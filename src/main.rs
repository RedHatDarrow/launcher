mod animation;
#[allow(dead_code)]
mod compositor;
mod config;
mod easing;
mod geometry;
mod instance;
mod layers;
mod scene;
mod screen;
mod state;
mod types;
mod ui;

use std::error::Error;
use std::sync::OnceLock;

use rune::{
    AnyWindowSpec, App, AppHandle, AppSpec, Cx, DisplayTarget, El, Key, KeyEvent, KeyPolicy,
    OverlayInput, OverlayOptions, OverlayPlacement, OverlaySpec, PointerButton, PointerEvent,
    TextEdit, Tx, WindowOptions, WindowSpec, col, el,
};

use animation::{AnimationClock, AnimationProgress};
use config::AppConfig;
use geometry::OverlayGeometry;
use types::Size;
use ui::{ViewMode, app_header, app_presentation, ref_scale, LINE_FACTOR, SEARCH_KEY};

/// Temporary diagnostic hook (enabled with `ALI_DBG=1`): prints which press/wheel
/// handler fired and the pointer coordinates Rune reports, so the hit-test space
/// (surface points vs global pixels) can be verified against a live compositor.
pub fn dbg_evt(what: &str) {
    if std::env::var_os("ALI_DBG").is_some() {
        eprintln!("[dbg-evt] {what}");
    }
}

/// The host app's handle. The overlay's own `Tx::quit` does not terminate a
/// windowless host app, so the overlay's key handler and single-instance IPC
/// quit through the app-level handle instead. The host app carries state `()`.
static APP_HANDLE: OnceLock<AppHandle<()>> = OnceLock::new();

