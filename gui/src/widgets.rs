//! The controls of the Android app, drawn the same way

use std::f32::consts::{PI, TAU};

use cosmic::{
    Element,
    iced::{Background, Border, Color, Length, Point, Radians, Rectangle, Size, alignment, mouse},
    widget::{self, canvas},
};

use crate::{art::LightFrame, fl, stage};

/// The icons of the Android app
#[derive(Debug, Clone, Copy)]
pub enum Icon {
    Previous,
    PlayPause,
    Next,
    Bass,
    Bluetooth,
    Unlink,
    Power,
    Plus,
    Close,
    Playing,
}

impl Icon {
    fn svg(self) -> &'static [u8] {
        macro_rules! filled {
            ($view_box:literal, $path:literal) => {
                concat!(
                    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox=""##,
                    $view_box,
                    r##""><path fill="#fff" d=""##,
                    $path,
                    r##""/></svg>"##
                )
            };
        }
        macro_rules! stroked {
            ($content:literal) => {
                concat!(
                    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">"##,
                    $content,
                    "</svg>"
                )
            };
        }
        match self {
            Self::Previous => filled!("0 0 24 24", "M6,6h2v12H6zM9.5,12l8.5,6V6z"),
            // the computer doesn't say whether it is playing, so the button shows both
            Self::PlayPause => filled!("0 0 24 24", "M3,5v14l10,-7zM15,5h2.5v14H15zM19.5,5H22v14h-2.5z"),
            Self::Next => filled!("0 0 24 24", "M6,18l8.5,-6L6,6zM16,6v12h2V6z"),
            Self::Bass => stroked!(
                r##"<circle cx="12" cy="12" r="2.5" fill="#fff" stroke="none"/><circle cx="12" cy="12" r="5.5"/><path d="M4,6.5Q0.5,12 4,17.5M20,6.5Q23.5,12 20,17.5"/>"##
            ),
            Self::Bluetooth => stroked!(r##"<path d="M7,7.5l10,9L12,21V3l5,4.5l-10,9"/>"##),
            Self::Unlink => stroked!(
                r##"<path d="M9,7H7a5,5 0,0 0,0 10h2M15,7h2a5,5 0,0 1,2.5 9.3M8,12h3M4,4l16,16"/>"##
            ),
            Self::Power => stroked!(r##"<path d="M12,3v9M7,6.3a8,8 0,1 0,10 0"/>"##),
            Self::Plus => stroked!(r##"<path d="M12,5v14M5,12h14"/>"##),
            Self::Close => stroked!(r##"<path d="M6,6l12,12M18,6L6,18"/>"##),
            Self::Playing => stroked!(r##"<path d="M5,10v7M10,5v12M15,12v5M20,8v9"/>"##),
        }
        .as_bytes()
    }

    pub fn view<'a, M: 'a>(self, size: u16) -> Element<'a, M> {
        widget::icon::from_svg_bytes(self.svg())
            .symbolic(true)
            .icon()
            .size(size)
            .into()
    }
}

pub fn accent(theme: &cosmic::Theme) -> Color {
    theme.cosmic().accent_color().into()
}

fn mix(a: Color, b: Color, amount: f32) -> Color {
    let channel = |a: f32, b: f32| a + (b - a) * amount;
    Color::from_rgb(channel(a.r, b.r), channel(a.g, b.g), channel(a.b, b.b))
}

/// The fill of a tile or button: filled with the accent color, tinted by it, or neutral
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fill {
    Accent,
    Tonal,
    Raised,
}

impl Fill {
    fn colors(self, theme: &cosmic::Theme) -> (Color, Color) {
        match self {
            Self::Accent => (accent(theme), stage::INK),
            Self::Tonal => (mix(stage::RAISED, accent(theme), 0.22), Color::WHITE),
            Self::Raised => (stage::RAISED, Color::WHITE),
        }
    }
}

/// A button with any content, which lightens when it is pointed at
pub fn tile_button<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    fill: Fill,
    radius: f32,
    on_press: M,
) -> widget::Button<'a, M> {
    let style = move |theme: &cosmic::Theme, lighten: f32, focused: bool| {
        let (background, foreground) = fill.colors(theme);
        let mut style = widget::button::Style::new();
        style.background = Some(mix(background, Color::WHITE, lighten).into());
        style.border_radius = radius.into();
        style.text_color = Some(foreground);
        style.icon_color = Some(foreground);
        if focused {
            style.outline_width = 2.0;
            style.outline_color = Color::WHITE;
        }
        style
    };
    widget::button::custom(content)
        .padding(0)
        .class(cosmic::theme::Button::Custom {
            active: Box::new(move |focused, theme| style(theme, 0.0, focused)),
            disabled: Box::new(move |theme| style(theme, 0.0, false)),
            hovered: Box::new(move |focused, theme| style(theme, 0.08, focused)),
            pressed: Box::new(move |focused, theme| style(theme, 0.16, focused)),
        })
        .on_press(on_press)
}

pub fn round_button<'a, M: Clone + 'static>(
    icon: Icon,
    size: f32,
    icon_size: u16,
    fill: Fill,
    on_press: M,
) -> Element<'a, M> {
    tile_button(
        widget::container(icon.view(icon_size)).center(Length::Fixed(size)),
        fill,
        size,
        on_press,
    )
    .into()
}

