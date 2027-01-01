//! Persistent UI session state (SPEC 11.7).
//!
//! The XDG Base Directory Specification designates `$XDG_STATE_HOME` for
//! "user-specific state files ... that need to be preserved between different
//! invocations of the application" (examples in the spec: application history,
//! recently used files, all kinds of saved state). That is exactly what the
//! launcher's interface choices are: the last presentation layout opened and
//! the theme that was active. They live here — NOT in the configuration
//! directory — so `config.toml` keeps the static preferences and the state
//! file carries only the session deltas.
//!
//! The file is `$XDG_STATE_HOME/ali-glass/state.toml` (fallback
//! `~/.local/state/ali-glass/state.toml`), written atomically (temporary file
//! + rename) with the same privacy policy as the configuration (directory
//! `0700`, file `0600`). State is non-essential: a missing, unreadable,
//! foreign-schema or invalid file is ignored and the launcher starts from the
//! configuration; write failures are diagnosed, never fatal.

use std::{
    env, fs,
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::config::AppConfig;

/// Comment header written above the serialized state so the file stays
/// self-explanatory when the user inspects it.
const HEADER: &str = "\
# Ali Glass — estado da interface da sessão anterior.
# Gerado automaticamente pelo lançador; valores inválidos são ignorados na carga.
# Schema: schema_version + [interface] { last_view_mode, active_theme, grid_mode,
#         icon_sizes { icons, cards, list, settings } }.
";

/// The persisted session state. `schema_version` guards the structure; new
/// domains of persisted state (for example the future library organization)
/// should arrive as new tables, not by changing these fields.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiState {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default)]
    pub interface: InterfaceState,
}

fn default_schema_version() -> u32 {
    1
}

/// The interface choices worth carrying into the next session. Each key is
/// optional: an absent key means "no session state for this choice", so the
/// configuration value is used unchanged.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterfaceState {
    /// Last presentation layout opened: `icons`, `cards` or `list`. The
    /// Settings panel never counts as the last layout used (SPEC 11.7), so
    /// this key is never written as `settings` and a recorded `settings`
    /// value (from an earlier build) is ignored on load.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_view_mode: Option<String>,
    /// Theme active in the last session: `day` or `night`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_theme: Option<String>,
    /// Icon grid style in the last session: `scroll` (continuous scroll) or
    /// `pages` (paged Launchpad distribution). Persisted so the chosen
    /// distribution survives re-execution (SPEC 7.2 / 11.7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grid_mode: Option<String>,
    /// Per-layout icon sizes (px) chosen in the Settings layout (SPEC 7.2 /
    /// 11.7). Each key is optional: an absent entry keeps the configured size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_sizes: Option<IconSizes>,
}

/// Per-layout icon size overrides (logical pixels), as chosen through the
/// Settings layout's icon-size cards. Every entry is optional so a state file
/// written by an earlier build (without this table) stays valid.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IconSizes {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icons: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cards: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<u32>,
}

impl UiState {
    /// Build a state snapshot from the last presentation layout (if any), the
    /// theme name and the icon grid style. The layout is `None` when no
    /// presentation layout has been opened — Settings never counts as the last
    /// layout used (SPEC 11.7), so the key is simply omitted and the
    /// configuration default stays in effect for the next session.
    pub fn new(
        last_presentation_layout: Option<&str>,
        theme: &str,
        grid_mode: &str,
        icon_sizes: IconSizes,
    ) -> Self {
        Self {
            schema_version: 1,
            interface: InterfaceState {
                last_view_mode: last_presentation_layout.map(str::to_owned),
                active_theme: Some(theme.to_owned()),
                grid_mode: Some(grid_mode.to_owned()),
                icon_sizes: Some(icon_sizes),
            },
        }
    }

    /// Load the session state from `$XDG_STATE_HOME`. `None` when the state is
    /// unavailable or unusable (see the module docs: state is non-essential).
    pub fn load() -> Option<Self> {
        let path = state_path()?;
        load_from(&path)
    }

