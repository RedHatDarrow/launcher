use std::{fs, path::Path};

use crate::easing::CubicBezier;
use rune::Color;
use serde::Deserialize;

pub(crate) const DEFAULT_CONFIG: &str = include_str!("../config/default.toml");
pub(crate) const THEME_DAY_CONFIG: &str = include_str!("../config/theme_day.toml");
pub(crate) const THEME_NIGHT_CONFIG: &str = include_str!("../config/theme_night.toml");

/// Built-in theme overlays keyed by the `theme` selector in config.toml.
fn builtin_theme(name: &str) -> Option<&'static str> {
    match name {
        "day" => Some(THEME_DAY_CONFIG),
        "night" => Some(THEME_NIGHT_CONFIG),
        _ => None,
    }
}

/// Parse a built-in theme overlay into a TOML table.
fn parse_theme(name: &str) -> Result<toml::Value, String> {
    let source = builtin_theme(name)
        .ok_or_else(|| format!("unknown theme '{name}'; expected 'day' or 'night'"))?;
    toml::from_str(source).map_err(|error| format!("invalid theme '{name}': {error}"))
}

/// Load a theme overlay for `name`. A user file `<config_dir>/theme_<name>.toml`
/// takes precedence over the built-in overlay with the same name.
fn load_theme_overlay(directory: &Path, name: &str) -> Result<toml::Value, String> {
    let user_path = directory.join(format!("theme_{name}.toml"));
    if user_path.is_file() {
        let source = fs::read_to_string(&user_path)
            .map_err(|error| format!("could not read {}: {error}", user_path.display()))?;
        return toml::from_str(&source)
            .map_err(|error| format!("invalid TOML in {}: {error}", user_path.display()));
    }
    parse_theme(name)
}

fn default_theme() -> String {
    "day".to_owned()
}

/// Empty table for the `#[serde(skip, default = ...)]` layer snapshots.
fn empty_table() -> toml::Value {
    toml::Value::Table(toml::Table::new())
}

/// The Settings-layout option keys that can be recorded in the current session
/// layer and persisted back to the user config with the pencil action
/// (SPEC 11.6, three-layer configuration stack).
pub const KEY_THEME: &[&str] = &["theme"];
pub const KEY_GRID_MODE: &[&str] = &["ui", "icons", "grid_mode"];
pub const KEY_MINIMALIST: &[&str] = &["ui", "minimalist"];
pub const KEY_ICON_SIZE_ICONS: &[&str] = &["ui", "icons", "icon_size"];
pub const KEY_ICON_SIZE_CARDS: &[&str] = &["ui", "cards", "icon_size"];
pub const KEY_ICON_SIZE_LIST: &[&str] = &["ui", "list", "icon_size"];
pub const KEY_ICON_SIZE_SETTINGS: &[&str] = &["ui", "settings", "icon_size"];

