mod animation;
mod config;
mod easing;
mod geometry;
mod instance;
mod opacity;
mod scene;
mod ui;

use std::error::Error;

use iced::{
    Alignment, Color, Element, Event, Fill, Length, Size, Subscription, Task, Theme,
    event, keyboard, window,
    widget::{column, container, mouse_area, opaque, row, space, stack},
};
use iced_layershell::{
    application as layer_application,
    reexport::{Anchor, KeyboardInteractivity, Layer},
    settings::{LayerShellSettings, Settings as LayerSettings, StartMode},
    to_layer_message,
};

use animation::AnimationClock;
use config::AppConfig;
use geometry::OverlayGeometry;
use scene::{Backdrop, SheetSurface, sheet_shadow_extents};
use ui::{DemoApp, ViewMode, app_content};

fn main() -> Result<(), Box<dyn Error>> {
    let _instance_guard = match instance::acquire()? {
        instance::AcquireResult::Primary(guard) => guard,
        instance::AcquireResult::AlreadyRunning => return Ok(()),
    };
    _instance_guard.install()?;

    let config = AppConfig::load_or_create().unwrap_or_else(|error| {
        eprintln!("Ali Glass: {error}. Using embedded defaults without overwriting the config file.");
        AppConfig::defaults()
    });

    let force_window = std::env::args().any(|arg| arg == "--windowed");
    if force_window || config.backend.mode == "window" {
        run_windowed(config)?;
        return Ok(());
    }

    match run_layer_shell(config.clone()) {
        Ok(()) => Ok(()),
        Err(layer_error) if config.backend.mode == "auto" && config.window_fallback.enabled => {
            eprintln!(
                "Ali Glass: layer-shell could not start ({layer_error}). Falling back to a normal window."
            );
            run_windowed(config)?;
            Ok(())
        }
        Err(layer_error) => Err(Box::new(layer_error)),
    }
}

fn run_layer_shell(config: AppConfig) -> Result<(), iced_layershell::Error> {
    let namespace = config.launcher.namespace.clone();
    let config_for_state = config.clone();
    let layer_settings = LayerShellSettings {
        anchor: configured_anchors(&config),
        layer: configured_layer(&config),
        size: Some((
            config.layer_shell.surface_width,
            config.layer_shell.surface_height,
        )),
        exclusive_zone: config.layer_shell.exclusive_zone,
        margin: (
            config.layer_shell.margin_top,
            config.layer_shell.margin_right,
            config.layer_shell.margin_bottom,
            config.layer_shell.margin_left,
        ),
        keyboard_interactivity: configured_keyboard_interactivity(&config),
        start_mode: configured_start_mode(&config),
        events_transparent: config.layer_shell.events_transparent,
        ..Default::default()
    };

    layer_application(
        move || Launcher::new(config_for_state.clone()),
        move || namespace.clone(),
        update,
        view,
    )
    .settings(LayerSettings {
        antialiasing: config.rendering.antialiasing,
        layer_settings,
        ..Default::default()
    })
    .subscription(subscription)
    .style(application_style)
    .run()
}

fn run_windowed(config: AppConfig) -> iced::Result {
    let antialiasing = config.rendering.antialiasing;
    let settings = &config.window_fallback;
    let window_settings = iced::window::Settings {
        size: Size::new(settings.initial_width as f32, settings.initial_height as f32),
        position: if settings.position == "centered" {
            window::Position::Centered
        } else {
            window::Position::Default
        },
        fullscreen: settings.fullscreen,
        decorations: settings.decorations,
        transparent: settings.transparent,
        resizable: settings.resizable,
        ..Default::default()
    };

    iced::application(
        move || Launcher::new(config.clone()),
        update,
        view,
    )
    .theme(|_: &Launcher| Theme::Dark)
    .style(application_style)
    .subscription(subscription)
    .antialiasing(antialiasing)
    .window(window_settings)
    .run()
}

fn configured_layer(config: &AppConfig) -> Layer {
    match config.layer_shell.layer.as_str() {
        "background" => Layer::Background,
        "bottom" => Layer::Bottom,
        "top" => Layer::Top,
        _ => Layer::Overlay,
    }
}

