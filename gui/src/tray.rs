//! The icon next to the Windows clock, and the small window it opens with the controls used most.
//! The close button of the main window leaves the app here.

use std::time::{Duration, Instant};

use cosmic::{
    Element,
    app::Task,
    iced::{Length, Point, Size, alignment, window},
    widget,
};
use tokio::sync::mpsc::UnboundedSender;
use tray_icon::{Icon, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::{
    app,
    device_settings::{self, DeviceSettingsModel},
    fl, stage,
};

const ICON_SIZE: u32 = 32;
const PANEL: Size = Size::new(360.0, 680.0);

#[derive(Debug, Clone, Copy)]
pub enum Message {
    Start,
    Opened(window::Id),
    Clicked,
    Unfocused(window::Id),
    CloseRequested(window::Id),
    /// the close button of the main window
    CloseMain,
    Open,
}

pub struct Tray {
    _icon: TrayIcon,
    panel: Option<window::Id>,
    /// clicking the icon takes focus from the panel, which closes it before the click arrives
    closed_at: Option<Instant>,
    main_hidden: bool,
}

impl Tray {
    /// Has to be called on the thread which runs the windows' event loop
    pub fn new(clicks: UnboundedSender<()>) -> anyhow::Result<Self> {
        let icon = Icon::from_rgba(
            include_bytes!("../resources/tray.rgba").to_vec(),
            ICON_SIZE,
            ICON_SIZE,
        )?;
        TrayIconEvent::set_event_handler(Some(move |event| {
            if let TrayIconEvent::Click {
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                _ = clicks.send(());
            }
        }));
        Ok(Self {
            _icon: TrayIconBuilder::new()
                .with_icon(icon)
                .with_tooltip(stage::APP_NAME)
                .build()?,
            panel: None,
            closed_at: None,
            main_hidden: false,
        })
    }

    pub fn is_panel(&self, id: window::Id) -> bool {
        self.panel == Some(id)
    }

    /// Whether anything of the app can be seen
    pub fn is_hidden(&self) -> bool {
        self.main_hidden && self.panel.is_none()
    }

    pub fn update(
        &mut self,
        message: Message,
        main_window: Option<window::Id>,
    ) -> Task<app::Message> {
        match message {
            Message::Start | Message::Opened(_) => Task::none(),
            Message::Clicked => {
                let just_closed = self
                    .closed_at
                    .is_some_and(|at| at.elapsed() < Duration::from_millis(300));
                if self.panel.is_some() {
                    self.close_panel()
                } else if just_closed {
                    Task::none()
                } else {
                    self.open_panel()
                }
            }
            Message::Unfocused(id) if self.is_panel(id) => self.close_panel(),
            Message::CloseRequested(id) if self.is_panel(id) => self.close_panel(),
            Message::CloseRequested(id) if Some(id) == main_window => {
                self.main_hidden = true;
                window::set_mode(id, window::Mode::Hidden)
            }
            Message::CloseMain => match main_window {
                Some(id) => {
                    self.main_hidden = true;
                    window::set_mode(id, window::Mode::Hidden)
                }
                None => Task::none(),
            },
            Message::Open => {
                let close = self.close_panel();
                let Some(id) = main_window else {
                    return close;
                };
                self.main_hidden = false;
                Task::batch([
                    close,
                    window::set_mode(id, window::Mode::Windowed),
                    window::gain_focus(id),
                ])
            }
            Message::Unfocused(_) | Message::CloseRequested(_) => Task::none(),
        }
    }

    fn open_panel(&mut self) -> Task<app::Message> {
        let settings = window::Settings {
            size: PANEL,
            // above the clock, where the taskbar is unless it has been moved
            position: window::Position::SpecificWith(|window, monitor| {
                Point::new(
                    monitor.width - window.width - 12.0,
                    monitor.height - window.height - 60.0,
                )
            }),
            decorations: false,
            resizable: false,
            level: window::Level::AlwaysOnTop,
            exit_on_close_request: false,
            ..Default::default()
        };
        #[cfg(windows)]
        let settings = {
            let mut settings = settings;
            settings.platform_specific.skip_taskbar = true;
            settings
        };
        let (id, open) = window::open(settings);
        self.panel = Some(id);
        open.then(move |_| window::gain_focus(id))
    }

    fn close_panel(&mut self) -> Task<app::Message> {
        let Some(id) = self.panel.take() else {
            return Task::none();
        };
        self.closed_at = Some(Instant::now());
        window::close(id)
    }
}

/// What the small window shows
pub fn panel(model: Option<&DeviceSettingsModel>) -> Element<'_, app::Message> {
    let controls = match model {
        Some(model) => model.view_quick_panel(),
        None => device_settings::view_quick_panel_without_device(),
    };
    let footer = widget::row![
        widget::button::suggested(fl!("open-app", name = stage::APP_NAME))
            .on_press(app::Message::Tray(Message::Open)),
        widget::space().width(Length::Fill),
        widget::button::standard(fl!("quit-app", name = stage::APP_NAME))
            .on_press(app::Message::Quit),
    ]
    .align_y(alignment::Vertical::Center)
    .padding(12);
    widget::container(widget::column![
        widget::scrollable(controls.map(app::Message::DeviceSettingsScreen)).height(Length::Fill),
        footer,
    ])
    .width(Length::Fill)
    .height(Length::Fill)
    .class(cosmic::style::Container::Background)
    .into()
}
