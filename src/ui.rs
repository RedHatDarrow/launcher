use iced::{
    Alignment, Background, Border, Color, Element, Fill, Length, Shadow, border,
    widget::{button, column, container, row, scrollable, space, text, text_input},
};

use crate::{
    Message,
    config::{
        self, CardsUiConfig, IconsUiConfig, ListUiConfig, ModeSwitchConfig, TextColors, UiConfig,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Icons,
    Cards,
    List,
}

impl ViewMode {
    pub fn from_name(value: &str) -> Self {
        match value {
            "cards" => Self::Cards,
            "list" => Self::List,
            _ => Self::Icons,
        }
    }

    fn label<'a>(self, settings: &'a ModeSwitchConfig) -> &'a str {
        match self {
            Self::Icons => &settings.label_icons,
            Self::Cards => &settings.label_cards,
            Self::List => &settings.label_list,
        }
    }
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
        Color::from_rgb(self.rgb[0], self.rgb[1], self.rgb[2])
    }
}

/// Visual placeholders only. Real .desktop discovery, icons and launching are
/// deliberately a separate next phase.
pub const DEMO_APPS: &[DemoApp] = &[
    DemoApp {
        name: "Browser",
        category: "Internet",
        glyph: "B",
        rgb: [0.18, 0.48, 0.86],
        description: "Web and browsing",
    },
    DemoApp {
        name: "Files",
        category: "System",
        glyph: "F",
        rgb: [0.82, 0.62, 0.22],
        description: "Manage your files",
    },
    DemoApp {
        name: "Terminal",
        category: "Development",
        glyph: ">_",
        rgb: [0.24, 0.30, 0.38],
        description: "Command line",
    },
    DemoApp {
        name: "Editor",
        category: "Development",
        glyph: "E",
        rgb: [0.18, 0.55, 0.72],
        description: "Code and text",
    },
    DemoApp {
        name: "Music",
        category: "Media",
        glyph: "M",
        rgb: [0.76, 0.28, 0.48],
        description: "Music library",
    },
    DemoApp {
        name: "Photos",
        category: "Graphics",
        glyph: "P",
        rgb: [0.45, 0.38, 0.82],
        description: "Image collection",
    },
    DemoApp {
        name: "Calendar",
        category: "Productivity",
        glyph: "31",
        rgb: [0.78, 0.31, 0.27],
        description: "Events and schedule",
    },
    DemoApp {
        name: "Settings",
        category: "System",
        glyph: "S",
        rgb: [0.38, 0.43, 0.50],
        description: "System preferences",
    },
    DemoApp {
        name: "Notes",
        category: "Productivity",
        glyph: "N",
        rgb: [0.73, 0.63, 0.28],
        description: "Quick notes",
    },
    DemoApp {
        name: "Messages",
        category: "Communication",
        glyph: "M",
        rgb: [0.22, 0.62, 0.42],
        description: "Chats and messages",
    },
    DemoApp {
        name: "Video",
        category: "Media",
        glyph: "▶",
        rgb: [0.30, 0.46, 0.72],
        description: "Video library",
    },
    DemoApp {
        name: "Archive",
        category: "Utilities",
        glyph: "A",
        rgb: [0.42, 0.46, 0.50],
        description: "Compressed files",
    },
];

