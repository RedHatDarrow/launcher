//! Three-layer configuration stack (SPEC 11.6, version 3.37).
//!
//! 1. **Default** — embedded in the binary (`config/default.toml` + the
//!    built-in themes). Loaded first as the baseline.
//! 2. **User** — `$XDG_CONFIG_HOME/ali-glass/config.toml` (fallback
//!    `~/.config/ali-glass/`), created on first launch. The user may edit it
//!    freely; it takes precedence over the default. The first-run copy holds
//!    commented-out examples only — no enabled keys — because the program
//!    already resolves every option from the embedded defaults.
//! 3. **Current** — `$XDG_STATE_HOME/ali-glass/config.toml` (fallback
//!    `~/.local/state/ali-glass/`). The Settings layout records the options
//!    changed during the session here (XDG Base Directory: `XDG_STATE_HOME`
//!    holds "user-specific state files ... preserved between different
//!    invocations"). It takes precedence over the user config and holds only
//!    the DIFFERENCE against the user layer (embedded default + the user's
//!    own edits) — never a full copy, which would be redundant duplication.
//!
//! Every layer holds all three configuration files — `config.toml`,
//! `theme_day.toml`, `theme_night.toml`. The default layer's copies are
//! embedded; the user layer is seeded with commented-out examples; the current
//! layer is seeded with empty stubs. Seeding never overwrites existing files.
//!
//! Merge order at load time (each overriding the previous):
//! default → built-in theme → user config → user theme file → current config
//! → current theme file.

use std::{
    env, fs,
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
};

use super::config::{DEFAULT_CONFIG, THEME_DAY_CONFIG, THEME_NIGHT_CONFIG};

/// Files every layer holds (requirement 4 of the three-layer design).
pub const LAYER_FILES: [&str; 3] = ["config.toml", "theme_day.toml", "theme_night.toml"];

/// Header of the user-layer files seeded on first launch (SPEC 11.6): the
/// layer starts with commented-out examples only, never enabled keys.
pub const USER_LAYER_HEADER: &str = "\
# Ali Glass — configuração do usuário (camada 2 de 3).
#
# Tem precedência sobre o padrão embutido no programa e é precedida pela
# camada de sessão (estado). Tudo o que pode ser modificado está listado
# abaixo, COMENTADO: descomente e ajuste as chaves que quiser. Chaves
# ausentes herdam o valor do padrão embutido no programa — por isso este
# arquivo começa sem nenhuma chave habilitada.
";

/// Header of the current-session-layer files (SPEC 11.6): the layer records
/// only the difference against the user layer, so it starts empty.
pub const CURRENT_LAYER_HEADER: &str = "\
# Ali Glass — configuração da sessão atual (camada 3 de 3, estado).
#
# Contém apenas a DIFERENÇA em relação à camada do usuário (padrão embutido
# + suas modificações): somente as chaves alteradas no layout Configurações
# aparecem aqui, enquanto a mudança não for gravada no config do usuário
# (ação do lápis). Esta camada tem precedência sobre a do usuário.
";

/// The user configuration directory (`$XDG_CONFIG_HOME/ali-glass`, fallback
/// `~/.config/ali-glass`).
pub fn user_dir() -> Option<PathBuf> {
    let base = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".config")))?;
    Some(base.join("ali-glass"))
}

/// The current-session configuration directory (`$XDG_STATE_HOME/ali-glass`,
/// fallback `~/.local/state/ali-glass`).
pub fn current_dir() -> Option<PathBuf> {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".local").join("state")))?;
    Some(base.join("ali-glass"))
}

