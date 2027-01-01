use std::sync::OnceLock;

use rune::{Color, El, ScrollSpec, TextStyle, col, el, row, text, text_input};

use crate::{State, config::self};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Icons,
    Cards,
    List,
    Settings,
}

impl ViewMode {
    pub fn from_name(value: &str) -> Self {
        match value {
            "cards" => Self::Cards,
            "list" => Self::List,
            "settings" => Self::Settings,
            _ => Self::Icons,
        }
    }

    /// The stable name of the layout, as persisted in the session state
    /// (SPEC 11.7, `state.toml`) and matched by `[ui].default_view`.
    pub fn name(self) -> &'static str {
        match self {
            Self::Icons => "icons",
            Self::Cards => "cards",
            Self::List => "list",
            Self::Settings => "settings",
        }
    }

    /// Whether the layout presents programs (`icons`, `cards`, `list`).
    /// Settings does not: it is a settings panel, so it never counts as
    /// "the last layout used" in the session state (SPEC 11.7).
    pub fn is_presentation_layout(self) -> bool {
        !matches!(self, Self::Settings)
    }
}

// The Icons, Cards and List mode-switch icons are drawn with `el()` primitives
// so that each one fills exactly the `icon_box × icon_box` content box and is
// centered on both axes (identical padding for all buttons). The Settings icon
// keeps its previously approved Unicode gear glyph (\u{2699}): the primitive
// gear drawing (circle with four teeth) was evaluated and rejected by the user.
// The glyph is enlarged by 1.45× (~45%) inside the fixed-size button card so it
// optically matches the three primitive icons, and is rendered inside a square
// container with `.center()` that grows with the glyph — perfectly centered on
// both axes — visually centered exactly like the three primitive icons.

/// The `Cards` layout icon: exactly two rounded rectangles stacked vertically —
/// one card on top of another — so it reads as "cards" instead of a single
/// rectangle. Two cards with generous height read better than a three-card pile.
/// The stack is centered on both axes (`.center()`) and the two cards fill the
/// icon box exactly (`2 * card_h + gap == icon_size`).
fn cards_stack(color: Color, icon_size: f32) -> El {
    let gap = icon_size * 0.12;
    let card_h = (icon_size - gap) / 2.0;
    let card_w = icon_size * 0.84;
    let card = || el().size(card_w, card_h).radius(card_h * 0.26).fill(color);
    col().gap(gap).center().children([card(), card()])
}

/// The `Icons` layout icon: a 2×2 grid of rounded squares filling the icon box
/// (`2 * side + gap == icon_size` on both axes).
fn icons_grid(color: Color, icon_size: f32) -> El {
    let gap = icon_size * 0.12;
    let side = (icon_size - gap) / 2.0;
    let cell = || el().size(side, side).radius(side * 0.18).fill(color);
    col().gap(gap).center().children([
        row().gap(gap).children([cell(), cell()]),
        row().gap(gap).children([cell(), cell()]),
    ])
}

/// The `List` layout icon: three full-width horizontal bars filling the icon box
/// (`3 * bar_h + 2 * gap == icon_size` on the vertical axis).
fn list_bars(color: Color, icon_size: f32) -> El {
    let gap = icon_size * 0.16;
    let bar_h = (icon_size - 2.0 * gap) / 3.0;
    let bar = || el().size(icon_size, bar_h).radius(bar_h / 2.0).fill(color);
    col().gap(gap).center().children([bar(), bar(), bar()])
}

#[derive(Debug, Clone, Copy)]
pub struct DemoApp {
    pub name: &'static str,
    pub category: &'static str,
    pub glyph: &'static str,
    pub rgb: [f32; 3],
    pub description: &'static str,
}

impl DemoApp {
    fn color(self) -> Color {
        Color::srgb_u8(
            (self.rgb[0] * 255.0) as u8,
            (self.rgb[1] * 255.0) as u8,
            (self.rgb[2] * 255.0) as u8,
        )
    }
}

/// Visual placeholders only. Real .desktop discovery, icons and launching are
/// deliberately a separate next phase. One hundred entries so the icon grid fills
/// the PresentationLayer's established share of the sheet and scrolls inside it.
type DemoDef = (&'static str, &'static str, &'static str, &'static str);