pub fn app_header<'a>(
    mode: ViewMode,
    query: &'a str,
    opacity: f32,
    settings: &'a UiConfig,
    text_colors: &TextColors,
) -> Element<'a, Message> {
    let primary = config::color(&text_colors.text_primary);
    let secondary = config::color(&text_colors.text_secondary);

    let heading = row![
        column![
            text(settings.heading.as_str())
                .size(settings.heading_title_size)
                .color(fade(primary, opacity)),
            text(settings.subtitle.as_str())
                .size(settings.heading_subtitle_size)
                .color(fade(secondary, opacity)),
        ]
        .spacing(settings.heading_text_spacing),
        space::horizontal(),
        mode_switch(mode, opacity, &settings.mode_switch, primary),
    ]
    .align_y(Alignment::Center)
    .spacing(settings.heading_content_spacing);

    let search_settings = &settings.search;
    let search_background = config::color(&search_settings.background_color);
    let search_border = config::color(&search_settings.border_color);
    let selection = config::color(&search_settings.selection_color);
    let search = text_input(settings.search_placeholder.as_str(), query)
        .on_input(Message::QueryChanged)
        .padding([
            search_settings.padding_vertical,
            search_settings.padding_horizontal,
        ])
        .size(search_settings.font_size)
        .width(Fill)
        .style(move |_theme, _status| iced::widget::text_input::Style {
            background: Background::Color(Color::from_rgba(
                search_background.r,
                search_background.g,
                search_background.b,
                search_settings.background_opacity * opacity,
            )),
            border: Border {
                radius: border::Radius::from(search_settings.corner_radius),
                width: search_settings.border_width,
                color: Color::from_rgba(
                    search_border.r,
                    search_border.g,
                    search_border.b,
                    search_settings.border_opacity * opacity,
                ),
            },
            icon: fade(secondary, opacity),
            placeholder: fade(secondary, opacity),
            value: fade(primary, opacity),
            selection: Color::from_rgba(
                selection.r,
                selection.g,
                selection.b,
                search_settings.selection_opacity * opacity,
            ),
        });

    column![heading, search]
        .spacing(settings.section_spacing)
        .width(Fill)
        .into()
}

pub fn app_presentation<'a>(
    mode: ViewMode,
    query: &str,
    apps: &'static [DemoApp],
    opacity: f32,
    settings: &'a UiConfig,
    text_colors: &TextColors,
) -> Element<'a, Message> {
    let primary = config::color(&text_colors.text_primary);
    let secondary = config::color(&text_colors.text_secondary);
    let normalized_query = query.trim().to_lowercase();
    let filtered: Vec<DemoApp> = apps
        .iter()
        .filter(|app| {
            normalized_query.is_empty()
                || app.name.to_lowercase().contains(&normalized_query)
                || app.category.to_lowercase().contains(&normalized_query)
        })
        .copied()
        .collect();

    if filtered.is_empty() {
        container(
            text(settings.empty_state_text.as_str())
                .size(settings.empty_state_font_size)
                .color(fade(secondary, opacity)),
        )
        .center_x(Fill)
        .center_y(Fill)
        .width(Fill)
        .height(Fill)
        .into()
    } else {
        let items = match mode {
            ViewMode::Icons => icons_view(&filtered, opacity, &settings.icons, primary),
            ViewMode::Cards => cards_view(&filtered, opacity, &settings.cards, primary, secondary),
            ViewMode::List => list_view(&filtered, opacity, &settings.list, primary, secondary),
        };

        scrollable(items).height(Fill).into()
    }
}

fn mode_switch<'a>(
    active: ViewMode,
    opacity: f32,
    settings: &'a ModeSwitchConfig,
    text_primary: Color,
) -> Element<'a, Message> {
    let active_color = config::color(&settings.active_background_color);
    let inactive_color = config::color(&settings.inactive_background_color);
    let hover_color = config::color(&settings.hover_background_color);
    let border_color = config::color(&settings.border_color);
    let font_size = settings.font_size;
    let padding = [settings.padding_vertical, settings.padding_horizontal];
    let radius = settings.corner_radius;
    let active_opacity = settings.active_background_opacity;
    let inactive_opacity = settings.inactive_background_opacity;
    let hover_opacity = settings.hover_background_opacity;
    let border_opacity = settings.border_opacity;
    let border_width = settings.border_width;

    let mode_button = |mode: ViewMode| {
        button(
            text(mode.label(settings))
                .size(font_size)
                .color(fade(text_primary, opacity)),
        )
        .on_press(Message::SetMode(mode))
        .padding(padding)
        .style(move |_theme, status| {
            let (background, alpha) = if mode == active {
                (active_color, active_opacity)
            } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                (hover_color, hover_opacity)
            } else {
                (inactive_color, inactive_opacity)
            };

            button::Style {
                background: Some(Background::Color(Color::from_rgba(
                    background.r,
                    background.g,
                    background.b,
                    alpha * opacity,
                ))),
                text_color: fade(text_primary, opacity),
                border: Border {
                    radius: border::Radius::from(radius),
                    width: border_width,
                    color: Color::from_rgba(
                        border_color.r,
                        border_color.g,
                        border_color.b,
                        border_opacity * opacity,
                    ),
                },
                shadow: Shadow::default(),
                ..Default::default()
            }
        })
    };

    row![
        mode_button(ViewMode::Icons),
        mode_button(ViewMode::Cards),
        mode_button(ViewMode::List),
    ]
    .spacing(settings.gap)
    .into()
}