/// Quit the whole app (which closes the layer-shell overlay). Falls back to the
/// per-window `Tx::quit` if the handle has not been stored yet.
fn quit_app(tx: &mut Tx) {
    match APP_HANDLE.get() {
        Some(handle) => handle.quit(),
        None => tx.quit(),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let _instance_guard = match instance::acquire()? {
        instance::AcquireResult::Primary(guard) => guard,
        instance::AcquireResult::AlreadyRunning => return Ok(()),
    };
    _instance_guard.install()?;

    let config = AppConfig::load_or_create().unwrap_or_else(|error| {
        eprintln!("Ali Glass: {error}. Using embedded defaults without overwriting the config file.");
        AppConfig::defaults()
    });

    // SPEC 11.7 (XDG Base Directory, `XDG_STATE_HOME`): the layout and theme of
    // the previous session override the static configuration for this session.
    // A missing, invalid or foreign state file is ignored and the configuration
    // is used unchanged.
    let config = match state::UiState::load() {
        Some(session) => state::apply_session(config, &session),
        None => config,
    };

    let force_window = std::env::args().any(|arg| arg == "--windowed");
    if force_window || config.backend.mode == "window" {
        run_windowed(config);
        return Ok(());
    }

    match run_overlay(config.clone()) {
        Ok(()) => Ok(()),
        Err(layer_error) if config.backend.mode == "auto" && config.window_fallback.enabled => {
            eprintln!(
                "Ali Glass: layer-shell could not start ({layer_error}). Falling back to a normal window."
            );
            run_windowed(config);
            Ok(())
        }
        Err(layer_error) => Err(layer_error),
    }
}

/// Shared state for both the layer-shell overlay and the windowed fallback.
pub struct State {
    pub config: AppConfig,
    pub query: TextEdit,
    pub view_mode: ViewMode,
    pub clock: AnimationClock,
    /// Last laid-out surface size, captured by the root's layout handler. The
    /// configured window size seeds it until the first layout runs.
    pub surface: (f32, f32),
    /// Active theme name ("day" or "night"). Toggled at runtime by the Settings
    /// layout's theme button; the config is re-loaded with the new theme overlay.
    pub theme: String,
    /// Current page of the icon grid when it uses the paged Launchpad
    /// distribution (SPEC 7.2). Reset to 0 whenever the grid mode or layout
    /// changes. Only meaningful while `config.ui.icons.grid_mode == "pages"`.
    pub icons_page: usize,
    /// Measured height of the HeaderLayer (title + subtitle + search), captured
    /// by a layout handler. Used to compute the vertical space left for the
    /// PresentationLayer so the paged icon grid and its page indicator fit
    /// inside the sheet instead of overflowing it (SPEC 7.2). 0 until the first
    /// layout runs, in which case a font-based estimate seeds it.
    pub header_height: f32,
    /// Last presentation layout the user opened (`icons`, `cards` or `list`),
    /// persisted to the session state so the next session reopens it (SPEC 11.7).
    /// Settings is deliberately excluded: it is not a presentation layout, so it
    /// never counts as "the last layout used". `None` until one is opened, in
    /// which case the configuration's `default_view` stays in effect.
    last_presentation_layout: Option<&'static str>,
    /// The primary output's name (e.g. "HDMI-A-1"), captured from Rune's display
    /// list at startup. Used to pick the matching DRM connector when reading the
    /// monitor's EDID physical size (window-manager independent; see src/screen.rs).
    pub output_name: Option<String>,
    /// Whether the pointer is over the page-indicator dots. While true the dots
    /// sit inside the LaunchOS glass capsule (SPEC 7.2, UI-04).
    pub dots_hovered: bool,
    /// Set by the window-wide press observer whenever a mouse button is pressed
    /// anywhere on the surface (SPEC 7.6). The focus request itself is issued from
    /// `poll`, i.e. after the press's own handlers ran, so a button that focuses
    /// itself cannot steal focus back from the search field afterwards.
    pub refocus_search: bool,
    /// Whether the pointer is over the search bar's left button while Minimalist
    /// mode is on (SPEC 3.55). The button's icon stays neutral until hovered.
    pub search_layout_hovered: bool,
    /// Whether the pointer is over the search bar's right (gear) button while
    /// Minimalist mode is on (SPEC 3.55).
    pub search_gear_hovered: bool,
}

impl State {
    fn new(config: AppConfig, seed_surface: (f32, f32), output_name: Option<String>) -> Self {
        let view_mode = ViewMode::from_name(&config.ui.default_view);
        // Focus the search field on open so typing goes straight to it (no click needed).
        let mut query = TextEdit::new("");
        query.focused = true;
        let theme = config.theme.clone();
        // Seed the persisted layout from the startup layout, but only when it is a
        // presentation layout: Settings never counts as "the last layout used".
        let last_presentation_layout = if view_mode.is_presentation_layout() {
            Some(view_mode.name())
        } else {
            None
        };
        Self {
            config,
            query,
            view_mode,
            clock: AnimationClock::start(),
            surface: seed_surface,
            theme,
            icons_page: 0,
            header_height: 0.0,
            last_presentation_layout,
            output_name,
            dots_hovered: false,
            refocus_search: false,
            search_layout_hovered: false,
            search_gear_hovered: false,
        }
    }

    /// Toggle between "day" and "night" themes. The choice is recorded in the
    /// current-session configuration layer (SPEC 11.6), so it takes precedence
    /// over the user config and is marked as modified in the Settings layout.
    /// The config is re-loaded with the new theme overlay and the live config is
    /// swapped, so every color and opacity in the UI updates immediately.
    pub fn toggle_theme(&mut self) {
        let next = if self.theme == "night" { "day" } else { "night" };
        if let Err(error) =
            self.config.record_current(config::KEY_THEME, toml::Value::String(next.to_owned()))
        {
            eprintln!("Ali Glass: could not record theme change: {error}");
        }
        match AppConfig::reload_with_theme(next) {
            Ok(config) => {
                self.config = config;
                self.theme = next.to_owned();
                self.persist_session();
            }
            Err(error) => {
                eprintln!("Ali Glass: theme switch to '{next}' failed: {error}");
            }
        }
    }

    /// Switch the icon grid between the continuous scroll distribution and the
    /// paged Launchpad distribution (SPEC 7.2). The page index resets because the
    /// number of pages changes with the distribution. The choice is persisted to
    /// the session state (SPEC 11.7) so the next session reopens with the same
    /// grid style.
    pub fn toggle_grid_mode(&mut self) {
        let next = if self.config.ui.icons.grid_mode == "pages" {
            "scroll"
        } else {
            "pages"
        };
        if let Err(error) = self.config.record_current(
            config::KEY_GRID_MODE,
            toml::Value::String(next.to_owned()),
        ) {
            eprintln!("Ali Glass: could not record grid mode change: {error}");
        }
        self.config.ui.icons.grid_mode = next.to_owned();
        self.icons_page = 0;
        self.persist_session();
    }

    /// Switch the presentation layout and persist the choice (SPEC 11.7). Only
    /// presentation layouts update the persisted "last layout"; opening Settings
    /// leaves the previous presentation layout recorded.
    pub fn set_view_mode(&mut self, mode: ViewMode) {
        self.view_mode = mode;
        self.icons_page = 0;
        if mode.is_presentation_layout() {
            self.last_presentation_layout = Some(mode.name());
        }
        self.persist_session();
    }

    /// The presentation layout the launcher returns to when leaving Settings
    /// (SPEC 3.55). `last_presentation_layout` never records Settings, so it is
    /// exactly "the layout the user was on before opening Settings".
    pub fn previous_presentation_layout(&self) -> ViewMode {
        self.last_presentation_layout
            .map(ViewMode::from_name)
            .unwrap_or(ViewMode::Icons)
    }

    /// Minimalist mode's gear button (SPEC 3.55): opens the Settings layout, and
    /// pressing it again returns to the previous presentation layout.
    pub fn toggle_settings_layout(&mut self) {
        let next = minimalist_gear_target(self.view_mode, self.previous_presentation_layout());
        self.set_view_mode(next);
    }

    /// Minimalist mode's layout button (SPEC 3.55): advances to the next
    /// presentation layout, skipping Settings. While Settings is open it behaves
    /// like the gear button and returns to the previous presentation layout.
    pub fn cycle_presentation_layout(&mut self) {
        let next = minimalist_layout_target(self.view_mode, self.previous_presentation_layout());
        self.set_view_mode(next);
    }

    /// Toggle Minimalist mode from the Settings layout (SPEC 3.55). The choice is
    /// recorded in the current-session layer like the other Settings options, so
    /// it shows the modified marker and the pencil action (SPEC 11.6).
    pub fn toggle_minimalist(&mut self) {
        let next = !self.config.ui.minimalist;
        if let Err(error) = self.config.record_current(
            config::KEY_MINIMALIST,
            toml::Value::Boolean(next),
        ) {
            eprintln!("Ali Glass: could not record minimalist change: {error}");
        }
        self.config.ui.minimalist = next;
    }

    /// The current icon size of one layout (SPEC 7.2).
    fn icon_size_of(&self, mode: ViewMode) -> f32 {
        match mode {
            ViewMode::Icons => self.config.ui.icons.icon_size,
            ViewMode::Cards => self.config.ui.cards.icon_size,
            ViewMode::List => self.config.ui.list.icon_size,
            ViewMode::Settings => self.config.ui.settings.icon_size,
        }
    }

    /// Apply a new icon size to one layout in memory (SPEC 7.2).
    fn set_icon_size(&mut self, mode: ViewMode, value: f32) {
        match mode {
            ViewMode::Icons => self.config.ui.icons.icon_size = value,
            ViewMode::Cards => self.config.ui.cards.icon_size = value,
            ViewMode::List => self.config.ui.list.icon_size = value,
            ViewMode::Settings => self.config.ui.settings.icon_size = value,
        }
    }

    /// Record a new icon size in the current-session layer and persist the
    /// session state (SPEC 11.7).
    fn record_icon_size(&mut self, mode: ViewMode, value: f32) {
        if let Err(error) = self.config.record_current(
            config::icon_size_key(mode.name()),
            toml::Value::Float(f64::from(value)),
        ) {
            eprintln!("Ali Glass: could not record icon size change: {error}");
        }
    }

    /// Cycle the icon size of one layout through the standard icon resolutions
    /// (SPEC 7.2): the Settings layout exposes one such card per layout. The
    /// grid re-aligns proportionally to the new size (LaunchOS ratios), and the
    /// choice is persisted to the session state (SPEC 11.7).
    pub fn cycle_icon_size(&mut self, mode: ViewMode) {
        let next = next_icon_size(self.icon_size_of(mode));
        self.set_icon_size(mode, next);
        self.record_icon_size(mode, next);
        self.persist_session();
    }

    /// Step one layout's icon size one interval along the Settings icon-size
    /// cycle (SPEC 3.56): `up` enlarges (the same direction as the Settings
    /// card, [`next_icon_size`]), `down` shrinks ([`prev_icon_size`]). Used by
    /// the Minimalist search-bar layout icon's mouse wheel. The choice is
    /// recorded in the current-session layer and persisted like any other
    /// Settings change.
    pub fn step_icon_size(&mut self, mode: ViewMode, up: bool) {
        let current = self.icon_size_of(mode);
        let next = if up { next_icon_size(current) } else { prev_icon_size(current) };
        self.set_icon_size(mode, next);
        self.record_icon_size(mode, next);
        self.persist_session();
    }

    /// Persist a Settings-layout option into the user configuration (SPEC 11.6,
    /// the pencil action next to a modified option): the current-session value
    /// becomes the user's default and the temporary override is removed, so the
    /// modified marker disappears and the choice survives as the user's own.
    pub fn persist_setting_to_user(&mut self, key: &'static [&'static str]) {
        if let Err(error) = self.config.save_setting_to_user(key) {
            eprintln!("Ali Glass: could not save setting to user config: {error}");
            return;
        }
        // Reload so the option is no longer marked as modified and the user
        // config's value is now the effective one.
        match AppConfig::reload_with_theme(&self.theme.clone()) {
            Ok(config) => self.config = config,
            Err(error) => eprintln!("Ali Glass: could not reload config after saving: {error}"),
        }
    }

    /// Persist the session state (last presentation layout + theme + icon grid
    /// style) to `$XDG_STATE_HOME` (SPEC 11.7). Called only on user-driven
    /// changes — never per frame. Failures are diagnosed, never fatal: the
    /// launcher keeps working from the configuration when the state file cannot
    /// be written.
    fn persist_session(&self) {
        let snapshot = state::UiState::new(
            self.last_presentation_layout,
            &self.theme,
            &self.config.ui.icons.grid_mode,
            state::IconSizes {
                icons: Some(self.config.ui.icons.icon_size as u32),
                cards: Some(self.config.ui.cards.icon_size as u32),
                list: Some(self.config.ui.list.icon_size as u32),
                settings: Some(self.config.ui.settings.icon_size as u32),
            },
        );
        if let Err(error) = snapshot.save() {
            eprintln!("Ali Glass: could not persist session state: {error}");
        }
    }
}

