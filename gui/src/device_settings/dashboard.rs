//! The first page of a device: the controls used most, picked only from what the device reports, so
//! that no model needs its own screen

use cosmic::{
    Apply, Element,
    iced::{Color, Length, alignment},
    widget,
};
use openscq30_i18n::Translate;
use openscq30_lib::settings::{self, CategoryId, SettingId};

use super::{
    DeviceSettingsModel, Message, Page, SettingDisplayKind, SettingUiState, SettingVariantUiState,
};
use crate::{
    art::{self, DeviceKind, LightFrame},
    equalizer_line::EqualizerLine,
    fl,
    media::MediaKey,
    stage,
    widgets::{self, Fill, Icon, SliderIcon},
};

struct Card {
    settings: &'static [SettingId],
    /// category that can be opened from this card for the rest of its settings
    category: CategoryId,
}

const CARDS: [Card; 4] = [
    Card {
        settings: &[
            SettingId::Volume,
            SettingId::AmbientSoundMode,
            SettingId::BassUp,
            SettingId::Auracast,
        ],
        category: CategoryId::SoundModes,
    },
    Card {
        settings: &[SettingId::PresetEqualizerProfile],
        category: CategoryId::Equalizer,
    },
    Card {
        settings: &[
            SettingId::LightsEnabled,
            SettingId::LightsBrightness,
            SettingId::LightsMode,
            SettingId::ButtonLight,
        ],
        category: CategoryId::Lights,
    },
    Card {
        settings: &[
            SettingId::DualConnections,
            SettingId::DualConnectionsDevices,
            SettingId::DualConnectionsPlayingDevice,
        ],
        category: CategoryId::DualConnections,
    },
];

/// No device connects to more at once
const MAX_CONNECTIONS: usize = 2;

const BATTERIES: [(SettingId, SettingId); 3] = [
    (SettingId::BatteryLevel, SettingId::IsCharging),
    (SettingId::BatteryLevelLeft, SettingId::IsChargingLeft),
    (SettingId::BatteryLevelRight, SettingId::IsChargingRight),
];

const LIGHT_COLORS: [SettingId; 6] = [
    SettingId::LightColor1,
    SettingId::LightColor2,
    SettingId::LightColor3,
    SettingId::LightColor4,
    SettingId::LightColor5,
    SettingId::LightColor6,
];

const PALETTE: [u32; 18] = [
    0xFF0000, 0xFF5A00, 0xFF9A00, 0xFFD000, 0xFFFF00, 0x9DFF00, 0x00FF00, 0x00FF9D, 0x00FFFF,
    0x00A2FF, 0x0048FF, 0x0000FF, 0x6A00FF, 0xB000FF, 0xFF00FF, 0xFF0090, 0xFF6E8A, 0xFFFFFF,
];

/// Settings changed or shown on the dashboard itself, so they are not repeated on category pages
pub(super) fn is_dashboard_control(setting_id: SettingId) -> bool {
    CARDS
        .iter()
        .flat_map(|card| card.settings)
        // the equalizer page keeps the preset next to its bands
        .filter(|id| **id != SettingId::PresetEqualizerProfile)
        .chain(LIGHT_COLORS.iter())
        .chain(
            BATTERIES
                .iter()
                .flat_map(|(level, charging)| [level, charging]),
        )
        // the play buttons replace the speaker's own play/pause
        .chain([
            &SettingId::CaseBatteryLevel,
            &SettingId::PowerOff,
            &SettingId::PlayPause,
        ])
        .any(|id| *id == setting_id)
}

/// Every setting the dashboard can show
pub(super) fn setting_ids() -> impl Iterator<Item = SettingId> {
    CARDS
        .iter()
        .flat_map(|card| card.settings.iter().copied())
        .chain(LIGHT_COLORS)
        .chain(
            BATTERIES
                .iter()
                .flat_map(|(level, charging)| [*level, *charging]),
        )
        .chain([SettingId::CaseBatteryLevel, SettingId::PowerOff])
}

/// Accepts either a percentage such as "80%" or a fraction such as "4/5"
fn battery_percent(text: &str) -> Option<u8> {
    let mut numbers = text
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|part| part.parse::<f32>().ok());
    let fraction = match (numbers.next()?, numbers.next()) {
        (value, Some(total)) if total > 0.0 => value / total,
        (value, _) => value / 100.0,
    };
    Some((fraction.clamp(0.0, 1.0) * 100.0).round() as u8)
}