fn icons_view<'a>(
    apps: &[DemoApp],
    opacity: f32,
    settings: &'a IconsUiConfig,
    text_primary: Color,
) -> Element<'a, Message> {
    let rows: Vec<Element<'a, Message>> = apps
        .chunks(settings.columns.max(1))
        .map(|chunk| {
            let tiles: Vec<Element<'a, Message>> = chunk
                .iter()
                .map(|app| icon_tile(*app, opacity, settings, text_primary))
                .collect();
            row(tiles)
                .spacing(settings.column_spacing)
                .align_y(Alignment::Center)
                .into()
        })
        .collect();

    column(rows)
        .spacing(settings.row_spacing)
        .width(Fill)
        .into()
}

fn icon_tile<'a>(
    app: DemoApp,
    opacity: f32,
    settings: &'a IconsUiConfig,
    text_primary: Color,
) -> Element<'a, Message> {
    let color = fade(app.color(), opacity);
    let icon_border = config::color(&settings.icon_border_color);
    let icon = container(
        text(app.glyph)
            .size(settings.placeholder_glyph_size)
            .color(fade(Color::WHITE, opacity)),
    )
    .width(settings.icon_size)
    .height(settings.icon_size)
    .center_x(Fill)
    .center_y(Fill)
    .style(move |_theme| container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            radius: border::Radius::from(settings.icon_corner_radius),
            width: settings.icon_border_width,
            color: Color::from_rgba(
                icon_border.r,
                icon_border.g,
                icon_border.b,
                settings.icon_border_opacity * opacity,
            ),
        },
        shadow: Shadow::default(),
        ..Default::default()
    });

    column![
        icon,
        text(app.name)
            .size(settings.label_font_size)
            .color(fade(text_primary, opacity)),
    ]
    .align_x(Alignment::Center)
    .spacing(settings.icon_label_spacing)
    .width(Length::Fixed(settings.tile_width))
    .into()
}

fn cards_view<'a>(
    apps: &[DemoApp],
    opacity: f32,
    settings: &'a CardsUiConfig,
    text_primary: Color,
    text_secondary: Color,
) -> Element<'a, Message> {
    let rows: Vec<Element<'a, Message>> = apps
        .chunks(settings.columns.max(1))
        .map(|chunk| {
            let cards: Vec<Element<'a, Message>> = chunk
                .iter()
                .map(|app| app_card(*app, opacity, settings, text_primary, text_secondary))
                .collect();
            row(cards)
                .spacing(settings.column_spacing)
                .align_y(Alignment::Center)
                .into()
        })
        .collect();

    column(rows)
        .spacing(settings.row_spacing)
        .width(Fill)
        .into()
}