/// An on or off setting as a large tile, filled when it is on
pub fn square_toggle<'a, M: Clone + 'static>(
    name: String,
    icon: Icon,
    checked: bool,
    on_press: M,
) -> Element<'a, M> {
    tile_button(
        widget::column![icon.view(28), widget::text::heading(name)]
            .spacing(20)
            .padding(16)
            .width(Length::Fill),
        if checked { Fill::Accent } else { Fill::Raised },
        22.0,
        on_press,
    )
    .width(Length::Fill)
    .into()
}

/// The height of a tile for a connected device, so that a free one next to it is as tall
const DEVICE_TILE_HEIGHT: f32 = 124.0;

/// A phone or computer that is connected, lit while its sound is playing
pub fn device_tile<'a, M: Clone + 'static>(
    name: String,
    is_playing: bool,
    on_disconnect: M,
) -> Element<'a, M> {
    let (icon, status, fill) = if is_playing {
        (Icon::Playing, fl!("playing"), Fill::Tonal)
    } else {
        (Icon::Bluetooth, fl!("connected"), Fill::Raised)
    };
    let icon = widget::container(icon.view(20))
        .center(Length::Fixed(40.0))
        .class(cosmic::style::Container::custom(move |theme| {
            let (background, foreground) = if is_playing {
                (accent(theme), stage::INK)
            } else {
                (mix(stage::RAISED, Color::WHITE, 0.1), Color::WHITE)
            };
            cosmic::iced::widget::container::Style {
                background: Some(background.into()),
                icon_color: Some(foreground),
                border: Border {
                    radius: 20.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }
        }));
    let status = widget::text::caption(status);
    let status = if is_playing {
        status.class(cosmic::theme::Text::Accent)
    } else {
        status
    };
    widget::container(
        widget::column![
            widget::row![
                icon,
                widget::space().width(Length::Fill),
                widget::tooltip(
                    round_button(Icon::Unlink, 36.0, 18, fill, on_disconnect),
                    widget::text::body(fl!("disconnect")),
                    widget::tooltip::Position::Top,
                ),
            ]
            .align_y(alignment::Vertical::Center),
            widget::space().height(Length::Fill),
            widget::text::heading(name).wrapping(cosmic::iced::widget::text::Wrapping::None),
            status,
        ]
        .spacing(2),
    )
    .padding(16)
    .width(Length::Fill)
    .height(Length::Fixed(DEVICE_TILE_HEIGHT))
    .clip(true)
    .class(cosmic::style::Container::custom(move |theme| {
        let (background, foreground) = fill.colors(theme);
        cosmic::iced::widget::container::Style {
            background: Some(background.into()),
            text_color: Some(foreground),
            icon_color: Some(foreground),
            border: Border {
                radius: 22.0.into(),
                width: 1.0,
                color: if is_playing {
                    accent(theme)
                } else {
                    background
                },
            },
            ..Default::default()
        }
    }))
    .into()
}