/// The batteries in one line, for the menu bar
#[cfg(target_os = "macos")]
pub fn battery_summary(
    device: &(dyn openscq30_lib::device::OpenSCQ30Device + Send + Sync),
) -> Option<String> {
    let levels = BATTERIES
        .iter()
        .filter_map(|(level, _)| {
            let Some(settings::Setting::Information {
                translated_value, ..
            }) = device.setting(level)
            else {
                return None;
            };
            let side = match level {
                SettingId::BatteryLevelLeft => "L ",
                SettingId::BatteryLevelRight => "R ",
                _ => "",
            };
            Some(format!("{side}{}%", battery_percent(&translated_value)?))
        })
        .collect::<Vec<_>>()
        .join("  ");
    (!levels.is_empty()).then(|| fl!("battery", percent = levels.as_str()))
}

fn rgb(hex: u32) -> Color {
    let [_, red, green, blue] = hex.to_be_bytes();
    Color::from_rgb8(red, green, blue)
}

impl DeviceSettingsModel {
    fn state(&self, setting_id: SettingId) -> Option<&SettingVariantUiState> {
        self.settings
            .get(&setting_id)
            .map(|setting| &setting.variant_state)
    }

    fn effect(&self) -> &str {
        match self.state(SettingId::LightsMode) {
            Some(SettingVariantUiState::Select { value, .. }) => value,
            _ => "",
        }
    }

    fn lights_on(&self) -> bool {
        !matches!(
            self.state(SettingId::LightsEnabled),
            Some(SettingVariantUiState::Toggle { value: false })
        )
    }

    /// The colors the current effect uses
    fn light_colors(&self) -> Vec<(SettingId, Color)> {
        LIGHT_COLORS
            .iter()
            .filter_map(|id| match self.state(*id) {
                Some(SettingVariantUiState::ColorPicker {
                    color: [red, green, blue],
                    ..
                }) => Some((*id, Color::from_rgb8(*red, *green, *blue))),
                _ => None,
            })
            .collect()
    }

    fn glow(&self) -> Vec<Color> {
        if !self.lights_on() {
            Vec::new()
        } else if self.effect() == "Rainbow" {
            art::RAINBOW.to_vec()
        } else {
            self.light_colors()
                .into_iter()
                .map(|(_, color)| color)
                .collect()
        }
    }

    /// The color of the app follows the light. Rainbow has no single color, so it leaves it alone.
    pub fn accent(&self) -> Color {
        if !self.lights_on() || self.effect() == "Rainbow" {
            return stage::AMBER;
        }
        self.light_colors()
            .first()
            .map_or(stage::AMBER, |(_, color)| stage::readable_accent(*color))
    }

    pub fn can_power_off(&self) -> bool {
        self.device.setting(&SettingId::PowerOff).is_some()
    }

    /// Whether something on the screen is moving, so it has to be redrawn
    pub fn is_animating(&self) -> bool {
        self.is_on_dashboard() && self.lights_on() && self.state(SettingId::LightsMode).is_some()
    }

    pub fn model_name(&self) -> String {
        self.device.model().translate()
    }

    /// Levels of each battery, with whether it is charging and which side it is
    pub fn batteries(&self) -> Vec<(&'static str, u8, bool)> {
        BATTERIES
            .into_iter()
            .chain([(SettingId::CaseBatteryLevel, SettingId::CaseBatteryLevel)])
            .filter_map(|(level, charging)| {
                let Some(SettingVariantUiState::Information {
                    translated_value, ..
                }) = self.state(level)
                else {
                    return None;
                };
                let is_charging = matches!(
                    self.state(charging),
                    Some(SettingVariantUiState::Information { value, .. }) if value == "Yes"
                );
                let side = match level {
                    SettingId::BatteryLevelLeft => "L ",
                    SettingId::BatteryLevelRight => "R ",
                    SettingId::CaseBatteryLevel => "▣ ",
                    _ => "",
                };
                Some((side, battery_percent(translated_value)?, is_charging))
            })
            .collect()
    }