/// (name, category, glyph, description); the tile color cycles over `PALETTE`.
const DEMO_DEFS: &[DemoDef] = &[
    ("Browser", "Internet", "B", "Web and browsing"),
    ("Files", "System", "F", "Manage your files"),
    ("Terminal", "Development", ">_", "Command line"),
    ("Editor", "Development", "E", "Code and text"),
    ("Music", "Media", "M", "Music library"),
    ("Photos", "Graphics", "P", "Image collection"),
    ("Calendar", "Productivity", "31", "Events and schedule"),
    ("Settings", "System", "S", "System preferences"),
    ("Notes", "Productivity", "N", "Quick notes"),
    ("Messages", "Communication", "M", "Chats and messages"),
    ("Video", "Media", "▶", "Video library"),
    ("Archive", "Utilities", "A", "Compressed files"),
    ("Mail", "Communication", "@", "Read and send mail"),
    ("Contacts", "Productivity", "C", "People and groups"),
    ("Maps", "Internet", "◎", "Directions and places"),
    ("Calculator", "Utilities", "=", "Quick arithmetic"),
    ("Clock", "Utilities", "◷", "Alarms and timers"),
    ("Weather", "Internet", "☂", "Forecast and radar"),
    ("Books", "Media", "❡", "Reading shelf"),
    ("Podcasts", "Media", "♫", "Episodes and shows"),
    ("Camera", "Graphics", "◉", "Photos and capture"),
    ("Console", "Development", "$", "Logs and shells"),
    ("Debugger", "Development", "⚙", "Breakpoints and steps"),
    ("Database", "Development", "⛁", "Queries and tables"),
    ("Git Client", "Development", "⑂", "Branches and commits"),
    ("Containers", "Development", "▣", "Images and volumes"),
    ("API Tools", "Development", "⇄", "Requests and mocks"),
    ("Designer", "Graphics", "✎", "Vectors and layout"),
    ("Render", "Graphics", "△", "Scenes and passes"),
    ("Scanner", "Utilities", "⇪", "Documents to disk"),
    ("Backup", "System", "⟲", "Snapshots and restore"),
    ("Monitor", "System", "▥", "Processes and load"),
    ("Disk Usage", "System", "▦", "Space per folder"),
    ("Network", "System", "≋", "Interfaces and routes"),
    ("Firewall", "System", "▤", "Rules and logs"),
    ("Passwords", "System", "⚿", "Vault and keys"),
    ("Tasks", "Productivity", "✓", "Lists and reminders"),
    ("Docs", "Productivity", "¶", "Notes and pages"),
    ("Slides", "Productivity", "▭", "Decks and handouts"),
    ("Sheets", "Productivity", "▤", "Tables and charts"),
    ("Forum", "Communication", "❏", "Threads and posts"),
    ("Calls", "Communication", "✆", "Dial and confer"),
    ("Radio", "Media", "◍", "Stations and streams"),
    ("Studio", "Media", "♬", "Recording and mix"),
    ("Gallery", "Graphics", "❒", "Albums and slides"),
    ( "Print", "Utilities", "⎙", "Queues and profiles"),
    ("Fonts", "Graphics", "Aa", "Families and glyphs"),
    ("Theme", "System", "◐", "Colors and wallpapers"),
    ("Gestures", "System", "☝", "Touch and mouse"),
    ("Launcher", "System", "⌘", "This very app"),
    ("Inbox Triage", "Communication", "IT", "Zero mailbox runs"),
    ("Chat Rooms", "Communication", "CR", "Spaces and threads"),
    ("Voice Memo", "Productivity", "VM", "Spoken reminders"),
    ("PDF Reader", "Utilities", "PDF", "Documents and forms"),
    ("Ebook Shelf", "Media", "EB", "Paged reading"),
    ("Comics", "Media", "CM", "Panels and volumes"),
    ("Audiobooks", "Media", "AB", "Narrated lists"),
    ("Streams", "Media", "ST", "Live channels"),
    ("Captions", "Media", "CC", "Subtitles and timing"),
    ("Transcode", "Media", "TC", "Formats and codecs"),
    ("Benchmarks", "Development", "BM", "Runs and scores"),
    ("Profiler", "Development", "PF", "Flames and samples"),
    ("Crash Logs", "Development", "CG", "Symbols and stacks"),
    ("Package Manager", "System", "PK", "Install and remove"),
    ("Updates", "System", "UP", "Channels and patches"),
    ("Drivers", "System", "DR", "Hardware bindings"),
    ("Kernel Modules", "System", "KM", "Load and probe"),
    ("Services", "System", "SV", "Units and targets"),
    ("Logs", "System", "LG", "Journal and filters"),
    ("Audit", "System", "AU", "Trails and rules"),
    ("Permissions", "System", "PM", "Owners and modes"),
    ("Users", "System", "US", "Groups and shells"),
    ("Sessions", "System", "SS", "Devices and seats"),
    ("Power", "System", "PW", "Profiles and limits"),
    ("Display", "System", "DP", "Outputs and scaling"),
    ("Input Devices", "System", "ID", "Keys and pointers"),
    ("Sounds", "System", "SN", "Mixers and routes"),
    ("Notifications", "System", "NT", "Rules and silence"),
    ("Wallpapers", "Graphics", "WP", "Sets and rotation"),
    ("Icons", "Graphics", "IC", "Sets and themes"),
    ("Palettes", "Graphics", "PL", "Colors and ramps"),
    ("Sprites", "Graphics", "SP", "Sheets and atlases"),
    ("Vectors", "Graphics", "VC", "Paths and anchors"),
    ("Raster Edit", "Graphics", "RS", "Layers and masks"),
    ("3D Viewer", "Graphics", "3D", "Meshes and materials"),
    ("Print Queue", "Utilities", "PQ", "Spools and profiles"),
    ("Scan Batch", "Utilities", "SC", "Multi-page capture"),
    ("Sync", "Utilities", "SY", "Peers and folders"),
    ("Torrents", "Internet", "TR", "Seeds and peers"),
    ("News", "Internet", "NW", "Feeds and digests"),
    ("Reader Mode", "Internet", "RM", "Articles cleaned"),
    ("Translator", "Internet", "TL", "Phrases and pages"),
    ("Speed Test", "Internet", "MS", "Latency and throughput"),
    ("VPN", "Internet", "VP", "Tunnels and profiles"),
    ("Proxy", "Internet", "PX", "Rules and chains"),
    ("Certificates", "System", "CT", "Chains and expiry"),
    ("Keys", "System", "KY", "Pairs and agents"),
    ("Backups Verify", "Utilities", "BV", "Check and restore"),
    ("Disk Erase", "Utilities", "DE", "Shred and wipe"),
    ("Partition", "System", "PT", "Tables and mounts"),
    ("Firmware", "System", "FW", "Flashes and checks"),
];

