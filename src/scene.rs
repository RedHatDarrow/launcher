use iced::{Color, Point, Rectangle, Theme};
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

        if self.config.background.covers_output {
            let backdrop = Path::rectangle(Point::ORIGIN, bounds.size());
            let color = config::color(&self.config.background.color);
            frame.fill(
                &backdrop,
                Color::from_rgba(
                    color.r,
                    color.g,
                    color.b,
                    self.config.background.opacity * self.animation.backdrop,
                ),
            );
        }

        let geometry = OverlayGeometry::calculate(
            bounds.size(),
            self.animation,
            &self.config.layout,
            &self.config.animation,
        );

        draw_sheet(
            &mut frame,
            geometry,
            self.animation.sheet,
            &self.config.sheet,
        );

        vec![frame.into_geometry()]
    }
}

fn draw_sheet(
    frame: &mut Frame,
    geometry: OverlayGeometry,
    progress: f32,
    style: &SheetConfig,
) {
    let opacity_progress = progress.clamp(0.0, 1.0);
    if opacity_progress <= 0.0 {
        return;
    }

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
                    style.shadow.opacity_per_layer * opacity_progress,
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
            style.opacity * opacity_progress,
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
                style.border_opacity * opacity_progress,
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
                    highlight.opacity * opacity_progress,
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