    pub fn battery_pills<'a, M: 'a>(&self) -> Element<'a, M> {
        let pills = self
            .batteries()
            .into_iter()
            .map(|(side, percent, charging)| {
                let level = format!("{percent}%");
                let label = if side.is_empty() {
                    fl!("battery", percent = level)
                } else {
                    format!("{side}{level}")
                };
                widgets::battery_pill(label, percent, charging)
            })
            .collect::<Vec<_>>();
        widget::row(pills).spacing(8).into()
    }

    pub(super) fn remember_effect_colors(&mut self) {
        let effect = self.effect().to_owned();
        let colors = self
            .light_colors()
            .into_iter()
            .map(|(_, color)| color)
            .collect::<Vec<_>>();
        if effect != "Rainbow" && !effect.is_empty() && !colors.is_empty() {
            self.effect_colors.insert(effect, colors);
        }
    }

    fn effect_colors(&self, effect: &str) -> Vec<Color> {
        if effect == "Rainbow" {
            art::RAINBOW.to_vec()
        } else {
            self.effect_colors
                .get(effect)
                .cloned()
                .unwrap_or_else(|| signature_colors(effect))
        }
    }

    fn seconds(&self) -> f32 {
        self.started.elapsed().as_secs_f32()
    }

    /// The controls of the small window next to the Windows clock. It has no other pages, so
    /// there is nothing here which would open one.
    #[cfg(windows)]
    pub fn view_quick_panel(&self) -> Element<'_, Message> {
        let mut column = widget::column![
            widget::text::title4(self.model_name()),
            self.battery_pills(),
        ]
        .spacing(12)
        .padding([16, 16, 4, 16])
        .width(Length::Fill)
        .align_x(alignment::Horizontal::Center);
        if self.state(SettingId::Volume).is_none() {
            column = column.push(card(media_controls()));
        }
        for dashboard_card in &CARDS {
            if matches!(
                dashboard_card.category,
                CategoryId::Equalizer | CategoryId::DualConnections
            ) {
                continue;
            }
            if let Some(view) = self.view_card(dashboard_card, false) {
                column = column.push(view);
            }
        }
        column.into()
    }

    pub(super) fn view_dashboard(&self) -> Element<'_, Message> {
        let mut column = widget::column![self.view_stage()].spacing(12);
        // Playback sits above the volume slider, or on its own for devices without one
        if self.state(SettingId::Volume).is_none() {
            column = column.push(card(media_controls()));
        }
        for dashboard_card in &CARDS {
            if let Some(view) = self.view_card(dashboard_card, true) {
                column = column.push(view);
            }
        }
        page(column)
    }

    /// The device itself, lit the way its lights are set
    fn view_stage(&self) -> Element<'_, Message> {
        let kind = art::device_kind(self.device.model());
        let frame = if self.is_animating() {
            art::light_frame(self.effect(), self.seconds())
        } else {
            LightFrame::default()
        };
        let height = if kind == DeviceKind::Speaker {
            220.0
        } else {
            190.0
        };
        widget::column![
            art::device_art(kind, self.glow(), frame, height),
            self.battery_pills(),
        ]
        .spacing(4)
        .width(Length::Fill)
        .align_x(alignment::Horizontal::Center)
        .into()
    }

    /// Whether a card on the dashboard stands for this category
    pub(super) fn has_card(&self, category: CategoryId) -> bool {
        CARDS.iter().any(|card| {
            card.category == category
                && card
                    .settings
                    .iter()
                    .any(|id| self.device.setting(id).is_some())
                && !self.page_settings(category).is_empty()
        })
    }

    /// Nothing is shown if the device has none of the card's settings
    fn view_card<'a>(
        &'a self,
        dashboard_card: &'a Card,
        opens_pages: bool,
    ) -> Option<Element<'a, Message>> {
        let present = dashboard_card
            .settings
            .iter()
            .filter_map(|id| self.settings.get(id).map(|state| (*id, state)))
            .collect::<Vec<_>>();
        if present.is_empty() {
            return None;
        }
        Some(match dashboard_card.category {
            CategoryId::Equalizer => self.view_equalizer_card(),
            CategoryId::Lights => self.view_lights_card(opens_pages),
            CategoryId::DualConnections => self.view_devices_card(),
            _ => self.view_controls_card(dashboard_card.category, &present, opens_pages),
        })
    }

    /// Volume, the play buttons and the switches of a device's sound
    fn view_controls_card<'a>(
        &'a self,
        category: CategoryId,
        present: &[(SettingId, &'a SettingUiState)],
        opens_pages: bool,
    ) -> Element<'a, Message> {
        let mut column = widget::column![].spacing(16);
        let mut tiles = Vec::new();
        for (setting_id, setting) in present {
            let setting_id = *setting_id;
            match &setting.variant_state {
                SettingVariantUiState::Toggle { value } => {
                    let icon = if setting_id == SettingId::BassUp {
                        Icon::Bass
                    } else {
                        Icon::Bluetooth
                    };
                    tiles.push(widgets::square_toggle(
                        setting.translated_name.clone(),
                        icon,
                        *value,
                        Message::SetSetting(setting_id, (!value).into()),
                    ));
                }
                SettingVariantUiState::I32Range {
                    setting: range,
                    value,
                } => {
                    if setting_id == SettingId::Volume {
                        column = column.push(media_controls());
                    }
                    column = column.push(widgets::fill_slider(
                        setting.translated_name.clone(),
                        SliderIcon::Volume,
                        range.range.clone(),
                        range.step,
                        *value,
                        move |value| Message::SetSetting(setting_id, value.into()),
                    ));
                }
                SettingVariantUiState::Select {
                    setting: select,
                    value,
                } => {
                    column = column.push(
                        widget::column![
                            widget::text::body(setting.translated_name.as_str()),
                            chips(setting_id, select, value),
                        ]
                        .spacing(8),
                    );
                }
                _ => column = column.push(self.setting_section(setting)),
            }
        }
        let mut tiles = tiles.into_iter();
        while let Some(first) = tiles.next() {
            let second = tiles
                .next()
                .unwrap_or_else(|| widget::space().width(Length::Fill).into());
            column = column.push(widget::row![first, second].spacing(12));
        }
        if opens_pages && !self.page_settings(category).is_empty() {
            column = column.push(link_row(category.translate(), Page::Category(category)));
        }
        card(column)
    }

    fn setting_section<'a>(&'a self, setting: &'a SettingUiState) -> Element<'a, Message> {
        let section = widget::settings::section();
        match self.view_setting(setting) {
            SettingDisplayKind::Single(element) => section.add(element),
            SettingDisplayKind::Vec(elements) => section.extend(elements),
            SettingDisplayKind::ListButton(button) => section.add(button),
            SettingDisplayKind::ListButtonVec(buttons) => section.extend(buttons),
        }
        .into()
    }

    /// Opens the equalizer when clicked anywhere
    fn view_equalizer_card(&self) -> Element<'_, Message> {
        let preset = match self.state(SettingId::PresetEqualizerProfile) {
            Some(SettingVariantUiState::PresetEqualizerProfileSelect {
                select,
                value: Some(value),
            }) => select
                .options
                .iter()
                .position(|option| option == value)
                .and_then(|i| select.localized_options.get(i).cloned()),
            _ => None,
        };
        let mut column = widget::column![
            widget::row![
                widget::text::heading(CategoryId::Equalizer.translate()).width(Length::Fill),
                widget::text::body(preset.unwrap_or_else(|| fl!("custom")))
                    .class(cosmic::theme::Text::Accent),
            ]
            .align_y(alignment::Vertical::Center)
        ]
        .spacing(16);
        if let Some(curve) = self.equalizer_curve() {
            column = column.push(curve);
        }
        cosmic::iced::widget::mouse_area(card(column))
            .on_press(Message::OpenPage(Page::Category(CategoryId::Equalizer)))
            .interaction(cosmic::iced::mouse::Interaction::Pointer)
            .into()
    }

    fn view_lights_card(&self, opens_pages: bool) -> Element<'_, Message> {
        let mut column = widget::column![].spacing(16);
        if let Some(SettingVariantUiState::Toggle { value }) = self.state(SettingId::LightsEnabled)
        {
            column = column.push(toggle_row(fl!("lights"), *value, |on| {
                Message::SetSetting(SettingId::LightsEnabled, on.into())
            }));
        }
        if let Some(SettingVariantUiState::I32Range { setting, value }) =
            self.state(SettingId::LightsBrightness)
        {
            column = column.push(widgets::fill_slider(
                fl!("brightness"),
                SliderIcon::Brightness,
                setting.range.clone(),
                setting.step,
                *value,
                |value| Message::SetSetting(SettingId::LightsBrightness, value.into()),
            ));
        }
        if let Some(SettingVariantUiState::Select { setting, value }) =
            self.state(SettingId::LightsMode)
        {
            column = column.push(self.view_effects(setting, value, opens_pages));
        }
        if let Some(button_light) = self.settings.get(&SettingId::ButtonLight)
            && let SettingVariantUiState::Toggle { value } = button_light.variant_state
        {
            column = column.push(toggle_row(
                button_light.translated_name.clone(),
                value,
                |on| Message::SetSetting(SettingId::ButtonLight, on.into()),
            ));
        }
        card(column)
    }

    /// Each effect is picked from a tile which shows how it moves
    fn view_effects<'a>(
        &'a self,
        setting: &'a settings::Select,
        selected: &str,
        opens_pages: bool,
    ) -> Element<'a, Message> {
        const PER_ROW: usize = 4;
        // holding an effect opens the page with its colors
        let has_colors = opens_pages && !self.light_colors().is_empty();
        let mut column = widget::column![]
            .spacing(8)
            .align_x(alignment::Horizontal::Center);
        if has_colors {
            column = column.push(widget::text::caption(fl!("hold-to-edit-colors")));
        }
        let tiles = setting
            .options
            .iter()
            .zip(&setting.localized_options)
            .map(|(option, label)| {
                let frame = art::light_frame(option, self.seconds());
                let is_selected = option == selected;
                let tile = widget::container(
                    widget::column![
                        widgets::effect_ring(self.effect_colors(option), frame),
                        widget::text::caption_heading(label.as_str()),
                    ]
                    .spacing(8)
                    .align_x(alignment::Horizontal::Center),
                )
                .padding([12, 0])
                .center_x(Length::Fill)
                .class(cosmic::style::Container::custom(move |theme| {
                    let background = if is_selected {
                        let accent = widgets::accent(theme);
                        Color { a: 0.28, ..accent }
                    } else {
                        stage::RAISED
                    };
                    cosmic::iced::widget::container::Style {
                        background: Some(background.into()),
                        border: cosmic::iced::Border {
                            radius: 20.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                }));
                let option = option.to_string();
                let mut area = cosmic::iced::widget::mouse_area(tile)
                    .interaction(cosmic::iced::mouse::Interaction::Pointer);
                area = if has_colors {
                    area.on_press(Message::PressEffect(option.clone()))
                        .on_release(Message::ReleaseEffect(option.clone()))
                        .on_right_press(Message::EditEffect(option))
                        .on_exit(Message::LeaveEffect)
                } else {
                    area.on_press(Message::SetSetting(
                        SettingId::LightsMode,
                        std::borrow::Cow::<str>::Owned(option).into(),
                    ))
                };
                area.into()
            })
            .collect::<Vec<Element<'a, Message>>>();
        let mut tiles = tiles.into_iter().peekable();
        while tiles.peek().is_some() {
            let mut row = tiles.by_ref().take(PER_ROW).collect::<Vec<_>>();
            row.resize_with(PER_ROW, || widget::space().width(Length::Fill).into());
            column = column.push(widget::row(row).spacing(8));
        }
        column.into()
    }

    /// The phones and computers the device is connected to, and those it remembers
    fn view_devices_card(&self) -> Element<'_, Message> {
        let is_enabled = match self.state(SettingId::DualConnections) {
            Some(SettingVariantUiState::Toggle { value }) => Some(*value),
            _ => None,
        };
        let mut column = widget::column![].spacing(16);
        if let Some(is_enabled) = is_enabled {
            column = column.push(
                widget::row![
                    widget::column![
                        widget::text::heading(SettingId::DualConnections.translate()),
                        widget::text::caption(fl!("dual-connections-help")),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    widget::toggler(is_enabled)
                        .on_toggle(|on| Message::SetSetting(SettingId::DualConnections, on.into())),
                ]
                .spacing(12)
                .align_y(alignment::Vertical::Center),
            );
        }
        if let Some(SettingVariantUiState::MultiSelectWithRemove {
            setting: select,
            values: connected,
        }) = self.state(SettingId::DualConnectionsDevices)
            && is_enabled != Some(false)
        {
            // the addresses tell apart devices with the same name
            let devices = select.options.iter().zip(&select.localized_options);
            let playing = match self.state(SettingId::DualConnectionsPlayingDevice) {
                Some(SettingVariantUiState::Information { value, .. }) => Some(value.as_str()),
                _ => None,
            };
            let mut slots = devices
                .clone()
                .filter(|(address, _)| connected.contains(address))
                .map(|(address, name)| {
                    let others = connected
                        .iter()
                        .filter(|other| *other != address)
                        .cloned()
                        .collect::<Vec<_>>();
                    widgets::device_tile(
                        name.clone(),
                        playing == Some(address.as_ref()),
                        Message::SetSetting(SettingId::DualConnectionsDevices, others.into()),
                    )
                })
                .collect::<Vec<_>>();
            let has_free_slot = slots.len() < MAX_CONNECTIONS;
            slots.resize_with(slots.len().max(MAX_CONNECTIONS), widgets::free_device_tile);
            column = column.push(widget::row(slots).spacing(12));

            let mut saved = devices
                .filter(|(address, _)| !connected.contains(address))
                .peekable();
            if saved.peek().is_some() {
                let mut list = widget::column![widget::text::caption(if has_free_slot {
                    fl!("saved-devices")
                } else {
                    fl!("saved-devices-full")
                }),]
                .spacing(8);
                for (address, name) in saved {
                    let connect = has_free_slot.then(|| {
                        let mut values = connected.clone();
                        values.push(address.clone());
                        Message::SetSetting(SettingId::DualConnectionsDevices, values.into())
                    });
                    list = list.push(widgets::saved_device_row(
                        name.clone(),
                        connect,
                        Message::AskForgetDevice(address.clone(), name.clone()),
                    ));
                }
                column = column.push(list);
            }
        }
        if !self.page_settings(CategoryId::DualConnections).is_empty() {
            column = column.push(link_row(
                CategoryId::DualConnections.translate(),
                Page::Category(CategoryId::DualConnections),
            ));
        }
        card(column)
    }

    fn equalizer_curve(&self) -> Option<Element<'_, Message>> {
        let (min, max, values) = self.equalizer.as_ref()?;
        Some(EqualizerLine::new(*min, *max, values.clone()).view(64.0))
    }

    pub(super) fn view_light_colors(&self) -> Element<'_, Message> {
        let title = match self.state(SettingId::LightsMode) {
            Some(SettingVariantUiState::Select { setting, value }) => setting
                .options
                .iter()
                .position(|option| option == value)
                .and_then(|i| setting.localized_options.get(i).cloned())
                .unwrap_or_default(),
            _ => String::new(),
        };
        let mut column = widget::column![widget::text::title3(title)].spacing(16);
        if !self.light_colors().is_empty() {
            column = column.push(self.view_colors());
        }
        page(widget::column![card(column)])
    }

    /// Pick one or several of the effect's colors, then a swatch to give them all that color
    fn view_colors(&self) -> Element<'_, Message> {
        let slots = self.light_colors();
        let selected = self.selected_colors(slots.len());
        let ring = art::color_ring(
            slots.iter().map(|(_, color)| *color).collect(),
            selected.clone(),
            Message::ToggleColorSlot,
        );

        let mut column = widget::column![ring]
            .spacing(14)
            .width(Length::Fill)
            .align_x(alignment::Horizontal::Center);
        if slots.len() > 1 {
            let numbered = slots
                .iter()
                .enumerate()
                .map(|(i, (_, color))| {
                    swatch(
                        *color,
                        selected.contains(&i),
                        Some(i + 1),
                        Message::ToggleColorSlot(i),
                    )
                })
                .collect();
            column = column
                .push(widget::flex_row(numbered).spacing(8))
                .push(widget::button::text(fl!("select-all")).on_press(Message::SelectAllColors));
        }
        let palette = PALETTE
            .iter()
            .map(|hex| {
                let color = rgb(*hex);
                let is_current = selected.iter().all(|i| slots[*i].1 == color);
                swatch(color, is_current, None, Message::SetColors(color))
            })
            .collect();
        column = column.push(widget::flex_row(palette).spacing(6));
        // any other hue can be picked from the slider, which sends only when it is released
        column = column.push(hue_bar()).push(
            widget::slider(0.0..=360.0, self.hue, Message::DragHue).on_release(Message::ReleaseHue),
        );
        column.into()
    }

    pub(super) fn selected_colors(&self, count: usize) -> Vec<usize> {
        // the number of colors differs between effects
        let selected = self
            .picked_colors
            .iter()
            .copied()
            .filter(|i| *i < count)
            .collect::<Vec<_>>();
        if selected.is_empty() && count > 0 {
            vec![0]
        } else {
            selected
        }
    }

    /// The settings to change when a color is picked, with their new values
    pub(super) fn color_changes(&self, color: Color) -> Vec<(SettingId, settings::Value)> {
        let slots = self.light_colors();
        let [red, green, blue, _] = color.into_rgba8();
        let hex = settings::color_to_hex([red, green, blue]);
        self.selected_colors(slots.len())
            .into_iter()
            .map(|i| {
                (
                    slots[i].0,
                    std::borrow::Cow::<str>::Owned(hex.clone()).into(),
                )
            })
            .collect()
    }
}