/// Standard icon resolutions offered by the Settings layout's icon-size cards
/// (SPEC 7.2): the cycle steps through these intervals (32–256 in steps of 16)
/// instead of arbitrary values.
pub const ICON_SIZE_PRESETS: [f32; 15] = [
    32.0, 48.0, 64.0, 80.0, 96.0, 112.0, 128.0, 144.0, 160.0, 176.0, 192.0, 208.0, 224.0,
    240.0, 256.0,
];

/// The next value of the Settings icon-size cycle (SPEC 7.2). Pure and tested:
/// Auto (`0`) jumps to the first concrete preset; from a preset the cycle climbs
/// the standard resolutions and wraps back to Auto after the last one.
pub fn next_icon_size(current: f32) -> f32 {
    if current <= 0.5 {
        ICON_SIZE_PRESETS[0]
    } else {
        ICON_SIZE_PRESETS
            .iter()
            .copied()
            .find(|preset| *preset > current + 0.5)
            .unwrap_or(0.0)
    }
}

/// The previous value of the Settings icon-size cycle (SPEC 3.56): the exact
/// mirror of [`next_icon_size`], so `prev(next(x)) == x` and `next(prev(x)) == x`
/// for every preset. Auto (`0`) sits between the last and first presets in the
/// cycle: stepping down from a preset below the first one lands on Auto, and
/// stepping down from Auto wraps to the last preset (256).
pub fn prev_icon_size(current: f32) -> f32 {
    let last = ICON_SIZE_PRESETS[ICON_SIZE_PRESETS.len() - 1];
    if current <= 0.5 {
        last
    } else {
        ICON_SIZE_PRESETS
            .iter()
            .copied()
            .rev()
            .find(|preset| *preset < current - 0.5)
            .unwrap_or(0.0)
    }
}

fn spec(title: &'static str, size: (f32, f32)) -> AppSpec<State> {
    AppSpec {
        poll: Some(poll),
        on_key: Some(on_key),
        setup: Some(setup),
        // The whole interface uses Inter Variable (SPEC 3.43).
        families: (ui::UI_FONT, "ui-monospace"),
        ..AppSpec::without_init(title, size, view)
    }
}

