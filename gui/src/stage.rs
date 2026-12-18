//! The look of the app, matching the Android app: a dark room, where the only color is the light of
//! the device

use std::sync::Arc;

use cosmic::{
    Element,
    cosmic_theme::{
        ThemeBuilder,
        palette::{Srgb, Srgba},
    },
    iced::{Border, Color, Length},
    widget,
};

pub const APP_NAME: &str = "OpenSCQ+";

pub const INK: Color = Color::from_rgb8(0x0B, 0x0C, 0x10);
pub const PANEL: Color = Color::from_rgb8(0x15, 0x17, 0x1D);
pub const RAISED: Color = Color::from_rgb8(0x22, 0x25, 0x2E);
pub const AMBER: Color = Color::from_rgb8(0xFF, 0xB2, 0x5B);

pub fn theme(accent: Color) -> cosmic::Theme {
    let srgba = |color: Color| Srgba::new(color.r, color.g, color.b, color.a);
    let theme = ThemeBuilder::dark()
        .bg_color(srgba(INK))
        .primary_container_bg(srgba(PANEL))
        .accent(Srgb::new(accent.r, accent.g, accent.b))
        .build();
    cosmic::Theme::custom(Arc::new(theme))
}

/// Lightens a color until it can be read on the dark background
pub fn readable_accent(color: Color) -> Color {
    let mut result = color;
    let mut amount: f32 = 0.0;
    while result.relative_luminance() < 0.3 && amount < 1.0 {
        amount += 0.05;
        let mix = |channel: f32| channel + (1.0 - channel) * amount.min(1.0);
        result = Color::from_rgb(mix(color.r), mix(color.g), mix(color.b));
    }
    result
}

/// A rounded panel
pub fn panel<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
) -> widget::Container<'a, M, cosmic::Theme> {
    widget::container(content)
        .padding(16)
        .width(Length::Fill)
        .class(cosmic::style::Container::custom(|_| {
            cosmic::iced::widget::container::Style {
                background: Some(PANEL.into()),
                border: Border {
                    radius: 20.0.into(),
                    width: 1.0,
                    color: RAISED,
                },
                ..Default::default()
            }
        }))
}

/// A pill shaped button, filled with the accent color when it is the selected choice
pub fn chip<'a, M: Clone + 'static>(label: String, selected: bool, on_press: M) -> Element<'a, M> {
    let button = if selected {
        widget::button::suggested(label)
    } else {
        widget::button::standard(label)
    };
    button.on_press(on_press).into()
}
