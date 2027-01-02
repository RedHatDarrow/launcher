use std::sync::OnceLock;

use rune::{
    Align, Color, El, Family, LineCap, ScrollSpec, Shape, TextStyle, WheelEvent, canvas, col, el,
    row, text, text_input,
};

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

/// The Settings layout marks an option whose current-session value differs from
/// the user config with this distinct "modified" colour (an amber chip) plus a
/// pencil action that persists the value into the user config (SPEC 11.6).
const MODIFIED_COLOR: &str = "#F5A623";
/// The pencil glyph shown next to a modified option's value chip.
const PENCIL_GLYPH: &str = "\u{270E}";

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

/// The single font family of the whole interface (SPEC 3.43): Inter Variable,
/// installed on the user's system (`fc-list` family "Inter Variable"). Every
/// text style pins it explicitly so the interface never depends on the default
/// "Inter" slot resolving to a fallback face.
pub const UI_FONT: &str = "Inter Variable";

fn font(size: f32) -> TextStyle {
    TextStyle::new(size, 400.0).family(Family::Named(UI_FONT))
}

fn fade(color: Color, opacity: f32) -> Color {
    color.alpha(color.a * opacity.clamp(0.0, 1.0))
}

/// Approximate number of label characters that fit in `available_width` at
/// `font_size`. Uses a conservative average glyph width (~0.58em) so long names
/// are truncated before they can wrap or overflow the fixed-width tile. Pure so
/// the truncation budget is unit-testable (LaunchOS labels are one line +
/// ellipsis).
fn label_char_budget(available_width: f32, font_size: f32) -> usize {
    let avg_char_width = (font_size * 0.58).max(1.0);
    (available_width / avg_char_width).floor().max(1.0) as usize
}

/// Truncate `name` to at most `max_chars` characters, appending an ellipsis
/// when it is cut (LaunchOS single-line labels). Pure so it is unit-testable.
fn ellipsize(name: &str, max_chars: usize) -> String {
    let count = name.chars().count();
    if count <= max_chars {
        return name.to_string();
    }
    let kept: String = name.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{kept}\u{2026}")
}

/// LaunchOS-style icon tile gradient: a lighter top blending down into the
/// app's base colour, giving the tile the depth of a macOS/LaunchOS app icon
/// (SPEC 7.2). Derived from the app's own colour, so no extra config keys.
fn tile_gradient(app: &DemoApp) -> (Color, Color) {
    let base = app.color();
    let top = base.mix(Color::WHITE, 0.28);
    let bottom = base.mix(Color::BLACK, 0.10);
    (top, bottom)
}

/// Soft drop shadow cast by icon tiles and glass surfaces (LaunchOS depth).
/// Scales with the sheet fade so it fades out with the entrance animation.
fn tile_shadow(opacity: f32) -> Color {
    Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.30 * opacity.clamp(0.0, 1.0),
    }
}

/// Subtle hover highlight for interactive tiles and surfaces (LaunchOS).
fn tile_hover() -> Color {
    Color::WHITE.alpha(0.10)
}

/// Focus key of the search field (SPEC 7.6). The field is the launcher's single
/// typing target, so every mouse press anywhere in the surface returns keyboard
/// focus to it; the key lets the handler recognise "already focused here" without
/// depending on element order (`Tx::focus_within` / `Tx::focus`).
pub const SEARCH_KEY: &str = "ali-glass-search";

/// Conservative line-height factor for estimating text block heights when the
/// paged grid must fit the available sheet height. Overestimating only shrinks
/// the icons slightly; underestimating would overflow the sheet.
pub const LINE_FACTOR: f32 = 1.35;

/// Floor for auto-shrunk paged-grid icons so a pathological rows/columns
/// config never renders invisible tiles.
const MIN_PAGED_ICON: f32 = 24.0;

/// LaunchOS grid proportions (LAUNCHOS_UI_REFERENCE UI-02, measured on the
/// 1920px reference frames): horizontal pitch ≈ 246.5px for a 102px icon
/// (≈ 2.42×), vertical pitch ≈ 181px (≈ 1.77×), label = 3/16 × ícone.
/// The grid re-aligns proportionally whenever the icon size changes.
/// The horizontal pitch is trimmed from the 2.42× reference to 2.39× so the
/// default 8-column grid fits the usable width at the default icon size on a
/// 4K sheet without the fit logic shrinking it back to 7 columns (SPEC 7.2).
pub const PITCH_H_FACTOR: f32 = 2.39;
pub const PITCH_V_FACTOR: f32 = 1.77;
// Label size = 3/16 × icon size (SPEC 7.2). Every preset is a multiple of 16,
// so the label is an exact integer at every size (6–48px; 24px at the default
// 128px icon) — no fractional font sizes, keeping the font's proportions.
pub const LABEL_FACTOR: f32 = 0.1875;

/// SPEC 3.50: the icons-grid reference size — the main label at the 128px
/// reference icon, the single typography every layout is anchored on.
pub const REFERENCE_LABEL_FONT: f32 = config::REFERENCE_ICON_SIZE * LABEL_FACTOR;
/// Legibility floor for the main label (tiny/auto icons).
const MIN_LABEL_FONT: f32 = 10.0;

/// SPEC 3.52: floor for the snapped subtitle (legibility, same spirit as the
/// main label's floor — the degenerate tiny-icon case is the only one that
/// reaches it).
const MIN_SUBTITLE_FONT: f32 = 8.0;

/// SPEC 3.53: the subtitle is ~3/4 of the main label (2/3 read too small next
/// to the 24px title), **snapped to the nearest recommended integer font size**
/// (the even ladder 8/10/12/14/16/18/20/22/24… — the MDN/Material scale
/// extended proportionally, per the 3.47 research), so a subtitle is never a
/// fractional size. Pure.
fn subtitle_font_size(main: f32) -> f32 {
    let ideal = main * 3.0 / 4.0;
    ((ideal / 2.0).round() * 2.0).max(MIN_SUBTITLE_FONT)
}

/// SPEC 3.48/3.50/3.52: one typography rule for EVERY layout. Each layout
/// renders its main label (app name in cards/list, setting title, icon-grid
/// label) at the icons-grid reference size (`REFERENCE_LABEL_FONT` = 24px)
/// **at its own default icon size** (`anchor`), so every layout reads the same
/// size at rest and, whenever the icon size changes in Settings, the fonts
/// scale exactly like the icons grid does (linear in the icon size, floor 10).
/// The secondary text keeps the project's ~3/4 subtitle proportion of the main
/// label, snapped to a recommended integer size (SPEC 3.53).
fn proportional_font_sizes(icon_size: f32, anchor: f32) -> (f32, f32) {
    let anchor = if anchor > 0.0 { anchor } else { config::REFERENCE_ICON_SIZE };
    let main = (icon_size * REFERENCE_LABEL_FONT / anchor).max(MIN_LABEL_FONT);
    (main, subtitle_font_size(main))
}

/// Hover growth of an icon tile (UI-02: a subtle ~3–6% scale-up). Applied as a
/// paint-only transform (`El::hover_scale`): layout and hit testing keep the
/// resting size, so neighbouring tiles never move while the pointer hovers.
const HOVER_SCALE: f32 = 1.06;

/// LaunchOS squircle radius (UI-02): ~23% of the tile side, PROPORTIONAL to the
/// icon size, so the corner reads the same at every configured size (the fixed
/// 20px radius drifted to 27.8% at the auto size and 13.8% at large sizes).
const TILE_CORNER_FACTOR: f32 = 0.23;

/// Proportional squircle radius for a tile of `icon_size` (UI-02). Pure.
fn tile_corner_radius(icon_size: f32) -> f32 {
    icon_size * TILE_CORNER_FACTOR
}

/// LaunchOS page-indicator geometry (UI-04), scaled by the 4K reference rule
/// f(base) = base * width/1920: dot diameter ~9.5px, centre-to-centre pitch
/// ~25.5px (gap ~16px), glass capsule ~72x26 (side padding ~5.75, vertical
/// padding ~8.25) at the 1920px reference. Pure and unit-tested.
fn page_indicator_geometry(scale: f32) -> (f32, f32, f32, f32) {
    (9.5 * scale, 16.0 * scale, 5.75 * scale, 8.25 * scale)
}

/// Deadzone for wheel page navigation (SPEC 7.2): wheel deltas below this
/// magnitude (in points) are ignored so trackpad jitter never flips a page.
const WHEEL_PAGE_DEADZONE: f32 = 0.5;

/// Number of pages of a `columns × rows` grid over `app_count` items — the same
/// page math `paginate` uses, factored out so the wheel navigation and the
/// rendered grid always agree on the page count. Pure (SPEC 7.2).
fn page_count(app_count: usize, columns: usize, rows: usize) -> usize {
    let page_size = columns.saturating_mul(rows.max(1)).max(1);
    app_count.div_ceil(page_size).max(1)
}