fn configured_anchors(config: &AppConfig) -> Anchor {
    config
        .layer_shell
        .anchors
        .iter()
        .fold(Anchor::empty(), |mut anchors, anchor| {
            anchors |= match anchor.as_str() {
                "top" => Anchor::Top,
                "bottom" => Anchor::Bottom,
                "left" => Anchor::Left,
                "right" => Anchor::Right,
                _ => Anchor::empty(),
            };
            anchors
        })
}

fn configured_keyboard_interactivity(config: &AppConfig) -> KeyboardInteractivity {
    match config.layer_shell.keyboard_interactivity.as_str() {
        "none" => KeyboardInteractivity::None,
        "on_demand" => KeyboardInteractivity::OnDemand,
        _ => KeyboardInteractivity::Exclusive,
    }
}

fn configured_start_mode(config: &AppConfig) -> StartMode {
    match config.layer_shell.output.as_str() {
        "active" => StartMode::Active,
        "all" => StartMode::AllScreens,
        output => StartMode::TargetScreen(output.to_owned()),
    }
}

#[to_layer_message]
#[derive(Debug, Clone)]
enum Message {
    Frame(std::time::Instant),
    Resized(Size),
    QueryChanged(String),
    SetMode(ViewMode),
    Close,
    EscapePressed,
    ToggleRequested,
}

struct Launcher {
    clock: AnimationClock,
    screen_size: Size,
    query: String,
    view_mode: ViewMode,
    demo_apps: &'static [DemoApp],
    config: AppConfig,
}

impl Launcher {
    fn new(config: AppConfig) -> Self {
        let view_mode = ViewMode::from_name(&config.ui.default_view);
        let initial_size = Size::new(
            config.window_fallback.initial_width as f32,
            config.window_fallback.initial_height as f32,
        );
        Self {
            clock: AnimationClock::start(),
            // The compositor's first configure/resize event replaces this
            // configured fallback size with the active output's dimensions.
            screen_size: initial_size,
            query: String::new(),
            view_mode,
            demo_apps: ui::DEMO_APPS,
            config,
        }
    }

    fn animation_progress(&self) -> animation::AnimationProgress {
        self.clock.progress(&self.config.animation)
    }

    fn geometry(&self) -> OverlayGeometry {
        OverlayGeometry::calculate(
            self.screen_size,
            self.animation_progress(),
            &self.config.layout,
            &self.config.animation,
        )
    }
}

fn update(state: &mut Launcher, message: Message) -> Task<Message> {
    match message {
        Message::Frame(now) => state.clock.advance(now),
        Message::Resized(size) => {
            if size.width > 0.0 && size.height > 0.0 {
                state.screen_size = size;
            }
        }
        Message::QueryChanged(query) => state.query = query,
        Message::SetMode(mode) => state.view_mode = mode,
        Message::Close | Message::ToggleRequested => return iced::exit(),
        Message::EscapePressed if state.config.launcher.close_on_escape => {
            return iced::exit();
        }
        Message::EscapePressed => {}
        // The macro adds protocol-action variants. This launcher does not
        // issue runtime layer-shell changes, so incoming action messages are ignored.
        _ => {}
    }

    Task::none()
}

fn subscription(state: &Launcher) -> Subscription<Message> {
    let animation = if state.clock.is_running(&state.config.animation) {
        window::frames().map(Message::Frame)
    } else {
        Subscription::none()
    };

    // iced 0.14 exposes `listen_with` as a function-pointer callback. Keep
    // configuration-dependent behavior in `update`, not in this callback.
    let events = event::listen_with(map_event);
    let instance = instance::subscription().map(|()| Message::ToggleRequested);

    Subscription::batch([animation, events, instance])
}


fn map_event(
    event: Event,
    _status: event::Status,
    _window_id: window::Id,
) -> Option<Message> {
    match event {
        Event::Window(window::Event::Opened { size, .. })
        | Event::Window(window::Event::Resized(size)) => Some(Message::Resized(size)),
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Escape),
            ..
        }) => Some(Message::EscapePressed),
        _ => None,
    }
}