/// Tile colors cycled across the demo entries so the grid stays colorful and stable.
const PALETTE: [[f32; 3]; 8] = [
    [0.18, 0.48, 0.86],
    [0.82, 0.62, 0.22],
    [0.24, 0.30, 0.38],
    [0.18, 0.55, 0.72],
    [0.76, 0.28, 0.48],
    [0.45, 0.38, 0.82],
    [0.22, 0.62, 0.42],
    [0.42, 0.46, 0.50],
];

static DEMO_APPS: OnceLock<Vec<DemoApp>> = OnceLock::new();

/// The demo library: one hundred entries built once from `DEMO_DEFS`.
pub fn demo_apps() -> &'static [DemoApp] {
    DEMO_APPS.get_or_init(|| {
        DEMO_DEFS
            .iter()
            .enumerate()
            .map(|(index, (name, category, glyph, description))| DemoApp {
                name,
                category,
                glyph,
                rgb: PALETTE[index % PALETTE.len()],
                description,
            })
            .collect()
    })
}

fn font(size: f32) -> TextStyle {
    TextStyle::new(size, 400.0)
}

fn fade(color: Color, opacity: f32) -> Color {
    color.alpha(color.a * opacity.clamp(0.0, 1.0))
}

fn txt(content: &str, size: f32, color: Color) -> El {
    text(content).font(font(size)).color(color)
}

