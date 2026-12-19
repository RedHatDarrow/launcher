use iced::{Color, Point, Rectangle, Size, Theme};
use iced::widget::canvas::{self, Frame, Path, Program, Stroke};

use crate::{
    animation::AnimationProgress,
    config::{self, AppConfig, SheetConfig},
    geometry::OverlayGeometry,
};

pub struct Backdrop<'a> {
    pub animation: AnimationProgress,
    pub config: &'a AppConfig,
}

impl<Message> Program<Message> for Backdrop<'_> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let geometry = OverlayGeometry::calculate(
            bounds.size(),
            self.animation,
            &self.config.layout,
            &self.config.animation,
        );

        if self.config.background.covers_output {
            // Keep the backdrop outside the sheet's opacity-group bounds so the
            // final destination-multiply pass only affects the sheet group.
            let (shadow_side, shadow_top, shadow_bottom) =
                sheet_shadow_extents(&self.config.sheet);
            let group = Rectangle {
                x: geometry.left - shadow_side,
                y: geometry.top - shadow_top,
                width: geometry.width + shadow_side * 2.0,
                height: geometry.height + shadow_top + shadow_bottom,
            };
            let color = config::color(&self.config.background.color);
            let backdrop_color = Color::from_rgba(
                color.r,
                color.g,
                color.b,
                self.config.background.opacity * self.animation.backdrop,
            );
            let left = group.x.clamp(0.0, bounds.width);
            let top = group.y.clamp(0.0, bounds.height);
            let right = (group.x + group.width).clamp(0.0, bounds.width);
            let bottom = (group.y + group.height).clamp(0.0, bounds.height);
            let regions = [
                Rectangle { x: 0.0, y: 0.0, width: bounds.width, height: top },
                Rectangle {
                    x: 0.0,
                    y: bottom,
                    width: bounds.width,
                    height: (bounds.height - bottom).max(0.0),
                },
                Rectangle {
                    x: 0.0,
                    y: top,
                    width: left,
                    height: (bottom - top).max(0.0),
                },
                Rectangle {
                    x: right,
                    y: top,
                    width: (bounds.width - right).max(0.0),
                    height: (bottom - top).max(0.0),
                },
            ];

            for region in regions {
                if region.width > 0.0 && region.height > 0.0 {
                    let backdrop = Path::rectangle(
                        Point::new(region.x, region.y),
                        Size::new(region.width, region.height),
                    );
                    frame.fill(&backdrop, backdrop_color);
                }
            }
        }

        vec![frame.into_geometry()]
    }
}

pub struct SheetSurface<'a> {
    pub geometry: OverlayGeometry,
    pub config: &'a SheetConfig,
}

impl<Message> Program<Message> for SheetSurface<'_> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        draw_sheet(&mut frame, self.geometry, self.config);
        vec![frame.into_geometry()]
    }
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

fn draw_sheet(frame: &mut Frame, geometry: OverlayGeometry, style: &SheetConfig) {
    let rect = Rectangle {
        x: geometry.left,
        y: geometry.top,
        width: geometry.width,
        height: geometry.height,
    };

    if style.shadow.enabled {
        let shadow_color = config::color(&style.shadow.color);
        for layer in (0..style.shadow.layers).rev() {
            let spread = style.shadow.spread_start + layer as f32 * style.shadow.spread_step;
            let shadow_rect = Rectangle {
                x: rect.x - spread * 0.5,
                y: rect.y + style.shadow.y_offset_start
                    + layer as f32 * style.shadow.y_offset_step,
                width: rect.width + spread,
                height: rect.height + spread,
            };
            let shadow = superellipse(
                shadow_rect,
                style.corner_exponent,
                style.corner_segments_per_corner,
                style.corner_radius_ratio,
                style.corner_radius_min,
                style.corner_radius_max,
            );
            frame.fill(
                &shadow,
                Color::from_rgba(
                    shadow_color.r,
                    shadow_color.g,
                    shadow_color.b,
                    style.shadow.opacity_per_layer,
                ),
            );
        }
    }

    let sheet = superellipse(
        rect,
        style.corner_exponent,
        style.corner_segments_per_corner,
        style.corner_radius_ratio,
        style.corner_radius_min,
        style.corner_radius_max,
    );
    let sheet_color = config::color(&style.color);
    frame.fill(
        &sheet,
        Color::from_rgba(
            sheet_color.r,
            sheet_color.g,
            sheet_color.b,
            style.opacity,
        ),
    );

    let border_color = config::color(&style.border_color);
    frame.stroke(
        &sheet,
        Stroke::default()
            .with_color(Color::from_rgba(
                border_color.r,
                border_color.g,
                border_color.b,
                style.border_opacity,
            ))
            .with_width(style.border_width),
    );

    if style.top_highlight.enabled {
        let highlight = &style.top_highlight;
        let highlight_color = config::color(&highlight.color);
        let top_edge = Path::line(
            Point::new(
                rect.x + rect.width * highlight.start_x_fraction,
                rect.y + highlight.y_offset,
            ),
            Point::new(
                rect.x + rect.width * highlight.end_x_fraction,
                rect.y + highlight.y_offset,
            ),
        );
        frame.stroke(
            &top_edge,
            Stroke::default()
                .with_color(Color::from_rgba(
                    highlight_color.r,
                    highlight_color.g,
                    highlight_color.b,
                    highlight.opacity,
                ))
                .with_width(highlight.width),
        );
    }
}

/// Four sampled superellipse corner arcs. This approximates continuous rounded
/// corners without claiming to reproduce Apple's private corner shader.
fn superellipse(
    rect: Rectangle,
    exponent: f32,
    segments_per_corner: usize,
    radius_ratio: f32,
    radius_min: f32,
    radius_max: f32,
) -> Path {
    let radius = (rect.width.min(rect.height) * radius_ratio)
        .clamp(radius_min, radius_max)
        .min(rect.width * 0.5)
        .min(rect.height * 0.5);
    let power = 2.0 / exponent;
    let corners = [
        (
            rect.x + radius,
            rect.y + radius,
            std::f32::consts::PI,
            1.5 * std::f32::consts::PI,
        ),
        (
            rect.x + rect.width - radius,
            rect.y + radius,
            1.5 * std::f32::consts::PI,
            std::f32::consts::TAU,
        ),
        (
            rect.x + rect.width - radius,
            rect.y + rect.height - radius,
            0.0,
            0.5 * std::f32::consts::PI,
        ),
        (
            rect.x + radius,
            rect.y + rect.height - radius,
            0.5 * std::f32::consts::PI,
            std::f32::consts::PI,
        ),
    ];

    Path::new(|builder| {
        let mut first = true;

        for (center_x, center_y, start, end) in corners {
            for index in 0..=segments_per_corner {
                let sample = index as f32 / segments_per_corner as f32;
                let angle = start + (end - start) * sample;
                let cosine = angle.cos();
                let sine = angle.sin();
                let point = Point::new(
                    center_x + radius * cosine.signum() * cosine.abs().powf(power),
                    center_y + radius * sine.signum() * sine.abs().powf(power),
                );

                if first {
                    builder.move_to(point);
                    first = false;
                } else {
                    builder.line_to(point);
                }
            }
        }

        builder.close();
    })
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
}
