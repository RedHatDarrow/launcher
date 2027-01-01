use std::{
    env, fs,
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
};

use crate::easing::CubicBezier;
use rune::Color;
use serde::Deserialize;

const DEFAULT_CONFIG: &str = include_str!("../config/default.toml");
const THEME_DAY_CONFIG: &str = include_str!("../config/theme_day.toml");
const THEME_NIGHT_CONFIG: &str = include_str!("../config/theme_night.toml");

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

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppConfig {
    pub schema_version: u32,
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
    #[serde(default, rename = "easing")]
    pub _legacy_easing: Option<String>,
    pub curves: AnimationCurvesConfig,
    pub backdrop_fade_ms: u64,
    pub sheet_delay_ms: u64,
    pub sheet_growth_ms: u64,
    pub sheet_initial_scale: f32,
    pub sheet_settle_start_scale: f32,
    pub sheet_initial_vertical_offset_percent: f32,
    #[serde(default, rename = "content_follows_sheet_opacity")]
    _legacy_content_follows_sheet_opacity: bool,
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
    pub heading: String,
    /// Deprecated/ignored: the rendered header subtitle mirrors the active
    /// layout's label from `[ui.mode_switch]`. Kept so existing config files
    /// still deserialize without warnings.
    pub subtitle: String,
    pub search_placeholder: String,
    pub empty_state_text: String,
    pub empty_state_font_size: f32,
    pub heading_title_size: f32,
    pub heading_subtitle_size: f32,
    pub heading_text_spacing: f32,
    pub heading_content_spacing: f32,
    pub section_spacing: f32,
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

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IconsUiConfig {
    pub columns: usize,
    pub column_spacing: f32,
    pub row_spacing: f32,
    pub tile_width: f32,
    pub icon_size: f32,
    pub icon_corner_radius: f32,
    pub icon_border_color: String,
    pub icon_border_opacity: f32,
    pub icon_border_width: f32,
    pub placeholder_glyph_size: f32,
    pub label_font_size: f32,
    pub icon_label_spacing: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardsUiConfig {
    pub columns: usize,
    pub column_spacing: f32,
    pub row_spacing: f32,
    pub width: f32,
    pub padding: f32,
    pub icon_size: f32,
    pub icon_corner_radius: f32,
    pub glyph_scale: f32,
    pub icon_text_spacing: f32,
    pub title_font_size: f32,
    pub description_font_size: f32,
    pub category_font_size: f32,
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
    pub placeholder_glyph_size: f32,
    pub title_font_size: f32,
    pub category_font_size: f32,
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
    /// DEPRECATED/ignored: the card width is now derived at runtime (half of the
    /// available content width, collapsing to one column below the minimum).
    /// Kept only so pre-existing configs still parse.
    pub card_width: f32,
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
    pub glyph_size: f32,
    pub title_font_size: f32,
    pub description_font_size: f32,
    pub value_font_size: f32,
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
    /// Parse the embedded defaults. The embedded TOML is validated by tests and
    /// is also the template copied to the user's config directory.
    pub fn defaults() -> Self {
        let mut merged: toml::Value =
            toml::from_str(DEFAULT_CONFIG).expect("embedded defaults must be valid");
        let theme = parse_theme("day").expect("embedded day theme must be valid");
        merge_values(&mut merged, &theme);
        merged
            .try_into()
            .expect("embedded Ali Glass defaults must be valid")
    }

    /// Load the user's configuration, creating it on first launch.
    /// Missing keys are filled from the embedded defaults in memory; the user's
    /// file is never rewritten merely because it omits optional settings.
    pub fn load_or_create() -> Result<Self, String> {
        let path = config_path()?;
        let directory = path
            .parent()
            .ok_or_else(|| "configuration path has no parent directory".to_owned())?;

        fs::create_dir_all(directory).map_err(|error| {
            format!("could not create config directory {}: {error}", directory.display())
        })?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(directory, fs::Permissions::from_mode(0o700)).map_err(
                |error| {
                    format!(
                        "could not protect config directory {}: {error}",
                        directory.display()
                    )
                },
            )?;
        }

        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }

        match options.open(&path) {
            Ok(mut file) => {
                file.write_all(DEFAULT_CONFIG.as_bytes())
                    .map_err(|error| format!("could not write {}: {error}", path.display()))?;
                // Seed the built-in theme files next to config.toml on first launch
                // so the user can inspect and customize them. Existing files are
                // never overwritten.
                for (theme_name, theme_source) in [
                    ("day", THEME_DAY_CONFIG),
                    ("night", THEME_NIGHT_CONFIG),
                ] {
                    let theme_path = directory.join(format!("theme_{theme_name}.toml"));
                    let mut theme_options = OpenOptions::new();
                    theme_options.write(true).create_new(true);
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::OpenOptionsExt;
                        theme_options.mode(0o600);
                    }
                    if let Ok(mut theme_file) = theme_options.open(&theme_path) {
                        let _ = theme_file.write_all(theme_source.as_bytes());
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => {
                return Err(format!("could not create {}: {error}", path.display()));
            }
        }

        let source = fs::read_to_string(&path)
            .map_err(|error| format!("could not read {}: {error}", path.display()))?;
        let supplied: toml::Value = toml::from_str(&source)
            .map_err(|error| format!("invalid TOML in {}: {error}", path.display()))?;

        // Resolve the active theme, then layer the theme overlay under any
        // explicit user overrides so inline keys still win.
        let theme_name = supplied
            .get("theme")
            .and_then(toml::Value::as_str)
            .unwrap_or("day")
            .to_owned();
        let theme_overlay = load_theme_overlay(directory, &theme_name)?;

        let mut merged: toml::Value = toml::from_str(DEFAULT_CONFIG)
            .map_err(|error| format!("embedded defaults are invalid: {error}"))?;
        merge_values(&mut merged, &theme_overlay);
        merge_values(&mut merged, &supplied);
        let config: Self = merged
            .try_into()
            .map_err(|error| format!("invalid settings in {}: {error}", path.display()))?;
        config.validate()?;
        Ok(config)
    }

    /// Re-load the config with a specific theme, for runtime theme switching.
    /// Reads the existing config file (no creation) and merges with the given
    /// theme overlay. Returns an error if the file is missing or invalid.
    pub fn reload_with_theme(theme: &str) -> Result<Self, String> {
        let path = config_path()?;
        let directory = path
            .parent()
            .ok_or_else(|| "configuration path has no parent directory".to_owned())?;

        let source =
            fs::read_to_string(&path).map_err(|error| format!("could not read {}: {error}", path.display()))?;
        let supplied: toml::Value = toml::from_str(&source)
            .map_err(|error| format!("invalid TOML in {}: {error}", path.display()))?;

        let theme_overlay = load_theme_overlay(directory, theme)?;

        let mut merged: toml::Value = toml::from_str(DEFAULT_CONFIG)
            .map_err(|error| format!("embedded defaults are invalid: {error}"))?;
        merge_values(&mut merged, &theme_overlay);
        merge_values(&mut merged, &supplied);
        let mut config: Self = merged
            .try_into()
            .map_err(|error| format!("invalid settings in {}: {error}", path.display()))?;
        config.theme = theme.to_owned();
        config.validate()?;
        Ok(config)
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
            ("ui.subtitle", self.ui.subtitle.as_str()),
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
            ("ui.icons.icon_size", self.ui.icons.icon_size),
            ("ui.icons.icon_corner_radius", self.ui.icons.icon_corner_radius),
            ("ui.icons.placeholder_glyph_size", self.ui.icons.placeholder_glyph_size),
            ("ui.icons.label_font_size", self.ui.icons.label_font_size),
            ("ui.cards.width", self.ui.cards.width),
            ("ui.cards.icon_size", self.ui.cards.icon_size),
            ("ui.cards.icon_corner_radius", self.ui.cards.icon_corner_radius),
            ("ui.cards.glyph_scale", self.ui.cards.glyph_scale),
            ("ui.cards.title_font_size", self.ui.cards.title_font_size),
            ("ui.cards.description_font_size", self.ui.cards.description_font_size),
            ("ui.cards.category_font_size", self.ui.cards.category_font_size),
            ("ui.cards.surface_corner_radius", self.ui.cards.surface_corner_radius),
            ("ui.list.icon_size", self.ui.list.icon_size),
            ("ui.list.icon_corner_radius", self.ui.list.icon_corner_radius),
            ("ui.list.placeholder_glyph_size", self.ui.list.placeholder_glyph_size),
            ("ui.list.title_font_size", self.ui.list.title_font_size),
            ("ui.list.category_font_size", self.ui.list.category_font_size),
            ("ui.list.disclosure_glyph_size", self.ui.list.disclosure_glyph_size),
            ("ui.list.surface_corner_radius", self.ui.list.surface_corner_radius),
            ("ui.settings.card_width", self.ui.settings.card_width),
            ("ui.settings.min_card_width_inches", self.ui.settings.min_card_width_inches),
            ("ui.settings.icon_size", self.ui.settings.icon_size),
            ("ui.settings.icon_corner_radius", self.ui.settings.icon_corner_radius),
            ("ui.settings.glyph_size", self.ui.settings.glyph_size),
            ("ui.settings.title_font_size", self.ui.settings.title_font_size),
            ("ui.settings.description_font_size", self.ui.settings.description_font_size),
            ("ui.settings.value_font_size", self.ui.settings.value_font_size),
            ("ui.settings.surface_corner_radius", self.ui.settings.surface_corner_radius),
        ] {
            finite_positive(name, value)?;
        }

        finite_range("ui.cards.glyph_scale", self.ui.cards.glyph_scale, 0.05, 1.0)?;

        finite_range(
            "ui.settings.min_card_width_fallback_fraction",
            self.ui.settings.min_card_width_fallback_fraction,
            0.0,
            1.0,
        )?;

        for (name, value) in [
            ("ui.heading_text_spacing", self.ui.heading_text_spacing),
            ("ui.heading_content_spacing", self.ui.heading_content_spacing),
            ("ui.section_spacing", self.ui.section_spacing),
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

fn config_path() -> Result<PathBuf, String> {
    let config_home = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| Path::new(&home).join(".config")))
        .ok_or_else(|| "neither XDG_CONFIG_HOME nor HOME is available".to_owned())?;

    Ok(config_home.join("ali-glass").join("config.toml"))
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
        assert!(config.ui.settings.card_width > 0.0);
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
    fn legacy_easing_key_remains_accepted() {
        let mut merged: toml::Value = merged_base("day");
        let supplied: toml::Value = toml::from_str(
            "[animation]\neasing = \"ease_out_quart\"\n",
        )
        .unwrap();
        merge_values(&mut merged, &supplied);
        let parsed: AppConfig = merged.try_into().unwrap();
        parsed.validate().unwrap();

        assert_eq!(parsed.animation._legacy_easing.as_deref(), Some("ease_out_quart"));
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
    fn inline_theme_key_overrides_overlay() {
        let mut merged = merged_base("day");
        let supplied: toml::Value = toml::from_str("[sheet]\ncolor = \"#123456\"\n").unwrap();
        merge_values(&mut merged, &supplied);
        let config: AppConfig = merged.try_into().unwrap();
        config.validate().unwrap();
        assert_eq!(config.sheet.color, "#123456");
    }
}