pub fn app_header(state: &State, opacity: f32) -> El {
    let settings = &state.config.ui;
    let text_colors = &state.config.colors;
    let primary = config::color(&text_colors.text_primary);
    let secondary = config::color(&text_colors.text_secondary);

    let title = txt(settings.heading.as_str(), settings.heading_title_size, fade(primary, opacity));
    // The subtitle mirrors the active layout's configured label (Icons / Cards /
    // List / Settings), so the heading always names the presentation on screen.
    let switch = &settings.mode_switch;
    let subtitle_label = match state.view_mode {
        ViewMode::Icons => switch.label_icons.as_str(),
        ViewMode::Cards => switch.label_cards.as_str(),
        ViewMode::List => switch.label_list.as_str(),
        ViewMode::Settings => switch.label_settings.as_str(),
    };
    let subtitle = txt(subtitle_label, settings.heading_subtitle_size, fade(secondary, opacity));
    let heading_text = col().gap(settings.heading_text_spacing).children([title, subtitle]);

    let heading = row()
        .gap(settings.heading_content_spacing)
        .items_center()
        .children([heading_text, el().grow(1.0), mode_switch(state, opacity)]);

    let search = search_field(state, opacity);

    col().gap(settings.section_spacing).children([heading, search])
}

fn search_field(state: &State, opacity: f32) -> El {
    let search_settings = &state.config.ui.search;
    let secondary = config::color(&state.config.colors.text_secondary);
    let primary = config::color(&state.config.colors.text_primary);

    text_input(&state.query, font(search_settings.font_size))
        // Single-line search field: typed text never wraps into extra rows inside
        // the bar and can never paint beyond the bar's bounds; the caret scrolls
        // horizontally inside the field instead.
        .single_line()
        .on_edit(|s: &mut State| &mut s.query)
        .placeholder(
            state.config.ui.search_placeholder.as_str(),
            fade(secondary, opacity),
        )
        .padding(search_settings.padding_horizontal)
        .radius(search_settings.corner_radius)
        .fill(fade(
            config::color(&search_settings.background_color),
            search_settings.background_opacity,
        ))
        .border(
            search_settings.border_width,
            fade(config::color(&search_settings.border_color), search_settings.border_opacity),
        )
        .color(fade(primary, opacity))
}

/// The icon painted inside a mode-switch button. Icons, Cards and List are
/// drawn with primitives so each one fills exactly the `icon_box × icon_box`
/// content box (identical border/padding for all four) and is perfectly
/// centered inside the button. Settings keeps its previously approved gear
/// glyph (\u{2699}) — the primitive gear was rejected by the user — enlarged
/// by 1.45× (~45%) inside the fixed-size card, centered on both axes via a
/// centered square wrapper that grows with the glyph (removes font-metric
/// slack).
fn mode_icon(mode: ViewMode, color: Color, opacity: f32, icon_size: f32) -> El {
    let c = fade(color, opacity);
    match mode {
        ViewMode::Icons => icons_grid(c, icon_size),
        ViewMode::Cards => cards_stack(c, icon_size),
        ViewMode::List => list_bars(c, icon_size),
        // The gear glyph is enlarged by 1.45× (≈45%) inside its button card so
        // it optically matches the three primitive icons; the wrapper grows
        // with the glyph and stays centered, so the glyph remains perfectly
        // centered within the fixed `button_side × button_side` card.
        ViewMode::Settings => {
            let gear = icon_size * 1.45;
            col().size(gear, gear).center().children([txt("\u{2699}", gear, c)])
        }
    }
}