/// Placeholder view for the hidden host App that only carries the layer-shell
/// overlay; it is never rendered, so an empty element is enough.
fn carrier_view(_state: &(), _cx: &mut Cx<()>) -> El {
    el()
}

fn run_overlay(config: AppConfig) -> Result<(), Box<dyn Error>> {
    let namespace: &'static str =
        Box::leak(config.launcher.namespace.clone().into_boxed_str());

    // `try_run_windows_with` (instead of `run_windows`) returns the startup error
    // instead of exiting the process, so `main` can fall back to a normal window
    // when layer-shell is unavailable.
    rune::try_run_windows_with(rune::RunOptions::default(), move |displays| {
        let seed = (
            config.window_fallback.initial_width as f32,
            config.window_fallback.initial_height as f32,
        );
        // The launcher is the fullscreen layer-shell overlay created below. The host
        // App exists only to carry that overlay (overlays are hosted by a window the
        // factory returns), so it gets a trivial state and a placeholder view. It is
        // `windowless`, so its own toplevel is never opened at launch; the only visible
        // surface is the fullscreen layer-shell overlay below. This mirrors the Rune
        // `overlay-lab` picker, the reference pattern for a fullscreen interactive
        // overlay: a windowless host app, a prewarmed overlay, and explicit key grab.
        let mut host_spec = AppSpec::new("Ali Glass", seed, || (), carrier_view);
        // The whole interface uses Inter Variable (SPEC 3.43); overlays inherit
        // these family slots from the host AppSpec (OverlayDefaults::from_spec),
        // so host-drawn text (tooltips) also uses it.
        host_spec.families = (ui::UI_FONT, "ui-monospace");
        let mut host = App::new(host_spec).windowless();
        // Store the app handle so the overlay's Escape key and single-instance
        // toggle can quit the whole app; `Tx::quit` alone does not stop a
        // windowless host, so the app-level handle is the reliable exit.
        let _ = APP_HANDLE.set(host.handle());

        let options = OverlayOptions {
            display: DisplayTarget::Primary,
            placement: Some(OverlayPlacement::FullScreen),
            input: OverlayInput::All,
            keys: configured_key_policy(&config),
            // Prewarm creates and warms the hidden native host at startup so the
            // layer-shell surface is ready (and sized) when the launcher is shown.
            prewarm: true,
            // Keep the exclusive keyboard grab for the whole session: the default
            // stall watchdog would hand focus back to the window below after ~2 s of
            // idle, making Escape and the search field stop working.
            release_keys_on_stall: false,
            // Forward the compositor's own keyboard shortcuts (e.g. Hyprland's Super+Q)
            // to the launcher while it holds keyboard focus, so Super+Q closes the
            // launcher instead of being swallowed by the compositor as killactive.
            inhibit_shortcuts: true,
            ..Default::default()
        };

        // The overlay is the interactive launcher surface, so it owns the view plus the
        // animation tick, key handling and startup hook that used to live on the AppSpec.
        let mut overlay = OverlaySpec::new(namespace, seed, view)
            .interactive(true)
            .wayland_layer(configured_layer(&config))
            .exclusive_zone(configured_exclusive_zone(&config))
            .options(options);
        overlay.on_key = Some(on_key);
        overlay.poll = Some(poll);
        overlay.setup = Some(setup);

        // The primary output's name picks the matching DRM connector for the EDID
        // physical size (window-manager independent; see src/screen.rs).
        let output_name = displays
            .iter()
            .find(|d| d.primary)
            .or_else(|| displays.first())
            .and_then(|d| d.name.clone());
        let state = State::new(config, seed, output_name);
        let handle = host.overlay(overlay, state);
        handle.show();
        // A layer-shell overlay does not take keyboard focus on its own. Grab it as soon
        // as the launcher is shown so keystrokes land here instead of the window below.
        handle.request_keys();

        // Overlays are only hosted by a window the factory returns, so the host App must
        // be returned as a window spec. It is windowless and transparent, so this carrier
        // toplevel is never mapped; the fullscreen layer-shell overlay is the only surface.
        vec![WindowSpec::from_app(namespace, host)
            .options(WindowOptions::default().transparent(true))
            .into()] as Vec<AnyWindowSpec>
    })
    .map_err(Into::into)
}

fn run_windowed(config: AppConfig) {
    let size = (
        config.window_fallback.initial_width as f32,
        config.window_fallback.initial_height as f32,
    );
    let resizable = config.window_fallback.resizable;
    rune::run_windows(move |displays| {
        let output_name = displays
            .iter()
            .find(|d| d.primary)
            .or_else(|| displays.first())
            .and_then(|d| d.name.clone());
        let state = State::new(config, size, output_name);
        let app = spec("Ali Glass", size).with_state(state);
        let options = WindowOptions::default().resizable(resizable);
        let window: AnyWindowSpec = WindowSpec::from_app("ali-glass", app).options(options).into();
        vec![window]
    });
}

fn configured_layer(config: &AppConfig) -> rune::WaylandLayer {
    match config.layer_shell.layer.as_str() {
        "background" => rune::WaylandLayer::Background,
        "bottom" => rune::WaylandLayer::Bottom,
        "top" => rune::WaylandLayer::Top,
        _ => rune::WaylandLayer::Overlay,
    }
}