/// Turn a configuration body into commented-out examples: every non-empty
/// line becomes a comment, so the file documents every key without enabling
/// any of them (SPEC 11.6: the user layer starts with examples only).
pub fn commented_example(body: &str) -> String {
    let mut out = String::with_capacity(body.len() * 2);
    for line in body.lines() {
        if line.trim().is_empty() {
            out.push('\n');
        } else {
            out.push_str("# ");
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn create_private_dir(directory: &Path) -> Result<(), String> {
    fs::create_dir_all(directory)
        .map_err(|error| format!("could not create {}: {error}", directory.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(directory, fs::Permissions::from_mode(0o700))
            .map_err(|error| format!("could not protect {}: {error}", directory.display()))?;
    }
    Ok(())
}

/// Seed the user layer (SPEC 11.6): `config.toml` plus the two theme files,
/// each holding the header plus the commented-out examples of its embedded
/// counterpart and NO enabled keys. Existing files are never overwritten.
pub fn seed_user_layer(directory: &Path) -> Result<(), String> {
    create_private_dir(directory)?;
    seed_example(directory, "config.toml", DEFAULT_CONFIG)?;
    seed_example(directory, "theme_day.toml", THEME_DAY_CONFIG)?;
    seed_example(directory, "theme_night.toml", THEME_NIGHT_CONFIG)?;
    Ok(())
}

fn seed_example(directory: &Path, name: &str, body: &str) -> Result<(), String> {
    let target = directory.join(name);
    if target.exists() {
        return Ok(());
    }
    write_private_file(&target, &format!("{USER_LAYER_HEADER}\n{}\n", commented_example(body)))
}

/// Seed the current-session layer (SPEC 11.6): the three files exist as empty
/// stubs — the layer records only the difference against the user layer, so
/// it never starts with a copy of anything. Existing files are never
/// overwritten.
pub fn seed_current_layer(directory: &Path) -> Result<(), String> {
    create_private_dir(directory)?;
    for name in LAYER_FILES {
        let target = directory.join(name);
        if target.exists() {
            continue;
        }
        write_private_file(&target, CURRENT_LAYER_HEADER)?;
    }
    Ok(())
}

/// Write `body` to `path` with private permissions (`0600` on Unix).
pub fn write_private_file(path: &Path, body: &str) -> Result<(), String> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .map_err(|error| format!("could not write {}: {error}", path.display()))?;
    file.write_all(body.as_bytes())
        .map_err(|error| format!("could not write {}: {error}", path.display()))?;
    Ok(())
}

/// Parse `path` as a TOML table. A missing file yields an empty table (the
/// layer contributes nothing); an invalid file is an error.
pub fn read_table(path: &Path) -> Result<toml::Value, String> {
    match fs::read_to_string(path) {
        Ok(source) => toml::from_str(&source)
            .map_err(|error| format!("invalid TOML in {}: {error}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(toml::Table::new().into()),
        Err(error) => Err(format!("could not read {}: {error}", path.display())),
    }
}

/// Serialize `table` into `directory`'s `config.toml` atomically (temporary
/// file + rename, `0600`), prefixed with `header` so the layer's seeded
/// comments survive programmatic writes. An empty table writes the header
/// alone (the current layer's steady state when nothing is modified).
pub fn write_config_table(
    directory: &Path,
    table: &toml::Value,
    header: &str,
) -> Result<(), String> {
    let body = toml::to_string(table)
        .map_err(|error| format!("could not serialize config layer: {error}"))?;
    let content = if body.trim().is_empty() {
        header.to_owned()
    } else {
        format!("{header}\n{body}")
    };
    let temp = directory.join("config.toml.tmp");
    write_private_file(&temp, &content)?;
    fs::rename(&temp, directory.join("config.toml"))
        .map_err(|error| format!("could not replace {}: {error}", temp.display()))
}

/// Set `path` to `value` inside `directory`'s `config.toml` (creating nested
/// tables), prefixed with `header`, written atomically.
pub fn set_key(
    directory: &Path,
    header: &str,
    path: &[&str],
    value: toml::Value,
) -> Result<(), String> {
    let config_path = directory.join("config.toml");
    let mut table = read_table(&config_path)?;
    set_nested(&mut table, path, value);
    write_config_table(directory, &table, header)
}

/// Remove `path` from `directory`'s `config.toml` (no-op when absent),
/// prefixed with `header`, written atomically.
pub fn remove_key(directory: &Path, header: &str, path: &[&str]) -> Result<(), String> {
    let config_path = directory.join("config.toml");
    let mut table = read_table(&config_path)?;
    remove_nested(&mut table, path);
    write_config_table(directory, &table, header)
}

/// Read the value at `path` from `directory`'s `config.toml`. Utility API for
/// the layer stack (exercised by the unit tests below); the running launcher
/// reads whole layers through `AppConfig` instead.
#[allow(dead_code)]
pub fn get_key(directory: &Path, path: &[&str]) -> Result<Option<toml::Value>, String> {
    let table = read_table(&directory.join("config.toml"))?;
    let mut current = &table;
    for segment in path {
        match current.get(*segment) {
            Some(value) => current = value,
            None => return Ok(None),
        }
    }
    Ok(Some(current.clone()))
}

pub(crate) fn set_nested(table: &mut toml::Value, path: &[&str], value: toml::Value) {
    let (last, parents) = path.split_last().expect("key path cannot be empty");
    let mut current = table;
    for segment in parents {
        current = current
            .as_table_mut()
            .expect("table root")
            .entry((*segment).to_owned())
            .or_insert_with(|| toml::Value::Table(toml::Table::new()));
    }
    if let Some(table_current) = current.as_table_mut() {
        table_current.insert((*last).to_owned(), value);
    }
}

pub(crate) fn remove_nested(table: &mut toml::Value, path: &[&str]) {
    let Some((last, parents)) = path.split_last() else {
        return;
    };
    let Some(root) = table.as_table_mut() else {
        return;
    };
    let mut current = root;
    for segment in parents {
        match current.get_mut(*segment).and_then(toml::Value::as_table_mut) {
            Some(next) => current = next,
            None => return,
        }
    }
    current.remove(*last);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ali-glass-layers-test-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn seed_user_layer_writes_commented_examples_only() {
        let dir = temp_dir("user-seed");
        seed_user_layer(&dir).unwrap();
        for name in LAYER_FILES {
            let body = fs::read_to_string(dir.join(name)).unwrap();
            // No enabled keys: every non-empty line is a comment, and the file
            // parses as an empty TOML table (the embedded defaults already
            // provide every value — SPEC 11.6).
            for line in body.lines() {
                assert!(
                    line.trim().is_empty() || line.starts_with('#'),
                    "{name} must hold commented examples only, found: {line}"
                );
            }
            let table: toml::Value = toml::from_str(&body).unwrap();
            assert!(
                table.as_table().unwrap().is_empty(),
                "{name} must carry no enabled keys"
            );
        }
        // The examples document the real keys (commented), e.g. the theme
        // selector from the embedded default config.
        let body = fs::read_to_string(dir.join("config.toml")).unwrap();
        assert!(
            body.contains("# theme = "),
            "examples must show the theme selector commented"
        );
        // Seeding never overwrites an existing file.
        fs::write(dir.join("config.toml"), "# edited\n").unwrap();
        seed_user_layer(&dir).unwrap();
        assert_eq!(fs::read_to_string(dir.join("config.toml")).unwrap(), "# edited\n");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let dir_mode = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
            let file_mode = fs::metadata(dir.join("config.toml")).unwrap().permissions().mode() & 0o777;
            assert_eq!(dir_mode, 0o700);
            assert_eq!(file_mode, 0o600);
        }
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn seed_current_layer_writes_empty_stubs_only() {
        let dir = temp_dir("current-seed");
        seed_current_layer(&dir).unwrap();
        for name in LAYER_FILES {
            let body = fs::read_to_string(dir.join(name)).unwrap();
            // The current layer is diff-only: it starts as a stub with no keys.
            let table: toml::Value = toml::from_str(&body).unwrap();
            assert!(
                table.as_table().unwrap().is_empty(),
                "{name} must start empty (diff-only layer)"
            );
        }
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn set_and_remove_keys_roundtrip() {
        let dir = temp_dir("keys");
        set_key(&dir, CURRENT_LAYER_HEADER, &["theme"], toml::Value::String("night".into())).unwrap();
        set_key(&dir, CURRENT_LAYER_HEADER, &["ui", "icons", "grid_mode"], "pages".into()).unwrap();
        assert_eq!(get_key(&dir, &["theme"]).unwrap().unwrap().as_str().unwrap(), "night");
        assert_eq!(
            get_key(&dir, &["ui", "icons", "grid_mode"]).unwrap().unwrap().as_str().unwrap(),
            "pages"
        );
        // The header survives programmatic writes.
        let body = fs::read_to_string(dir.join("config.toml")).unwrap();
        assert!(body.starts_with("# Ali Glass"));
        // A previously absent key reads as None.
        assert!(get_key(&dir, &["ui", "list", "icon_size"]).unwrap().is_none());

        remove_key(&dir, CURRENT_LAYER_HEADER, &["theme"]).unwrap();
        assert!(get_key(&dir, &["theme"]).unwrap().is_none());
        // Removing an absent key is a no-op, and the sibling survives.
        remove_key(&dir, CURRENT_LAYER_HEADER, &["theme"]).unwrap();
        assert_eq!(
            get_key(&dir, &["ui", "icons", "grid_mode"]).unwrap().unwrap().as_str().unwrap(),
            "pages"
        );
        // Removing the last key leaves the header-only stub.
        remove_key(&dir, CURRENT_LAYER_HEADER, &["ui"]).unwrap();
        let table: toml::Value = toml::from_str(&fs::read_to_string(dir.join("config.toml")).unwrap()).unwrap();
        assert!(table.as_table().unwrap().is_empty());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn read_table_tolerates_missing_file() {
        let dir = temp_dir("missing");
        let table = read_table(&dir.join("config.toml")).unwrap();
        assert!(table.as_table().unwrap().is_empty());
        fs::remove_dir_all(&dir).ok();
    }
}