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
- Three sample presentations: Icons, Cards and List, all styled through TOML.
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

- **Iced 0.14**: UI framework.
- **wgpu**: GPU renderer used by Iced on native platforms.
- **iced_layershell 0.19.1**: Wayland layer-shell integration.
- **Serde + TOML**: typed configuration parsing and validation.

The build enables the Wayland and `wgpu` features, not X11. The `image` and `svg` features are enabled in preparation for real desktop icons.

## Build

On CachyOS/Arch, install Rust and the GTK/Wayland development libraries required by the layer-shell dependency, then run:

```bash
cargo check
cargo run --release
```

Force the configured normal-window fallback:

```bash
cargo run --release -- --windowed
```

## Project layout

```text
config/
└── default.toml  # Embedded default config and first-run template
src/
├── animation.rs  # Configurable time-based entrance animation
├── config.rs     # TOML loading, defaults, validation and XDG path
├── geometry.rs   # Responsive sheet geometry and tests
├── main.rs       # Configured layer-shell setup and window fallback
├── scene.rs      # GPU canvas: backdrop, sheet, shadows and superellipse
└── ui.rs         # Three configurable sample app presentations
```
