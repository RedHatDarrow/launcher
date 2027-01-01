//! Window-manager-independent physical screen-size detection.
//!
//! Rune (and winit underneath) report the output's pixel size, scale factor and
//! name, but **not** the physical panel size: the Wayland `zxdg_output` protocol
//! only carries the *logical* size, so the physical dimensions are a kernel
//! property that no compositor is required to forward. The kernel exposes them
//! through the monitor's EDID, which the DRM subsystem exports at
//! `/sys/class/drm/cardN-<connector>/edid`. Bytes `0x15`/`0x16` of the EDID base
//! block hold the horizontal and vertical image size in **centimetres**.
//!
//! Reading that file bypasses the compositor entirely, so the same code works on
//! every Wayland compositor (Hyprland, Sway, KDE, GNOME, ...) and on X11. The
//! output *name* used to pick the matching connector comes from Rune's display
//! list (`rune::displays()`), which is itself WM-independent (wl_output /
//! zxdg_output metadata); when the name is unknown or matches nothing we fall
//! back to the first connected connector that reports a usable size.
//!
//! When no usable physical size can be determined (no EDID data, unreadable
//! sysfs), callers apply a configurable fraction of the screen width as the
//! collapse threshold instead (SPEC 7.2; see `fallback_min_width_px`).

use std::fs;
use std::path::Path;
use std::sync::OnceLock;

/// EDID base-block offsets of the physical image size (centimetres).
const EDID_HORIZ_CM: usize = 0x15; // 21
const EDID_VERT_CM: usize = 0x16; // 22
/// Minimum EDID length needed to read the physical-size bytes.
const EDID_MIN_LEN: usize = EDID_VERT_CM + 1;
const CM_PER_INCH: f32 = 2.54;

/// Parse the physical image size (width, height in centimetres) from a raw EDID
/// base block. Returns `None` when the block is too short or the display reports
/// a zero/unknown size (common for some KVMs and virtual displays).
fn parse_physical_size(edid: &[u8]) -> Option<(f32, f32)> {
    if edid.len() < EDID_MIN_LEN {
        return None;
    }
    let width_cm = edid[EDID_HORIZ_CM] as f32;
    let height_cm = edid[EDID_VERT_CM] as f32;
    if width_cm <= 0.0 || height_cm <= 0.0 {
        return None;
    }
    Some((width_cm, height_cm))
}

/// The connector name of a `/sys/class/drm` entry, e.g. `card1-HDMI-A-1` →
/// `HDMI-A-1`. Returns `None` for non-connector nodes (`card1`, `renderD128`, ...).
fn connector_name(dir_name: &str) -> Option<&str> {
    // DRM connector dirs are `card{N}-{Connector}` (e.g. `card1-HDMI-A-1`). The
    // connector name itself can contain hyphens (`HDMI-A-1`, `eDP-1`), so strip the
    // `card{N}-` prefix by splitting at the FIRST hyphen, not the last.
    dir_name.split_once('-').map(|(_, connector)| connector)
}

/// Physical panel size (width, height in centimetres) reported by the kernel for
/// the active display. `conn_hint` is an output name (e.g. `HDMI-A-1`); when it
/// matches a connector's name that connector wins, which keeps the right panel on
/// multi-monitor setups. Otherwise the first *connected* connector with a usable
/// EDID size is used. `None` when no connector reports a usable physical size.
fn physical_size_cm(conn_hint: Option<&str>) -> Option<(f32, f32)> {
    let drm = Path::new("/sys/class/drm");
    let entries = fs::read_dir(drm).ok()?;
    let mut fallback: Option<(f32, f32)> = None;

    for entry in entries.flatten() {
        let dir_name = entry.file_name().to_string_lossy().to_string();
        let Some(connector) = connector_name(&dir_name) else {
            continue;
        };
        let path = entry.path();

        // Only consider connectors the kernel reports as connected.
        let status = fs::read_to_string(path.join("status")).unwrap_or_default();
        if status.trim() != "connected" {
            continue;
        }

        let Ok(edid) = fs::read(path.join("edid")) else {
            continue;
        };
        let Some(size) = parse_physical_size(&edid) else {
            continue;
        };

        if let Some(hint) = conn_hint
            && connector.eq_ignore_ascii_case(hint)
        {
            return Some(size);
        }
        if fallback.is_none() {
            fallback = Some(size);
        }
    }

    fallback
}