/// Maps the configured exclusive zone to Rune's semantics. The project config documents
/// `-1` as "ignora zonas exclusivas de outras superfícies" (config/default.toml), so
/// negative values map to `ExclusiveZone::Ignore`: the surface is placed at the true
/// output edges even above surfaces that reserve exclusive zones (panels/bars such as
/// the Noctalia bar). Previously negative values collapsed to `ExclusiveZone::None`,
/// which keeps the surface clear of other surfaces' exclusive zones — that made the
/// backdrop stop just short of the bar instead of covering it (SPEC 4.12, 11.3).
fn configured_exclusive_zone(config: &AppConfig) -> rune::ExclusiveZone {
    let zone = config.layer_shell.exclusive_zone;
    if zone > 0 {
        rune::ExclusiveZone::Reserve(zone as u32)
    } else if zone < 0 {
        rune::ExclusiveZone::Ignore
    } else {
        rune::ExclusiveZone::None
    }
}

fn configured_key_policy(config: &AppConfig) -> KeyPolicy {
    match config.layer_shell.keyboard_interactivity.as_str() {
        "none" => KeyPolicy::None,
        "on_demand" => KeyPolicy::OnDemand,
        _ => KeyPolicy::Exclusive,
    }
}

/// Per-frame hook: consumes single-instance toggle requests and keeps the
/// entrance animation running while it has not settled.
fn poll(state: &mut State, _now: f64, tx: &mut Tx) -> bool {
    if instance::toggle_requested() {
        quit_app(tx);
        return true;
    }

    // SPEC 7.6: any mouse press anywhere on the surface returns keyboard focus to
    // the search field. The observer only raises `refocus_search`; the request is
    // made here — after the press's own handlers — so a focused control (a button,
    // a scrolled list) never keeps focus after being clicked.
    if std::mem::take(&mut state.refocus_search) && needs_search_focus(tx) {
        tx.focus(SEARCH_KEY, false);
    }

    state.clock.advance(std::time::Instant::now());
    // Keep the event loop turning while the launcher is shown. Rune releases an
    // exclusive layer-shell keyboard grab after ~2 s with no event-loop turn, and
    // the single-instance toggle can arrive after the entrance animation settles,
    // so the loop must stay alive to keep the grab and notice the toggle.
    tx.request_poll();
    true
}

/// Whether keyboard focus should be moved to the search field. Pure decision used
/// by `poll` (SPEC 7.6): focus only when it is not already inside the field, so a
/// press on the field itself does not re-request focus on every frame.
fn needs_search_focus(tx: &Tx) -> bool {
    !tx.focus_within(SEARCH_KEY)
}

/// True when the key is one of the launcher's close chords: Escape (when enabled),
/// Super+D (the launcher's own open chord) or Super+Q (Hyprland's close-window chord).
/// Shared by the capture-phase preview and the app-level handler so all three stay in sync.
fn is_close_chord(state: &State, event: &KeyEvent) -> bool {
    match &event.key {
        Key::Escape => state.config.launcher.close_on_escape,
        Key::Text(k) if event.mods.logo => {
            k.eq_ignore_ascii_case("d") || k.eq_ignore_ascii_case("q")
        }
        _ => false,
    }
}

/// The character a chord is about: the single typed character of a plain key, or the
/// character of a primary-modifier chord. Rune reports `Ctrl+<char>` as `Key::Command('<char>')`
/// on Linux and Windows — Control also sets `Mods::cmd` there (rune-core `keys.rs`: "off macOS
/// `cmd` is set with it") — while a window backend can type the same key as `Key::Text`, so both
/// variants have to be read or a Ctrl chord never matches.
fn chord_char(event: &KeyEvent) -> Option<char> {
    match &event.key {
        Key::Text(text) if text.chars().count() == 1 => text.chars().next(),
        Key::Command(c) => Some(*c),
        _ => None,
    }
}

/// The layout a chord selects, if the key is one of the launcher's layout
/// shortcuts: Alt+1 (Icons), Alt+2 (Cards), Alt+3 (List), Alt+4 or Ctrl+, (Settings).
fn layout_chord(event: &KeyEvent) -> Option<ViewMode> {
    let c = chord_char(event)?;
    if event.mods.alt && !event.mods.ctrl && !event.mods.logo {
        match c {
            '1' => Some(ViewMode::Icons),
            '2' => Some(ViewMode::Cards),
            '3' => Some(ViewMode::List),
            '4' => Some(ViewMode::Settings),
            _ => None,
        }
    } else if (event.mods.ctrl || event.mods.cmd) && !event.mods.alt && !event.mods.logo && c == ',' {
        Some(ViewMode::Settings)
    } else {
        None
    }
}

/// Handles one key chord for both the capture-phase preview and the bubble-phase
/// handler, so close and layout shortcuts stay in sync everywhere. Returns true
/// when the chord was consumed (the launcher closed or switched layout).
fn handle_chord(state: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    if is_close_chord(state, event) {
        quit_app(tx);
        return true;
    }
    if let Some(mode) = layout_chord(event) {
        state.set_view_mode(mode);
        return true;
    }
    false
}

fn on_key(state: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    handle_chord(state, event, tx)
}

/// The presentation layout that follows `mode` when the Minimalist search-bar
/// button is pressed (SPEC 3.55): Icons → Cards → List → Icons. Settings is
/// never a cycling target — it is only reachable through the gear button.
fn next_presentation_layout(mode: ViewMode) -> ViewMode {
    match mode {
        ViewMode::Icons => ViewMode::Cards,
        ViewMode::Cards => ViewMode::List,
        _ => ViewMode::Icons,
    }
}

/// What the Minimalist gear button selects (SPEC 3.55): Settings when a
/// presentation layout is showing, and the previous presentation layout when
/// Settings is already open.
fn minimalist_gear_target(mode: ViewMode, previous: ViewMode) -> ViewMode {
    if mode == ViewMode::Settings {
        previous
    } else {
        ViewMode::Settings
    }
}

