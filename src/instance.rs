use std::{
    env, fs,
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    os::unix::{
        fs::{FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt},
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, OnceLock,
    },
    thread,
    time::Duration,
};

use fs2::FileExt;

const LOCK_NAME: &str = "ali-glass.lock";
const SOCKET_NAME: &str = "ali-glass.sock";
const TOGGLE_COMMAND: &[u8] = b"TOGGLE\n";

static INSTANCE_LISTENER: OnceLock<UnixListener> = OnceLock::new();
static TOGGLE_REQUESTED: OnceLock<Arc<AtomicBool>> = OnceLock::new();

pub enum AcquireResult {
    Primary(InstanceGuard),
    AlreadyRunning,
}

pub struct InstanceGuard {
    listener: UnixListener,
    _lock_file: File,
    socket_path: PathBuf,
    runtime_uid: u32,
}

impl InstanceGuard {
    /// Publishes the listener and starts the background thread that turns a
    /// second launch's `TOGGLE` command into a flag the app polls. Rune has no
    /// Iced-style subscription, so the flag (plus an optional [`Waker`] stored
    /// by the app) is how the event loop learns about the request.
    pub fn install(&self) -> io::Result<()> {
        let listener = self.listener.try_clone()?;
        INSTANCE_LISTENER.set(listener).map_err(|_| {
            io::Error::new(
                io::ErrorKind::AlreadyExists,
                "Ali Glass single-instance listener is already installed",
            )
        })?;

        let flag = Arc::new(AtomicBool::new(false));
        TOGGLE_REQUESTED
            .set(Arc::clone(&flag))
            .map_err(|_| {
                io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "Ali Glass toggle flag is already installed",
                )
            })?;

        thread::Builder::new()
            .name("ali-glass-ipc".to_owned())
            .spawn(move || {
                let Some(listener) = INSTANCE_LISTENER.get() else {
                    return;
                };
                let Ok(listener) = listener.try_clone() else {
                    return;
                };

                loop {
                    match listener.accept() {
                        Ok((mut stream, _)) => {
                            let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
                            let mut command = [0; TOGGLE_COMMAND.len()];

                            if stream.read_exact(&mut command).is_ok()
                                && command.as_slice() == TOGGLE_COMMAND
                            {
                                eprintln!("[dbg] IPC received TOGGLE, waking");
                                flag.store(true, Ordering::SeqCst);
                                if let Some(waker) = wake_handle() {
                                    (waker)();
                                }
                            }
                        }
                        Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                        Err(error) => {
                            eprintln!("Ali Glass: single-instance listener stopped: {error}");
                            break;
                        }
                    }
                }
            })?;

        Ok(())
    }
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        if let Ok(metadata) = fs::symlink_metadata(&self.socket_path) {
            if metadata.file_type().is_socket() && metadata.uid() == self.runtime_uid {
                let _ = fs::remove_file(&self.socket_path);
            }
        }
    }
}

pub fn acquire() -> io::Result<AcquireResult> {
    let runtime_dir = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "XDG_RUNTIME_DIR is not set; cannot create the single-instance socket",
            )
        })?;

    let runtime_metadata = fs::metadata(&runtime_dir)?;
    if !runtime_metadata.is_dir() || runtime_metadata.permissions().mode() & 0o077 != 0 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "XDG_RUNTIME_DIR must be a private directory owned by the current user",
        ));
    }

    if let Some(home) = env::var_os("HOME") {
        let home_metadata = fs::metadata(home)?;
        if runtime_metadata.uid() != home_metadata.uid() {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "XDG_RUNTIME_DIR and HOME have different owners",
            ));
        }
    }

    let lock_path = runtime_dir.join(LOCK_NAME);
    validate_existing_path(&lock_path, runtime_metadata.uid(), false)?;

    let lock_file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .mode(0o600)
        .open(&lock_path)?;
    let lock_metadata = lock_file.metadata()?;
    if !lock_metadata.is_file() || lock_metadata.uid() != runtime_metadata.uid() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "unexpected Ali Glass lock file",
        ));
    }
    fs::set_permissions(&lock_path, fs::Permissions::from_mode(0o600))?;

    match lock_file.try_lock_exclusive() {
        Ok(()) => create_primary(lock_file, &runtime_dir, runtime_metadata.uid()),
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
            wait_for_instance_or_takeover(lock_file, &runtime_dir, runtime_metadata.uid())
        }
        Err(error) => Err(error),
    }
}

fn create_primary(
    lock_file: File,
    runtime_dir: &Path,
    runtime_uid: u32,
) -> io::Result<AcquireResult> {
    let socket_path = runtime_dir.join(SOCKET_NAME);
    validate_existing_path(&socket_path, runtime_uid, true)?;

    match fs::symlink_metadata(&socket_path) {
        Ok(_) => fs::remove_file(&socket_path)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    let listener = UnixListener::bind(&socket_path)?;
    if let Err(error) = fs::set_permissions(&socket_path, fs::Permissions::from_mode(0o600)) {
        let _ = fs::remove_file(&socket_path);
        return Err(error);
    }

    Ok(AcquireResult::Primary(InstanceGuard {
        listener,
        _lock_file: lock_file,
        socket_path,
        runtime_uid,
    }))
}

fn wait_for_instance_or_takeover(
    lock_file: File,
    runtime_dir: &Path,
    runtime_uid: u32,
) -> io::Result<AcquireResult> {
    let socket_path = runtime_dir.join(SOCKET_NAME);

    for _ in 0..50 {
        match UnixStream::connect(&socket_path) {
            Ok(mut stream) => {
                stream.set_write_timeout(Some(Duration::from_secs(1)))?;
                stream.write_all(TOGGLE_COMMAND)?;
                return Ok(AcquireResult::AlreadyRunning);
            }
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::NotFound
                        | io::ErrorKind::ConnectionRefused
                        | io::ErrorKind::WouldBlock
                ) =>
            {
                match lock_file.try_lock_exclusive() {
                    Ok(()) => return create_primary(lock_file, runtime_dir, runtime_uid),
                    Err(lock_error) if lock_error.kind() == io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(20));
                    }
                    Err(lock_error) => return Err(lock_error),
                }
            }
            Err(error) => return Err(error),
        }
    }

    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "Ali Glass instance lock is busy, but its IPC socket did not become available",
    ))
}

fn validate_existing_path(path: &Path, runtime_uid: u32, socket: bool) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            let expected_type = if socket {
                metadata.file_type().is_socket()
            } else {
                metadata.is_file()
            };
            if !expected_type || metadata.uid() != runtime_uid {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "refusing to use an unexpected Ali Glass runtime path",
                ));
            }
            Ok(())
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// Consumes the pending single-instance toggle request, if any.
pub fn toggle_requested() -> bool {
    TOGGLE_REQUESTED
        .get()
        .map(|flag| flag.swap(false, Ordering::SeqCst))
        .unwrap_or(false)
}

/// The app registers its [`Waker`] here so the IPC thread can wake an idle
/// event loop as soon as a toggle arrives.
static WAKE_HANDLE: OnceLock<rune::Waker> = OnceLock::new();

fn wake_handle() -> Option<&'static rune::Waker> {
    WAKE_HANDLE.get()
}

pub fn register_waker(waker: rune::Waker) {
    let _ = WAKE_HANDLE.set(waker);
    eprintln!("[dbg] waker handle stored");
}