/// Cached physical size for the process: the EDID never changes while running, so
/// read it once. `conn_hint` is taken from the first call (the primary output name
/// is stable for a session).
fn cached_physical_size(conn_hint: Option<&str>) -> Option<(f32, f32)> {
    static CACHE: OnceLock<Option<(f32, f32)>> = OnceLock::new();
    *CACHE.get_or_init(|| physical_size_cm(conn_hint))
}

/// Minimum width, in the UI's logical-pixel space, that spans `inches` of real
/// screen width. `logical_width` is the output's width in logical pixels (the same
/// space the sheet lays out in, so any compositor scale is already baked in).
///
/// `min = inches * logical_width / physical_width_inches`.
pub fn min_width_for_inches(inches: f32, logical_width: f32, physical_cm: (f32, f32)) -> f32 {
    let physical_inches = physical_cm.0 / CM_PER_INCH;
    if physical_inches <= 0.0 || logical_width <= 0.0 || inches <= 0.0 {
        return f32::INFINITY;
    }
    inches * logical_width / physical_inches
}

/// Fallback minimum used when the kernel reports no usable physical size
/// (SPEC 7.2): `fraction` of the screen's logical width. A non-positive (or
/// invalid) fraction disables the fallback (minimum 0 → the grid never
/// collapses); a degenerate screen width yields no threshold either.
pub fn fallback_min_width_px(fraction: f32, logical_width: f32) -> f32 {
    if fraction.is_finite() && fraction > 0.0 && logical_width.is_finite() && logical_width > 0.0 {
        fraction * logical_width
    } else {
        0.0
    }
}

/// Effective Settings card minimum width (logical pixels): the physical minimum
/// from `inches` when the kernel EDID reports a usable physical size, otherwise
/// the `fraction`-of-screen fallback (SPEC 7.2).
pub fn effective_min_width_px(
    inches: f32,
    logical_width: f32,
    physical_cm: Option<(f32, f32)>,
    fraction: f32,
) -> f32 {
    match physical_cm {
        Some(physical) => min_width_for_inches(inches, logical_width, physical),
        None => fallback_min_width_px(fraction, logical_width),
    }
}

