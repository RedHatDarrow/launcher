use crate::types::Size;

use crate::{
    animation::AnimationProgress,
    config::{AnimationConfig, LayoutConfig},
};

#[derive(Debug, Clone, Copy)]
pub struct OverlayGeometry {
    pub width: f32,
    pub height: f32,
    pub left: f32,
    pub top: f32,
}

impl OverlayGeometry {
    pub fn calculate(
        screen: Size,
        animation: AnimationProgress,
        layout: &LayoutConfig,
        animation_config: &AnimationConfig,
    ) -> Self {
        let screen_width = screen.width.max(1.0);
        let screen_height = screen.height.max(1.0);

        let final_size = if layout.preserve_screen_aspect_ratio {
            // A single scale factor retains the output's exact aspect ratio.
            let scale = layout
                .screen_fraction
                .min(layout.max_width / screen_width)
                .min(layout.max_height / screen_height)
                .min(1.0);
            Size::new(screen_width * scale, screen_height * scale)
        } else {
            Size::new(
                (screen_width * layout.screen_fraction).min(layout.max_width),
                (screen_height * layout.screen_fraction).min(layout.max_height),
            )
        };

        // The sheet starts at the configured fraction of its final size.
        let initial_scale = animation_config.sheet_initial_scale;
        let growth = initial_scale + ((1.0 - initial_scale) * animation.sheet.max(0.0));
        let width = final_size.width * growth;
        let height = final_size.height * growth;

        // Keep the initial vertical displacement until the sheet reaches the
        // configured settling threshold, then remove it over the final scale range.
        let vertical_offset = final_size.height
            * (animation_config.sheet_initial_vertical_offset_percent / 100.0)
            * (1.0 - animation.sheet_position);

        let left = (screen_width - width) * 0.5;
        let top = screen_height * 0.5 + vertical_offset - height * 0.5;

        Self {
            width,
            height,
            left,
            top,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::AppConfig;

    #[test]
    fn keeps_the_screen_aspect_ratio() {
        let config = AppConfig::defaults();
        let geometry = OverlayGeometry::calculate(
            Size::new(2560.0, 1440.0),
            AnimationProgress {
                backdrop: 1.0,
                sheet_started: true,
                sheet: 1.0,
                sheet_position: 1.0,
            },
            &config.layout,
            &config.animation,
        );

        let screen_ratio = 2560.0 / 1440.0;
        let sheet_ratio = geometry.width / geometry.height;
        assert!((screen_ratio - sheet_ratio).abs() < 0.0001);
    }

    #[test]
    fn starts_at_85_percent_and_finishes_centered_with_25_percent_offset() {
        let config = AppConfig::defaults();
        let start = OverlayGeometry::calculate(
            Size::new(3840.0, 2160.0),
            AnimationProgress {
                backdrop: 0.0,
                sheet_started: false,
                sheet: 0.0,
                sheet_position: 0.0,
            },
            &config.layout,
            &config.animation,
        );
        let end = OverlayGeometry::calculate(
            Size::new(3840.0, 2160.0),
            AnimationProgress {
                backdrop: 1.0,
                sheet_started: true,
                sheet: 1.0,
                sheet_position: 1.0,
            },
            &config.layout,
            &config.animation,
        );

        assert!((start.width / end.width - 0.85).abs() < 0.0001);
        assert_eq!(end.width, 3072.0);
        assert_eq!(end.height, 1728.0);

        let start_center = start.top + start.height * 0.5;
        let end_center = end.top + end.height * 0.5;
        assert!((start_center - (1080.0 + end.height * 0.25)).abs() < 0.0001);
        assert!((end_center - 1080.0).abs() < 0.0001);
    }

    #[test]
    fn preserves_ratio_on_ultrawide_outputs_with_the_4k_cap() {
        let config = AppConfig::defaults();
        let geometry = OverlayGeometry::calculate(
            Size::new(5120.0, 1440.0),
            AnimationProgress {
                backdrop: 1.0,
                sheet_started: true,
                sheet: 1.0,
                sheet_position: 1.0,
            },
            &config.layout,
            &config.animation,
        );

        assert!(geometry.width <= 3072.0);
        assert!(geometry.height <= 1728.0);
        assert!((geometry.width / geometry.height - 5120.0 / 1440.0).abs() < 0.0001);
    }
}