/// The place of a device that could still be connected
pub fn free_device_tile<'a, M: 'a>() -> Element<'a, M> {
    widget::container(widget::text::caption(fl!("free-connection")))
        .center_x(Length::Fill)
        .center_y(Length::Fixed(DEVICE_TILE_HEIGHT))
        .class(cosmic::style::Container::custom(|_| {
            cosmic::iced::widget::container::Style {
                text_color: Some(Color {
                    a: 0.6,
                    ..Color::WHITE
                }),
                border: Border {
                    radius: 22.0.into(),
                    width: 1.0,
                    color: stage::RAISED,
                },
                ..Default::default()
            }
        }))
        .into()
}

/// A device that is remembered but not connected. It can't be connected without a message for it.
pub fn saved_device_row<'a, M: Clone + 'static>(
    name: String,
    on_connect: Option<M>,
    on_forget: M,
) -> Element<'a, M> {
    widget::container(
        widget::row![
            widget::text::body(name)
                .wrapping(cosmic::iced::widget::text::Wrapping::None)
                .width(Length::Fill),
            widget::button::text(fl!("connect")).on_press_maybe(on_connect),
            widget::tooltip(
                round_button(Icon::Close, 32.0, 14, Fill::Raised, on_forget),
                widget::text::body(fl!("remove")),
                widget::tooltip::Position::Top,
            ),
        ]
        .spacing(8)
        .align_y(alignment::Vertical::Center),
    )
    .padding([8, 8, 8, 16])
    .width(Length::Fill)
    .class(pill(stage::RAISED, 16.0))
    .into()
}

fn pill(background: Color, radius: f32) -> cosmic::theme::Container<'static> {
    cosmic::style::Container::custom(move |_| cosmic::iced::widget::container::Style {
        background: Some(background.into()),
        text_color: Some(Color::WHITE),
        icon_color: Some(Color::WHITE),
        border: Border {
            radius: radius.into(),
            ..Default::default()
        },
        ..Default::default()
    })
}

fn bar<'a, M: 'a>(width: f32, color: Color) -> widget::Container<'a, M, cosmic::Theme> {
    widget::container(widget::space())
        .width(Length::Fixed(width))
        .height(Length::Fixed(12.0))
        .class(pill(color, 3.0))
}

/// The battery as a small bar that fills, with its level written next to it
pub fn battery_pill<'a, M: 'a>(label: String, percent: u8, charging: bool) -> Element<'a, M> {
    let color = if !charging && percent <= 20 {
        Color::from_rgb8(0xFF, 0x8A, 0x80)
    } else {
        Color::from_rgb8(0x7C, 0xF0, 0xA8)
    };
    let gauge = widget::container(bar(26.0 * f32::from(percent) / 100.0, color))
        .width(Length::Fixed(26.0))
        .class(pill(
            Color {
                a: 0.2,
                ..Color::WHITE
            },
            3.0,
        ));
    let label = if charging {
        format!("⚡ {label}")
    } else {
        label
    };
    widget::container(
        widget::row![gauge, widget::text::heading(label)]
            .spacing(8)
            .align_y(alignment::Vertical::Center),
    )
    .padding([8, 14])
    .class(pill(
        Color {
            a: 0.1,
            ..Color::WHITE
        },
        40.0,
    ))
    .into()
}

#[derive(Debug, Clone, Copy)]
pub enum SliderIcon {
    Volume,
    Brightness,
}

/// A thick bar that is dragged, with its name and level written inside
struct FillSlider<M> {
    name: String,
    icon: SliderIcon,
    start: i32,
    end: i32,
    step: i32,
    value: i32,
    on_change: Box<dyn Fn(i32) -> M>,
}

pub fn fill_slider<'a, M: 'a>(
    name: String,
    icon: SliderIcon,
    range: std::ops::RangeInclusive<i32>,
    step: i32,
    value: i32,
    on_change: impl Fn(i32) -> M + 'static,
) -> Element<'a, M> {
    canvas::Canvas::new(FillSlider {
        name,
        icon,
        start: *range.start(),
        end: *range.end(),
        step: step.max(1),
        value,
        on_change: Box::new(on_change),
    })
    .width(Length::Fill)
    .height(Length::Fixed(64.0))
    .into()
}