fn mode_switch(state: &State, opacity: f32) -> El {
    let settings = &state.config.ui.mode_switch;
    let primary = config::color(&state.config.colors.text_primary);
    // The sheet surface sits behind the switch; it is the inverted half of the
    // selected icon.
    let sheet = config::color(&state.config.sheet.color);

    // Icon-only buttons: each layout is represented by a drawn icon instead of
    // its text label. The selected layout keeps the blue selection pill
    // (`active_background_color`); what changes on selection is the ICON color,
    // which is inverted — the icon is painted in the sheet color instead of the
    // primary text color.
    // Every layout icon lives inside an identical fixed `button_side ×
    // button_side` box, so the four switch buttons have identical
    // border/padding. Icons, Cards and List are drawn with primitives that fill
    // the `icon_box × icon_box` content box; Settings keeps its approved gear
    // glyph rendered inside the same box.
    let icon_box = settings.icon_font_size;
    let button_side = icon_box + settings.padding_vertical * 2.0;
    let make_button = |mode: ViewMode| -> El {
        let selected = state.view_mode == mode;
        let (fill, alpha, glyph_color) = if selected {
            (
                config::color(&settings.active_background_color),
                settings.active_background_opacity,
                sheet,
            )
        } else {
            (
                config::color(&settings.inactive_background_color),
                settings.inactive_background_opacity,
                primary,
            )
        };
        let label = match mode {
            ViewMode::Icons => settings.label_icons.as_str(),
            ViewMode::Cards => settings.label_cards.as_str(),
            ViewMode::List => settings.label_list.as_str(),
            ViewMode::Settings => settings.label_settings.as_str(),
        };

        el()
            .size(button_side, button_side)
            .center()
            .radius(settings.corner_radius)
            .fill(fill.alpha(alpha * opacity))
            .border(
                settings.border_width,
                config::color(&settings.border_color).alpha(settings.border_opacity * opacity),
            )
            .on_press(move |s: &mut State| {
                s.set_view_mode(mode);
            })
            // Hovering a layout icon shows a balloon naming that layout.
            .help(label)
            .help_above()
            .child(mode_icon(mode, glyph_color, opacity, icon_box))
    };

    row().gap(settings.gap).children([
        make_button(ViewMode::Icons),
        make_button(ViewMode::Cards),
        make_button(ViewMode::List),
        make_button(ViewMode::Settings),
    ])
}

pub fn app_presentation(state: &State, opacity: f32, content_width: f32, min_card_px: f32) -> El {
    let settings = &state.config.ui;
    let text_colors = &state.config.colors;
    let primary = config::color(&text_colors.text_primary);
    let secondary = config::color(&text_colors.text_secondary);

    // The Settings layout is not an application list: it never filters against the
    // search query and never shows the empty state.
    if state.view_mode == ViewMode::Settings {
        return settings_view(
            opacity,
            &settings.settings,
            &state.config.ui.mode_switch,
            text_colors,
            &state.theme,
            content_width,
            min_card_px,
        )
        .scroll(ScrollSpec::default());
    }

    let normalized_query = state.query.text.trim().to_lowercase();
    let filtered: Vec<DemoApp> = demo_apps()
        .iter()
        .filter(|app| {
            normalized_query.is_empty()
                || app.name.to_lowercase().contains(&normalized_query)
                || app.category.to_lowercase().contains(&normalized_query)
        })
        .copied()
        .collect();

    if filtered.is_empty() {
        return el()
            .center()
            .child(txt(
                settings.empty_state_text.as_str(),
                settings.empty_state_font_size,
                fade(secondary, opacity),
            ));
    }

    let body = match state.view_mode {
        ViewMode::Icons => icons_view(&filtered, opacity, &settings.icons, primary),
        ViewMode::Cards => cards_view(
            &filtered,
            opacity,
            &settings.cards,
            primary,
            secondary,
        ),
        ViewMode::List => list_view(&filtered, opacity, &settings.list, primary, secondary),
        ViewMode::Settings => unreachable!("handled above"),
    };

    body.scroll(ScrollSpec::default())
}

/// Placeholder settings entries (excluding the interactive Theme toggle,
/// which is rendered separately). Like the demo applications, real configurable
/// preferences arrive with a later phase; these cards establish the Settings
/// layout's visual structure (icon + title + description + value chip).
type DemoSetting = (&'static str, &'static str, &'static str, &'static str);

/// (glyph, title, description, value)
const DEMO_SETTINGS: &[DemoSetting] = &[
    ("\u{25C8}", "Accent color", "Highlight color across the launcher", "Blue"),
    ("\u{23FB}", "Start with Hyprland", "Launch the launcher on login", "On"),
    ("\u{2295}", "Language", "Interface language", "English"),
    ("\u{24D8}", "About", "Ali Glass version", "0.1.0"),
];