/// Mouse-wheel page navigation for the paged icon grid (SPEC 7.2): a downward
/// wheel delta (positive `dy` — content moving down) advances one page, an
/// upward delta goes back one page, clamped to the first and last page. The
/// page count comes from the filtered list, so searching narrows the
/// navigation to the pages the results actually occupy. Returns `true` when
/// the wheel event was consumed.
fn wheel_page(state: &mut State, dy: f32, columns: usize, rows: usize) -> bool {
    // Rune reports the wheel with the wl_pointer axis convention: scrolling the
    // wheel down (towards later pages) arrives as a NEGATIVE dy. A positive
    // dy therefore retreats a page and a negative dy advances one.
    let step = if dy <= -WHEEL_PAGE_DEADZONE {
        1
    } else if dy >= WHEEL_PAGE_DEADZONE {
        -1
    } else {
        return false;
    };
    let last = page_count(filtered_apps(state).len(), columns, rows).saturating_sub(1) as i64;
    let next = (state.icons_page as i64 + step).clamp(0, last);
    if next as usize == state.icons_page {
        return false;
    }
    state.icons_page = next as usize;
    true
}

/// The demo apps matching the current search query (name or category, case
/// insensitive). Shared by the presentation and the wheel page navigation so
/// both always see the same filtered list and page count.
fn filtered_apps(state: &State) -> Vec<DemoApp> {
    let normalized_query = state.query.text.trim().to_lowercase();
    demo_apps()
        .iter()
        .filter(|app| {
            normalized_query.is_empty()
                || app.name.to_lowercase().contains(&normalized_query)
                || app.category.to_lowercase().contains(&normalized_query)
        })
        .copied()
        .collect()
}

/// Split the app list into pages of `columns × rows` tiles. Returns the current
/// page's slice, the total page count and the clamped current page index. Pure
/// so the page math is unit-testable without a UI (SPEC 7.2).
fn paginate(
    apps: &[DemoApp],
    columns: usize,
    rows: usize,
    page: usize,
) -> (&[DemoApp], usize, usize) {
    let page_size = columns.saturating_mul(rows.max(1)).max(1);
    let page_count = apps.len().div_ceil(page_size).max(1);
    let current = page.min(page_count.saturating_sub(1));
    let start = current * page_size;
    let end = (start + page_size).min(apps.len());
    (&apps[start..end], page_count, current)
}

/// Icon size + column count for the LaunchOS grid (SPEC 7.2). Returns
/// `(icon_size, columns)`.
///
/// - `configured > 0` is **authoritative**: the Settings icon-size cards drive
///   the grid directly, so the icon renders at exactly the configured size
///   (clamped). The column count shrinks to whatever fits the usable width so
///   the grid never overflows the sheet — the grid re-aligns around the chosen
///   size instead of silently keeping the auto size (ceiling semantics made
///   the setting a no-op whenever auto sizing was already smaller).
/// - `configured == 0` selects pure auto sizing: the block follows the
///   reference proportions and fills the usable width
///   (`columns × PITCH_H_FACTOR`), keeping every configured column.
/// - In pages mode the size is additionally capped by the page height budget
///   (`rows × PITCH_V_FACTOR` plus a page-indicator reserve) so a page always
///   fits the viewport and the indicator stays visible.
/// - `max_grid_width > 0` caps the usable width.
///
/// Pure so the fit math is unit-testable.
/// Width of a complete grid row: `count` fixed-width items separated by `gap`.
/// Every row of a grid — including a short trailing one — is laid out at this
/// width so the first item of each row stays in the same column: the last row
/// is never centred (user request, SPEC 7.2). Pure and unit-tested.
fn grid_row_width(count: usize, item_width: f32, gap: f32) -> f32 {
    if count == 0 {
        0.0
    } else {
        count as f32 * item_width + gap * (count as f32 - 1.0)
    }
}

pub fn fit_icon_size(
    configured: f32,
    columns: usize,
    rows: usize,
    content_width: f32,
    content_height: f32,
    max_grid_width: f32,
    paged: bool,
    scale: f32,
) -> (f32, usize) {
    let usable_width = if max_grid_width > 0.0 {
        content_width.min(max_grid_width)
    } else {
        content_width
    };
    let width_fit = usable_width / (columns.max(1) as f32 * PITCH_H_FACTOR);
    let mut icon = if configured <= 0.0 {
        // Auto (0) follows the reference proportions.
        width_fit
    } else {
        // A positive configured size IS the icon size (no ceiling).
        configured
    };
    if paged && content_height > 0.0 {
        // The page indicator sits below the grid with a little breathing room;
        // a page must fit the viewport, so the size shrinks to the height budget.
        // The reserve scales with the reference rule (the indicator capsule is
        // ~26px tall at the 1920px reference).
        let indicator_reserve = 26.0 * scale;
        let height_fit =
            (content_height - indicator_reserve) / (rows.max(1) as f32 * PITCH_V_FACTOR);
        icon = icon.min(height_fit.max(MIN_PAGED_ICON));
    }
    let icon = icon.clamp(MIN_PAGED_ICON, 512.0);
    // The grid never overflows the sheet: shrink the column count until the
    // block fits the usable width (auto mode fits by construction; a zero
    // width on the opening frame keeps the configured columns).
    let columns = if usable_width > 0.0 {
        let fit_columns =
            (usable_width / (icon * PITCH_H_FACTOR) + 1e-3).floor().max(1.0) as usize;
        columns.max(1).min(fit_columns)
    } else {
        columns.max(1)
    };
    (icon, columns)
}

/// LaunchOS reference scale factor: the reference frames are 1920px wide and
/// absolute lengths scale linearly with the output width
/// (docs/LAUNCHOS_UI_REFERENCE_4K.md, rule f(base) = base * width/1920).
pub fn ref_scale(output_width: f32) -> f32 {
    (output_width / 1920.0).clamp(0.5, 4.0)
}

/// The gear glyph (\u{2699}) at a given font size paints less ink than a
/// primitive icon that fills the same box, so the mode switch enlarges the gear
/// by this factor to optically match the three primitive icons (SPEC 7.2), and
/// the Minimalist search-bar buttons shrink the primitives by the same factor
/// to match the gear (SPEC 3.56). Pure constant, unit-adjacent to the icons.
const GEAR_OPTICAL_FACTOR: f32 = 1.45;

/// The search pill's side-button box (SPEC 3.56): both ends of the pill reserve
/// this square so the pill keeps the SAME height whether it shows the loupe +
/// dots (normal mode) or the layout icon + gear (Minimalist mode). The glyph
/// inside is drawn at [`SEARCH_SIDE_ICON`] so all three share one optical size.
const SEARCH_SIDE_BUTTON: f32 = 28.0;

/// The glyph size inside the search pill's side-button box — the loupe's size,
/// reused by the Minimalist layout icon and the gear (SPEC 3.55/3.56).
const SEARCH_SIDE_ICON: f32 = 18.0;

/// The Minimalist search-bar's left-button box (SPEC 3.57). The glyph must sit
/// EXACTLY where the loupe sits in normal mode: the loupe occupies a
/// `glyph × glyph` box at the pill's left padding, so the button box keeps the
/// side-button HEIGHT (the pill height stays identical in both modes, SPEC
/// 3.56) but its WIDTH equals the glyph width — centring the glyph inside the
/// box then lands its centre exactly on the loupe's centre. The previous full
/// `side × side` square pushed the glyph right by `(side − glyph) / 2` (user
/// report). Pure so the alignment contract is unit-testable.
pub fn search_side_box(glyph: f32, side: f32) -> (f32, f32) {
    (glyph, side)
}

/// LaunchOS search pill width (UI-03): ~345px at the 1920px reference, scaled
/// linearly, clamped to a usable minimum and to the available content width.
pub fn search_pill_width(scale: f32, content_width: f32) -> f32 {
    (345.0 * scale).clamp(240.0, content_width.max(240.0))
}

fn txt(content: &str, size: f32, color: Color) -> El {
    text(content).font(font(size)).color(color)
}

/// The symbol painted inside an icon tile is exactly half the tile's height
/// (SPEC 3.51). Pure so the proportion is unit-testable.
pub const GLYPH_RATIO: f32 = 0.5;

/// Symbol size for a tile of `icon_size`: 50% of the icon's total height.
fn tile_glyph_size(icon_size: f32) -> f32 {
    icon_size * GLYPH_RATIO
}

/// The centred symbol of an icon tile (SPEC 3.51). The glyph lives in a square
/// that grows with it and stays centred inside the tile, so the symbol is
/// perfectly centred on both axes at every icon size — the same rule the
/// approved Settings gear uses. The symbol is regular weight (400), like the
/// rest of the interface.
fn tile_glyph(glyph: &str, icon_size: f32, color: Color) -> El {
    let size = tile_glyph_size(icon_size);
    col().size(size, size).center().children([txt(glyph, size, color)])
}