impl<M> FillSlider<M> {
    fn fraction(&self) -> f32 {
        (self.value - self.start) as f32 / (self.end - self.start).max(1) as f32
    }

    fn value_at(&self, fraction: f32) -> i32 {
        let steps = (fraction.clamp(0.0, 1.0) * (self.end - self.start) as f32 / self.step as f32)
            .round() as i32;
        (self.start + steps * self.step).min(self.end)
    }

    fn contents(
        &self,
        frame: &mut canvas::Frame<cosmic::Renderer>,
        size: Size,
        background: Color,
        foreground: Color,
    ) {
        frame.fill(
            &canvas::Path::rounded_rectangle(Point::ORIGIN, size, 20.0.into()),
            background,
        );
        let center = Point::new(30.0, size.height / 2.0);
        let stroke = canvas::Stroke::default()
            .with_color(foreground)
            .with_width(2.0)
            .with_line_cap(canvas::LineCap::Round);
        let at = |x: f32, y: f32| Point::new(center.x + x, center.y + y);
        match self.icon {
            SliderIcon::Volume => {
                let speaker = canvas::Path::new(|path| {
                    path.move_to(at(-9.0, -4.0));
                    path.line_to(at(-4.0, -4.0));
                    path.line_to(at(2.0, -10.0));
                    path.line_to(at(2.0, 10.0));
                    path.line_to(at(-4.0, 4.0));
                    path.line_to(at(-9.0, 4.0));
                    path.close();
                });
                frame.stroke(&speaker, stroke);
                let wave = canvas::Path::new(|path| {
                    path.arc(canvas::path::Arc {
                        center: at(3.0, 0.0),
                        radius: 6.0,
                        start_angle: Radians(-PI / 3.0),
                        end_angle: Radians(PI / 3.0),
                    });
                });
                frame.stroke(&wave, stroke);
            }
            SliderIcon::Brightness => {
                frame.stroke(&canvas::Path::circle(center, 4.5), stroke);
                for ray in 0..8u8 {
                    let angle = f32::from(ray) / 8.0 * TAU;
                    let (x, y) = (angle.cos(), angle.sin());
                    frame.stroke(
                        &canvas::Path::line(at(x * 8.0, y * 8.0), at(x * 10.5, y * 10.5)),
                        stroke,
                    );
                }
            }
        }
        let text = |content: String, x: f32, size_px: f32, align_x| canvas::Text {
            content,
            position: Point::new(x, size.height / 2.0),
            color: foreground,
            size: size_px.into(),
            align_x,
            align_y: alignment::Vertical::Center,
            ..Default::default()
        };
        frame.fill_text(canvas::Text {
            font: cosmic::font::semibold(),
            ..text(
                self.name.clone(),
                54.0,
                16.0,
                cosmic::iced::widget::text::Alignment::Left,
            )
        });
        frame.fill_text(canvas::Text {
            font: cosmic::font::light(),
            ..text(
                format!("{:.0}%", self.fraction() * 100.0),
                size.width - 18.0,
                28.0,
                cosmic::iced::widget::text::Alignment::Right,
            )
        });
    }
}

impl<M> canvas::Program<M, cosmic::Theme, cosmic::Renderer> for FillSlider<M> {
    /// whether it is being dragged
    type State = bool;