/// The Settings-layout option key a presentation layout's icon-size card
/// records (SPEC 11.6).
pub fn icon_size_key(layout: &str) -> &'static [&'static str] {
    match layout {
        "cards" => KEY_ICON_SIZE_CARDS,
        "list" => KEY_ICON_SIZE_LIST,
        "settings" => KEY_ICON_SIZE_SETTINGS,
        _ => KEY_ICON_SIZE_ICONS,
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    pub schema_version: u32,
    /// Layer snapshots for the Settings layout's modification markers
    /// (SPEC 11.6): `user_effective` is the default + theme + user config
    /// merged (the value the user config resolves to), and `current_overlay`
    /// is the current-session layer's `config.toml` (the options changed in
    /// the Settings layout). Not part of the file format.
    #[serde(skip, default = "empty_table")]
    pub user_effective: toml::Value,
    #[serde(skip, default = "empty_table")]
    pub current_overlay: toml::Value,
    /// Active theme overlay ("day" or "night"). Theme colors/opacities live in
    /// theme_*.toml and are merged over config.toml at load time.
    #[serde(default = "default_theme")]
    pub theme: String,
    pub launcher: LauncherConfig,
    pub backend: BackendConfig,
    pub layer_shell: LayerShellConfig,
    pub window_fallback: WindowFallbackConfig,
    pub rendering: RenderingConfig,
    pub layout: LayoutConfig,
    pub animation: AnimationConfig,
    pub background: BackgroundConfig,
    pub sheet: SheetConfig,
    pub colors: TextColors,
    pub ui: UiConfig,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LauncherConfig {
    pub namespace: String,
    pub close_on_escape: bool,
    pub close_on_backdrop_click: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackendConfig {
    pub mode: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayerShellConfig {
    pub layer: String,
    pub output: String,
    pub keyboard_interactivity: String,
    pub exclusive_zone: i32,
    pub margin_top: i32,
    pub margin_right: i32,
    pub margin_bottom: i32,
    pub margin_left: i32,
    pub surface_width: u32,
    pub surface_height: u32,
    pub anchors: Vec<String>,
    pub events_transparent: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowFallbackConfig {
    pub enabled: bool,
    pub fullscreen: bool,
    pub decorations: bool,
    pub transparent: bool,
    pub resizable: bool,
    pub position: String,
    pub initial_width: u32,
    pub initial_height: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenderingConfig {
    pub antialiasing: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayoutConfig {
    pub screen_fraction: f32,
    pub preserve_screen_aspect_ratio: bool,
    pub max_width: f32,
    pub max_height: f32,
    pub max_size_unit: String,
    pub padding_left: f32,
    pub padding_right: f32,
    pub padding_top: f32,
    pub padding_bottom: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimationConfig {
    pub curves: AnimationCurvesConfig,
    pub backdrop_fade_ms: u64,
    pub sheet_delay_ms: u64,
    pub sheet_growth_ms: u64,
    pub sheet_initial_scale: f32,
    pub sheet_settle_start_scale: f32,
    pub sheet_initial_vertical_offset_percent: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimationCurvesConfig {
    pub backdrop_fade: CubicBezier,
    pub sheet_scale: CubicBezier,
    pub sheet_position: CubicBezier,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BackgroundConfig {
    pub covers_output: bool,
    pub color: String,
    pub opacity: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SheetConfig {
    pub color: String,
    pub opacity: f32,
    pub corner_shape: String,
    pub corner_exponent: f32,
    pub corner_segments_per_corner: usize,
    pub corner_radius_ratio: f32,
    pub corner_radius_min: f32,
    pub corner_radius_max: f32,
    pub border_color: String,
    pub border_opacity: f32,
    pub border_width: f32,
    pub shadow: ShadowConfig,
    pub top_highlight: TopHighlightConfig,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShadowConfig {
    pub enabled: bool,
    pub color: String,
    pub layers: usize,
    pub opacity_per_layer: f32,
    pub spread_start: f32,
    pub spread_step: f32,
    pub y_offset_start: f32,
    pub y_offset_step: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TopHighlightConfig {
    pub enabled: bool,
    pub color: String,
    pub opacity: f32,
    pub width: f32,
    pub y_offset: f32,
    pub start_x_fraction: f32,
    pub end_x_fraction: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextColors {
    pub text_primary: String,
    pub text_secondary: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiConfig {
    pub default_view: String,
    /// Minimalist mode (SPEC 3.55): hides the sheet heading and the layout
    /// switch, moving layout navigation into the search bar itself.
    pub minimalist: bool,
    pub heading: String,
    pub search_placeholder: String,
    pub empty_state_text: String,
    pub empty_state_font_size: f32,
    pub heading_title_size: f32,
    pub heading_subtitle_size: f32,
    pub heading_text_spacing: f32,
    pub heading_content_spacing: f32,
    pub search: SearchUiConfig,
    pub mode_switch: ModeSwitchConfig,
    pub icons: IconsUiConfig,
    pub cards: CardsUiConfig,
    pub list: ListUiConfig,
    pub settings: SettingsUiConfig,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchUiConfig {
    pub font_size: f32,
    pub padding_vertical: f32,
    pub padding_horizontal: f32,
    pub corner_radius: f32,
    pub background_color: String,
    pub background_opacity: f32,
    pub border_color: String,
    pub border_opacity: f32,
    pub border_width: f32,
    pub selection_color: String,
    pub selection_opacity: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModeSwitchConfig {
    pub label_icons: String,
    pub label_cards: String,
    pub label_list: String,
    pub label_settings: String,
    pub gap: f32,
    pub font_size: f32,
    /// Font size of the glyph painted inside each icon-only switch button. The
    /// switch no longer shows text labels; each layout is a glyph instead.
    /// Default doubled to 36.0 at the user's request.
    pub icon_font_size: f32,
    pub padding_vertical: f32,
    pub padding_horizontal: f32,
    pub corner_radius: f32,
    /// Blue selection pill of the active mode. Selection combines this
    /// background with the inverted icon color (glyph painted in the sheet
    /// color instead of the primary text color).
    pub active_background_color: String,
    pub active_background_opacity: f32,
    pub inactive_background_color: String,
    pub inactive_background_opacity: f32,
    pub hover_background_color: String,
    pub hover_background_opacity: f32,
    pub border_color: String,
    pub border_opacity: f32,
    pub border_width: f32,
}

/// Typography anchors (SPEC 3.50): the default icon size of each layout, as
/// mirrored from `config/default.toml` (asserted by
/// `typography_anchors_match_the_embedded_defaults`). Each layout renders its
/// main label at the icons-grid reference size at its own default icon size,
/// so the whole interface shares one resting typography and scales with the
/// icon proportionally.
pub const REFERENCE_ICON_SIZE: f32 = 128.0;
pub const CARDS_DEFAULT_ICON_SIZE: f32 = 96.0;
pub const LIST_DEFAULT_ICON_SIZE: f32 = 80.0;
pub const SETTINGS_DEFAULT_ICON_SIZE: f32 = 80.0;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IconsUiConfig {
    pub columns: usize,
    /// Rows per page in the LaunchOS paged distribution (`grid_mode = "pages"`).
    /// One page holds `columns * rows` apps; overflow moves to the next page.
    /// Ignored in `"scroll"` mode, where every row flows in one scrollable list.
    pub rows: usize,
    /// How the icon grid distributes overflow: `"scroll"` (one scrollable grid)
    /// or `"pages"` (LaunchOS-style fixed pages with a page indicator).
    pub grid_mode: String,
    /// Maximum grid width in logical pixels. The grid never grows past this, so
    /// on large displays it stays a compact, scannable block instead of stretching
    /// across the whole sheet (LaunchOS "maximum width of the grid").
    pub max_grid_width: f32,
    pub column_spacing: f32,
    pub row_spacing: f32,
    pub tile_width: f32,
    pub icon_size: f32,
    pub icon_corner_radius: f32,
    pub icon_border_color: String,
    pub icon_border_opacity: f32,
    pub icon_border_width: f32,
    // SPEC 3.51: the symbol inside a tile is not a key — it is 50% of the icon
    // size (ui.rs::tile_glyph_size), perfectly centred in the tile.
    pub icon_label_spacing: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardsUiConfig {
    pub columns: usize,
    pub column_spacing: f32,
    pub row_spacing: f32,
    // SPEC 3.49: the card width is not a key — it is derived from the icon size
    // (`3 x icon_size + 2 x padding`, see ui.rs::cards_card_width).
    pub padding: f32,
    pub icon_size: f32,
    pub icon_corner_radius: f32,
    // SPEC 3.51: the card symbol is 50% of the icon size (ui.rs::tile_glyph_size).
    pub icon_text_spacing: f32,
    // SPEC 3.48: title/description/category font sizes are not keys — they
    // derive from the icons-grid proportion (ui.rs::proportional_font_sizes).
    pub text_spacing: f32,
    pub surface_color: String,
    pub surface_opacity: f32,
    pub border_color: String,
    pub border_opacity: f32,
    pub border_width: f32,
    pub surface_corner_radius: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListUiConfig {
    pub row_spacing: f32,
    pub padding_vertical: f32,
    pub padding_horizontal: f32,
    pub icon_size: f32,
    pub icon_corner_radius: f32,
    // SPEC 3.51: the row symbol is 50% of the icon size (ui.rs::tile_glyph_size).
    // SPEC 3.48: title/category font sizes derive from the icons-grid
    // proportion (ui.rs::proportional_font_sizes); no longer configuration.
    pub text_spacing: f32,
    pub icon_text_spacing: f32,
    pub disclosure_glyph: String,
    pub disclosure_glyph_size: f32,
    pub surface_color: String,
    pub surface_opacity: f32,
    pub border_color: String,
    pub border_opacity: f32,
    pub border_width: f32,
    pub surface_corner_radius: f32,
}

/// Presentation settings for the Settings layout. The layout mirrors the List
/// row structure (icon + title + description + trailing value chip) so the two
/// presentations stay visually consistent.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsUiConfig {
    /// Number of columns in the Settings card grid. The Settings layout is
    /// presented like the Cards layout (fixed-width cards in a centred grid),
    /// with two columns by user request. Each card takes half of the available
    /// content width; if that half would be narrower than the minimum card width
    /// (physical `min_card_width_inches` from the kernel EDID, or the
    /// `min_card_width_fallback_fraction` fallback when the EDID is unavailable)
    /// the grid collapses to one full-width column.
    pub columns: usize,
    pub column_spacing: f32,
    /// Minimum real-world card width, in inches of physical screen width. The
    /// grid collapses from two half-width columns to one full-width column when a
    /// half-width card would be narrower than this. The physical size comes from
    /// the kernel EDID (window-manager independent; see src/screen.rs).
    pub min_card_width_inches: f32,
    /// Fallback minimum card width, as a fraction of the screen's logical width
    /// (0.10 = 10% of the screen). Used only when the kernel reports no usable
    /// physical size (no EDID data); 0 disables the fallback so the grid never
    /// collapses (SPEC 7.2).
    pub min_card_width_fallback_fraction: f32,
    pub row_spacing: f32,
    pub padding_vertical: f32,
    pub padding_horizontal: f32,
    pub icon_size: f32,
    pub icon_corner_radius: f32,
    // SPEC 3.51: the card symbol is 50% of the icon size (ui.rs::tile_glyph_size).
    // SPEC 3.48: title/description/value font sizes derive from the
    // icons-grid proportion (ui.rs::proportional_font_sizes); no longer
    // configuration.
    pub text_spacing: f32,
    pub icon_text_spacing: f32,
    pub surface_color: String,
    pub surface_opacity: f32,
    pub border_color: String,
    pub border_opacity: f32,
    pub border_width: f32,
    pub surface_corner_radius: f32,
}

impl AppConfig {
    /// Parse the embedded defaults. The embedded TOML is validated by tests;
    /// the user-layer files seeded on first launch are commented-out examples
    /// of this baseline (SPEC 11.6), never copies of enabled keys.
    pub fn defaults() -> Self {
        let mut merged: toml::Value =
            toml::from_str(DEFAULT_CONFIG).expect("embedded defaults must be valid");
        let theme = parse_theme("day").expect("embedded day theme must be valid");
        merge_values(&mut merged, &theme);
        let mut config: Self = merged
            .clone()
            .try_into()
            .expect("embedded Ali Glass defaults must be valid");
        config.user_effective = merged;
        config
    }

    /// Build the full three-layer stack (SPEC 11.6): embedded default →
    /// built-in theme → user config → user theme file → current-session
    /// config → current theme file. `theme_override` forces the theme name
    /// (runtime theme switch); otherwise the selector is resolved from the
    /// current layer first, then the user layer, then the default.
    fn build(theme_override: Option<&str>) -> Result<Self, String> {
        let user_directory = crate::layers::user_dir()
            .ok_or_else(|| "neither XDG_CONFIG_HOME nor HOME is available".to_owned())?;
        let current_directory = crate::layers::current_dir()
            .ok_or_else(|| "neither XDG_STATE_HOME nor HOME is available".to_owned())?;

        // Layer seeding (SPEC 11.6): the user layer starts with commented-out
        // examples only (no enabled keys — the embedded defaults already
        // resolve every option); the current-session layer starts as empty
        // stubs because it records only the difference against the user layer.
        // Seeding never overwrites existing files.
        crate::layers::seed_user_layer(&user_directory)?;
        crate::layers::seed_current_layer(&current_directory)?;

        let mut user_supplied =
            crate::layers::read_table(&user_directory.join("config.toml"))?;
        let mut current_supplied =
            crate::layers::read_table(&current_directory.join("config.toml"))?;
        // Migrate stale config files (SPEC 11.6): drop keys retired from the
        // schema so a pre-3.38 file never breaks startup.
        strip_retired_keys(&mut user_supplied);
        strip_retired_keys(&mut current_supplied);

        let theme_name = match theme_override {
            Some(name) => name.to_owned(),
            None => {
                let from_current = current_supplied
                    .get("theme")
                    .and_then(toml::Value::as_str)
                    .map(str::to_owned);
                let from_user = user_supplied
                    .get("theme")
                    .and_then(toml::Value::as_str)
                    .map(str::to_owned);
                from_current.or(from_user).unwrap_or_else(default_theme)
            }
        };

        // The user-effective snapshot (default + theme + user config) is what
        // the Settings layout compares the current layer against.
        let mut user_effective: toml::Value = toml::from_str(DEFAULT_CONFIG)
            .map_err(|error| format!("embedded defaults are invalid: {error}"))?;
        merge_values(&mut user_effective, &parse_theme(&theme_name)?);
        merge_values(&mut user_effective, &user_supplied);
        merge_values(&mut user_effective, &load_theme_overlay(&user_directory, &theme_name)?);

        // Diff-only status layer (SPEC 11.6): the current-session file records
        // only the differences against the user layer (the embedded default +
        // the user's own edits). Keys that already match the user-resolved
        // value carry no information, so drop them — this also migrates the
        // full copies written by older versions back to a minimal diff.
        let pruned_current = prune_equal(&user_effective, &current_supplied);
        if pruned_current != current_supplied {
            crate::layers::write_config_table(
                &current_directory,
                &pruned_current,
                crate::layers::CURRENT_LAYER_HEADER,
            )?;
            current_supplied = pruned_current;
        }

        let mut merged = user_effective.clone();
        merge_values(&mut merged, &current_supplied);
        merge_values(&mut merged, &load_theme_overlay(&current_directory, &theme_name)?);

        let mut config: Self = merged
            .try_into()
            .map_err(|error| format!("invalid settings: {error}"))?;
        config.user_effective = user_effective;
        config.current_overlay = current_supplied;
        config.validate()?;
        Ok(config)
    }

    /// Load the full three-layer configuration stack (SPEC 11.6), creating the
    /// user layer on first launch and seeding the current layer from it.
    /// Missing keys are filled from the embedded defaults in memory; the user's
    /// file is never rewritten merely because it omits optional settings.
    pub fn load_or_create() -> Result<Self, String> {
        Self::build(None)
    }

    /// Re-load the config with a specific theme, for runtime theme switching.
    /// Reads the existing layers (no creation beyond seeding) and merges with
    /// the given theme overlay. Returns an error if a file is invalid.
    pub fn reload_with_theme(theme: &str) -> Result<Self, String> {
        let mut config = Self::build(Some(theme))?;
        config.theme = theme.to_owned();
        Ok(config)
    }

    /// Whether the Settings layout should mark the option at `path` as
    /// modified (SPEC 11.6): the current-session layer records a value that
    /// differs from the user layer's resolved value. An option the current
    /// layer does not record is never marked.
    pub fn is_setting_modified(&self, path: &[&str]) -> bool {
        let current = match get_nested(&self.current_overlay, path) {
            Some(value) => value,
            None => return false,
        };
        match get_nested(&self.user_effective, path) {
            Some(user_value) => current != user_value,
            None => true,
        }
    }

    /// Record the option at `path` in the current-session layer (SPEC 11.6):
    /// the value changed in the Settings layout becomes what the launcher uses
    /// from now on, taking precedence over the user config. The file stays a
    /// minimal diff: keys that would equal the user layer's resolved value are
    /// never written.
    pub fn record_current(&mut self, path: &[&str], value: toml::Value) -> Result<(), String> {
        let directory = crate::layers::current_dir()
            .ok_or_else(|| "neither XDG_STATE_HOME nor HOME is available".to_owned())?;
        self.record_current_in(&directory, path, value)
    }

    /// Record into an explicit directory (test seam; production uses
    /// `record_current`, which resolves `$XDG_STATE_HOME`).
    pub(crate) fn record_current_in(
        &mut self,
        directory: &Path,
        path: &[&str],
        value: toml::Value,
    ) -> Result<(), String> {
        let mut table = crate::layers::read_table(&directory.join("config.toml"))?;
        crate::layers::set_nested(&mut table, path, value);
        let pruned = prune_equal(&self.user_effective, &table);
        crate::layers::write_config_table(directory, &pruned, crate::layers::CURRENT_LAYER_HEADER)?;
        // Keep the in-memory overlay in sync with the file just written, so
        // `is_setting_modified` (and thus the modified marker + pencil in the
        // Settings layout) reflect the change immediately, without waiting for
        // a reload (SPEC 11.6).
        self.current_overlay = pruned;
        Ok(())
    }

    /// Persist the option at `path` into the user layer (SPEC 11.6, the
    /// Settings layout's pencil action): the current-session value becomes the
    /// user's default and the temporary current-layer override is removed.
    /// The value written is the one the launcher is currently using (the
    /// current-session overlay when the option is modified there).
    pub fn save_setting_to_user(&self, path: &[&str]) -> Result<(), String> {
        let directory = crate::layers::user_dir()
            .ok_or_else(|| "neither XDG_CONFIG_HOME nor HOME is available".to_owned())?;
        let value = get_nested(&self.current_overlay, path)
            .or_else(|| get_nested(&self.user_effective, path))
            .ok_or_else(|| format!("option {} is not recorded", path.join(".")))?;
        // Keep the user file illustrative (SPEC 11.6): the pencil writes the
        // value under the seeded header with the commented-out examples of the
        // embedded default preserved alongside it.
        let prefix = format!(
            "{}\n{}",
            crate::layers::USER_LAYER_HEADER,
            crate::layers::commented_example(DEFAULT_CONFIG)
        );
        crate::layers::set_key(&directory, &prefix, path, value.clone())?;
        let current_directory = crate::layers::current_dir()
            .ok_or_else(|| "neither XDG_STATE_HOME nor HOME is available".to_owned())?;
        crate::layers::remove_key(
            &current_directory,
            crate::layers::CURRENT_LAYER_HEADER,
            path,
        )
    }

    fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 {
            return Err(format!(
                "unsupported config schema_version {}; expected 1",
                self.schema_version
            ));
        }

        if self.launcher.namespace.trim().is_empty() {
            return Err("launcher.namespace cannot be empty".to_owned());
        }
        if !matches!(self.backend.mode.as_str(), "auto" | "layer_shell" | "window") {
            return Err("backend.mode must be auto, layer_shell or window".to_owned());
        }
        if !matches!(self.layer_shell.layer.as_str(), "background" | "bottom" | "top" | "overlay") {
            return Err("layer_shell.layer must be background, bottom, top or overlay".to_owned());
        }
        if !matches!(
            self.layer_shell.keyboard_interactivity.as_str(),
            "none" | "exclusive" | "on_demand"
        ) {
            return Err(
                "layer_shell.keyboard_interactivity must be none, exclusive or on_demand"
                    .to_owned(),
            );
        }
        if self.layer_shell.output.trim().is_empty() {
            return Err("layer_shell.output cannot be empty".to_owned());
        }
        for anchor in &self.layer_shell.anchors {
            if !matches!(anchor.as_str(), "top" | "bottom" | "left" | "right") {
                return Err(format!("invalid layer_shell anchor: {anchor}"));
            }
        }
        if self.layer_shell.anchors.is_empty() {
            return Err("layer_shell.anchors must contain at least one anchor".to_owned());
        }
        if !matches!(self.window_fallback.position.as_str(), "centered" | "default") {
            return Err("window_fallback.position must be centered or default".to_owned());
        }
        if self.window_fallback.initial_width == 0 || self.window_fallback.initial_height == 0 {
            return Err("window_fallback initial dimensions must be greater than zero".to_owned());
        }

        finite_range("layout.screen_fraction", self.layout.screen_fraction, 0.05, 1.0)?;
        finite_positive("layout.max_width", self.layout.max_width)?;
        finite_positive("layout.max_height", self.layout.max_height)?;
        if self.layout.max_size_unit != "logical_pixels" {
            return Err("layout.max_size_unit currently supports only logical_pixels".to_owned());
        }
        for (name, value) in [
            ("layout.padding_left", self.layout.padding_left),
            ("layout.padding_right", self.layout.padding_right),
            ("layout.padding_top", self.layout.padding_top),
            ("layout.padding_bottom", self.layout.padding_bottom),
        ] {
            finite_range(name, value, 0.0, 0.45)?;
        }
        if self.layout.padding_left + self.layout.padding_right >= 0.9
            || self.layout.padding_top + self.layout.padding_bottom >= 0.9
        {
            return Err("layout padding leaves too little room for the content".to_owned());
        }

        for (name, curve) in [
            ("animation.curves.backdrop_fade", self.animation.curves.backdrop_fade),
            ("animation.curves.sheet_scale", self.animation.curves.sheet_scale),
            ("animation.curves.sheet_position", self.animation.curves.sheet_position),
        ] {
            curve.validate(name)?;
        }
        if self.animation.backdrop_fade_ms > 10_000
            || self.animation.sheet_delay_ms > 10_000
            || self.animation.sheet_growth_ms > 10_000
        {
            return Err("animation durations cannot exceed 10000 ms".to_owned());
        }
        finite_range("animation.sheet_initial_scale", self.animation.sheet_initial_scale, 0.1, 0.999)?;
        finite_range(
            "animation.sheet_settle_start_scale",
            self.animation.sheet_settle_start_scale,
            self.animation.sheet_initial_scale,
            0.999,
        )?;
        finite_range(
            "animation.sheet_initial_vertical_offset_percent",
            self.animation.sheet_initial_vertical_offset_percent,
            0.0,
            100.0,
        )?;

        finite_range("background.opacity", self.background.opacity, 0.0, 1.0)?;
        finite_range("sheet.opacity", self.sheet.opacity, 0.0, 1.0)?;
        finite_range("sheet.border_opacity", self.sheet.border_opacity, 0.0, 1.0)?;
        finite_positive("sheet.border_width", self.sheet.border_width)?;
        if self.sheet.corner_shape != "superellipse" {
            return Err("sheet.corner_shape currently supports only superellipse".to_owned());
        }
        finite_range("sheet.corner_exponent", self.sheet.corner_exponent, 2.0, 8.0)?;
        if !(4..=128).contains(&self.sheet.corner_segments_per_corner) {
            return Err("sheet.corner_segments_per_corner must be between 4 and 128".to_owned());
        }
        finite_range("sheet.corner_radius_ratio", self.sheet.corner_radius_ratio, 0.0, 0.25)?;
        finite_positive("sheet.corner_radius_min", self.sheet.corner_radius_min)?;
        finite_positive("sheet.corner_radius_max", self.sheet.corner_radius_max)?;
        if self.sheet.corner_radius_max < self.sheet.corner_radius_min {
            return Err("sheet.corner_radius_max must be >= corner_radius_min".to_owned());
        }
        finite_range("sheet.shadow.opacity_per_layer", self.sheet.shadow.opacity_per_layer, 0.0, 1.0)?;
        if self.sheet.shadow.layers > 32 {
            return Err("sheet.shadow.layers cannot exceed 32".to_owned());
        }
        finite_non_negative("sheet.shadow.spread_start", self.sheet.shadow.spread_start)?;
        finite_non_negative("sheet.shadow.spread_step", self.sheet.shadow.spread_step)?;
        finite_non_negative("sheet.shadow.y_offset_start", self.sheet.shadow.y_offset_start)?;
        finite_non_negative("sheet.shadow.y_offset_step", self.sheet.shadow.y_offset_step)?;
        finite_range("sheet.top_highlight.opacity", self.sheet.top_highlight.opacity, 0.0, 1.0)?;
        finite_non_negative("sheet.top_highlight.width", self.sheet.top_highlight.width)?;
        finite_range("sheet.top_highlight.start_x_fraction", self.sheet.top_highlight.start_x_fraction, 0.0, 1.0)?;
        finite_range("sheet.top_highlight.end_x_fraction", self.sheet.top_highlight.end_x_fraction, 0.0, 1.0)?;
        if self.sheet.top_highlight.end_x_fraction <= self.sheet.top_highlight.start_x_fraction {
            return Err("top highlight end_x_fraction must be greater than start_x_fraction".to_owned());
        }

        for (name, value) in all_color_values(self) {
            validate_color(name, value)?;
        }
        if !matches!(self.ui.default_view.as_str(), "icons" | "cards" | "list" | "settings") {
            return Err("ui.default_view must be icons, cards, list or settings".to_owned());
        }
        for (name, value) in [
            ("ui.heading", self.ui.heading.as_str()),
            ("ui.search_placeholder", self.ui.search_placeholder.as_str()),
            ("ui.empty_state_text", self.ui.empty_state_text.as_str()),
            ("ui.list.disclosure_glyph", self.ui.list.disclosure_glyph.as_str()),
            ("ui.mode_switch.label_icons", self.ui.mode_switch.label_icons.as_str()),
            ("ui.mode_switch.label_cards", self.ui.mode_switch.label_cards.as_str()),
            ("ui.mode_switch.label_list", self.ui.mode_switch.label_list.as_str()),
            ("ui.mode_switch.label_settings", self.ui.mode_switch.label_settings.as_str()),
        ] {
            if value.trim().is_empty() {
                return Err(format!("{name} cannot be empty"));
            }
        }
        for (name, columns) in [
            ("ui.icons.columns", self.ui.icons.columns),
            ("ui.cards.columns", self.ui.cards.columns),
        ] {
            if !(1..=16).contains(&columns) {
                return Err(format!("{name} must be between 1 and 16"));
            }
        }
        if !(1..=16).contains(&self.ui.icons.rows) {
            return Err("ui.icons.rows must be between 1 and 16".to_owned());
        }
        if !matches!(self.ui.icons.grid_mode.as_str(), "scroll" | "pages") {
            return Err("ui.icons.grid_mode must be scroll or pages".to_owned());
        }
        if !(self.ui.icons.max_grid_width >= 0.0) || !self.ui.icons.max_grid_width.is_finite() {
            return Err(
                "ui.icons.max_grid_width must be a non-negative finite number (0 = auto)".to_owned(),
            );
        }
        if !(self.ui.icons.icon_size >= 0.0) || !self.ui.icons.icon_size.is_finite() {
            return Err(
                "ui.icons.icon_size must be a non-negative finite number (0 = auto)".to_owned(),
            );
        }

        // Validate every numeric UI metric before it reaches Rune's layout
        // system. This avoids NaN/negative sizes producing broken widget trees.
        for (name, value) in [
            ("ui.heading_title_size", self.ui.heading_title_size),
            ("ui.heading_subtitle_size", self.ui.heading_subtitle_size),
            ("ui.empty_state_font_size", self.ui.empty_state_font_size),
            ("ui.search.font_size", self.ui.search.font_size),
            ("ui.search.corner_radius", self.ui.search.corner_radius),
            ("ui.mode_switch.font_size", self.ui.mode_switch.font_size),
            ("ui.mode_switch.icon_font_size", self.ui.mode_switch.icon_font_size),
            ("ui.mode_switch.corner_radius", self.ui.mode_switch.corner_radius),
            ("ui.icons.tile_width", self.ui.icons.tile_width),
            ("ui.icons.icon_corner_radius", self.ui.icons.icon_corner_radius),
            ("ui.cards.icon_size", self.ui.cards.icon_size),
            ("ui.cards.icon_corner_radius", self.ui.cards.icon_corner_radius),
            ("ui.cards.surface_corner_radius", self.ui.cards.surface_corner_radius),
            ("ui.list.icon_size", self.ui.list.icon_size),
            ("ui.list.icon_corner_radius", self.ui.list.icon_corner_radius),
            ("ui.list.disclosure_glyph_size", self.ui.list.disclosure_glyph_size),
            ("ui.list.surface_corner_radius", self.ui.list.surface_corner_radius),
            ("ui.settings.min_card_width_inches", self.ui.settings.min_card_width_inches),
            ("ui.settings.icon_size", self.ui.settings.icon_size),
            ("ui.settings.icon_corner_radius", self.ui.settings.icon_corner_radius),
            ("ui.settings.surface_corner_radius", self.ui.settings.surface_corner_radius),
        ] {
            finite_positive(name, value)?;
        }

        finite_range(
            "ui.settings.min_card_width_fallback_fraction",
            self.ui.settings.min_card_width_fallback_fraction,
            0.0,
            1.0,
        )?;

        for (name, value) in [
            ("ui.heading_text_spacing", self.ui.heading_text_spacing),
            ("ui.heading_content_spacing", self.ui.heading_content_spacing),
            ("ui.search.padding_vertical", self.ui.search.padding_vertical),
            ("ui.search.padding_horizontal", self.ui.search.padding_horizontal),
            ("ui.search.border_width", self.ui.search.border_width),
            ("ui.mode_switch.gap", self.ui.mode_switch.gap),
            ("ui.mode_switch.padding_vertical", self.ui.mode_switch.padding_vertical),
            ("ui.mode_switch.padding_horizontal", self.ui.mode_switch.padding_horizontal),
            ("ui.mode_switch.border_width", self.ui.mode_switch.border_width),
            ("ui.icons.column_spacing", self.ui.icons.column_spacing),
            ("ui.icons.row_spacing", self.ui.icons.row_spacing),
            ("ui.icons.icon_border_width", self.ui.icons.icon_border_width),
            ("ui.icons.icon_label_spacing", self.ui.icons.icon_label_spacing),
            ("ui.cards.column_spacing", self.ui.cards.column_spacing),
            ("ui.cards.row_spacing", self.ui.cards.row_spacing),
            ("ui.cards.padding", self.ui.cards.padding),
            ("ui.cards.icon_text_spacing", self.ui.cards.icon_text_spacing),
            ("ui.cards.text_spacing", self.ui.cards.text_spacing),
            ("ui.cards.border_width", self.ui.cards.border_width),
            ("ui.list.row_spacing", self.ui.list.row_spacing),
            ("ui.list.padding_vertical", self.ui.list.padding_vertical),
            ("ui.list.padding_horizontal", self.ui.list.padding_horizontal),
            ("ui.list.text_spacing", self.ui.list.text_spacing),
            ("ui.list.icon_text_spacing", self.ui.list.icon_text_spacing),
            ("ui.list.border_width", self.ui.list.border_width),
            ("ui.settings.column_spacing", self.ui.settings.column_spacing),
            ("ui.settings.row_spacing", self.ui.settings.row_spacing),
            ("ui.settings.padding_vertical", self.ui.settings.padding_vertical),
            ("ui.settings.padding_horizontal", self.ui.settings.padding_horizontal),
            ("ui.settings.text_spacing", self.ui.settings.text_spacing),
            ("ui.settings.icon_text_spacing", self.ui.settings.icon_text_spacing),
            ("ui.settings.border_width", self.ui.settings.border_width),
            ("sheet.top_highlight.y_offset", self.sheet.top_highlight.y_offset),
        ] {
            finite_non_negative(name, value)?;
        }

        for (name, value) in [
            ("ui.search.background_opacity", self.ui.search.background_opacity),
            ("ui.search.border_opacity", self.ui.search.border_opacity),
            ("ui.search.selection_opacity", self.ui.search.selection_opacity),
            ("ui.mode_switch.active_background_opacity", self.ui.mode_switch.active_background_opacity),
            ("ui.mode_switch.inactive_background_opacity", self.ui.mode_switch.inactive_background_opacity),
            ("ui.mode_switch.hover_background_opacity", self.ui.mode_switch.hover_background_opacity),
            ("ui.mode_switch.border_opacity", self.ui.mode_switch.border_opacity),
            ("ui.icons.icon_border_opacity", self.ui.icons.icon_border_opacity),
            ("ui.cards.surface_opacity", self.ui.cards.surface_opacity),
            ("ui.cards.border_opacity", self.ui.cards.border_opacity),
            ("ui.list.surface_opacity", self.ui.list.surface_opacity),
            ("ui.list.border_opacity", self.ui.list.border_opacity),
            ("ui.settings.surface_opacity", self.ui.settings.surface_opacity),
            ("ui.settings.border_opacity", self.ui.settings.border_opacity),
        ] {
            finite_range(name, value, 0.0, 1.0)?;
        }

        Ok(())
    }
}

/// Follow `path` (e.g. `["ui", "icons", "icon_size"]`) inside a TOML table.
fn get_nested<'a>(table: &'a toml::Value, path: &[&str]) -> Option<&'a toml::Value> {
    let mut current = table;
    for segment in path {
        current = current.get(*segment)?;
    }
    Some(current)
}

/// Recursively drop from `overlay` every leaf whose value equals the resolved
/// value in `base` (tables that become empty are removed too). The result is
/// the pure difference overlay → base: what the current-session layer must
/// keep to stay a minimal diff against the user layer (SPEC 11.6). Keys the
/// base does not define at all are always kept.
fn prune_equal(base: &toml::Value, overlay: &toml::Value) -> toml::Value {
    match (base, overlay) {
        (toml::Value::Table(base_table), toml::Value::Table(overlay_table)) => {
            let mut pruned = toml::Table::new();
            for (key, overlay_value) in overlay_table {
                let candidate = match base_table.get(key) {
                    Some(base_value) => prune_equal(base_value, overlay_value),
                    None => overlay_value.clone(),
                };
                if !is_empty_table(&candidate) {
                    pruned.insert(key.clone(), candidate);
                }
            }
            toml::Value::Table(pruned)
        }
        (base_value, overlay_value) if base_value == overlay_value => {
            // Equal leaves carry no difference; the empty-table marker lets the
            // caller drop them (and collapse tables that become empty).
            toml::Value::Table(toml::Table::new())
        }
        (_, overlay_value) => overlay_value.clone(),
    }
}

fn is_empty_table(value: &toml::Value) -> bool {
    matches!(value, toml::Value::Table(table) if table.is_empty())
}

/// Keys retired from the configuration schema (SPEC 11.6 migration). Older
/// config files may still carry them; they are dropped before deserialization
/// so a stale file never breaks startup.
const RETIRED_KEYS: &[&[&str]] = &[
    &["ui", "subtitle"],
    &["ui", "section_spacing"],
    &["ui", "icons", "label_font_size"],
    &["ui", "settings", "card_width"],
    &["animation", "easing"],
    &["animation", "legacy_easing"],
    &["animation", "content_follows_sheet_opacity"],
    // SPEC 3.48: the same derived proportion (main label = 3/16 x icon,
    // secondary = 2/3 of it) now covers every layout — these former keys no
    // longer configure anything (see ui.rs::proportional_font_sizes).
    &["ui", "cards", "title_font_size"],
    // SPEC 3.49: the Cards-layout card width is derived from the icon size
    // (3 x icon_size + 2 x padding, ui.rs::cards_card_width) — the former
    // independent width key no longer configures anything.
    &["ui", "cards", "width"],
    &["ui", "cards", "description_font_size"],
    &["ui", "cards", "category_font_size"],
    &["ui", "list", "title_font_size"],
    &["ui", "list", "category_font_size"],
    &["ui", "settings", "title_font_size"],
    &["ui", "settings", "description_font_size"],
    &["ui", "settings", "value_font_size"],
    // SPEC 3.51: every tile symbol is 50% of its icon size and perfectly
    // centred (ui.rs::tile_glyph_size) — the former per-layout symbol sizes no
    // longer configure anything.
    &["ui", "icons", "placeholder_glyph_size"],
    &["ui", "cards", "glyph_scale"],
    &["ui", "list", "placeholder_glyph_size"],
    &["ui", "settings", "glyph_size"],
];

/// Drop every retired key from `table` (no-op when absent).
fn strip_retired_keys(table: &mut toml::Value) {
    for path in RETIRED_KEYS {
        crate::layers::remove_nested(table, path);
    }
}

fn merge_values(defaults: &mut toml::Value, supplied: &toml::Value) {
    match (defaults, supplied) {
        (toml::Value::Table(default_table), toml::Value::Table(supplied_table)) => {
            for (key, supplied_value) in supplied_table {
                if let Some(default_value) = default_table.get_mut(key) {
                    merge_values(default_value, supplied_value);
                } else {
                    default_table.insert(key.clone(), supplied_value.clone());
                }
            }
        }
        (default_value, supplied_value) => *default_value = supplied_value.clone(),
    }
}

fn finite_range(name: &str, value: f32, min: f32, max: f32) -> Result<(), String> {
    if !value.is_finite() || value < min || value > max {
        return Err(format!("{name} must be a finite value between {min} and {max}"));
    }
    Ok(())
}

fn finite_positive(name: &str, value: f32) -> Result<(), String> {
    if !value.is_finite() || value <= 0.0 {
        return Err(format!("{name} must be a finite value greater than zero"));
    }
    Ok(())
}

fn finite_non_negative(name: &str, value: f32) -> Result<(), String> {
    if !value.is_finite() || value < 0.0 {
        return Err(format!("{name} must be a finite non-negative value"));
    }
    Ok(())
}

fn validate_color(name: &str, value: &str) -> Result<(), String> {
    let digits = value.strip_prefix('#').unwrap_or(value);
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("{name} must be a six-digit hexadecimal color such as #AABBCC"));
    }
    Ok(())
}

/// Convert a validated #RRGGBB string to a Rune color.
///
/// Rune stores colors in linear sRGB, so `Color::srgb` decodes the packed
/// `0xRRGGBB` value the same way Iced's `Color::from_rgb` did for sRGB input.
pub fn color(value: &str) -> Color {
    let digits = value.strip_prefix('#').unwrap_or(value);
    let parsed = u32::from_str_radix(digits, 16).unwrap_or(0);
    Color::srgb(parsed)
}

fn all_color_values(config: &AppConfig) -> Vec<(&'static str, &str)> {
    vec![
        ("background.color", &config.background.color),
        ("sheet.color", &config.sheet.color),
        ("sheet.border_color", &config.sheet.border_color),
        ("sheet.shadow.color", &config.sheet.shadow.color),
        ("sheet.top_highlight.color", &config.sheet.top_highlight.color),
        ("colors.text_primary", &config.colors.text_primary),
        ("colors.text_secondary", &config.colors.text_secondary),
        ("ui.search.background_color", &config.ui.search.background_color),
        ("ui.search.border_color", &config.ui.search.border_color),
        ("ui.search.selection_color", &config.ui.search.selection_color),
        ("ui.mode_switch.active_background_color", &config.ui.mode_switch.active_background_color),
        ("ui.mode_switch.inactive_background_color", &config.ui.mode_switch.inactive_background_color),
        ("ui.mode_switch.hover_background_color", &config.ui.mode_switch.hover_background_color),
        ("ui.mode_switch.border_color", &config.ui.mode_switch.border_color),
        ("ui.icons.icon_border_color", &config.ui.icons.icon_border_color),
        ("ui.cards.surface_color", &config.ui.cards.surface_color),
        ("ui.cards.border_color", &config.ui.cards.border_color),
        ("ui.list.surface_color", &config.ui.list.surface_color),
        ("ui.list.border_color", &config.ui.list.border_color),
        ("ui.settings.surface_color", &config.ui.settings.surface_color),
        ("ui.settings.border_color", &config.ui.settings.border_color),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// DEFAULT_CONFIG merged with a built-in theme overlay (the full base).
    fn merged_base(theme: &str) -> toml::Value {
        let mut merged: toml::Value = toml::from_str(DEFAULT_CONFIG).unwrap();
        let overlay = parse_theme(theme).unwrap();
        merge_values(&mut merged, &overlay);
        merged
    }

    #[test]
    fn embedded_default_config_deserializes_and_validates() {
        let config = AppConfig::defaults();
        config.validate().expect("default config should be valid");
    }

    #[test]
    fn typography_anchors_match_the_embedded_defaults() {
        // SPEC 3.50: the anchors used by ui.rs::proportional_font_sizes must
        // stay in sync with the embedded defaults, or the layouts drift apart.
        let config = AppConfig::defaults();
        assert_eq!(config.ui.icons.icon_size, REFERENCE_ICON_SIZE);
        assert_eq!(config.ui.cards.icon_size, CARDS_DEFAULT_ICON_SIZE);
        assert_eq!(config.ui.list.icon_size, LIST_DEFAULT_ICON_SIZE);
        assert_eq!(config.ui.settings.icon_size, SETTINGS_DEFAULT_ICON_SIZE);
    }

    #[test]
    fn default_4k_cap_is_eighty_percent_of_uhd() {
        let config = AppConfig::defaults();
        assert_eq!(config.layout.max_width, 3072.0);
        assert_eq!(config.layout.max_height, 1728.0);
    }

    #[test]
    fn settings_layout_defaults_to_a_two_column_card_grid() {
        // SPEC 7.2 (3.17): the Settings layout mirrors the Cards layout —
        // fixed-width cards in a grid — with exactly two columns.
        let config = AppConfig::defaults();
        config.validate().expect("default config should be valid");
        assert_eq!(config.ui.settings.columns, 2);
        assert_eq!(config.ui.settings.min_card_width_inches, 3.0);
        // SPEC 7.2 (3.19): without EDID data the collapse threshold falls back
        // to 10% of the screen's logical width.
        assert!((config.ui.settings.min_card_width_fallback_fraction - 0.10).abs() < 0.001);
        assert!(config.ui.settings.column_spacing >= 0.0);

        // A partial user config that only overrides other [ui.settings] keys
        // must inherit the two-column grid defaults (SPEC 11.6 merge order).
        let mut merged: toml::Value = merged_base("day");
        let supplied: toml::Value =
            toml::from_str("[ui.settings]\nrow_spacing = 30.0\n").unwrap();
        merge_values(&mut merged, &supplied);
        let parsed: AppConfig = merged.try_into().unwrap();
        parsed.validate().unwrap();
        assert_eq!(parsed.ui.settings.columns, 2);
        assert_eq!(parsed.ui.settings.row_spacing, 30.0);
    }

    #[test]
    fn icon_grid_distribution_defaults_and_validation() {
        // SPEC 7.2 (3.24): the icon layout distributes apps on a LaunchOS-style
        // fixed grid (columns x rows per page) with a maximum grid width, and the
        // overflow style is selectable between the scroll and paged distributions.
        let config = AppConfig::defaults();
        config.validate().expect("default config should be valid");
        assert_eq!(config.ui.icons.grid_mode, "scroll");
        assert!(config.ui.icons.rows >= 1);
        // SPEC 7.2 (3.28): 0.0 means "auto" (derive from the available area);
        // a positive value is an explicit ceiling.
        assert!(config.ui.icons.max_grid_width >= 0.0);

        // An invalid grid mode is rejected.
        let mut bad: toml::Value = merged_base("day");
        let supplied: toml::Value =
            toml::from_str("[ui.icons]\ngrid_mode = \"carousel\"\n").unwrap();
        merge_values(&mut bad, &supplied);
        let parsed: AppConfig = bad.try_into().unwrap();
        assert!(parsed.validate().is_err());

        // The paged distribution validates, and a partial [ui.icons] override
        // inherits the remaining grid defaults (SPEC 11.6 merge order).
        let mut merged: toml::Value = merged_base("day");
        let supplied: toml::Value = toml::from_str("[ui.icons]\ngrid_mode = \"pages\"\n").unwrap();
        merge_values(&mut merged, &supplied);
        let parsed: AppConfig = merged.try_into().unwrap();
        parsed.validate().unwrap();
        assert_eq!(parsed.ui.icons.grid_mode, "pages");
        assert!(parsed.ui.icons.max_grid_width >= 0.0);
    }

    #[test]
    fn partial_configuration_inherits_unspecified_defaults() {
        let mut merged: toml::Value = merged_base("day");
        let supplied: toml::Value = toml::from_str(
            "[layout]\nscreen_fraction = 0.75\n[animation]\nsheet_initial_vertical_offset_percent = 25.0\n",
        )
        .unwrap();
        merge_values(&mut merged, &supplied);
        let parsed: AppConfig = merged.try_into().unwrap();
        parsed.validate().unwrap();

        assert_eq!(parsed.layout.screen_fraction, 0.75);
        assert_eq!(parsed.layout.max_width, 3072.0);
        assert_eq!(parsed.layout.max_height, 1728.0);
        assert_eq!(parsed.animation.sheet_initial_vertical_offset_percent, 25.0);
    }

    #[test]
    fn backdrop_close_is_enabled_by_default_and_survives_partial_config() {
        // SPEC 11.5: close_on_backdrop_click defaults to true; a partial config
        // that only overrides other [launcher] keys must keep it enabled, so the
        // root backdrop click-to-close stays active.
        let defaults = AppConfig::defaults();
        assert!(defaults.launcher.close_on_backdrop_click);

        let mut merged: toml::Value = merged_base("day");
        let supplied: toml::Value =
            toml::from_str("[launcher]\nclose_on_escape = true\n").unwrap();
        merge_values(&mut merged, &supplied);
        let parsed: AppConfig = merged.try_into().unwrap();
        parsed.validate().unwrap();

        assert!(parsed.launcher.close_on_backdrop_click);
    }

    #[test]
    fn color_parser_reads_rgb_hex() {
        let parsed = color("#336699");
        assert_eq!(parsed, Color::srgb(0x336699));
    }

    #[test]
    fn theme_selector_defaults_to_day() {
        let config = AppConfig::defaults();
        assert_eq!(config.theme, "day");
    }

    #[test]
    fn night_theme_overrides_day_values() {
        let merged = merged_base("night");
        let config: AppConfig = merged.try_into().unwrap();
        config.validate().unwrap();
        assert_eq!(config.sheet.color, "#1E2126");
        assert_eq!(config.colors.text_primary, "#E8EAED");
        assert_eq!(config.ui.cards.surface_opacity, 0.08);
    }

    #[test]
    fn both_builtin_themes_merge_and_validate() {
        for theme in ["day", "night"] {
            let config: AppConfig = merged_base(theme).try_into().unwrap();
            config.validate().unwrap();
        }
    }

    #[test]
    fn unknown_theme_is_rejected() {
        assert!(parse_theme("foo").is_err());
    }

    #[test]
    fn prune_equal_keeps_only_the_difference_against_the_user_layer() {
        // SPEC 11.6: the current-session layer holds only the difference
        // against the user layer (embedded default + user edits), never a full
        // copy. Equal keys are dropped; real differences and keys the base
        // does not define survive.
        let base: toml::Value = toml::from_str(
            "theme = \"day\"\n[ui.icons]\nicon_size = 72.0\ncolumns = 8\n",
        )
        .unwrap();
        let overlay: toml::Value = toml::from_str(
            "theme = \"day\"\n[ui.icons]\nicon_size = 96.0\ncolumns = 8\n[ui.cards]\nwidth = 300.0\n",
        )
        .unwrap();
        let pruned = prune_equal(&base, &overlay);
        assert!(pruned.get("theme").is_none(), "equal key must be pruned");
        let ui = pruned.get("ui").unwrap();
        let icons = ui.get("icons").unwrap();
        assert_eq!(icons.get("icon_size").unwrap().as_float().unwrap(), 96.0);
        assert!(icons.get("columns").is_none(), "equal key must be pruned");
        assert_eq!(
            ui.get("cards").unwrap().get("width").unwrap().as_float().unwrap(),
            300.0
        );

        // A full copy of the base prunes to nothing (the migration case for
        // the exhaustive files written by older versions).
        let full_copy = prune_equal(&base, &base);
        assert!(full_copy.as_table().unwrap().is_empty());

        // Keys the base does not define are always kept.
        let extra: toml::Value = toml::from_str("[launcher]\nnamespace = \"ali\"\n").unwrap();
        let pruned_extra = prune_equal(&base, &extra);
        assert_eq!(
            pruned_extra.get("launcher").unwrap().get("namespace").unwrap().as_str().unwrap(),
            "ali"
        );
    }

    #[test]
    fn inline_theme_key_overrides_overlay() {
        let mut merged = merged_base("day");
        let supplied: toml::Value = toml::from_str("[sheet]\ncolor = \"#123456\"\n").unwrap();
        merge_values(&mut merged, &supplied);
        let config: AppConfig = merged.try_into().unwrap();
        config.validate().unwrap();
        assert_eq!(config.sheet.color, "#123456");
    }

    /// A fresh temporary directory for hermetic current-layer tests.
    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ali-glass-config-test-{name}-{}-{}",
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

    /// SPEC 11.6 regression: `record_current` must keep the in-memory
    /// `current_overlay` in sync with the file it writes, so a changed option is
    /// marked modified (amber chip + pencil) immediately — the bug was that the
    /// overlay stayed stale and the marker/pencil never appeared.
    #[test]
    fn record_current_marks_option_modified_in_memory() {
        let dir = temp_dir("record-current");
        let mut config = AppConfig::defaults();
        // Nothing recorded yet: no option is modified.
        assert!(!config.is_setting_modified(KEY_GRID_MODE));

        // Change the icon grid mode to a value that differs from the user layer.
        config
            .record_current_in(
                &dir,
                KEY_GRID_MODE,
                toml::Value::String("pages".to_owned()),
            )
            .unwrap();
        assert!(
            config.is_setting_modified(KEY_GRID_MODE),
            "a changed option must be marked modified right after record_current"
        );
        // The value was persisted to the current-layer file (diff-only).
        let written: toml::Value =
            toml::from_str(&fs::read_to_string(dir.join("config.toml")).unwrap()).unwrap();
        assert_eq!(
            written
                .get("ui")
                .and_then(|ui| ui.get("icons"))
                .and_then(|icons| icons.get("grid_mode"))
                .and_then(|v| v.as_str()),
            Some("pages")
        );

        // Recording the value the user layer already resolves to carries no
        // difference: it is pruned and the option is not marked modified.
        let user_grid = config.user_effective
            .get("ui")
            .and_then(|ui| ui.get("icons"))
            .and_then(|icons| icons.get("grid_mode"))
            .and_then(|v| v.as_str())
            .unwrap()
            .to_owned();
        config
            .record_current_in(
                &dir,
                KEY_GRID_MODE,
                toml::Value::String(user_grid),
            )
            .unwrap();
        assert!(
            !config.is_setting_modified(KEY_GRID_MODE),
            "recording the user-layer value must not mark the option modified"
        );
        fs::remove_dir_all(&dir).ok();
    }

    /// SPEC 11.6: retired keys carried by an older config file are dropped
    /// before deserialization, so a pre-3.38 file still loads.
    #[test]
    fn retired_keys_are_stripped_before_deserialization() {
        let mut stale: toml::Value = toml::from_str(
            "[ui]\nsubtitle = \"old\"\nsection_spacing = 24.0\n[ui.icons]\nlabel_font_size = 22.0\n[ui.cards]\nwidth = 255.0\ntitle_font_size = 16.0\ndescription_font_size = 12.0\ncategory_font_size = 11.0\n[ui.list]\ntitle_font_size = 15.0\ncategory_font_size = 12.0\n[ui.settings]\ncard_width = 320.0\ntitle_font_size = 15.0\ndescription_font_size = 12.0\nvalue_font_size = 13.0\n[animation]\neasing = \"ease_out_quart\"\n",
        )
        .unwrap();
        strip_retired_keys(&mut stale);
        // Merging the stripped table over the defaults + theme must deserialize
        // without hitting the removed fields.
        let mut merged = merged_base("day");
        merge_values(&mut merged, &stale);
        let config: AppConfig = merged.try_into().unwrap();
        config.validate().unwrap();
    }

    /// TEMP reproduction of the Settings theme-toggle flow (run with
    /// --test-threads=1 --exact; mutates process env).
    #[test]
    fn repro_theme_toggle() {
        let base = std::env::temp_dir().join(format!("ali-glass-repro-{}", std::process::id()));
        // user_dir() = $XDG_CONFIG_HOME/ali-glass, current_dir() = $XDG_STATE_HOME/ali-glass.
        let cfg_base = base.join("config");
        let state_base = base.join("state");
        let cfg_dir = cfg_base.join("ali-glass");
        let state_dir = state_base.join("ali-glass");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&cfg_dir).unwrap();
        fs::create_dir_all(&state_dir).unwrap();
        // User config pins theme = night (like the user's real file).
        fs::write(cfg_dir.join("config.toml"), "theme = \"night\"\n").unwrap();
        fs::write(cfg_dir.join("theme_day.toml"), "").unwrap();
        fs::write(cfg_dir.join("theme_night.toml"), "").unwrap();
        // SAFETY: single-threaded reproduction test (--test-threads=1).
        unsafe {
            std::env::set_var("XDG_CONFIG_HOME", &cfg_base);
            std::env::set_var("XDG_STATE_HOME", &state_base);
        }

        // Startup build (no current layer yet).
        let mut config = AppConfig::build(None).expect("build");
        println!("STARTUP theme={} sheet={:?}", config.theme, config.sheet.color);
        assert_eq!(config.theme, "night");
        let night_sheet = config.sheet.color.clone();

        // apply_session overrides to day (session state says day).
        config = AppConfig::reload_with_theme("day").expect("reload day");
        println!("AFTER apply_session(day) theme={} sheet={:?}", config.theme, config.sheet.color);
        assert_eq!(config.theme, "day");
        let day_sheet = config.sheet.color.clone();
        assert_ne!(day_sheet, night_sheet);

        // --- toggle_theme: day -> night ---
        let next = "night";
        config
            .record_current(KEY_THEME, toml::Value::String(next.to_owned()))
            .expect("record_current");
        println!("current layer after record: {}", fs::read_to_string(state_dir.join("config.toml")).unwrap());
        config = AppConfig::reload_with_theme(next).expect("reload night");
        println!("AFTER toggle theme={} sheet={:?}", config.theme, config.sheet.color);
        assert_eq!(config.theme, "night", "theme must become night after toggle");
        assert_eq!(config.sheet.color, night_sheet, "sheet color must be the night color after toggle");

        fs::remove_dir_all(&base).ok();
    }
}