/// What the Minimalist layout button selects (SPEC 3.55): the next presentation
/// layout, or — while Settings is open — the previous presentation layout, which
/// is the same behaviour as the gear button.
fn minimalist_layout_target(mode: ViewMode, previous: ViewMode) -> ViewMode {
    if mode == ViewMode::Settings {
        previous
    } else {
        next_presentation_layout(mode)
    }
}

/// Registers the event-loop waker so the single-instance IPC thread can wake an
/// idle launcher as soon as a toggle arrives.
fn setup(_state: &mut State, waker: rune::Waker) {
    instance::register_waker(waker);
}



fn view(state: &State, _cx: &mut Cx<State>) -> El {
    let progress = state.clock.progress(&state.config.animation);
    let geometry = OverlayGeometry::calculate(
        Size::new(state.surface.0, state.surface.1),
        progress,
        &state.config.layout,
        &state.config.animation,
    );

    let mut root = el()
        .w_full()
        .h_full()
        .fill(scene::backdrop_color(&state.config, &progress))
        // Backdrop click closes the launcher, exactly like Escape (SPEC 4.2,
        // 4.12 item 5 and 11.5 `close_on_backdrop_click`, default true). The root
        // is the fullscreen backdrop, so a click anywhere outside the sheet hits
        // this handler; clicks inside the sheet stop at the sheet's own absorber
        // (see `sheet`) and never bubble up here.
        .on_press(|s: &mut State, tx: &mut Tx| {
            dbg_evt("backdrop");
            if s.config.launcher.close_on_backdrop_click {
                quit_app(tx);
            }
        })
        // Window-wide press observer (SPEC 7.6): observers run before the press's
        // own handlers and fire for any pointer button over the surface, so this is
        // what makes "any clicked point/surface/object/button" return focus to the
        // search field. The actual focus request is deferred to `poll`.
        .on_any_press(
            |s: &mut State, _button: PointerButton, event: PointerEvent, _tx: &mut Tx| {
                dbg_evt(&format!(
                    "any-press x={:.0} y={:.0} wx={:.0} wy={:.0} w={:.0} h={:.0}",
                    event.x, event.y, event.window_x, event.window_y, event.w, event.h
                ));
                s.refocus_search = true;
            },
        )
        // Capture-phase key preview: runs from the root down to the focused element BEFORE
        // the focused search field's own text-editing handling, so Escape closes the launcher
        // on the first press even while the search field is focused (instead of first blurring
        // the field). Super+D / Super+Q and the layout chords (Alt+1..4, Ctrl+,) are caught
        // here too, while the overlay holds the grab.
        .on_key_preview(|s: &mut State, event: &KeyEvent, tx: &mut Tx| handle_chord(s, event, tx))
        .on_layout_tx(|s: &mut State, rect: [f32; 4], _tx: &mut Tx| {
            if rect[2] > 0.0 && rect[3] > 0.0 {
                s.surface = (rect[2], rect[3]);
            }
        });

    // Keep the sheet absent during its configured delay; once it starts, its
    // scale/position track independently from the already-fading backdrop.
    if progress.sheet_started {
        root = root.child(sheet(state, geometry));
    }

    root
}