/// The effective minimum Settings card width (logical pixels) used to decide
/// whether the grid collapses to one column: the physical minimum from `inches`
/// when the kernel EDID reports a usable physical size, otherwise
/// `fraction` (e.g. 0.10) of the screen's logical width (SPEC 7.2).
pub fn settings_min_width_px(
    inches: f32,
    logical_width: f32,
    fraction: f32,
    conn_hint: Option<&str>,
) -> f32 {
    effective_min_width_px(inches, logical_width, cached_physical_size(conn_hint), fraction)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a minimal 128-byte EDID base block with the given physical sizes.
    fn edid_with(width_cm: u8, height_cm: u8) -> Vec<u8> {
        let mut block = vec![0u8; 128];
        block[EDID_HORIZ_CM] = width_cm;
        block[EDID_VERT_CM] = height_cm;
        block
    }

    #[test]
    fn parses_physical_size_from_edid_bytes() {
        // The LG TV used during development reports 160x90 cm (1600x900 mm).
        let size = parse_physical_size(&edid_with(160, 90));
        assert_eq!(size, Some((160.0, 90.0)));
    }

    #[test]
    fn rejects_short_or_zero_edid() {
        assert_eq!(parse_physical_size(&[]), None);
        assert_eq!(parse_physical_size(&vec![0u8; EDID_MIN_LEN - 1]), None);
        // A display reporting 0x0 has an unknown physical size.
        assert_eq!(parse_physical_size(&edid_with(0, 0)), None);
        assert_eq!(parse_physical_size(&edid_with(160, 0)), None);
    }

    #[test]
    fn connector_name_extracts_connector_part() {
        assert_eq!(connector_name("card1-HDMI-A-1"), Some("HDMI-A-1"));
        assert_eq!(connector_name("card0-DP-2"), Some("DP-2"));
        assert_eq!(connector_name("card1"), None);
        assert_eq!(connector_name("renderD128"), None);
    }

    #[test]
    fn min_width_scales_with_inches_and_resolution() {
        // 160 cm wide panel == 62.992 in. At a 3840 px logical width the effective
        // density is ~60.96 px/in, so 3 inches ~= 182.9 px.
        let min = min_width_for_inches(3.0, 3840.0, (160.0, 90.0));
        assert!((min - 182.88).abs() < 0.5, "got {min}");
        // Doubling the inches doubles the minimum; doubling the resolution too.
        let min2 = min_width_for_inches(6.0, 3840.0, (160.0, 90.0));
        assert!((min2 - 2.0 * min).abs() < 0.5);
        let min3 = min_width_for_inches(3.0, 7680.0, (160.0, 90.0));
        assert!((min3 - 2.0 * min).abs() < 0.5);
    }

    #[test]
    fn degenerate_inputs_never_collapse() {
        assert_eq!(min_width_for_inches(3.0, 0.0, (160.0, 90.0)), f32::INFINITY);
        assert_eq!(min_width_for_inches(0.0, 3840.0, (160.0, 90.0)), f32::INFINITY);
        assert_eq!(min_width_for_inches(3.0, 3840.0, (0.0, 0.0)), f32::INFINITY);
    }

    #[test]
    fn fallback_is_a_fraction_of_the_screen_width() {
        // SPEC 7.2: without EDID data the minimum is 10% of the screen width.
        assert!((fallback_min_width_px(0.10, 1920.0) - 192.0).abs() < 0.01);
        assert!((fallback_min_width_px(0.10, 3840.0) - 384.0).abs() < 0.01);
        // A zero (or invalid) fraction disables the fallback: minimum 0 never
        // triggers a collapse; a degenerate screen width yields no threshold.
        assert_eq!(fallback_min_width_px(0.0, 1920.0), 0.0);
        assert_eq!(fallback_min_width_px(-1.0, 1920.0), 0.0);
        assert_eq!(fallback_min_width_px(0.10, 0.0), 0.0);
        assert_eq!(fallback_min_width_px(f32::NAN, 1920.0), 0.0);
    }

    #[test]
    fn effective_minimum_prefers_edid_and_falls_back_to_fraction() {
        let physical = Some((160.0, 90.0));
        // With EDID data the physical minimum wins (3 in at 3840 px ≈ 182.9 px).
        let min = effective_min_width_px(3.0, 3840.0, physical, 0.10);
        assert!((min - 182.88).abs() < 0.5, "got {min}");
        // Without EDID data the fraction-of-screen fallback applies instead of
        // keeping the grid multi-column unconditionally (SPEC 7.2).
        let fallback = effective_min_width_px(3.0, 3840.0, None, 0.10);
        assert!((fallback - 384.0).abs() < 0.01, "got {fallback}");
        // A disabled fallback (0.0) keeps the old "never collapse" behaviour.
        assert_eq!(effective_min_width_px(3.0, 3840.0, None, 0.0), 0.0);
    }

    #[test]
    fn real_system_reports_a_positive_size() {
        // On any machine with a real connected display this must find a usable
        // physical size; on a headless/CI box with no connected DRM connectors it is
        // legitimately None, so only assert when a connector is actually connected.
        let drm = Path::new("/sys/class/drm");
        if !drm.exists() {
            return;
        }
        let mut any_connected = false;
        if let Ok(entries) = fs::read_dir(drm) {
            for entry in entries.flatten() {
                let status = fs::read_to_string(entry.path().join("status")).unwrap_or_default();
                if status.trim() == "connected" {
                    any_connected = true;
                    break;
                }
            }
        }
        if any_connected {
            let size = physical_size_cm(None);
            println!("physical_size_cm(None) = {size:?}");
            assert!(size.is_some(), "a connected connector reported no physical size");
            let (w, h) = size.unwrap();
            assert!(w > 0.0 && h > 0.0, "non-positive physical size {w}x{h}");
        }
    }
}