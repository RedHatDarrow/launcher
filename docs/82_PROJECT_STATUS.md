# Ali Glass — Project Status 82 (SPEC 3.56)

**Date:** 2027-01-02
**Branch:** `launchos`
**SPEC:** 3.55 → **3.56**

## Request

The user reported three problems with the Minimalist-mode search-bar buttons and asked for fixes:

1. **Search-bar height changed between the normal mode and Minimalist mode** — the normal mode height should be used in both modes.
2. **The layout icons in the top-left of the search bar look too large** — they should have the same proportion as the Settings gear icon in Minimalist mode.
3. **Mouse wheel over the layout icon (Minimalist mode)** should change that layout's icon size, exactly like clicking the corresponding option in the Settings layout: scrolling up enlarges, scrolling down shrinks.

## Changes

### `src/ui.rs`
- New constants: `GEAR_OPTICAL_FACTOR = 1.45` (the factor by which the gear glyph is enlarged to optically match the primitive icons), `SEARCH_SIDE_BUTTON = 28.0` (the side-button box that gives the pill its height) and `SEARCH_SIDE_ICON = 18.0` (the glyph size — the loupe's size).
- `mode_icon` now uses `GEAR_OPTICAL_FACTOR` instead of the literal `1.45`.
- `search_bar_icon`: the three presentation-layout primitives are drawn at `size / GEAR_OPTICAL_FACTOR` so they share the gear's optical size; the gear keeps the glyph at `size`.
- `search_bar_left` / `search_bar_right`: both Minimalist buttons now reserve a `SEARCH_SIDE_BUTTON × SEARCH_SIDE_BUTTON` box, so the pill height is identical to the normal mode (loupe + dots); the glyph stays at `SEARCH_SIDE_ICON`.
- `search_bar_left`: added `.on_wheel` — wheel up (`dy >= deadzone`, wl_pointer convention) calls `step_icon_size(mode, true)`, wheel down calls `step_icon_size(mode, false)`.

### `src/main.rs`
- New pure function `prev_icon_size(current)`: the exact mirror of `next_icon_size` (`prev(next(x)) == x`, `next(prev(x)) == x` for every preset; Auto wraps to 256 and down).
- Refactored `State::cycle_icon_size` into helpers `icon_size_of` / `set_icon_size` / `record_icon_size` and added `State::step_icon_size(mode, up)`, which records the change in the current-session layer and persists it like any other Settings change.
- New test `icon_size_cycle_reverses_exactly`.

### Docs
- `docs/ALI_GLASS_SPEC.md`: version 3.55 → 3.56; section 7.6 (button size/proportion/height + wheel); history row 3.56.
- This status snapshot.

## Verification

- `cargo check --offline`: 0 errors, 0 warnings.
- `cargo test --offline --release`: **94 passed, 0 failed** (was 93; +1 `icon_size_cycle_reverses_exactly`).
- `cargo build --offline --release`: OK (`target/release/ali-glass` rebuilt).
- **Screenshot validation (SPEC 16.5): not performed** — ydotool/UI takeover is banned by default and no capture was requested this round. The wheel-resize behaviour is interactive and needs a live run to confirm; offer to run `scripts/capture_states.py` (with a new Minimalist state) on request.

## Notes

- Normal mode is unchanged: loupe at `SEARCH_SIDE_ICON`, dots button at `SEARCH_SIDE_BUTTON`.
- The pill height is now `max(text field, SEARCH_SIDE_BUTTON × scale) + 2 × vertical padding + border` in both modes, so toggling Minimalist no longer changes the bar height.