fn settings_view(
    opacity: f32,
    settings: &config::SettingsUiConfig,
    switch_settings: &config::ModeSwitchConfig,
    text_colors: &config::TextColors,
    theme: &str,
    content_width: f32,
    min_card_px: f32,
) -> El {
    // The interactive theme toggle card replaces the former static "Theme" entry.
    // Clicking it flips between "day" and "night", re-loading the config with the
    // opposite theme overlay so every color and opacity updates immediately.
    let theme_label = if theme == "night" { "Night" } else { "Day" };
    let theme_glyph = if theme == "night" { "\u{233E}" } else { "\u{2600}" }; // ☽ / ☀

    // Column / card-width policy (SPEC 7.2): the grid targets `settings.columns`
    // (two by default) half-width cards. If a card at that column count would be
    // narrower than the minimum (`min_card_px`: the physical minimum from the
    // kernel EDID — window-manager independent — or, when the EDID reports no
    // usable size, the configured fraction of the screen width), the grid
    // collapses to a single full-width column so cards never shrink below the
    // configured minimum size.
    let target_columns = settings.columns.max(1);
    let gap = settings.column_spacing;
    let per_card = (content_width - gap * (target_columns as f32 - 1.0)) / target_columns as f32;
    let collapsed = target_columns > 1 && per_card < min_card_px;
    let column_count = if collapsed { 1 } else { target_columns };
    let card_width = (content_width - gap * (column_count as f32 - 1.0)) / column_count as f32;

    let toggle_card = theme_toggle_card(
        theme_glyph,
        "Theme",
        "Switch between day and night appearance",
        theme_label,
        opacity,
        settings,
        switch_settings,
        text_colors,
        card_width,
    );

    let mut cards: Vec<El> = vec![toggle_card];
    cards.extend(DEMO_SETTINGS.iter().map(|(glyph, title, description, value)| {
        setting_card(
            *glyph,
            *title,
            *description,
            *value,
            opacity,
            settings,
            switch_settings,
            text_colors,
            card_width,
        )
    }));

    // Same centring rule as the other presentations: the summed card block sits
    // centred inside the PresentationLayer's available width.
    let mut rows: Vec<El> = Vec::new();
    let mut row_items: Vec<El> = Vec::new();
    for card in cards {
        row_items.push(card);
        if row_items.len() == column_count {
            rows.push(
                row()
                    .gap(gap)
                    .items_center()
                    .children(std::mem::take(&mut row_items)),
            );
        }
    }
    if !row_items.is_empty() {
        rows.push(
            row()
                .gap(gap)
                .items_center()
                .children(row_items),
        );
    }

    col().gap(settings.row_spacing).items_center().w_full().children(rows)
}

/// Interactive theme toggle card: same visual structure as a regular setting
/// card (icon + title + description + value chip), but the value chip is a
/// clickable button that toggles between "day" and "night" themes.
fn theme_toggle_card(
    glyph: &'static str,
    title: &'static str,
    description: &'static str,
    value: &'static str,
    opacity: f32,
    settings: &config::SettingsUiConfig,
    switch_settings: &config::ModeSwitchConfig,
    text_colors: &config::TextColors,
    card_width: f32,
) -> El {
    let icon = el()
        .size(settings.icon_size, settings.icon_size)
        .center()
        .radius(settings.icon_corner_radius)
        .fill(fade(config::color(&switch_settings.inactive_background_color), opacity))
        .child(txt(
            glyph,
            settings.glyph_size,
            fade(Color::WHITE, opacity),
        ));

    let title_text = txt(
        title,
        settings.title_font_size,
        fade(config::color(&text_colors.text_primary), opacity),
    );
    let description_text = txt(
        description,
        settings.description_font_size,
        fade(config::color(&text_colors.text_secondary), opacity),
    );
    let text_column =
        col().gap(settings.text_spacing).children([title_text, description_text]);

    // The value chip is a clickable button that toggles the theme.
    let toggle_button = el()
        .padding(settings.padding_vertical * 0.5)
        .radius(settings.surface_corner_radius * 0.6)
        .fill(
            config::color(&switch_settings.active_background_color)
                .alpha(switch_settings.active_background_opacity * 0.55 * opacity),
        )
        .on_press(|s: &mut State| {
            s.toggle_theme();
        })
        .child(txt(
            value,
            settings.value_font_size,
            fade(Color::WHITE, opacity),
        ));

    el()
        .padding(settings.padding_horizontal)
        .w(card_width)
        .radius(settings.surface_corner_radius)
        .fill(
            config::color(&settings.surface_color)
                .alpha(settings.surface_opacity * opacity),
        )
        .border(
            settings.border_width,
            config::color(&settings.border_color).alpha(settings.border_opacity * opacity),
        )
        // The inner row fills the card's content box (`.w_full()`: 100% of the
        // width left after the card's padding and border), so the `grow(1.0)`
        // spacer absorbs the free space and anchors the toggle chip to the
        // right edge of the card, respecting every padding/border value.
        .child(
            row()
                .w_full()
                .gap(settings.icon_text_spacing)
                .items_center()
                .children([
                    icon,
                    text_column,
                    el().grow(1.0),
                    toggle_button,
                ]),
        )
}

