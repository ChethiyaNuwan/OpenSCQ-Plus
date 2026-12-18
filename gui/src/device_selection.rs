use std::sync::Arc;

use cosmic::{
    Apply, Element, Task,
    iced::{Length, alignment},
    widget,
};
use macaddr::MacAddr6;
use openscq30_i18n::Translate;
use openscq30_lib::{OpenSCQ30Session, settings::SettingId, storage::PairedDevice};

use crate::{
    art::{self, DeviceKind, LightFrame},
    device_settings::DeviceSettingsModel,
    fl, handle_soft_error, stage,
    utils::coalesce_result,
    widgets::{self, Fill, Icon},
};

/// The device that is still connected, and lit on the list
pub struct Connected<'a> {
    pub address: MacAddr6,
    pub model: &'a DeviceSettingsModel,
}

pub struct DeviceSelectionModel {
    paired_devices: Vec<PairedDevice>,
}

#[derive(Debug, Clone)]
pub enum Message {
    ConnectToDevice(usize),
    RemoveDevice(usize),
    AddDevice,
    Disconnect,
    PowerOff,
    SetPairedDevices(Vec<PairedDevice>),
    Warning(String),
}

pub enum Action {
    ConnectToDevice(PairedDevice),
    RemoveDevice(PairedDevice),
    AddDevice,
    Disconnect,
    PowerOff,
    None,
    Warning(String),
}

impl DeviceSelectionModel {
    pub fn new(session: Arc<OpenSCQ30Session>) -> (Self, Task<Message>) {
        let model = Self {
            paired_devices: Vec::new(),
        };
        (model, Self::refresh_paired_devices(session))
    }

    pub fn refresh_paired_devices(session: Arc<OpenSCQ30Session>) -> Task<Message> {
        Task::future(async move {
            Ok(Message::SetPairedDevices(
                session
                    .paired_devices()
                    .await
                    .map_err(handle_soft_error!())?,
            ))
        })
        .map(coalesce_result)
    }

    pub fn view<'a>(&'a self, connected: Option<Connected<'a>>) -> Element<'a, Message> {
        let devices: Element<'a, Message> = if self.paired_devices.is_empty() {
            stage::panel(
                widget::column![
                    art::device_art(
                        DeviceKind::Speaker,
                        Vec::new(),
                        LightFrame::default(),
                        150.0
                    ),
                    widget::text::body(fl!("no-devices")),
                ]
                .spacing(12)
                .align_x(alignment::Horizontal::Center),
            )
            .into()
        } else {
            widget::column(
                self.paired_devices
                    .iter()
                    .enumerate()
                    .map(|(index, device)| {
                        let model = connected
                            .as_ref()
                            .filter(|connected| connected.address == device.mac_address)
                            .map(|connected| connected.model);
                        Self::card(index, device, model)
                    })
                    .collect::<Vec<_>>(),
            )
            .spacing(16)
            .into()
        };

        let add = widget::tooltip(
            widgets::round_button(Icon::Plus, 64.0, 28, Fill::Tonal, Message::AddDevice),
            widget::text::body(fl!("add-device")),
            widget::tooltip::Position::Left,
        );

        widget::column![
            widget::scrollable(
                devices
                    .apply(widget::container)
                    .padding([0, 16, 16, 16])
                    .max_width(600)
                    .apply(widget::container)
                    .center_x(Length::Fill),
            )
            .height(Length::Fill),
            widget::container(add)
                .padding(16)
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Right),
        ]
        .into()
    }

    fn card<'a>(
        index: usize,
        device: &PairedDevice,
        connected: Option<&'a DeviceSettingsModel>,
    ) -> Element<'a, Message> {
        let button = |icon, message, name: String| -> Element<'a, Message> {
            widget::tooltip(
                widgets::round_button(icon, 40.0, 20, Fill::Raised, message),
                widget::text::body(name),
                widget::tooltip::Position::Bottom,
            )
            .into()
        };
        let mut buttons = widget::row![widget::space().width(Length::Fill)].spacing(8);
        if let Some(model) = connected {
            if model.can_power_off() {
                buttons = buttons.push(button(
                    Icon::Power,
                    Message::PowerOff,
                    SettingId::PowerOff.translate(),
                ));
            }
            buttons = buttons.push(button(Icon::Unlink, Message::Disconnect, fl!("disconnect")));
        } else {
            buttons = buttons.push(
                widget::button::icon(widget::icon::from_name("edit-delete-symbolic"))
                    .on_press(Message::RemoveDevice(index)),
            );
        }

        let mut column = widget::column![
            buttons,
            art::device_art(
                art::device_kind(device.model),
                connected.map_or_else(Vec::new, |model| vec![model.accent()]),
                LightFrame::default(),
                130.0
            ),
            widget::text::title3(device.model.translate()),
        ]
        .spacing(10)
        .align_x(alignment::Horizontal::Center);
        match connected {
            Some(model) => column = column.push(model.battery_pills()),
            None => {
                column = column.push(widget::text::body(if device.is_demo {
                    fl!("demo")
                } else {
                    fl!("click-to-connect")
                }));
            }
        }

        let card = widget::container(column)
            .padding(16)
            .width(Length::Fill)
            .class(cosmic::style::Container::custom(if connected.is_some() {
                widgets::lit_card
            } else {
                |_: &cosmic::Theme| cosmic::iced::widget::container::Style {
                    background: Some(stage::PANEL.into()),
                    border: cosmic::iced::Border {
                        radius: 28.0.into(),
                        ..Default::default()
                    },
                    ..Default::default()
                }
            }));
        cosmic::iced::widget::mouse_area(card)
            .on_press(Message::ConnectToDevice(index))
            .interaction(cosmic::iced::mouse::Interaction::Pointer)
            .into()
    }

    #[must_use]
    pub fn update(&mut self, message: Message) -> Action {
        match message {
            Message::ConnectToDevice(index) => {
                return Action::ConnectToDevice(self.paired_devices[index]);
            }
            Message::RemoveDevice(index) => {
                return Action::RemoveDevice(self.paired_devices[index]);
            }
            Message::AddDevice => return Action::AddDevice,
            Message::Disconnect => return Action::Disconnect,
            Message::PowerOff => return Action::PowerOff,
            Message::SetPairedDevices(paired_devices) => self.paired_devices = paired_devices,
            Message::Warning(message) => return Action::Warning(message),
        }
        Action::None
    }
}