fn app_card<'a>(
    app: DemoApp,
    opacity: f32,
    settings: &'a CardsUiConfig,
    text_primary: Color,
    text_secondary: Color,
) -> Element<'a, Message> {
    let color = fade(app.color(), opacity);
    let icon = container(
        text(app.glyph)
            .size(settings.icon_size * settings.glyph_scale)
            .color(fade(Color::WHITE, opacity)),
    )
    .width(settings.icon_size)
    .height(settings.icon_size)
    .center_x(Fill)
    .center_y(Fill)
    .style(move |_theme| container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            radius: border::Radius::from(settings.icon_corner_radius),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        ..Default::default()
    });

    let card_color = config::color(&settings.surface_color);
    let card_border = config::color(&settings.border_color);
    container(
        row![
            icon,
            column![
                text(app.name)
                    .size(settings.title_font_size)
                    .color(fade(text_primary, opacity)),
                text(app.description)
                    .size(settings.description_font_size)
                    .color(fade(text_secondary, opacity)),
                text(app.category)
                    .size(settings.category_font_size)
                    .color(fade(text_secondary, opacity)),
            ]
            .spacing(settings.text_spacing),
        ]
        .spacing(settings.icon_text_spacing)
        .align_y(Alignment::Center),
    )
    .padding(settings.padding)
    .width(Length::Fixed(settings.width))
    .style(move |_theme| {
        panel_card_style(
            card_color,
            settings.surface_opacity,
            card_border,
            settings.border_opacity,
            settings.border_width,
            settings.surface_corner_radius,
            opacity,
        )
    })
    .into()
}

fn list_view<'a>(
    apps: &[DemoApp],
    opacity: f32,
    settings: &'a ListUiConfig,
    text_primary: Color,
    text_secondary: Color,
) -> Element<'a, Message> {
    let rows: Vec<Element<'a, Message>> = apps
        .iter()
        .map(|app| app_list_row(*app, opacity, settings, text_primary, text_secondary))
        .collect();
    column(rows)
        .spacing(settings.row_spacing)
        .width(Fill)
        .into()
}

fn app_list_row<'a>(
    app: DemoApp,
    opacity: f32,
    settings: &'a ListUiConfig,
    text_primary: Color,
    text_secondary: Color,
) -> Element<'a, Message> {
    let color = fade(app.color(), opacity);
    let icon = container(
        text(app.glyph)
            .size(settings.placeholder_glyph_size)
            .color(fade(Color::WHITE, opacity)),
    )
    .width(settings.icon_size)
    .height(settings.icon_size)
    .center_x(Fill)
    .center_y(Fill)
    .style(move |_theme| container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            radius: border::Radius::from(settings.icon_corner_radius),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
        ..Default::default()
    });

    let surface_color = config::color(&settings.surface_color);
    let border_color = config::color(&settings.border_color);
    container(
        row![
            icon,
            column![
                text(app.name)
                    .size(settings.title_font_size)
                    .color(fade(text_primary, opacity)),
                text(app.category)
                    .size(settings.category_font_size)
                    .color(fade(text_secondary, opacity)),
            ]
            .spacing(settings.text_spacing),
            space::horizontal(),
            text(settings.disclosure_glyph.as_str())
                .size(settings.disclosure_glyph_size)
                .color(fade(text_secondary, opacity)),
        ]
        .align_y(Alignment::Center)
        .spacing(settings.icon_text_spacing),
    )
    .padding([settings.padding_vertical, settings.padding_horizontal])
    .width(Fill)
    .style(move |_theme| {
        panel_card_style(
            surface_color,
            settings.surface_opacity,
            border_color,
            settings.border_opacity,
            settings.border_width,
            settings.surface_corner_radius,
            opacity,
        )
    })
    .into()
}

fn panel_card_style(
    surface_color: Color,
    surface_opacity: f32,
    border_color: Color,
    border_opacity: f32,
    border_width: f32,
    corner_radius: f32,
    animation_opacity: f32,
) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(
            surface_color.r,
            surface_color.g,
            surface_color.b,
            surface_opacity * animation_opacity,
        ))),
        border: Border {
            radius: border::Radius::from(corner_radius),
            width: border_width,
            color: Color::from_rgba(
                border_color.r,
                border_color.g,
                border_color.b,
                border_opacity * animation_opacity,
            ),
        },
        shadow: Shadow::default(),
        ..Default::default()
    }
}

fn fade(color: Color, opacity: f32) -> Color {
    Color::from_rgba(color.r, color.g, color.b, color.a * opacity.clamp(0.0, 1.0))
}