fn setting_card(
    glyph: &'static str,
    title: &'static str,
    description: &'static str,
    value: &'static str,
    opacity: f32,
    settings: &config::SettingsUiConfig,
    switch_settings: &config::ModeSwitchConfig,
    text_colors: &config::TextColors,
    card_width: f32,
) -> El {
    let icon = el()
        .size(settings.icon_size, settings.icon_size)
        .center()
        .radius(settings.icon_corner_radius)
        .fill(fade(config::color(&switch_settings.inactive_background_color), opacity))
        .child(txt(
            glyph,
            settings.glyph_size,
            fade(Color::WHITE, opacity),
        ));

    let title_text = txt(
        title,
        settings.title_font_size,
        fade(config::color(&text_colors.text_primary), opacity),
    );
    let description_text = txt(
        description,
        settings.description_font_size,
        fade(config::color(&text_colors.text_secondary), opacity),
    );
    let text_column =
        col().gap(settings.text_spacing).children([title_text, description_text]);

    // The value reads as a compact chip using the mode switch's accent surface.
    let value_chip = el()
        .padding(settings.padding_vertical * 0.5)
        .radius(settings.surface_corner_radius * 0.6)
        .fill(
            config::color(&switch_settings.active_background_color)
                .alpha(switch_settings.active_background_opacity * 0.55 * opacity),
        )
        .child(txt(
            value,
            settings.value_font_size,
            fade(Color::WHITE, opacity),
        ));

    el()
        .padding(settings.padding_horizontal)
        .w(card_width)
        .radius(settings.surface_corner_radius)
        .fill(
            config::color(&settings.surface_color)
                .alpha(settings.surface_opacity * opacity),
        )
        .border(
            settings.border_width,
            config::color(&settings.border_color).alpha(settings.border_opacity * opacity),
        )
        // The inner row fills the card's content box (`.w_full()`: 100% of the
        // width left after the card's padding and border), so the `grow(1.0)`
        // spacer absorbs the free space and anchors the value chip to the
        // right edge of the card, respecting every padding/border value.
        .child(
            row()
                .w_full()
                .gap(settings.icon_text_spacing)
                .items_center()
                .children([
                    icon,
                    text_column,
                    el().grow(1.0),
                    value_chip,
                ]),
        )
}

fn icons_view(
    apps: &[DemoApp],
    opacity: f32,
    settings: &config::IconsUiConfig,
    text_primary: Color,
) -> El {
    let rows: Vec<El> = apps
        .chunks(settings.columns.max(1))
        .map(|chunk| {
            let tiles: Vec<El> = chunk
                .iter()
                .map(|app| icon_tile(*app, opacity, settings, text_primary))
                .collect();
            row().gap(settings.column_spacing).items_center().children(tiles)
        })
        .collect();

    // The whole grid block is centred inside the PresentationLayer's available
    // width instead of hugging its left edge (SPEC 7.1: centred content area).
    col().gap(settings.row_spacing).items_center().w_full().children(rows)
}

fn icon_tile(
    app: DemoApp,
    opacity: f32,
    settings: &config::IconsUiConfig,
    text_primary: Color,
) -> El {
    let icon = el()
        .size(settings.icon_size, settings.icon_size)
        .center()
        .radius(settings.icon_corner_radius)
        .fill(fade(app.color(), opacity))
        .border(
            settings.icon_border_width,
            config::color(&settings.icon_border_color).alpha(settings.icon_border_opacity * opacity),
        )
        .child(txt(app.glyph, settings.placeholder_glyph_size, fade(Color::WHITE, opacity)));

    col()
        .items_center()
        .gap(settings.icon_label_spacing)
        .w(settings.tile_width)
        .children([
            icon,
            txt(app.name, settings.label_font_size, fade(text_primary, opacity)),
        ])
}

