# Ali Glass

A new Rust implementation inspired by the application-library idea of Ali, with a macOS Launchpad-style presentation and Samsung-style app groups planned for a later phase.

## Current phase

This milestone establishes the visual shell:

- Wayland layer-shell surface on the configured layer (default: `Overlay`).
- Uses the active output by default; can target a named output or all outputs.
- Configurable keyboard interactivity and layer-shell anchors.
- Full-output neutral translucent backdrop and centered sheet.
- Sheet size starts at 80% of the output and is capped at **3072 × 1728 logical pixels** (80% of 4K UHD), preserving aspect ratio by default.
- Configurable background fade, sheet delay, growth, vertical settling and easing curve.
- Configurable superellipse-inspired shape, corner radius, border, shadow and top highlight.
- Four sample presentations: Icons, Cards, List and Settings, all styled through TOML. The header subtitle mirrors the active layout's label, and the top-right mode switch shows one icon per layout.
- Escape and backdrop-click dismissal can be enabled or disabled.
- `auto` backend mode tries layer-shell and uses the configured fullscreen-window fallback if layer-shell startup fails.

The applications shown in this milestone are mock data. Real `.desktop` discovery, icon loading, launching, folders/groups, drag-and-drop and persistent library layout remain future work.

## Configuration

The application reads:

```text
$XDG_CONFIG_HOME/ali-glass/config.toml
```

If `XDG_CONFIG_HOME` is not set to an absolute path, it uses:

```text
~/.config/ali-glass/config.toml
```

On first launch, it creates the directory and copies `config/default.toml` to that location. Existing user configuration files are never overwritten. Missing keys are filled from the embedded defaults in memory, so new configuration options can be introduced without requiring users to replace their file. Unknown keys and invalid values produce a clear warning; the application then starts with embedded defaults and leaves the invalid file untouched.

All dimensions are logical pixels unless noted. Colors use `#RRGGBB`; opacity values range from `0.0` to `1.0`.

### Main configuration sections

| Section | Controls |
|---|---|
| `[launcher]` | Layer namespace and dismissal behavior |
| `[backend]` | Automatic, layer-shell-only or normal-window mode |
| `[layer_shell]` | Layer, output, keyboard focus, size, anchors and input transparency |
| `[window_fallback]` | Fullscreen/window behavior, decorations, position and initial size |
| `[rendering]` | Antialiasing |
| `[layout]` | Relative size, maximum dimensions, aspect ratio and internal padding |
| `[animation]` | Easing, durations, initial scale, settling threshold and 25% vertical offset |
| `[background]` | Full-output backdrop color and opacity |
| `[sheet]` | Surface color, opacity, superellipse geometry, border, shadow and top highlight |
| `[colors]` | Primary and secondary text colors |
| `[ui]` | Default view, labels, typography and spacing |
| `[ui.search]` | Search field dimensions, colors and selection |
| `[ui.mode_switch]` | Icons/Cards/List selector labels and style |
| `[ui.icons]` | Icon grid columns, dimensions and spacing |
| `[ui.cards]` | Card grid dimensions, typography and surfaces |
| `[ui.list]` | List row dimensions, typography and surfaces |

The full annotated template is in `config/default.toml`. The file is read at startup; restart Ali Glass after editing it. Missing keys inherit the built-in defaults, while unknown keys and invalid values cause a warning and the built-in defaults to be used without changing the user's file.

## Rendering stack

- **Rune** (`rune` / `rune-host`): UI framework, GPU renderer and Wayland layer-shell backend in one crate. Pinned by exact git revision in `Cargo.toml` (pre-1.0, subject to churn).
- **Wayland layer-shell**: provided by Rune's `wlr-layer-shell` backend (`OverlaySpec` + `OverlayOptions`), no separate layer-shell crate.
- **Serde + TOML**: typed configuration parsing and validation.

The migration from Iced 0.14 + wgpu + `iced_layershell` 0.19 to Rune was requested by the user (SPEC 3.1, §3.2). It consolidates interface, GPU rendering and layer-shell integration into a single framework and removes the need for a vendored `iced_wgpu` patch for group opacity.

## Build

On CachyOS/Arch, install Rust and the Wayland development libraries, then run:

```bash
cargo check
cargo run --release
```

Force the configured normal-window fallback:

```bash
cargo run --release -- --windowed
```

Because the Rune dependency is pinned to an exact revision, a clean checkout fetches it from the git source recorded in `Cargo.lock`.

## Project layout

```text
config/
└── default.toml  # Embedded default config and first-run template
src/
├── animation.rs   # Configurable time-based entrance animation (clock + easing progress)
├── compositor.rs  # Logical layer model: ordered composition independent of widgets
├── config.rs      # TOML loading, defaults, validation and XDG path
├── easing.rs      # Cubic-bezier easing curves
├── geometry.rs    # Responsive sheet geometry and tests
├── instance.rs    # Single-instance lock + toggle IPC over a Unix socket
├── main.rs        # Rune AppSpec bootstrap, layer-shell overlay and window fallback
├── opacity.rs     # Group-opacity helpers
├── scene.rs       # Scene composition: backdrop, sheet, shadows and superellipse
├── types.rs       # Shared primitives (Rectangle, Color, etc.)
└── ui.rs          # Four configurable sample presentations (Icons/Cards/List/Settings)
```