pub fn app_header(state: &State, opacity: f32, content_width: f32, scale: f32) -> El {
    let settings = &state.config.ui;
    let text_colors = &state.config.colors;
    let primary = config::color(&text_colors.text_primary);
    let secondary = config::color(&text_colors.text_secondary);

    // Title and subtitle follow the same 4K scaling rule as the search bar, so by
    // default the title renders at exactly the search string's size and the
    // subtitle at 2/3 of it (user request; SPEC 7.7).
    let title = txt(
        settings.heading.as_str(),
        settings.heading_title_size * scale,
        fade(primary, opacity),
    );
    // The subtitle mirrors the active layout's configured label (Icons / Cards /
    // List / Settings), so the heading always names the presentation on screen.
    let switch = &settings.mode_switch;
    let subtitle_label = match state.view_mode {
        ViewMode::Icons => switch.label_icons.as_str(),
        ViewMode::Cards => switch.label_cards.as_str(),
        ViewMode::List => switch.label_list.as_str(),
        ViewMode::Settings => switch.label_settings.as_str(),
    };
    let subtitle = txt(
        subtitle_label,
        settings.heading_subtitle_size * scale,
        fade(secondary, opacity),
    );
    let heading_text = col().gap(settings.heading_text_spacing).children([title, subtitle]);

    // LaunchOS search pill (UI-03): a compact centred pill (~345px at the 1920px
    // reference, scaled linearly with the output width), not a full-width bar.
    let pill_width = search_pill_width(scale, content_width);
    let search = search_field(state, opacity, pill_width, scale);

    // Minimalist mode (SPEC 3.55): the heading and the layout switch disappear.
    // The two grow zones stay empty so the search pill keeps its approved
    // centre position in the row.
    if state.config.ui.minimalist {
        return row()
            .gap(settings.heading_content_spacing)
            .items_center()
            .children([col().grow(1.0), search, col().grow(1.0)]);
    }

    // First row of the HeaderLayer (user request, SPEC 7.6): title on the left,
    // search pill in the middle, mode switch on the right. The two grow zones
    // share the leftover space equally, so the pill sits at the centre of the
    // row — between the title and the switch.
    row()
        .gap(settings.heading_content_spacing)
        .items_center()
        .children([
            col().grow(1.0).child(heading_text),
            search,
            col().grow(1.0).items_end().child(mode_switch(state, opacity)),
        ])
}

/// LaunchOS loupe (magnifier) for the search pill (UI-03): a lens ring plus a
/// diagonal handle, drawn as vector primitives (`Shape::stroke_svg` on a 24×24
/// view box stretched to the element) because no monochrome magnifier glyph is
/// reliably available in the default font. The previous plain bordered circle
/// read as "a circle", not a magnifier (user report), so the handle is now part
/// of the drawing. Rendered ~18px in the given color.
fn loupe(color: Color, size: f32) -> El {
    // Lens ring: two semicircular arcs (center 10,10 radius 6); handle: a
    // round-capped stroke from the ring's lower-right edge toward the corner.
    const LOUPE_PATH: &str =
        "M 4 10 A 6 6 0 1 1 16 10 A 6 6 0 1 1 4 10 M 14.6 14.6 L 20.5 20.5";
    canvas(
        Shape::new()
            .stroke_svg(LOUPE_PATH, 2.2, LineCap::Round, color)
            .view_box(24.0, 24.0),
    )
    .size(size, size)
}

/// The search field's placeholder: the configured string with the active layout's
/// name appended after a dash ("Search Applications - Icons"), so the layout
/// stays named inside the pill — which matters in Minimalist mode, where the
/// heading and its subtitle are hidden (user request; SPEC 3.55).
fn search_placeholder(state: &State) -> String {
    let switch = &state.config.ui.mode_switch;
    let label = match state.view_mode {
        ViewMode::Icons => switch.label_icons.as_str(),
        ViewMode::Cards => switch.label_cards.as_str(),
        ViewMode::List => switch.label_list.as_str(),
        ViewMode::Settings => switch.label_settings.as_str(),
    };
    placeholder_with_layout(state.config.ui.search_placeholder.as_str(), label)
}

/// Pure form of [`search_placeholder`]: the configured search string with the
/// layout's name appended after a dash ("Search Applications - Icons").
pub fn placeholder_with_layout(base: &str, label: &str) -> String {
    format!("{base} - {label}")
}

/// The icon drawn inside a Minimalist-mode search-bar button (SPEC 3.55/3.56).
/// It is painted at the size of the loupe it replaces, so the pill keeps its
/// geometry. The three presentation layouts reuse the mode-switch primitives,
/// but a primitive fills its whole box while the gear glyph paints less ink, so
/// the primitives are drawn at `size / GEAR_OPTICAL_FACTOR` — the same factor by
/// which the Settings gear is enlarged — to give every button icon the SAME
/// optical size. Settings keeps the approved gear glyph in a centred wrapper.
fn search_bar_icon(mode: ViewMode, color: Color, opacity: f32, size: f32) -> El {
    let c = fade(color, opacity);
    let primitive = size / GEAR_OPTICAL_FACTOR;
    match mode {
        ViewMode::Icons => icons_grid(c, primitive),
        ViewMode::Cards => cards_stack(c, primitive),
        ViewMode::List => list_bars(c, primitive),
        ViewMode::Settings => col()
            .size(size, size)
            .center()
            .children([txt("\u{2699}", size, c)]),
    }
}

/// The circular button at the right end of the search pill: a theme-colored
/// ring (~35%) and dots. It opens the Settings layout for now; the full global
/// menu (Sort By / Display Mode / Browsing Style) is a later phase.
fn search_more_button(opacity: f32, size: f32, scale: f32, fg: Color) -> El {
    el()
        .size(size, size)
        .center()
        .radius(size / 2.0)
        .fill(fg.alpha(0.0))
        .border(1.5 * scale, fg.alpha(0.35 * opacity))
        .help("Settings and more")
        .on_press(|s: &mut State| {
            s.set_view_mode(ViewMode::Settings);
        })
        .child(txt("…", size * 0.54, fade(fg, opacity * 0.9)))
}

fn search_field(state: &State, opacity: f32, pill_width: f32, scale: f32) -> El {
    let search_settings = &state.config.ui.search;
    // Theme-derived foreground (the white-on-blue-glass foreground was reverted
    // to the theme colors per user request; the pill geometry is kept).
    let secondary = config::color(&state.config.colors.text_secondary);
    let primary = config::color(&state.config.colors.text_primary);

    // LaunchOS search bar (UI-03): a fully-rounded glass pill holding a loupe on
    // the left, the single-line field in the middle (its text centered, user
    // request) and a circular button on the right. The pill fill/border come
    // from the theme ([ui.search].background_color / border_color, LaunchOS
    // blue glass in both themes); the radius is half the pill height so both
    // ends are full semicircles.
    // 4K reference rule (LAUNCHOS_UI_REFERENCE_4K.md): every absolute length
    // inside the pill scales linearly with the output width (f(base) = base ×
    // width/1920), so the pill stays internally coherent on any resolution.
    let font_size = search_settings.font_size * scale;
    let padding_vertical = search_settings.padding_vertical * scale;
    let padding_horizontal = search_settings.padding_horizontal * scale;
    // The corner radius keeps the approved rounding (original proportions) and is
    // intentionally independent of the (now slimmer) vertical padding, so only the
    // bar's height changes — the rounded ends look exactly as before.
    let pill_radius = (font_size + 14.0 * scale * 2.0) / 2.0;

    row()
        .items_center()
        .gap(padding_horizontal)
        .w(pill_width)
        .pt(padding_vertical)
        .pb(padding_vertical)
        .pl(padding_horizontal)
        .pr(padding_horizontal)
        .radius(pill_radius)
        .fill(fade(
            config::color(&search_settings.background_color),
            search_settings.background_opacity,
        ))
        .border(
            search_settings.border_width,
            fade(config::color(&search_settings.border_color), search_settings.border_opacity),
        )
        .children([
            search_bar_left(state, opacity, scale, primary, secondary),
            // Single-line field: typed text never wraps into extra rows and the
            // caret scrolls horizontally inside the field instead. The text
            // (typed content and placeholder) is centered horizontally inside
            // the field (user request).
            text_input(&state.query, font(font_size))
                .single_line()
                .key(SEARCH_KEY)
                .align(Align::Center)
                .on_edit(|s: &mut State| &mut s.query)
                .placeholder(search_placeholder(state), fade(secondary, opacity))
                .color(fade(primary, opacity))
                .grow(1.0),
            search_bar_right(state, opacity, scale, primary, secondary),
        ])
}

/// The search pill's left button (SPEC 3.55). Outside Minimalist mode it is the
/// loupe. In Minimalist mode the loupe is replaced by the current layout's icon:
/// pressing it advances to the next presentation layout (skipping Settings), and
/// while Settings is open it returns to the previous presentation layout — the
/// same behaviour as the gear. The icon stays neutral until the pointer is over
/// it, then takes the theme's text colour (black on the day pill, white on the
/// night pill); the blue selection colour is deliberately not used here.
fn search_bar_left(
    state: &State,
    opacity: f32,
    scale: f32,
    primary: Color,
    secondary: Color,
) -> El {
    let glyph = SEARCH_SIDE_ICON * scale;
    if !state.config.ui.minimalist {
        return loupe(fade(secondary, opacity * 0.85), glyph);
    }
    // Inside Settings the button shows the layout it returns to, which is also
    // the layout the press selects and the wheel resizes.
    let mode = match state.view_mode {
        ViewMode::Settings => state.previous_presentation_layout(),
        mode => mode,
    };
    let color = if state.search_layout_hovered { primary } else { secondary };
    // SPEC 3.57: the glyph is centred EXACTLY where the loupe sits in normal
    // mode — the box keeps the side-button height (the pill height stays
    // identical in both modes, SPEC 3.56) but its width equals the glyph width,
    // so the glyph's centre lands on the loupe's centre. The mouse wheel over
    // the button steps this layout's icon size.
    let (box_w, box_h) = search_side_box(glyph, SEARCH_SIDE_BUTTON * scale);
    el()
        .size(box_w, box_h)
        .center()
        .on_hover_change(|s: &mut State, inside, _| {
            s.search_layout_hovered = inside;
        })
        .on_press(|s: &mut State| {
            s.cycle_presentation_layout();
        })
        .on_wheel(move |s: &mut State, event: WheelEvent, _tx| {
            // SPEC 3.56: the wheel over the layout icon steps its icon size along
            // the Settings cycle. Rune reports the wheel with the wl_pointer axis
            // convention (SPEC 7.2): rolling up (positive dy) enlarges, rolling
            // down (negative dy) shrinks.
            if event.dy >= WHEEL_PAGE_DEADZONE {
                s.step_icon_size(mode, true);
                true
            } else if event.dy <= -WHEEL_PAGE_DEADZONE {
                s.step_icon_size(mode, false);
                true
            } else {
                false
            }
        })
        .child(search_bar_icon(mode, color, opacity, glyph))
}