fn sheet(state: &State, geometry: OverlayGeometry) -> El {
    let layout = &state.config.layout;
    let sheet_config = &state.config.sheet;

    // The Settings grid decides its column count from the *settled* content width
    // (the sheet's final size), so the layout never reflows while the entrance
    // animation scales the sheet. The minimum card width comes from the kernel
    // EDID (window-manager independent; see src/screen.rs); when the kernel
    // reports no usable physical size the threshold becomes
    // `min_card_width_fallback_fraction` of the screen width (SPEC 7.2).
    let settled = OverlayGeometry::calculate(
        Size::new(state.surface.0, state.surface.1),
        AnimationProgress { backdrop: 1.0, sheet_started: true, sheet: 1.0, sheet_position: 1.0 },
        layout,
        &state.config.animation,
    );
    let settled_content_width = settled.width * (1.0 - layout.padding_left - layout.padding_right);
    // Vertical budget for the PresentationLayer: the settled sheet's content
    // height minus the HeaderLayer (title + subtitle + search) and the derived
    // gap between header and presentation. The header height is measured once
    // (it never changes with content); until the first layout runs, a
    // conservative font-based estimate seeds it so the paged grid is sized
    // sensibly on the opening frame. The paged icon grid fits its icons into
    // this budget so the page indicator stays visible and nothing overflows the
    // sheet (SPEC 7.2).
    let ui = &state.config.ui;
    // The header's text and the search pill scale together by the 4K rule, so the
    // first-frame height estimate must use the same factor (SPEC 7.6/7.7).
    let scale = ref_scale(state.surface.0);
    // SPEC 7.6: the space between the search bar and the presentation objects is
    // half of the space between the search bar and the sheet's top edge. The
    // pill sits vertically centred inside the single header row, so the space
    // above it is the sheet's top padding plus the row's slack above the pill.
    // Both terms come from the settled geometry so the gap stays stable while
    // the entrance animation scales the sheet.
    let pill_height = (ui.search.font_size * LINE_FACTOR + 2.0 * ui.search.padding_vertical) * scale
        + 2.0 * ui.search.border_width;
    let heading_block =
        (ui.heading_title_size + ui.heading_subtitle_size) * scale * LINE_FACTOR
            + ui.heading_text_spacing;
    let header_height = if state.header_height > 0.5 {
        state.header_height
    } else {
        heading_block.max(pill_height)
    };
    let settled_content_height =
        settled.height * (1.0 - layout.padding_top - layout.padding_bottom);
    let space_above_search =
        settled.height * layout.padding_top + ((header_height - pill_height) / 2.0).max(0.0);
    let presentation_gap = space_above_search / 2.0;
    let presentation_height =
        (settled_content_height - header_height - presentation_gap).max(0.0);
    let min_card_px = screen::settings_min_width_px(
        state.config.ui.settings.min_card_width_inches,
        state.surface.0,
        state.config.ui.settings.min_card_width_fallback_fraction,
        state.output_name.as_deref(),
    );

    // ContentLayer fills the whole sheet (BorderBox is Rune's default, so the padding below is
    // subtracted from these full extents). With the configured 10% padding per side this yields
    // the SPEC's ~80% content area; HeaderLayer keeps its natural height and PresentationLayer
    // takes the remaining space via grow, so the internal layers occupy the sheet's content area
    // instead of hugging their content.
    let header = app_header(state, 1.0, settled_content_width, scale)
        .on_layout_tx(|s: &mut State, rect: [f32; 4], _tx: &mut Tx| {
            let h = rect[3];
            if h > 0.5 && (h - s.header_height).abs() > 0.5 {
                s.header_height = h;
            }
        });

    let content = col()
        .w_full()
        .h_full()
        .pt(geometry.height * layout.padding_top)
        .pb(geometry.height * layout.padding_bottom)
        .pl(geometry.width * layout.padding_left)
        .pr(geometry.width * layout.padding_right)
        .gap(presentation_gap)
        .child(header)
        .child(
            app_presentation(
                state,
                1.0,
                settled_content_width,
                min_card_px,
                presentation_height,
                ref_scale(state.surface.0),
            )
            .grow(1.0),
        );

    let mut sheet_el = el()
        .absolute(geometry.left, geometry.top)
        .size(geometry.width, geometry.height)
        .radius(scene::sheet_corner_radius(&geometry, sheet_config))
        .fill(scene::sheet_fill(sheet_config))
        .border(sheet_config.border_width, scene::sheet_border(sheet_config))
        // Absorber: a click on the sheet's own surface (regions without an
        // interactive descendant) stops here instead of bubbling to the root's
        // backdrop-close handler (SPEC 4.12, item 4: the sheet receives events
        // on its surface outside interactive descendants). Interactive children
        // keep their own handlers, which hit-test before this absorber.
        .on_press(|_s: &mut State| {
            dbg_evt("absorber");
        });

    if sheet_config.shadow.enabled {
        // sheet_shadow_extents returns the (side, top, bottom) pixel extents the
        // layered shadow needs; Rune paints a single CSS-style drop shadow, so the
        // vertical extent drives the offset and the side extent the blur radius.
        let (side, _top, bottom) = scene::sheet_shadow_extents(sheet_config);
        let shadow_alpha = sheet_config.shadow.opacity_per_layer
            * state.config.background.opacity.max(0.0);
        sheet_el = sheet_el.shadow(
            bottom.max(2.0),
            side.max(1.0) * 2.0,
            config::color(&sheet_config.shadow.color).alpha(shadow_alpha),
        );
    }

    sheet_el.child(content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::Mods;

    /// Rune's Linux/Windows modifier set for a Ctrl chord: Control sets both `ctrl` and `cmd`.
    const LINUX_CTRL: Mods = Mods { shift: false, cmd: true, alt: false, ctrl: true, logo: false };
    /// Rune's modifier set for an Alt chord (`Mods::cmd` stays false: Alt is not primary).
    const ALT: Mods = Mods { shift: false, cmd: false, alt: true, ctrl: false, logo: false };

    fn event(key: Key, mods: Mods) -> KeyEvent {
        KeyEvent { key, mods }
    }

    /// SPEC 7.6: the search field is the launcher's single typing target, so its
    /// focus key is stable and resolvable by `Tx::focus` / `Tx::focus_within` — an
    /// unkeyed or `/`-bearing key would break the "any click returns focus" policy.
    #[test]
    fn search_field_focus_key_is_stable_and_unique() {
        assert_eq!(SEARCH_KEY, "ali-glass-search");
        assert!(!SEARCH_KEY.contains('#'));
        assert!(!SEARCH_KEY.contains('/'));
    }

    #[test]
    fn search_placeholder_names_the_current_layout() {
        assert_eq!(
            ui::placeholder_with_layout("Search Applications", "Icons"),
            "Search Applications - Icons"
        );
        assert_eq!(
            ui::placeholder_with_layout("Search Applications", "Cards"),
            "Search Applications - Cards"
        );
    }

    #[test]
    fn minimalist_gear_toggles_settings_and_returns_to_the_previous_layout() {
        // From a presentation layout the gear opens Settings.
        assert_eq!(minimalist_gear_target(ViewMode::Icons, ViewMode::List), ViewMode::Settings);
        assert_eq!(minimalist_gear_target(ViewMode::List, ViewMode::Icons), ViewMode::Settings);
        // From Settings it returns to the layout the user came from.
        assert_eq!(minimalist_gear_target(ViewMode::Settings, ViewMode::List), ViewMode::List);
    }

    #[test]
    fn minimalist_layout_button_cycles_and_never_lands_on_settings() {
        assert_eq!(next_presentation_layout(ViewMode::Icons), ViewMode::Cards);
        assert_eq!(next_presentation_layout(ViewMode::Cards), ViewMode::List);
        assert_eq!(next_presentation_layout(ViewMode::List), ViewMode::Icons);
        // Settings is not part of the cycle.
        assert_ne!(next_presentation_layout(ViewMode::Settings), ViewMode::Settings);
        // While Settings is open the layout button returns to the previous layout.
        assert_eq!(minimalist_layout_target(ViewMode::Settings, ViewMode::List), ViewMode::List);
    }

    #[test]
    fn alt_digit_chords_select_their_layout() {
        for (digit, mode) in [('1', ViewMode::Icons), ('2', ViewMode::Cards), ('3', ViewMode::List), ('4', ViewMode::Settings)] {
            assert_eq!(
                layout_chord(&event(Key::Text(digit.to_string()), ALT)),
                Some(mode),
                "Alt+{digit} should select {mode:?}"
            );
        }
    }

    #[test]
    fn ctrl_comma_selects_settings_on_both_key_variants() {
        // The layer-shell Wayland path reports Ctrl+, as Key::Command (Ctrl sets Mods::cmd).
        assert_eq!(layout_chord(&event(Key::Command(','), LINUX_CTRL)), Some(ViewMode::Settings));
        // A window backend typing it as text must still work.
        assert_eq!(layout_chord(&event(Key::Text(",".to_owned()), LINUX_CTRL)), Some(ViewMode::Settings));
    }

    #[test]
    fn unmodified_keys_are_not_chords() {
        assert_eq!(layout_chord(&event(Key::Text("1".to_owned()), Mods::default())), None);
        assert_eq!(layout_chord(&event(Key::Command(','), Mods::default())), None);
        assert_eq!(layout_chord(&event(Key::Text(",".to_owned()), Mods::default())), None);
    }

    #[test]
    fn other_modifiers_do_not_trigger_the_layout_chords() {
        // Super+1..4 belongs to the compositor, and Shift/Ctrl+digit are not bound.
        let super_mods = Mods { shift: false, cmd: false, alt: false, ctrl: false, logo: true };
        assert_eq!(layout_chord(&event(Key::Text("1".to_owned()), super_mods)), None);
        let ctrl_only = Mods { shift: false, cmd: true, alt: false, ctrl: true, logo: false };
        assert_eq!(layout_chord(&event(Key::Text("1".to_owned()), ctrl_only)), None);
        assert_eq!(layout_chord(&event(Key::Command('1'), ctrl_only)), None);
        // A held Shift does not block the layout switch (Alt+Shift+1 still selects Icons).
        let alt_shift = Mods { shift: true, cmd: false, alt: true, ctrl: false, logo: false };
        assert_eq!(layout_chord(&event(Key::Text("1".to_owned()), alt_shift)), Some(ViewMode::Icons));
        // Super+comma is not the Settings chord.
        assert_eq!(layout_chord(&event(Key::Text(",".to_owned()), super_mods)), None);
        assert_eq!(layout_chord(&event(Key::Command(','), super_mods)), None);
    }

    #[test]
    fn multi_character_text_is_not_a_chord_character() {
        assert_eq!(layout_chord(&event(Key::Text("ab".to_owned()), ALT)), None);
        assert_eq!(chord_char(&event(Key::Text(String::new()), ALT)), None);
    }

    /// SPEC 7.2: the Settings icon-size card cycles through the standard
    /// intervals (32–256 in steps of 16) with Auto: Auto → 32 → … → 256 → Auto.
    #[test]
    fn icon_size_cycle_steps_through_the_standard_intervals() {
        assert_eq!(ICON_SIZE_PRESETS.len(), 15);
        let expected = [
            32.0, 48.0, 64.0, 80.0, 96.0, 112.0, 128.0, 144.0, 160.0, 176.0, 192.0, 208.0,
            224.0, 240.0, 256.0, 0.0,
        ];
        let mut value = 0.0; // Auto
        for want in expected {
            value = next_icon_size(value);
            assert_eq!(value, want, "ciclo de tamanho de ícone");
        }
        // A session value that is not a preset advances to the next larger one.
        assert_eq!(next_icon_size(100.0), 112.0);
        assert_eq!(next_icon_size(256.0), 0.0);
    }

    /// SPEC 3.56: the Minimalist search-bar wheel steps the icon size down with
    /// `prev_icon_size`, the exact mirror of `next_icon_size` — every preset
    /// round-trips and Auto wraps to the last preset.
    #[test]
    fn icon_size_cycle_reverses_exactly() {
        assert_eq!(prev_icon_size(0.0), 256.0); // Auto wraps down to the last preset
        assert_eq!(prev_icon_size(32.0), 0.0); // the first preset steps down to Auto
        assert_eq!(prev_icon_size(48.0), 32.0);
        assert_eq!(prev_icon_size(256.0), 240.0);
        // A session value that is not a preset retreats to the next smaller one.
        assert_eq!(prev_icon_size(100.0), 96.0);
        // Round-trip in both directions for every preset.
        for &preset in &ICON_SIZE_PRESETS {
            assert_eq!(prev_icon_size(next_icon_size(preset)), preset);
            assert_eq!(next_icon_size(prev_icon_size(preset)), preset);
        }
        assert_eq!(prev_icon_size(next_icon_size(0.0)), 0.0);
    }

    #[test]
    fn exclusive_zone_maps_negative_to_ignore_and_zero_to_none() {
        // config/default.toml documents -1 as "ignora zonas exclusivas de outras
        // superfícies": the launcher must cover the full output, including bars that
        // reserve an exclusive zone (e.g. the Noctalia bar). Each branch is exercised
        // with an explicit value (never relying on the default's own value).
        let mut config = AppConfig::defaults();
        config.layer_shell.exclusive_zone = -7;
        assert_eq!(
            configured_exclusive_zone(&config),
            rune::ExclusiveZone::Ignore,
            "negative exclusive_zone must ignore other surfaces' exclusive zones"
        );
        config.layer_shell.exclusive_zone = 0;
        assert_eq!(
            configured_exclusive_zone(&config),
            rune::ExclusiveZone::None,
            "zero exclusive_zone declares no zone"
        );
        config.layer_shell.exclusive_zone = 36;
        assert_eq!(
            configured_exclusive_zone(&config),
            rune::ExclusiveZone::Reserve(36),
            "positive exclusive_zone reserves that many pixels"
        );
    }
}