/// One column in the middle, like the screen of a phone
fn page(column: widget::Column<'_, Message, cosmic::Theme>) -> Element<'_, Message> {
    widget::scrollable(
        column
            .padding([0, 16, 16, 16])
            .max_width(600)
            .apply(widget::container)
            .center_x(Length::Fill),
    )
    .height(Length::Fill)
    .into()
}

fn card<'a>(content: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    stage::panel(content).padding(20).into()
}

fn toggle_row<'a>(
    name: impl Into<std::borrow::Cow<'a, str>> + 'a,
    value: bool,
    on_toggle: impl Fn(bool) -> Message + 'a,
) -> Element<'a, Message> {
    widget::row![
        widget::text::heading(name).width(Length::Fill),
        widget::toggler(value).on_toggle(on_toggle),
    ]
    .spacing(12)
    .align_y(alignment::Vertical::Center)
    .into()
}

fn link_row<'a>(name: String, target: Page) -> Element<'a, Message> {
    cosmic::iced::widget::mouse_area(
        widget::row![
            widget::text::body(name)
                .class(cosmic::theme::Text::Accent)
                .width(Length::Fill),
            widget::text::title4("›").class(cosmic::theme::Text::Accent),
        ]
        .align_y(alignment::Vertical::Center),
    )
    .on_press(Message::OpenPage(target))
    .interaction(cosmic::iced::mouse::Interaction::Pointer)
    .into()
}

