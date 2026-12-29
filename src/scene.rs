use rune::Color;

use crate::{
    animation::AnimationProgress,
    config::{self, AppConfig, SheetConfig},
    geometry::OverlayGeometry,
};

/// Backdrop fill colour with the animated fade applied.
///
/// The Iced implementation drew this with a fullscreen canvas `Program`; Rune
/// fills the root element instead, so this reduces to the computed colour.
pub fn backdrop_color(app_config: &AppConfig, animation: &AnimationProgress) -> Color {
    let base = config::color(&app_config.background.color);
    base.alpha(app_config.background.opacity * animation.backdrop)
}

/// Sheet fill colour with the configured opacity applied.
pub fn sheet_fill(style: &SheetConfig) -> Color {
    let base = config::color(&style.color);
    base.alpha(style.opacity)
}

/// Sheet border colour with the configured opacity applied.
pub fn sheet_border(style: &SheetConfig) -> Color {
    let base = config::color(&style.border_color);
    base.alpha(style.border_opacity)
}

/// Corner radius of the sheet, matching the superellipse radius formula used
/// by the Iced renderer.
///
/// Rune paints rounded corners with `El::corner_radius` (circular arcs); the
/// superellipse exponent is retained in the config for the future custom-shape
/// path, but the visible radius is computed here so the geometry tests and the
/// renderer agree.
pub fn sheet_corner_radius(geometry: &OverlayGeometry, style: &SheetConfig) -> f32 {
    (geometry.width.min(geometry.height) * style.corner_radius_ratio)
        .clamp(style.corner_radius_min, style.corner_radius_max)
        .min(geometry.width * 0.5)
        .min(geometry.height * 0.5)
}

pub fn sheet_shadow_extents(style: &SheetConfig) -> (f32, f32, f32) {
    if !style.shadow.enabled || style.shadow.layers == 0 {
        return (0.0, 0.0, 0.0);
    }

    let mut side = 0.0_f32;
    let mut top = 0.0_f32;
    let mut bottom = 0.0_f32;

    for layer in 0..style.shadow.layers {
        let spread = (style.shadow.spread_start
            + layer as f32 * style.shadow.spread_step)
            .max(0.0);
        let offset = style.shadow.y_offset_start
            + layer as f32 * style.shadow.y_offset_step;

        side = side.max(spread * 0.5);
        top = top.max(-offset);
        bottom = bottom.max(offset + spread);
    }

    (side, top.max(0.0), bottom.max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opacity_group_extents_cover_configured_shadows() {
        let config = crate::config::AppConfig::defaults();
        let (side, top, bottom) = sheet_shadow_extents(&config.sheet);

        let mut expected_side = 0.0_f32;
        let mut expected_top = 0.0_f32;
        let mut expected_bottom = 0.0_f32;
        for layer in 0..config.sheet.shadow.layers {
            let spread = (config.sheet.shadow.spread_start
                + layer as f32 * config.sheet.shadow.spread_step)
                .max(0.0);
            let offset = config.sheet.shadow.y_offset_start
                + layer as f32 * config.sheet.shadow.y_offset_step;
            expected_side = expected_side.max(spread * 0.5);
            expected_top = expected_top.max(-offset);
            expected_bottom = expected_bottom.max(offset + spread);
        }

        assert_eq!(side, expected_side);
        assert_eq!(top, expected_top.max(0.0));
        assert_eq!(bottom, expected_bottom.max(0.0));
    }

    #[test]
    fn corner_radius_is_clamped_to_the_sheet() {
        let config = crate::config::AppConfig::defaults();
        let geometry = OverlayGeometry {
            width: 100.0,
            height: 100.0,
            left: 0.0,
            top: 0.0,
        };
        let radius = sheet_corner_radius(&geometry, &config.sheet);
        assert!(radius <= 50.0);
        assert!(radius >= config.sheet.corner_radius_min);
    }
}