    /// Persist the state atomically under `$XDG_STATE_HOME`. The error is for
    /// diagnostics only; callers log it and keep running.
    pub fn save(&self) -> Result<(), String> {
        let directory = state_dir()
            .ok_or_else(|| "neither XDG_STATE_HOME nor HOME is available".to_owned())?;
        write_state(&directory, self)
    }

    /// Persist into an explicit directory (test seam; production uses `save`).
    #[cfg(test)]
    pub fn save_into(&self, directory: &Path) -> Result<(), String> {
        write_state(directory, self)
    }
}

/// `$XDG_STATE_HOME/ali-glass`, falling back to `~/.local/state/ali-glass`
/// (XDG Base Directory Specification). `None` when neither the environment
/// variable nor `HOME` yields a usable absolute path.
fn state_dir() -> Option<PathBuf> {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            env::var_os("HOME").map(|home| Path::new(&home).join(".local").join("state"))
        })?;
    Some(base.join("ali-glass"))
}

fn state_path() -> Option<PathBuf> {
    Some(state_dir()?.join("state.toml"))
}

/// Parse a state file. Any problem (missing, unreadable, invalid TOML, unknown
/// fields, foreign schema version) yields `None` so startup never breaks.
fn load_from(path: &Path) -> Option<UiState> {
    let source = fs::read_to_string(path).ok()?;
    let parsed: UiState = toml::from_str(&source).ok()?;
    if parsed.schema_version != 1 {
        return None;
    }
    Some(parsed)
}