    fn update(
        &self,
        dragging: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<M>> {
        let canvas::Event::Mouse(event) = event else {
            return None;
        };
        match event {
            mouse::Event::ButtonPressed(mouse::Button::Left) if cursor.is_over(bounds) => {
                *dragging = true;
            }
            mouse::Event::ButtonReleased(mouse::Button::Left) => {
                *dragging = false;
                return None;
            }
            mouse::Event::CursorMoved { .. } if *dragging => {}
            _ => return None,
        }
        let position = cursor.position()?;
        let value = self.value_at((position.x - bounds.x) / bounds.width);
        if value == self.value {
            Some(canvas::Action::capture())
        } else {
            Some(canvas::Action::publish((self.on_change)(value)).and_capture())
        }
    }

    fn mouse_interaction(
        &self,
        _dragging: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor.is_over(bounds) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        _dragging: &Self::State,
        renderer: &cosmic::Renderer,
        theme: &cosmic::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry<cosmic::Renderer>> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let size = bounds.size();
        let split = size.width * self.fraction();
        // Drawn in two halves that don't overlap, so that the writing can be read on both sides
        if split > 0.0 {
            frame.with_clip(
                Rectangle::new(Point::ORIGIN, Size::new(split, size.height)),
                |frame| self.contents(frame, size, accent(theme), stage::INK),
            );
        }
        if split < size.width {
            frame.with_clip(
                Rectangle::new(
                    Point::new(split, 0.0),
                    Size::new(size.width - split, size.height),
                ),
                |frame| self.contents(frame, size, stage::RAISED, Color::WHITE),
            );
        }
        vec![frame.into_geometry()]
    }
}

/// A ring showing the colors of a light effect and how it moves
struct EffectRing {
    colors: Vec<Color>,
    frame: LightFrame,
}

pub fn effect_ring<'a, M: 'a>(colors: Vec<Color>, frame: LightFrame) -> Element<'a, M> {
    canvas::Canvas::new(EffectRing { colors, frame })
        .width(Length::Fixed(40.0))
        .height(Length::Fixed(40.0))
        .into()
}

impl<M> canvas::Program<M, cosmic::Theme, cosmic::Renderer> for EffectRing {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &cosmic::Renderer,
        _theme: &cosmic::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry<cosmic::Renderer>> {
        const SEGMENTS: usize = 48;
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let mut colors = self.colors.clone();
        // a single color still needs a darker side to be seen turning
        if let [only] = colors.as_slice() {
            colors.push(mix(*only, stage::RAISED, 0.75));
        }
        if colors.is_empty() {
            return vec![frame.into_geometry()];
        }
        for segment in 0..SEGMENTS {
            let position = segment as f32 / SEGMENTS as f32 * colors.len() as f32;
            let color = mix(
                colors[position as usize % colors.len()],
                colors[(position as usize + 1) % colors.len()],
                position.fract(),
            );
            let start = self.frame.rotation + segment as f32 / SEGMENTS as f32 * TAU;
            let arc = canvas::Path::new(|path| {
                path.arc(canvas::path::Arc {
                    center: frame.center(),
                    radius: bounds.width / 2.0 - 3.0,
                    start_angle: Radians(start),
                    end_angle: Radians(start + TAU / SEGMENTS as f32 + 0.02),
                });
            });
            frame.stroke(
                &arc,
                canvas::Stroke::default()
                    .with_color(Color {
                        a: self.frame.level,
                        ..color
                    })
                    .with_width(6.0),
            );
        }
        vec![frame.into_geometry()]
    }
}

/// A card lit from the top, for the connected device
pub fn lit_card(theme: &cosmic::Theme) -> cosmic::iced::widget::container::Style {
    let accent = accent(theme);
    let gradient = cosmic::iced::gradient::Linear::new(cosmic::iced::Degrees(180.0))
        .add_stop(0.0, mix(stage::PANEL, accent, 0.22))
        .add_stop(1.0, stage::PANEL);
    cosmic::iced::widget::container::Style {
        background: Some(Background::Gradient(gradient.into())),
        border: Border {
            radius: 28.0.into(),
            width: 1.0,
            color: mix(stage::PANEL, accent, 0.45),
        },
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slider_positions_snap_to_steps_within_the_range() {
        let slider = FillSlider::<()> {
            name: String::new(),
            icon: SliderIcon::Volume,
            start: 10,
            end: 20,
            step: 5,
            value: 15,
            on_change: Box::new(|_| ()),
        };
        assert_eq!(slider.fraction(), 0.5);
        assert_eq!(slider.value_at(-1.0), 10);
        assert_eq!(slider.value_at(0.6), 15);
        assert_eq!(slider.value_at(2.0), 20);
    }
}