fn media_controls<'a>() -> Element<'a, Message> {
    let button = |icon, size, icon_size, fill, message, name: String| {
        widget::tooltip(
            widgets::round_button(icon, size, icon_size, fill, message),
            widget::text::body(name),
            widget::tooltip::Position::Top,
        )
    };
    widget::row![
        button(
            Icon::Previous,
            56.0,
            24,
            Fill::Tonal,
            Message::Media(MediaKey::Previous),
            fl!("previous-track"),
        ),
        button(
            Icon::PlayPause,
            72.0,
            36,
            Fill::Accent,
            Message::PressPlay,
            fl!("play-pause"),
        ),
        button(
            Icon::Next,
            56.0,
            24,
            Fill::Tonal,
            Message::Media(MediaKey::Next),
            fl!("next-track"),
        ),
    ]
    .spacing(24)
    .align_y(alignment::Vertical::Center)
    .apply(widget::container)
    .center_x(Length::Fill)
    .into()
}

/// Playback works without a device
#[cfg(windows)]
pub fn view_quick_panel_without_device<'a>() -> Element<'a, Message> {
    widget::column![
        widget::text::title4(fl!("no-device-connected")),
        card(media_controls()),
    ]
    .spacing(12)
    .padding(16)
    .width(Length::Fill)
    .align_x(alignment::Horizontal::Center)
    .into()
}