/// The search pill's right button (SPEC 3.55). Outside Minimalist mode it is the
/// circular dots button. In Minimalist mode the dots are replaced by the gear
/// already used for Settings, drawn in the same style as the left button: same
/// size, neutral until hovered, theme text colour on hover. Pressing it opens
/// Settings and pressing it again returns to the previous presentation layout.
fn search_bar_right(
    state: &State,
    opacity: f32,
    scale: f32,
    primary: Color,
    secondary: Color,
) -> El {
    let glyph = SEARCH_SIDE_ICON * scale;
    if !state.config.ui.minimalist {
        return search_more_button(opacity, SEARCH_SIDE_BUTTON * scale, scale, secondary);
    }
    let color = if state.search_gear_hovered { primary } else { secondary };
    // SPEC 3.56: the gear button reserves the same side-button box as the left
    // button so the pill height is identical in both modes; the glyph keeps the
    // loupe's size.
    let side = SEARCH_SIDE_BUTTON * scale;
    el()
        .size(side, side)
        .center()
        .on_hover_change(|s: &mut State, inside, _| {
            s.search_gear_hovered = inside;
        })
        .on_press(|s: &mut State| {
            s.toggle_settings_layout();
        })
        .child(search_bar_icon(ViewMode::Settings, color, opacity, glyph))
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
        // The gear glyph is enlarged by GEAR_OPTICAL_FACTOR inside its button
        // card so it optically matches the three primitive icons; the wrapper
        // grows with the glyph and stays centered, so the glyph remains perfectly
        // centered within the fixed `button_side × button_side` card.
        ViewMode::Settings => {
            let gear = icon_size * GEAR_OPTICAL_FACTOR;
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

pub fn app_presentation(
    state: &State,
    opacity: f32,
    content_width: f32,
    min_card_px: f32,
    content_height: f32,
    scale: f32,
) -> El {
    let settings = &state.config.ui;
    let text_colors = &state.config.colors;
    let primary = config::color(&text_colors.text_primary);
    let secondary = config::color(&text_colors.text_secondary);

    // The Settings layout is not an application list: it never filters against the
    // search query and never shows the empty state.
    if state.view_mode == ViewMode::Settings {
        return settings_view(state, opacity, settings, text_colors, content_width, min_card_px)
            .scroll(ScrollSpec::default());
    }

    let filtered = filtered_apps(state);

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
        ViewMode::Icons => icons_view(
            state,
            &filtered,
            opacity,
            &settings.icons,
            primary,
            content_width,
            content_height,
            state.icons_page,
            scale,
        ),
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

    // Paged icon grids are navigated with the page indicator or the mouse
    // wheel, not scrolled (SPEC 7.2): one wheel notch advances/retreats one
    // page. The scroll distribution and the other layouts scroll continuously.
    if state.view_mode == ViewMode::Icons && settings.icons.grid_mode == "pages" {
        let columns = settings.icons.columns.max(1);
        let rows = settings.icons.rows.max(1);
        body.on_wheel(move |s: &mut State, event: WheelEvent, _tx| {
            crate::dbg_evt(&format!("wheel dx={:.2} dy={:.2}", event.dx, event.dy));
            wheel_page(s, event.dy, columns, rows)
        })
    } else {
        body.scroll(ScrollSpec::default())
    }
}

fn settings_view(
    state: &State,
    opacity: f32,
    ui: &config::UiConfig,
    text_colors: &config::TextColors,
    content_width: f32,
    min_card_px: f32,
) -> El {
    let settings = &ui.settings;
    let switch_settings = &ui.mode_switch;
    let grid_mode = ui.icons.grid_mode.as_str();
    // The interactive theme toggle card replaces the former static "Theme" entry.
    // Clicking it flips between "day" and "night", re-loading the config with the
    // opposite theme overlay so every color and opacity updates immediately. The
    // choice is recorded in the current-session layer (SPEC 11.6), so while it
    // differs from the user config the card is marked as modified and offers the
    // pencil action to persist it.
    let theme = state.theme.as_str();
    let theme_label = if theme == "night" { "Night" } else { "Day" };
    let theme_glyph = if theme == "night" { "\u{233E}" } else { "\u{2600}" }; // ☽ / ☀
    let grid_label = if grid_mode == "pages" { "Pages" } else { "Scroll" };
    let grid_glyph = if grid_mode == "pages" { "\u{25A6}" } else { "\u{2630}" }; // ▦ / ☰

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

    let tile = |index: usize| {
        let rgb = PALETTE[index % PALETTE.len()];
        Color::srgb_u8(
            (rgb[0] * 255.0) as u8,
            (rgb[1] * 255.0) as u8,
            (rgb[2] * 255.0) as u8,
        )
    };

    let toggle_card = setting_card(
        theme_glyph.to_string(),
        "Theme".to_string(),
        "Switch between day and night appearance".to_string(),
        theme_label.to_string(),
        opacity,
        settings,
        switch_settings,
        text_colors,
        card_width,
        tile(0),
        state.config.is_setting_modified(config::KEY_THEME),
        config::KEY_THEME,
        |s: &mut State| {
            s.toggle_theme();
        },
    );
    let grid_toggle_card = setting_card(
        grid_glyph.to_string(),
        "Grid mode".to_string(),
        "Scroll the icon grid continuously or page through it".to_string(),
        grid_label.to_string(),
        opacity,
        settings,
        switch_settings,
        text_colors,
        card_width,
        tile(1),
        state.config.is_setting_modified(config::KEY_GRID_MODE),
        config::KEY_GRID_MODE,
        |s: &mut State| {
            s.toggle_grid_mode();
        },
    );

    // Minimalist mode (SPEC 3.55): hides the sheet heading and the layout switch
    // and moves layout navigation into the search bar. Like the other options it
    // is recorded in the current-session layer, so it shows the modified marker
    // and the pencil action (SPEC 11.6).
    let minimalist_card = setting_card(
        "\u{25A1}".to_string(),
        "Minimalist".to_string(),
        "Hide the heading and layout switch; navigate layouts from the search bar".to_string(),
        if ui.minimalist { "On" } else { "Off" }.to_string(),
        opacity,
        settings,
        switch_settings,
        text_colors,
        card_width,
        tile(2),
        state.config.is_setting_modified(config::KEY_MINIMALIST),
        config::KEY_MINIMALIST,
        |s: &mut State| {
            s.toggle_minimalist();
        },
    );

    let mut cards: Vec<El> = vec![toggle_card, grid_toggle_card, minimalist_card];
    // One icon-size card per layout (SPEC 7.2): clicking cycles the layout's
    // icon through the standard resolutions (main.rs ICON_SIZE_PRESETS); every
    // grid re-aligns proportionally to the new size (LaunchOS ratios).
    let size_cards = [
        (ViewMode::Icons, ui.icons.icon_size),
        (ViewMode::Cards, ui.cards.icon_size),
        (ViewMode::List, ui.list.icon_size),
        (ViewMode::Settings, ui.settings.icon_size),
    ];
    for (index, (mode, size)) in size_cards.iter().enumerate() {
        let mode = *mode;
        let size = *size;
        let glyph = match mode {
            ViewMode::Icons => "\u{25A6}",
            ViewMode::Cards => "\u{25A4}",
            ViewMode::List => "\u{2630}",
            ViewMode::Settings => "\u{2699}",
        };
        cards.push(setting_card(
            glyph.to_string(),
            format!("Icon size \u{2014} {}", mode.name()),
            "Standard icon resolution; the grid re-aligns proportionally".to_string(),
            if size <= 0.5 {
                "Auto".to_string()
            } else {
                format!("{size:.0}px")
            },
            opacity,
            settings,
            switch_settings,
            text_colors,
            card_width,
            tile(index + 3),
            state.config.is_setting_modified(config::icon_size_key(mode.name())),
            config::icon_size_key(mode.name()),
            move |s: &mut State| {
                s.cycle_icon_size(mode);
            },
        ));
    }
    // Same centring rule as the other presentations: the summed card block sits
    // centred inside the PresentationLayer's available width.
    // Every row — including a short trailing one — carries the full grid width
    // so cards pack from the start: the last row's first card aligns with the
    // first card of the other rows instead of the row being centred (SPEC 7.2).
    let row_width = grid_row_width(column_count, card_width, gap);
    let mut rows: Vec<El> = Vec::new();
    let mut row_items: Vec<El> = Vec::new();
    for card in cards {
        row_items.push(card);
        if row_items.len() == column_count {
            rows.push(
                row()
                    .gap(gap)
                    .items_center()
                    .w(row_width)
                    .children(std::mem::take(&mut row_items)),
            );
        }
    }
    if !row_items.is_empty() {
        rows.push(
            row()
                .gap(gap)
                .items_center()
                .w(row_width)
                .children(row_items),
        );
    }

    col().gap(settings.row_spacing).items_center().w_full().children(rows)
}

fn setting_card(
    glyph: String,
    title: String,
    description: String,
    value: String,
    opacity: f32,
    settings: &config::SettingsUiConfig,
    switch_settings: &config::ModeSwitchConfig,
    text_colors: &config::TextColors,
    card_width: f32,
    tile_base: Color,
    modified: bool,
    save_key: &'static [&'static str],
    action: impl Fn(&mut State) + 'static,
) -> El {
    // LaunchOS-style coloured tile (palette-cycled by the caller) so the white
    // glyph always contrasts; the theme's inactive surface colour can be
    // near-white (night theme), which made the glyph invisible on it.
    let icon = el()
        .size(settings.icon_size, settings.icon_size)
        .center()
        .radius(tile_corner_radius(settings.icon_size))
        .fill(fade(tile_base, opacity))
        .gradient(
            tile_base.mix(Color::WHITE, 0.22),
            tile_base.mix(Color::BLACK, 0.10),
        )
        .drop_shadow(0.0, 2.0, 6.0, tile_shadow(opacity))
        .child(tile_glyph(glyph.as_str(), settings.icon_size, fade(Color::WHITE, opacity)));

    // SPEC 3.50: anchored on the icons-grid reference — at the Settings
    // default icon the title is the reference size; description and value chip
    // follow the icon proportionally.
    let (title_size, secondary_size) =
        proportional_font_sizes(settings.icon_size, config::SETTINGS_DEFAULT_ICON_SIZE);
    let title_text = txt(
        title.as_str(),
        title_size,
        fade(config::color(&text_colors.text_primary), opacity),
    );
    let description_text = txt(
        description.as_str(),
        secondary_size,
        fade(config::color(&text_colors.text_secondary), opacity),
    );
    let text_column =
        col().gap(settings.text_spacing).children([title_text, description_text]);

    // The value reads as a compact chip. Normally it uses the mode switch's
    // accent surface; when the option's current-session value differs from the
    // user config (SPEC 11.6) it is marked with the distinct "modified" colour.
    // The chip is a clickable button that runs the card's action.
    let chip_fill = if modified {
        config::color(MODIFIED_COLOR).alpha(0.85 * opacity)
    } else {
        config::color(&switch_settings.active_background_color)
            .alpha(switch_settings.active_background_opacity * 0.55 * opacity)
    };
    let value_chip = el()
        .padding(settings.padding_vertical * 0.5)
        .radius(settings.surface_corner_radius * 0.6)
        .fill(chip_fill)
        .on_press(move |s: &mut State| {
            action(s);
        })
        .child(txt(
            value.as_str(),
            title_size,
            fade(Color::WHITE, opacity),
        ));

    // A modified option gets a pencil action to the LEFT of its value chip
    // (SPEC 11.6): clicking it persists the current-session value into the user
    // config, making it the user's default and clearing the modified marker. The
    // chip stays the right-most element so the argument never moves when the
    // marker appears or disappears (user request).
    let pencil = if modified && !save_key.is_empty() {
        Some(
            el()
                .padding(settings.padding_vertical * 0.4)
                .radius(settings.surface_corner_radius * 0.6)
                .fill(config::color(MODIFIED_COLOR).alpha(0.55 * opacity))
                .help("Gravar no config do usuário")
                .help_above()
                .on_press(move |s: &mut State| {
                    s.persist_setting_to_user(save_key);
                })
                .child(txt(
                    PENCIL_GLYPH,
                    title_size,
                    fade(Color::WHITE, opacity),
                )),
        )
    } else {
        None
    };

    // The inner row fills the card's content box (`.w_full()`: 100% of the width
    // left after the card's padding and border), so the `grow(1.0)` spacer
    // absorbs the free space and anchors the value chip — and the pencil just
    // before it — to the right edge of the card, respecting every padding/border
    // value. The chip is always the right-most element: the argument does not
    // move when the modification marker appears or disappears.
    let mut row_children = vec![icon, text_column, el().grow(1.0)];
    if let Some(pencil_el) = pencil {
        row_children.push(pencil_el);
    }
    row_children.push(value_chip);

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
        .drop_shadow(0.0, 3.0, 10.0, tile_shadow(opacity))
        .child(
            row()
                .w_full()
                .gap(settings.icon_text_spacing)
                .items_center()
                .children(row_children),
        )
}

fn icons_view(
    state: &State,
    apps: &[DemoApp],
    opacity: f32,
    settings: &config::IconsUiConfig,
    text_primary: Color,
    content_width: f32,
    content_height: f32,
    page: usize,
    scale: f32,
) -> El {
    // LaunchOS grid geometry (LAUNCHOS_UI_REFERENCE UI-02): the pitch is a
    // fixed multiple of the icon size — horizontal pitch ≈ 2.42×icon, vertical
    // pitch ≈ 1.77×icon — so the grid re-aligns proportionally whenever the
    // icon size changes (the Settings layout's icon-size cards).
    let configured_columns = settings.columns.max(1);
    let rows = settings.rows.max(1);
    // The configured icon size (Settings card) drives the grid directly; the
    // column count shrinks to fit the usable width when the chosen size needs
    // more room (SPEC 7.2), so the setting is always visible in the grid.
    let (icon_size, columns) = fit_icon_size(
        settings.icon_size,
        configured_columns,
        rows,
        content_width,
        content_height,
        settings.max_grid_width,
        settings.grid_mode == "pages",
        scale,
    );
    let pitch_h = icon_size * PITCH_H_FACTOR;
    let pitch_v = icon_size * PITCH_V_FACTOR;
    // Fixed full-row width (tiles are `pitch_h`-wide cells packed without gap):
    // a short trailing row keeps this width, so its first item stays in the
    // first column instead of the row being centred (SPEC 7.2).
    let grid_width = grid_row_width(columns, pitch_h, 0.0);
    let (label_size, _) = proportional_font_sizes(icon_size, config::REFERENCE_ICON_SIZE);
    let label_spacing = icon_size * 0.06;
    let label_band = label_size * LINE_FACTOR;
    let row_gap = (pitch_v - icon_size - label_spacing - label_band).max(0.0);

    // Paged distribution (LaunchOS Launchpad): one page holds `columns * rows`
    // apps. Only the current page's apps are rendered — previously every app was
    // emitted, which overflowed the sheet and pushed the indicator off-screen.
    // The page indicator below lets the user jump between pages. The scroll
    // distribution shows the whole grid in one continuous scroll instead.
    let (page_apps, page_count, current) = if settings.grid_mode == "pages" {
        paginate(apps, columns, rows, page)
    } else {
        (apps, 1usize, 0usize)
    };
    // Each cell is a fixed `pitch_h`-wide slot with the icon centred on top and
    // its label below; the row gap completes the vertical pitch. The hover
    // growth is paint-only, so no cell ever resizes and neighbours never move.
    let rows_el: Vec<El> = page_apps
        .chunks(columns)
        .map(|chunk| {
            let tiles: Vec<El> = chunk
                .iter()
                .map(|app| {
                    icon_tile(
                        *app,
                        opacity,
                        text_primary,
                        icon_size,
                        pitch_h,
                        label_size,
                        label_spacing,
                    )
                })
                .collect();
            row().items_center().w(grid_width).children(tiles)
        })
        .collect();

    // The whole grid block is centred inside the PresentationLayer's available
    // width instead of hugging its left edge (SPEC 7.1: centred content area).
    // Every row — including a short trailing one — carries the full grid width,
    // so items pack from the start and the last row's first item aligns with
    // the first item of the other rows instead of the row being centred.
    let grid = col().gap(row_gap).items_center().w_full().children(rows_el);

    if settings.grid_mode == "pages" {
        let indicator = page_indicator(state, current, page_count, opacity, text_primary, scale);
        // The reference anchors the page dots near the bottom of the presentation
        // area (LAUNCHOS_UI_REFERENCE UI-04: y ≈ 87% of the screen height) with the
        // grid at the top, so a growing spacer pushes the indicator to the bottom
        // instead of letting it hug the grid.
        if content_height > 0.0 {
            col()
                .size(content_width, content_height)
                .items_center()
                .children([grid, el().grow(1.0), indicator])
        } else {
            col()
                .gap(settings.row_spacing)
                .items_center()
                .w_full()
                .children([grid, el().grow(1.0), indicator])
        }
    } else {
        grid
    }
}

/// LaunchOS-style page indicator: one dot per page, the current page solid and
/// the others faded (UI-04). Clicking a dot jumps to that page. Hovering the
/// dots reveals the LaunchOS glass capsule behind them (UI-04): a fully-rounded
/// blue-glass pill tinted from the search-bar materials so it reads on both the
/// day and night sheets.
fn page_indicator(
    state: &State,
    current: usize,
    count: usize,
    opacity: f32,
    text_primary: Color,
    scale: f32,
) -> El {
    // UI-04 geometry, scaled by the reference rule: ~9.5px dots on a ~25.5px
    // pitch behind a ~72x26 glass capsule (the previous 18px pitch was tighter
    // than the reference).
    let (dot, gap, pad_x, pad_y) = page_indicator_geometry(scale);
    let dots: Vec<El> = (0..count)
        .map(|index| {
            let active = index == current;
            el()
                .size(dot, dot)
                .center()
                .radius(dot / 2.0)
                .fill(fade(
                    text_primary,
                    if active { opacity } else { opacity * 0.4 },
                ))
                .on_press(move |s: &mut State| {
                    s.icons_page = index;
                })
        })
        .collect();

    // The capsule is always laid out (stable hover bounds) but only painted when
    // the pointer is over the dots, so it appears/disappears without shifting.
    let search = &state.config.ui.search;
    let capsule_fill = config::color(&search.background_color).alpha(
        if state.dots_hovered {
            search.background_opacity * opacity
        } else {
            0.0
        },
    );
    let capsule_border = config::color(&search.border_color).alpha(
        if state.dots_hovered {
            search.border_opacity * opacity
        } else {
            0.0
        },
    );

    el()
        .px(pad_x)
        .py(pad_y)
        // Fully rounded capsule: radius = half the capsule height (UI-04).
        .radius((dot + pad_y * 2.0) / 2.0)
        .fill(capsule_fill)
        .border(1.0, capsule_border)
        .on_hover_change(|s: &mut State, inside, _| {
            s.dots_hovered = inside;
        })
        .child(row().gap(gap).items_center().children(dots))
}

fn icon_tile(
    app: DemoApp,
    opacity: f32,
    text_primary: Color,
    icon_size: f32,
    cell_width: f32,
    label_size: f32,
    label_spacing: f32,
) -> El {
    // LaunchOS Launchpad tile: a gradient-filled squircle with a soft shadow.
    // The hover growth (UI-02: a subtle ~3–6% scale-up) is a paint-only
    // transform (`hover_scale`): layout and hit testing keep the resting size,
    // so the icon grows anchored at its centre and never pushes neighbours.
    let (top, bottom) = tile_gradient(&app);
    // LaunchOS tile (UI-02): proportional squircle radius, NO frame — the
    // reference icons carry no border; the depth comes from the gradient and
    // the soft shadow alone. The former white border was an Ali Glass
    // invention and is removed for fidelity.
    let icon = el()
        .size(icon_size, icon_size)
        .center()
        .radius(tile_corner_radius(icon_size))
        .fill(fade(app.color(), opacity))
        .gradient(top, bottom)
        .drop_shadow(0.0, 3.0, 8.0, tile_shadow(opacity))
        .hover_scale(HOVER_SCALE)
        .hover(tile_hover())
        .child(tile_glyph(app.glyph, icon_size, fade(Color::WHITE, opacity)));

    // LaunchOS label: regular weight (SPEC 3.51 — the icons layout no longer
    // emphasizes its labels), single line + ellipsis when the name is too long
    // for the cell width (the horizontal pitch), plus the reference's subtle
    // drop shadow (UI-02: "sombra sutil").
    let label = ellipsize(app.name, label_char_budget(cell_width, label_size));
    col()
        .items_center()
        .gap(label_spacing)
        .w(cell_width)
        .children([
            icon,
            text(label.as_str())
                .font(font(label_size))
                .color(fade(text_primary, opacity))
                .text_shadow(
                    0.0,
                    label_size * 0.07,
                    label_size * 0.14,
                    Color {
                        r: 0.0,
                        g: 0.0,
                        b: 0.0,
                        a: 0.35 * opacity,
                    },
                ),
        ])
}

/// Cards-layout card width (SPEC 7.2, user request): tied to the icon size —
/// the card is exactly three icon widths plus the padding of both sides
/// (`3 x icon_size + 2 x padding`). Pure and unit-tested.
fn cards_card_width(icon_size: f32, padding: f32) -> f32 {
    3.0 * icon_size + 2.0 * padding
}

fn cards_view(
    apps: &[DemoApp],
    opacity: f32,
    settings: &config::CardsUiConfig,
    text_primary: Color,
    text_secondary: Color,
) -> El {
    let columns = settings.columns.max(1);
    // The card width is derived from the icon size (SPEC 7.2), never configured
    // independently: `3 x icon_size + 2 x padding`.
    let card_width = cards_card_width(settings.icon_size, settings.padding);
    // Every row — including a short trailing one — carries the full grid width
    // so cards pack from the start: the last row's first card aligns with the
    // first card of the other rows instead of the row being centred (SPEC 7.2).
    let row_width = grid_row_width(columns, card_width, settings.column_spacing);
    let rows: Vec<El> = apps
        .chunks(columns)
        .map(|chunk| {
            let cards: Vec<El> = chunk
                .iter()
                .map(|app| {
                    app_card(*app, opacity, settings, card_width, text_primary, text_secondary)
                })
                .collect();
            row()
                .gap(settings.column_spacing)
                .items_center()
                .w(row_width)
                .children(cards)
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
    card_width: f32,
    text_primary: Color,
    text_secondary: Color,
) -> El {
    let (top, bottom) = tile_gradient(&app);
    let icon = el()
        .size(settings.icon_size, settings.icon_size)
        .center()
        .radius(tile_corner_radius(settings.icon_size))
        .fill(fade(app.color(), opacity))
        .gradient(top, bottom)
        .drop_shadow(0.0, 2.0, 6.0, tile_shadow(opacity))
        .child(tile_glyph(app.glyph, settings.icon_size, fade(Color::WHITE, opacity)));

    // SPEC 3.50: anchored on the icons-grid reference — at the Cards default
    // icon the title is the reference size; description and category keep the
    // 2/3 proportion and everything scales with the icon.
    let (title_size, secondary_size) =
        proportional_font_sizes(settings.icon_size, config::CARDS_DEFAULT_ICON_SIZE);
    let name = txt(app.name, title_size, fade(text_primary, opacity));
    let description = txt(app.description, secondary_size, fade(text_secondary, opacity));
    let category = txt(app.category, secondary_size, fade(text_secondary, opacity));
    let text_column = col().gap(settings.text_spacing).children([name, description, category]);

    el()
        .padding(settings.padding)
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
        // LaunchOS glass depth: a soft shadow lifts the card off the sheet.
        .drop_shadow(0.0, 3.0, 10.0, tile_shadow(opacity))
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
    let (top, bottom) = tile_gradient(&app);
    let icon = el()
        .size(settings.icon_size, settings.icon_size)
        .center()
        .radius(tile_corner_radius(settings.icon_size))
        .fill(fade(app.color(), opacity))
        .gradient(top, bottom)
        .drop_shadow(0.0, 2.0, 6.0, tile_shadow(opacity))
        .child(tile_glyph(app.glyph, settings.icon_size, fade(Color::WHITE, opacity)));

    // SPEC 3.50: anchored on the icons-grid reference — at the List default
    // icon the title is the reference size and the category keeps 2/3 of it.
    let (title_size, secondary_size) =
        proportional_font_sizes(settings.icon_size, config::LIST_DEFAULT_ICON_SIZE);
    let name = txt(app.name, title_size, fade(text_primary, opacity));
    let category = txt(app.category, secondary_size, fade(text_secondary, opacity));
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
        // LaunchOS glass depth: a soft shadow lifts the row off the sheet.
        .drop_shadow(0.0, 3.0, 10.0, tile_shadow(opacity))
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
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ref_scale_and_pill_width_follow_the_reference_rules() {
        // f(base) = base * width/1920 (LAUNCHOS_UI_REFERENCE_4K.md).
        assert!((ref_scale(1920.0) - 1.0).abs() < 1e-6);
        assert!((ref_scale(3840.0) - 2.0).abs() < 1e-6);
        // Clamped to sane bounds on tiny/huge outputs.
        assert!((ref_scale(100.0) - 0.5).abs() < 1e-6);
        assert!((ref_scale(99999.0) - 4.0).abs() < 1e-6);
        // Pill: 345px scaled, floored at 240 and capped by the content width.
        assert!((search_pill_width(2.0, 4000.0) - 690.0).abs() < 1e-6);
        assert!((search_pill_width(1.0, 300.0) - 300.0).abs() < 1e-6);
        assert!((search_pill_width(0.5, 4000.0) - 240.0).abs() < 1e-6);
    }

    #[test]
    fn every_layout_shares_one_reference_typography() {
        // SPEC 3.50: every layout renders its main label at the icons-grid
        // reference size (24px) at its own default icon size, and scales it
        // linearly with the icon exactly like the icons grid.
        let (main, secondary) = proportional_font_sizes(128.0, config::REFERENCE_ICON_SIZE);
        assert!((main - 24.0).abs() < 1e-6);
        assert!((secondary - 18.0).abs() < 1e-6);
        // Cards default icon (96) also gets the reference size.
        let (cards, cards_sec) = proportional_font_sizes(96.0, config::CARDS_DEFAULT_ICON_SIZE);
        assert!((cards - 24.0).abs() < 1e-6);
        assert!((cards_sec - 18.0).abs() < 1e-6);
        // List/Settings default icon (80) likewise.
        let (list, list_sec) = proportional_font_sizes(80.0, config::LIST_DEFAULT_ICON_SIZE);
        assert!((list - 24.0).abs() < 1e-6);
        assert!((list_sec - 18.0).abs() < 1e-6);
        let (settings, _) = proportional_font_sizes(80.0, config::SETTINGS_DEFAULT_ICON_SIZE);
        assert!((settings - 24.0).abs() < 1e-6);
    }

    #[test]
    fn fonts_scale_with_the_icon_size_like_the_icons_grid() {
        // SPEC 3.50: doubling the icon doubles the fonts (icons grid rule), and
        // a zero/invalid anchor falls back to the reference icon size.
        let (main, secondary) = proportional_font_sizes(192.0, config::CARDS_DEFAULT_ICON_SIZE);
        assert!((main - 48.0).abs() < 1e-6);
        assert!((secondary - 36.0).abs() < 1e-6);
        let (list, _) = proportional_font_sizes(160.0, config::LIST_DEFAULT_ICON_SIZE);
        assert!((list - 48.0).abs() < 1e-6);
        // Floor: tiny icons still get a legible main label, and the subtitle
        // keeps its legibility floor (SPEC 3.52).
        let (tiny, tiny_sec) = proportional_font_sizes(0.0, config::REFERENCE_ICON_SIZE);
        assert!((tiny - 10.0).abs() < 1e-6);
        assert!((tiny_sec - 8.0).abs() < 1e-6);
        // Degenerate anchor (0) does not panic nor divide by zero.
        let (fallback, _) = proportional_font_sizes(128.0, 0.0);
        assert!((fallback - 24.0).abs() < 1e-6);
    }

    #[test]
    fn subtitle_is_always_an_integer_on_the_recommended_ladder() {
        // SPEC 3.53: at EVERY icon preset of EVERY layout anchor the subtitle
        // is an integer on the recommended even ladder (~3/4 of the main
        // label), never a fractional size; the default stays 18 (3/4 of 24).
        for anchor in [
            config::REFERENCE_ICON_SIZE,
            config::CARDS_DEFAULT_ICON_SIZE,
            config::LIST_DEFAULT_ICON_SIZE,
            config::SETTINGS_DEFAULT_ICON_SIZE,
        ] {
            for icon in (32..=256).step_by(16) {
                let (main, secondary) = proportional_font_sizes(icon as f32, anchor);
                assert!(
                    (secondary % 2.0).abs() < 1e-6 && secondary >= MIN_SUBTITLE_FONT,
                    "icon {icon} anchor {anchor}: subtitle {secondary} not on ladder"
                );
                // ~3/4 of the main label: the snap never drifts more than 2px.
                assert!(
                    (secondary - main * 3.0 / 4.0).abs() <= 2.0 + 1e-6,
                    "icon {icon} anchor {anchor}: subtitle {secondary} drifted from 3/4 of {main}"
                );
            }
        }
        // The four layout defaults keep the reference pairing 24 -> 18.
        for anchor in [
            config::REFERENCE_ICON_SIZE,
            config::CARDS_DEFAULT_ICON_SIZE,
            config::LIST_DEFAULT_ICON_SIZE,
            config::SETTINGS_DEFAULT_ICON_SIZE,
        ] {
            let (_, secondary) = proportional_font_sizes(anchor, anchor);
            assert!((secondary - 18.0).abs() < 1e-6, "anchor {anchor}");
        }
    }

    #[test]
    fn every_text_style_pins_inter_variable_and_never_uses_bold() {
        // SPEC 3.44/3.51: the whole interface uses Inter Variable at the regular
        // weight (400) — no emphasized weight and no bold (>= 700) anywhere.
        assert_eq!(font(16.0).family, Family::Named(UI_FONT));
        assert_eq!(UI_FONT, "Inter Variable");
        assert_eq!(font(16.0).weight, 400.0);
    }

    #[test]
    fn tile_symbol_is_half_the_icon_and_centred() {
        // SPEC 3.51: the symbol inside a tile is 50% of the icon's height at
        // every icon size, including the auto/zero fallbacks.
        assert_eq!(tile_glyph_size(128.0), 64.0);
        assert_eq!(tile_glyph_size(96.0), 48.0);
        assert_eq!(tile_glyph_size(80.0), 40.0);
        assert_eq!(tile_glyph_size(0.0), 0.0);
        // The centred wrapper grows with the symbol, so it stays centred on
        // both axes inside the fixed tile at every size.
        let symbol = tile_glyph("\u{25A6}", 128.0, Color::WHITE);
        let style = symbol.children[0].text.as_ref().unwrap().style;
        assert_eq!(style.size, 64.0);
        assert_eq!(style.weight, 400.0);
        assert_eq!(style.family, Family::Named(UI_FONT));
    }

    #[test]
    fn ellipsize_keeps_short_names_and_truncates_long_ones() {
        // Short names pass through unchanged.
        assert_eq!(ellipsize("Files", 10), "Files");
        assert_eq!(ellipsize("Exactly ten chars", 10), "Exactly t\u{2026}");
        // Long names are cut so the result is exactly max_chars incl. the ellipsis.
        assert_eq!(ellipsize("System Settings", 8), "System \u{2026}");
        assert_eq!(ellipsize("System Settings", 8).chars().count(), 8);
        // Degenerate budgets never panic and still yield an ellipsis.
        assert_eq!(ellipsize("Name", 1), "\u{2026}");
        assert_eq!(ellipsize("Name", 0), "\u{2026}");
    }

    #[test]
    fn label_char_budget_shrinks_with_narrower_tiles() {
        let wide = label_char_budget(200.0, 14.0);
        let narrow = label_char_budget(80.0, 14.0);
        assert!(wide > narrow);
        assert!(narrow >= 1);
    }

    fn apps(n: usize) -> Vec<DemoApp> {
        (0..n)
            .map(|_| DemoApp {
                name: "app",
                category: "cat",
                glyph: "g",
                rgb: [0.5, 0.5, 0.5],
                description: "desc",
            })
            .collect()
    }

    #[test]
    fn grid_row_width_is_the_full_row_extent() {
        // A complete row spans every item plus the gaps between them; a short
        // trailing row keeps this same width so its first item stays in the
        // first column (the row is never centred).
        assert_eq!(grid_row_width(0, 120.0, 16.0), 0.0);
        assert_eq!(grid_row_width(1, 120.0, 16.0), 120.0);
        assert!((grid_row_width(6, 320.0, 16.0) - (6.0 * 320.0 + 5.0 * 16.0)).abs() < 1e-6);
        // Icon-grid cells pack without gap: width is columns × pitch.
        assert!((grid_row_width(8, 74.0, 0.0) - 592.0).abs() < 1e-6);
    }

    #[test]
    fn cards_card_width_is_three_icons_plus_both_paddings() {
        // SPEC 7.2 (user request): the card width is tied to the icon size —
        // `3 x icon_size + 2 x padding`. Defaults: 3 x 96 + 2 x 15 = 318.
        assert!((cards_card_width(96.0, 15.0) - 318.0).abs() < 1e-6);
        // The width scales linearly with the icon size.
        assert!((cards_card_width(128.0, 15.0) - 414.0).abs() < 1e-6);
        assert!((cards_card_width(64.0, 20.0) - 232.0).abs() < 1e-6);
        // Zero padding collapses to exactly three icon widths.
        assert!((cards_card_width(100.0, 0.0) - 300.0).abs() < 1e-6);
    }

    #[test]
    fn paginate_splits_the_list_into_fixed_pages() {
        // 100 apps, 8 columns x 5 rows = 40 per page -> 3 pages (40, 40, 20).
        let list = apps(100);
        let (page0, count, current0) = paginate(&list, 8, 5, 0);
        assert_eq!(count, 3);
        assert_eq!(current0, 0);
        assert_eq!(page0.len(), 40);

        let (page1, _, current1) = paginate(&list, 8, 5, 1);
        assert_eq!(current1, 1);
        assert_eq!(page1.len(), 40);

        let (page2, _, current2) = paginate(&list, 8, 5, 2);
        assert_eq!(current2, 2);
        assert_eq!(page2.len(), 20);

        // Pages are disjoint and cover the whole list in order.
        assert_eq!(page0[0].name, page1[0].name); // same placeholder data
        let total: usize = page0.len() + page1.len() + page2.len();
        assert_eq!(total, 100);
    }

    #[test]
    fn paginate_clamps_an_out_of_range_page_to_the_last_one() {
        let list = apps(100);
        let (_, count, current) = paginate(&list, 8, 5, 99);
        assert_eq!(count, 3);
        assert_eq!(current, 2, "a page beyond the last must clamp to the last page");
    }

    #[test]
    fn paginate_handles_empty_and_degenerate_inputs() {
        let empty: Vec<DemoApp> = vec![];
        let (slice, count, current) = paginate(&empty, 8, 5, 0);
        assert_eq!(count, 1, "an empty list still has one (empty) page");
        assert_eq!(current, 0);
        assert!(slice.is_empty());

        // rows = 0 is floored to 1 so page_size never collapses to 0.
        let list = apps(10);
        let (slice, count, _) = paginate(&list, 4, 0, 0);
        assert_eq!(slice.len(), 4);
        assert_eq!(count, 3);
    }

    #[test]
    fn paginate_single_page_when_everything_fits() {
        let list = apps(10);
        let (slice, count, current) = paginate(&list, 8, 5, 0);
        assert_eq!(count, 1);
        assert_eq!(current, 0);
        assert_eq!(slice.len(), 10);
    }

    #[test]
    fn fit_icon_size_configured_size_drives_grid_and_columns_shrink() {
        // Auto (0) follows the reference proportions: the block fills the
        // usable width (8 columns × 2.42 × icon) and keeps every column.
        let (auto, auto_columns) = fit_icon_size(0.0, 8, 5, 3110.0, 0.0, 0.0, false, 1.0);
        assert!((auto - 3110.0 / (8.0 * PITCH_H_FACTOR)).abs() < 0.01, "got {auto}");
        assert_eq!(auto_columns, 8);
        // A positive configured size IS the icon size (no ceiling): 256 stays
        // 256 even when the auto fit is smaller, and the columns shrink to fit.
        let (big, big_columns) = fit_icon_size(256.0, 8, 5, 3110.0, 0.0, 0.0, false, 1.0);
        assert!((big - 256.0).abs() < 0.01, "got {big}");
        assert_eq!(
            big_columns,
            (3110.0 / (256.0 * PITCH_H_FACTOR) + 1e-3).floor() as usize
        );
        assert!(big_columns < 8, "the grid must re-align around the big size");
        // A configured size smaller than the auto fit keeps every column.
        let (small, small_columns) = fit_icon_size(64.0, 8, 5, 3110.0, 0.0, 0.0, false, 1.0);
        assert!((small - 64.0).abs() < 0.01, "got {small}");
        assert_eq!(small_columns, 8);
        // Width cap: the usable width is capped by max_grid_width.
        let (wide, wide_columns) = fit_icon_size(0.0, 8, 5, 4000.0, 0.0, 1600.0, false, 1.0);
        assert!((wide - 1600.0 / (8.0 * PITCH_H_FACTOR)).abs() < 0.01, "got {wide}");
        assert_eq!(wide_columns, 8);
        // Pages: 5 rows × 1.77 × icon plus the indicator reserve inside 1000px.
        let (paged, _) = fit_icon_size(0.0, 8, 5, 4000.0, 1000.0, 0.0, true, 1.0);
        assert!(paged < 128.0, "the page must shrink to fit, got {paged}");
        assert!(paged >= MIN_PAGED_ICON);
        // Pages cap a configured size too: a page must fit the viewport.
        let (capped, _) = fit_icon_size(256.0, 8, 5, 4000.0, 1000.0, 0.0, true, 1.0);
        assert!(capped < 256.0, "the page must shrink to fit, got {capped}");
        // Tiny height: the floor keeps the icon visible instead of collapsing.
        let (tiny, _) = fit_icon_size(0.0, 8, 40, 4000.0, 60.0, 0.0, true, 1.0);
        assert!((tiny - MIN_PAGED_ICON).abs() < 0.01, "expected the floor, got {tiny}");
        // Degenerate width (opening frame): the configured columns survive.
        let (zero, zero_columns) = fit_icon_size(128.0, 6, 5, 0.0, 0.0, 0.0, false, 1.0);
        assert!((zero - 128.0).abs() < 0.01, "got {zero}");
        assert_eq!(zero_columns, 6);
        // The 4K rule scales the indicator reserve: a 2× output reserves more
        // height for the (larger) indicator, shrinking the page icons further.
        let (paged2, _) = fit_icon_size(0.0, 8, 5, 4000.0, 1000.0, 0.0, true, 2.0);
        assert!(paged2 <= paged, "2× reserve must not grow the page icons");
    }

    #[test]
    fn default_eight_column_grid_fits_at_the_default_icon_size() {
        // User request (SPEC 7.2): the Icons grid defaults to 8 columns. At the
        // default icon size (128) on a 4K sheet — content width 3072 × 0.8 =
        // 2457.6px — the 8 columns must fit without the fit logic shrinking
        // them back to 7. The horizontal pitch was trimmed to 2.39× to make
        // this fit (8 × 128 × 2.39 = 2447.4px ≤ 2457.6px).
        let content_width = 3072.0 * 0.8;
        let (icon, columns) = fit_icon_size(128.0, 8, 5, content_width, 0.0, 0.0, false, 1.0);
        assert!(
            (icon - 128.0).abs() < 0.01,
            "the icon must stay at the configured size, got {icon}"
        );
        assert_eq!(columns, 8, "the 8th column must fit at the default icon size");
    }

    /// UI-02: the squircle radius is proportional to the icon size (~23% of the
    /// side), so the corner reads the same at every configured size.
    #[test]
    fn tile_corner_radius_is_proportional_to_the_icon() {
        assert!((tile_corner_radius(102.0) - 102.0 * 0.23).abs() < 1e-4);
        assert!((tile_corner_radius(72.0) / 72.0 - TILE_CORNER_FACTOR).abs() < 1e-6);
        assert!(tile_corner_radius(256.0) > tile_corner_radius(72.0));
    }

    /// UI-04: the page indicator follows the reference geometry (dot ~9.5px on
    /// a ~25.5px pitch) and the 4K rule scales every absolute length.
    #[test]
    fn page_indicator_geometry_follows_the_reference_and_scales() {
        let (dot, gap, pad_x, pad_y) = page_indicator_geometry(1.0);
        assert!((dot - 9.5).abs() < 1e-6);
        assert!((dot + gap - 25.5).abs() < 1e-3, "pitch ~25.5px (UI-04)");
        let (dot2, gap2, px2, py2) = page_indicator_geometry(2.0);
        assert!((dot2 - 2.0 * dot).abs() < 1e-6);
        assert!((gap2 - 2.0 * gap).abs() < 1e-6);
        assert!((px2 - 2.0 * pad_x).abs() < 1e-6);
        assert!((py2 - 2.0 * pad_y).abs() < 1e-6);
    }

    /// A state for the wheel/grid tests: default config, Icons layout.
    fn wheel_state() -> State {
        let config = config::AppConfig::defaults();
        let mut state = State::new(config, (1024.0, 768.0), None);
        state.view_mode = ViewMode::Icons;
        state
    }

    #[test]
    fn page_count_matches_the_paginate_page_math() {
        // 100 apps in 8×5 pages = 40 per page -> 3 pages (as `paginate` splits).
        assert_eq!(page_count(100, 8, 5), 3);
        // Exactly one full page, and degenerate inputs keep at least one page.
        assert_eq!(page_count(40, 8, 5), 1);
        assert_eq!(page_count(0, 8, 5), 1);
        // Degenerate columns floor the page size to 1 tile per page.
        assert_eq!(page_count(10, 0, 0), 10);
        assert_eq!(page_count(10, 4, 0), 3); // rows floored to 1 -> 4 per page
        assert_eq!(page_count(10, 10, 5), 1);
    }

    #[test]
    fn wheel_page_advances_retreats_and_clamps() {
        let mut state = wheel_state();
        let columns = state.config.ui.icons.columns;
        let rows = state.config.ui.icons.rows;
        let total = filtered_apps(&state).len();
        let last = page_count(total, columns, rows) - 1;
        assert!(last >= 1, "the demo library must span multiple pages for this test");

        // A downward notch (negative dy, wl_pointer convention) advances one
        // page; an upward notch goes back.
        assert!(wheel_page(&mut state, -3.0, columns, rows));
        assert_eq!(state.icons_page, 1);
        assert!(wheel_page(&mut state, 3.0, columns, rows));
        assert_eq!(state.icons_page, 0);

        // Clamped at the edges: no page change past the first or the last page.
        assert!(!wheel_page(&mut state, 3.0, columns, rows));
        assert_eq!(state.icons_page, 0);
        state.icons_page = last;
        assert!(!wheel_page(&mut state, -3.0, columns, rows));
        assert_eq!(state.icons_page, last);

        // Deltas inside the deadzone are ignored (jitter must not flip pages).
        assert!(!wheel_page(&mut state, 0.1, columns, rows));
        assert!(!wheel_page(&mut state, -0.5 + 0.4, columns, rows));
        assert_eq!(state.icons_page, last);
    }

    #[test]
    fn minimalist_left_button_centres_the_glyph_on_the_loupe() {
        // The loupe in normal mode occupies a glyph × glyph box at the pill's
        // left padding: its centre sits glyph/2 from the padding edge. The
        // Minimalist box must place the glyph's centre at the SAME point
        // (SPEC 3.57): width = glyph, while the height keeps the side-button
        // box so the pill height stays identical in both modes (SPEC 3.56).
        let glyph = SEARCH_SIDE_ICON * 2.0;
        let side = SEARCH_SIDE_BUTTON * 2.0;
        let (w, h) = search_side_box(glyph, side);
        assert!((w - glyph).abs() < 1e-6, "box width must equal the glyph width, got {w}");
        assert!((h - side).abs() < 1e-6, "box height must keep the side-button box, got {h}");
        assert!(
            (w / 2.0 - glyph / 2.0).abs() < 1e-6,
            "glyph centre must land on the loupe's centre"
        );
        assert!(side > glyph, "the side-button box must stay taller than the glyph");
    }

    #[test]
    fn wheel_page_navigation_follows_the_filtered_list() {
        let mut state = wheel_state();
        let columns = state.config.ui.icons.columns;
        let rows = state.config.ui.icons.rows;

        // Searching narrows the results to a single page: wheeling is a no-op.
        state.query.text = "browser".to_owned();
        assert_eq!(filtered_apps(&state).len(), 1);
        assert_eq!(page_count(filtered_apps(&state).len(), columns, rows), 1);
        state.icons_page = 0;
        assert!(!wheel_page(&mut state, 3.0, columns, rows));
        assert_eq!(state.icons_page, 0);

        // Clearing the query restores the full library and its pages.
        state.query.text = String::new();
        assert!(page_count(filtered_apps(&state).len(), columns, rows) > 1);
    }
}