/// Write the state atomically: serialize into a temporary file in the target
/// directory, then rename over `state.toml` (atomic on POSIX). Directory
/// `0700`, file `0600`, matching the configuration folder's policy (SPEC 11.3).
fn write_state(directory: &Path, state: &UiState) -> Result<(), String> {
    fs::create_dir_all(directory)
        .map_err(|error| format!("could not create {}: {error}", directory.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(directory, fs::Permissions::from_mode(0o700))
            .map_err(|error| format!("could not protect {}: {error}", directory.display()))?;
    }

    let body = format!(
        "{HEADER}{}",
        toml::to_string(state)
            .map_err(|error| format!("could not serialize state: {error}"))?
    );
    let temp = directory.join("state.toml.tmp");
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(&temp)
        .map_err(|error| format!("could not write {}: {error}", temp.display()))?;
    file.write_all(body.as_bytes())
        .and_then(|_| file.sync_all())
        .map_err(|error| format!("could not write {}: {error}", temp.display()))?;
    fs::rename(&temp, directory.join("state.toml"))
        .map_err(|error| format!("could not replace state file: {error}"))?;
    Ok(())
}

/// The presentation layout a session state selects, when it carries a valid
/// one. `settings` is deliberately not valid: Settings is not a presentation
/// layout and never counts as the last layout used (SPEC 11.7); a state file
/// written by an earlier build that recorded `settings` is ignored.
fn valid_view_mode(value: &str) -> bool {
    matches!(value, "icons" | "cards" | "list")
}

/// The theme a session state selects, when it carries a valid one.
fn valid_theme(value: &str) -> bool {
    matches!(value, "day" | "night")
}

/// The icon grid style a session state selects, when it carries a valid one.
fn valid_grid_mode(value: &str) -> bool {
    matches!(value, "scroll" | "pages")
}

/// Bounds for a persisted icon size (SPEC 7.2): sane icon pixel sizes only.
/// Anything outside the range (or missing) keeps the configured size.
pub const ICON_SIZE_MIN: u32 = 32;
pub const ICON_SIZE_MAX: u32 = 512;

fn valid_icon_size(value: u32) -> bool {
    (ICON_SIZE_MIN..=ICON_SIZE_MAX).contains(&value)
}

/// Apply a session state to a configuration loaded from disk (SPEC 11.7):
///
/// - `active_theme` overrides the configured theme — the configuration is
///   re-loaded with the matching theme overlay, exactly like the runtime
///   theme toggle;
/// - `last_view_mode` overrides `ui.default_view` for this session;
/// - `grid_mode` overrides `ui.icons.grid_mode` for this session (the icon
///   grid distribution the user chose last time, SPEC 7.2).
///
/// Invalid or unknown values are ignored so a corrupted state file can never
/// break startup; the configuration values remain in effect.
pub fn apply_session(config: AppConfig, session: &UiState) -> AppConfig {
    let mut config = config;
    if let Some(theme) = session.interface.active_theme.as_deref() {
        if valid_theme(theme) && theme != config.theme {
            match AppConfig::reload_with_theme(theme) {
                Ok(reloaded) => config = reloaded,
                Err(error) => {
                    eprintln!("Ali Glass: session theme '{theme}' could not be applied: {error}");
                }
            }
        }
    }
    if let Some(mode) = session.interface.last_view_mode.as_deref() {
        if valid_view_mode(mode) {
            config.ui.default_view = mode.to_owned();
        }
    }
    if let Some(grid_mode) = session.interface.grid_mode.as_deref() {
        if valid_grid_mode(grid_mode) {
            config.ui.icons.grid_mode = grid_mode.to_owned();
        }
    }
    if let Some(sizes) = session.interface.icon_sizes.as_ref() {
        if let Some(value) = sizes.icons.filter(|v| valid_icon_size(*v)) {
            config.ui.icons.icon_size = value as f32;
        }
        if let Some(value) = sizes.cards.filter(|v| valid_icon_size(*v)) {
            config.ui.cards.icon_size = value as f32;
        }
        if let Some(value) = sizes.list.filter(|v| valid_icon_size(*v)) {
            config.ui.list.icon_size = value as f32;
        }
        if let Some(value) = sizes.settings.filter(|v| valid_icon_size(*v)) {
            config.ui.settings.icon_size = value as f32;
        }
    }
    config
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh temporary directory for hermetic state-file tests.
    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ali-glass-state-test-{name}-{}-{}",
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
    fn roundtrip_save_and_load() {
        let dir = temp_dir("roundtrip");
        let state = UiState::new(Some("cards"), "night", "pages", IconSizes::default());
        state.save_into(&dir).unwrap();

        let loaded = load_from(&dir.join("state.toml")).expect("saved state must load");
        assert_eq!(loaded.schema_version, 1);
        assert_eq!(loaded.interface.last_view_mode.as_deref(), Some("cards"));
        assert_eq!(loaded.interface.active_theme.as_deref(), Some("night"));
        assert_eq!(loaded.interface.grid_mode.as_deref(), Some("pages"));
        // The atomic write leaves no temporary file behind.
        assert!(!dir.join("state.toml.tmp").exists());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn missing_or_invalid_state_is_ignored() {
        let dir = temp_dir("ignored");
        assert!(load_from(&dir.join("state.toml")).is_none());

        fs::write(dir.join("state.toml"), "not [ valid toml").unwrap();
        assert!(load_from(&dir.join("state.toml")).is_none());

        fs::write(dir.join("state.toml"), "schema_version = 99\n").unwrap();
        assert!(load_from(&dir.join("state.toml")).is_none());

        fs::write(dir.join("state.toml"), "unexpected_key = 1\n").unwrap();
        assert!(load_from(&dir.join("state.toml")).is_none());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn partial_state_keeps_other_choices_unset() {
        let dir = temp_dir("partial");
        fs::write(
            dir.join("state.toml"),
            "schema_version = 1\n\n[interface]\nlast_view_mode = \"cards\"\n",
        )
        .unwrap();
        let loaded = load_from(&dir.join("state.toml")).expect("valid state must load");
        assert_eq!(loaded.interface.last_view_mode.as_deref(), Some("cards"));
        assert_eq!(loaded.interface.active_theme, None);
        fs::remove_dir_all(&dir).ok();
    }

    #[cfg(unix)]
    #[test]
    fn save_uses_private_directory_and_file() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp_dir("perms");
        UiState::new(Some("icons"), "day", "scroll", IconSizes::default())
            .save_into(&dir)
            .unwrap();

        let dir_mode = fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
        let file_mode =
            fs::metadata(dir.join("state.toml")).unwrap().permissions().mode() & 0o777;
        assert_eq!(dir_mode, 0o700);
        assert_eq!(file_mode, 0o600);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn apply_session_overrides_layout_and_ignores_invalid_values() {
        let mut config = AppConfig::defaults();
        config.ui.default_view = "icons".to_owned();

        // A valid layout override is applied; an invalid theme is ignored so
        // the configuration theme ("day") stays in effect.
        let session = UiState {
            schema_version: 1,
            interface: InterfaceState {
                last_view_mode: Some("cards".to_owned()),
                active_theme: Some("bogus".to_owned()),
                grid_mode: None,
                icon_sizes: None,
            },
        };
        let applied = apply_session(config.clone(), &session);
        assert_eq!(applied.ui.default_view, "cards");
        assert_eq!(applied.theme, "day");

        // An invalid layout is ignored too.
        let session = UiState {
            schema_version: 1,
            interface: InterfaceState {
                last_view_mode: Some("carousel".to_owned()),
                active_theme: None,
                grid_mode: None,
                icon_sizes: None,
            },
        };
        let applied = apply_session(config, &session);
        assert_eq!(applied.ui.default_view, "icons");
    }

    /// The icon grid style is a session choice (SPEC 7.2 / 11.7): a persisted
    /// `pages`/`scroll` value overrides the configured distribution, an invalid
    /// recorded value is ignored so the configuration stays in effect.
    #[test]
    fn grid_mode_roundtrips_and_invalid_values_are_ignored() {
        let dir = temp_dir("grid-mode");
        UiState::new(Some("icons"), "day", "pages", IconSizes::default())
            .save_into(&dir)
            .unwrap();
        let loaded = load_from(&dir.join("state.toml")).expect("state must load");
        assert_eq!(loaded.interface.grid_mode.as_deref(), Some("pages"));

        let configured = AppConfig::defaults();
        assert_eq!(configured.ui.icons.grid_mode, "scroll");
        let applied = apply_session(configured.clone(), &loaded);
        assert_eq!(applied.ui.icons.grid_mode, "pages");

        // An invalid recorded grid mode leaves the configuration in effect.
        let session = UiState {
            schema_version: 1,
            interface: InterfaceState {
                last_view_mode: None,
                active_theme: None,
                grid_mode: Some("carousel".to_owned()),
                icon_sizes: None,
            },
        };
        let applied = apply_session(configured, &session);
        assert_eq!(applied.ui.icons.grid_mode, "scroll");
        fs::remove_dir_all(&dir).ok();
    }

    /// A state file written by an older build without `grid_mode` still loads:
    /// the missing key means "no session state for this choice" and the
    /// configuration value remains (SPEC 11.7 schema rules).
    #[test]
    fn legacy_state_without_grid_mode_loads() {
        let dir = temp_dir("legacy-grid");
        fs::write(
            dir.join("state.toml"),
            "schema_version = 1\n\n[interface]\nlast_view_mode = \"cards\"\nactive_theme = \"night\"\n",
        )
        .unwrap();
        let loaded = load_from(&dir.join("state.toml")).expect("legacy state must load");
        assert_eq!(loaded.interface.last_view_mode.as_deref(), Some("cards"));
        assert_eq!(loaded.interface.active_theme.as_deref(), Some("night"));
        assert_eq!(loaded.interface.grid_mode, None);
        // The configured grid mode survives a legacy state without the key.
        // The session used here carries no theme override on purpose: a theme
        // change routes through `reload_with_theme`, which resolves the real
        // config layers of the machine running the tests and would make this
        // assertion environment-dependent.
        let mut configured = AppConfig::defaults();
        configured.ui.icons.grid_mode = "pages".to_owned();
        let session = UiState {
            schema_version: 1,
            interface: InterfaceState {
                last_view_mode: Some("cards".to_owned()),
                active_theme: None,
                grid_mode: None,
                icon_sizes: None,
            },
        };
        let applied = apply_session(configured, &session);
        assert_eq!(applied.ui.default_view, "cards");
        assert_eq!(applied.ui.icons.grid_mode, "pages");
        fs::remove_dir_all(&dir).ok();
    }

    /// Per-layout icon sizes round-trip through the state file and override
    /// the configuration on load; out-of-range or missing entries keep the
    /// configured size (SPEC 7.2 / 11.7).
    #[test]
    fn icon_sizes_roundtrip_and_override_configuration() {
        let dir = temp_dir("icon-sizes");
        let sizes = IconSizes {
            icons: Some(192),
            cards: Some(128),
            list: None,
            settings: Some(64),
        };
        UiState::new(Some("icons"), "day", "scroll", sizes)
            .save_into(&dir)
            .unwrap();
        let loaded = load_from(&dir.join("state.toml")).expect("state must load");
        let applied = apply_session(AppConfig::defaults(), &loaded);
        assert_eq!(applied.ui.icons.icon_size, 192.0);
        assert_eq!(applied.ui.cards.icon_size, 128.0);
        assert_eq!(applied.ui.settings.icon_size, 64.0);
        // `list` was absent: the configured size stays in effect.
        assert_eq!(applied.ui.list.icon_size, AppConfig::defaults().ui.list.icon_size);

        // An out-of-range recorded size is ignored.
        let session = UiState {
            schema_version: 1,
            interface: InterfaceState {
                last_view_mode: None,
                active_theme: None,
                grid_mode: None,
                icon_sizes: Some(IconSizes {
                    icons: Some(5),
                    ..Default::default()
                }),
            },
        };
        let applied = apply_session(AppConfig::defaults(), &session);
        assert_eq!(applied.ui.icons.icon_size, AppConfig::defaults().ui.icons.icon_size);
        fs::remove_dir_all(&dir).ok();
    }

    /// Settings never counts as the last layout used (SPEC 11.7): a state
    /// snapshot without a presentation layout omits the key, and a recorded
    /// `settings` value (legacy state file) is ignored on load.
    #[test]
    fn settings_never_counts_as_last_layout() {
        let dir = temp_dir("settings-not-last");

        // Writing without a presentation layout omits `last_view_mode` and
        // keeps the theme choice; the configuration default stays in effect.
        let state = UiState::new(None, "night", "scroll", IconSizes::default());
        state.save_into(&dir).unwrap();
        let source = fs::read_to_string(dir.join("state.toml")).unwrap();
        // The header comment mentions the schema's key names, so check the
        // assignment form, not a bare substring.
        assert!(
            !source.contains("last_view_mode ="),
            "last_view_mode must be omitted when no presentation layout was used"
        );
        let loaded = load_from(&dir.join("state.toml")).expect("state must load");
        assert_eq!(loaded.interface.last_view_mode, None);
        assert_eq!(loaded.interface.active_theme.as_deref(), Some("night"));

        // A legacy state file recording `settings` is ignored as a layout.
        fs::write(
            dir.join("state.toml"),
            "schema_version = 1\n\n[interface]\nlast_view_mode = \"settings\"\n",
        )
        .unwrap();
        let applied = apply_session(AppConfig::defaults(), &load_from(&dir.join("state.toml")).unwrap());
        assert_eq!(applied.ui.default_view, "icons");
        fs::remove_dir_all(&dir).ok();
    }
}