/// What each effect is shown in until its own colors have been seen
fn signature_colors(effect: &str) -> Vec<Color> {
    match effect {
        "Flash" => vec![rgb(0xFFFFFF)],
        "Flame" => vec![rgb(0xFF3D00), rgb(0xFFC400)],
        "Lightning" => vec![rgb(0x7FB8FF), rgb(0xFFFFFF)],
        "Energy" => vec![rgb(0x00E676), rgb(0x00B0FF)],
        "Scan" => vec![rgb(0x00E5FF)],
        "Cyclone" => vec![rgb(0x7C4DFF), rgb(0x00E5FF)],
        "Bounce" => vec![rgb(0xFF4081), rgb(0xFFAB40)],
        _ => vec![stage::AMBER],
    }
}

/// Every hue from left to right, to show what the slider under it picks
fn hue_bar<'a>() -> Element<'a, Message> {
    widget::container(widget::space())
        .width(Length::Fill)
        .height(Length::Fixed(10.0))
        .class(cosmic::style::Container::custom(|_| {
            let gradient = (0..=6u8).fold(
                cosmic::iced::gradient::Linear::new(cosmic::iced::Degrees(90.0)),
                |gradient, i| {
                    let color = [0xFF0000, 0xFFFF00, 0x00FF00, 0x00FFFF, 0x0000FF, 0xFF00FF];
                    gradient.add_stop(f32::from(i) / 6.0, rgb(color[usize::from(i % 6)]))
                },
            );
            cosmic::iced::widget::container::Style {
                background: Some(gradient.into()),
                border: cosmic::iced::Border {
                    radius: 5.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        }))
        .into()
}

/// All of the choices at once, rather than hidden in a dropdown
fn chips<'a>(
    setting_id: SettingId,
    setting: &'a settings::Select,
    value: &str,
) -> Element<'a, Message> {
    let chips = setting
        .options
        .iter()
        .zip(&setting.localized_options)
        .map(|(option, label)| {
            stage::chip(
                label.clone(),
                option == value,
                Message::SetSetting(setting_id, option.clone().into()),
            )
        })
        .collect();
    widget::flex_row(chips).spacing(8).into()
}