fn cards_view(
    apps: &[DemoApp],
    opacity: f32,
    settings: &config::CardsUiConfig,
    text_primary: Color,
    text_secondary: Color,
) -> El {
    let rows: Vec<El> = apps
        .chunks(settings.columns.max(1))
        .map(|chunk| {
            let cards: Vec<El> = chunk
                .iter()
                .map(|app| app_card(*app, opacity, settings, text_primary, text_secondary))
                .collect();
            row().gap(settings.column_spacing).items_center().children(cards)
        })
        .collect();

    // Same centring rule as the icon grid: the summed card block sits centred
    // inside the available width, not anchored to the left edge.
    col().gap(settings.row_spacing).items_center().w_full().children(rows)
}

fn app_card(
    app: DemoApp,
    opacity: f32,
    settings: &config::CardsUiConfig,
    text_primary: Color,
    text_secondary: Color,
) -> El {
    let icon = el()
        .size(settings.icon_size, settings.icon_size)
        .center()
        .radius(settings.icon_corner_radius)
        .fill(fade(app.color(), opacity))
        .child(txt(
            app.glyph,
            settings.icon_size * settings.glyph_scale,
            fade(Color::WHITE, opacity),
        ));

    let name = txt(app.name, settings.title_font_size, fade(text_primary, opacity));
    let description = txt(
        app.description,
        settings.description_font_size,
        fade(text_secondary, opacity),
    );
    let category = txt(
        app.category,
        settings.category_font_size,
        fade(text_secondary, opacity),
    );
    let text_column = col().gap(settings.text_spacing).children([name, description, category]);

    el()
        .padding(settings.padding)
        .w(settings.width)
        .radius(settings.surface_corner_radius)
        .fill(
            config::color(&settings.surface_color)
                .alpha(settings.surface_opacity * opacity),
        )
        .border(
            settings.border_width,
            config::color(&settings.border_color).alpha(settings.border_opacity * opacity),
        )
        .child(
            row()
                .gap(settings.icon_text_spacing)
                .items_center()
                .children([icon, text_column]),
        )
}

fn list_view(
    apps: &[DemoApp],
    opacity: f32,
    settings: &config::ListUiConfig,
    text_primary: Color,
    text_secondary: Color,
) -> El {
    let rows: Vec<El> = apps
        .iter()
        .map(|app| app_list_row(*app, opacity, settings, text_primary, text_secondary))
        .collect();

    col().gap(settings.row_spacing).children(rows)
}

fn app_list_row(
    app: DemoApp,
    opacity: f32,
    settings: &config::ListUiConfig,
    text_primary: Color,
    text_secondary: Color,
) -> El {
    let icon = el()
        .size(settings.icon_size, settings.icon_size)
        .center()
        .radius(settings.icon_corner_radius)
        .fill(fade(app.color(), opacity))
        .child(txt(app.glyph, settings.placeholder_glyph_size, fade(Color::WHITE, opacity)));

    let name = txt(app.name, settings.title_font_size, fade(text_primary, opacity));
    let category = txt(
        app.category,
        settings.category_font_size,
        fade(text_secondary, opacity),
    );
    let text_column = col().gap(settings.text_spacing).children([name, category]);

    el()
        .padding(settings.padding_horizontal)
        .radius(settings.surface_corner_radius)
        .fill(
            config::color(&settings.surface_color)
                .alpha(settings.surface_opacity * opacity),
        )
        .border(
            settings.border_width,
            config::color(&settings.border_color).alpha(settings.border_opacity * opacity),
        )
        .child(
            row()
                .gap(settings.icon_text_spacing)
                .items_center()
                .children([
                    icon,
                    text_column,
                    el().grow(1.0),
                    txt(
                        settings.disclosure_glyph.as_str(),
                        settings.disclosure_glyph_size,
                        fade(text_secondary, opacity),
                    ),
                ]),
        )
}