fn view(state: &Launcher) -> Element<'_, Message> {
    let geometry = state.geometry();
    let animation = state.animation_progress();

    let backdrop = iced::widget::canvas(Backdrop {
        animation,
        config: &state.config,
    })
    .width(Fill)
    .height(Fill);

    let click_to_close: Element<'_, Message> = if state.config.launcher.close_on_backdrop_click {
        mouse_area(
            container(space::Space::new().width(Fill).height(Fill))
                .width(Fill)
                .height(Fill),
        )
        .on_press(Message::Close)
        .into()
    } else {
        container(space::Space::new().width(Fill).height(Fill))
            .width(Fill)
            .height(Fill)
            .into()
    };

    let sheet = sheet_layer(state, geometry);

    stack![backdrop, click_to_close, sheet]
        .width(Fill)
        .height(Fill)
        .into()
}

fn sheet_layer(state: &Launcher, geometry: OverlayGeometry) -> Element<'_, Message> {
    let layout = &state.config.layout;
    let padding = iced::Padding {
        top: geometry.height * layout.padding_top,
        right: geometry.width * layout.padding_right,
        bottom: geometry.height * layout.padding_bottom,
        left: geometry.width * layout.padding_left,
    };

    let animation = state.animation_progress();
    // Descendants keep their normal alpha; the final GPU draw fades the group.
    let content = app_content(
        state.view_mode,
        &state.query,
        state.demo_apps,
        1.0,
        &state.config.ui,
        &state.config.colors,
    );

    let sheet_contents = container(content)
        .width(Length::Fixed(geometry.width))
        .height(Length::Fixed(geometry.height))
        .padding(padding)
        .style(container::transparent);

    let (shadow_side, shadow_top, shadow_bottom) =
        sheet_shadow_extents(&state.config.sheet);
    let group_width = geometry.width + shadow_side * 2.0;
    let group_height = geometry.height + shadow_top + shadow_bottom;

    let sheet_surface = iced::widget::canvas(SheetSurface {
        geometry: OverlayGeometry {
            width: geometry.width,
            height: geometry.height,
            left: shadow_side,
            top: shadow_top,
        },
        config: &state.config.sheet,
    })
    .width(Length::Fixed(group_width))
    .height(Length::Fixed(group_height));

    let content_layer = column![
        space::Space::new().height(Length::Fixed(shadow_top)),
        row![
            space::Space::new().width(Length::Fixed(shadow_side)),
            sheet_contents,
            space::horizontal(),
        ]
        .width(Fill)
        .height(Length::Fixed(geometry.height))
        .align_y(Alignment::Start),
        space::Space::new().height(Length::Fixed(shadow_bottom)),
    ]
    .width(Fill)
    .height(Fill);

    let opacity_mask: Element<'_, Message> = if animation.sheet_opacity < 1.0 {
        iced::widget::shader::Shader::new(opacity::SheetOpacityMask {
            opacity: animation.sheet_opacity,
        })
        .width(Fill)
        .height(Fill)
        .into()
    } else {
        space::Space::new().width(Fill).height(Fill).into()
    };

    // The surface, shadows, and widgets are drawn before one final group-opacity operation.
    // `opaque` captures pointer events; it does not change visual opacity.
    let sheet_group = stack![sheet_surface, opaque(content_layer), opacity_mask]
        .width(Length::Fixed(group_width))
        .height(Length::Fixed(group_height));

    let positioned_sheet = column![
        space::Space::new().height(Length::Fixed(geometry.top - shadow_top)),
        sheet_group,
        space::Space::new().height(Fill),
    ]
    .width(Fill)
    .height(Fill)
    .align_x(Alignment::Center);

    positioned_sheet.into()
}

fn application_style(_state: &Launcher, _theme: &Theme) -> iced::theme::Style {
    iced::theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: Color::from_rgb(0.94, 0.95, 0.98),
    }
}