fn swatch<'a>(
    color: Color,
    is_selected: bool,
    number: Option<usize>,
    on_press: Message,
) -> Element<'a, Message> {
    let size = if number.is_some() { 44.0 } else { 34.0 };
    let text_color = if color.relative_luminance() > 0.4 {
        Color::BLACK
    } else {
        Color::WHITE
    };
    let dot = widget::container(widget::text(
        number.map_or_else(String::new, |n| n.to_string()),
    ))
    .center(Length::Fixed(size - 10.0))
    .class(cosmic::style::Container::custom(move |_| {
        cosmic::iced::widget::container::Style {
            background: Some(color.into()),
            text_color: Some(text_color),
            border: cosmic::iced::Border {
                radius: size.into(),
                ..Default::default()
            },
            ..Default::default()
        }
    }));
    let ring =
        widget::container(dot)
            .center(Length::Fixed(size))
            .class(cosmic::style::Container::custom(move |_| {
                cosmic::iced::widget::container::Style {
                    border: cosmic::iced::Border {
                        radius: size.into(),
                        width: 2.0,
                        color: if is_selected {
                            Color::WHITE
                        } else {
                            Color::TRANSPARENT
                        },
                    },
                    ..Default::default()
                }
            }));
    cosmic::iced::widget::mouse_area(ring)
        .on_press(on_press)
        .interaction(cosmic::iced::mouse::Interaction::Pointer)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn battery_text_can_be_a_fraction_or_a_percentage() {
        assert_eq!(battery_percent("4/5"), Some(80));
        assert_eq!(battery_percent("80%"), Some(80));
        assert_eq!(battery_percent("unknown"), None);
    }

    #[test]
    fn dashboard_controls_are_not_repeated_on_category_pages() {
        assert!(is_dashboard_control(SettingId::Volume));
        assert!(is_dashboard_control(SettingId::LightColor6));
        assert!(is_dashboard_control(SettingId::PlayPause));
        assert!(!is_dashboard_control(SettingId::PresetEqualizerProfile));
        assert!(!is_dashboard_control(SettingId::VolumeAdjustments));
    }
}
