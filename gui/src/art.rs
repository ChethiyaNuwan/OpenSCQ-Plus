//! Original artwork of generic devices and their lights, the same as in the Android app

use std::f32::consts::{PI, TAU};

use cosmic::{
    Element,
    iced::{Color, Length, Point, Radians, Rectangle, Size, mouse},
    widget::canvas,
};
use openscq30_lib::DeviceModel;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceKind {
    Speaker,
    Earbuds,
    Headphones,
}

pub fn device_kind(model: DeviceModel) -> DeviceKind {
    match <&'static str>::from(model) {
        "SoundcoreA3116" | "SoundcoreA3134" => DeviceKind::Speaker,
        "SoundcoreA3004"
        | "SoundcoreA3005"
        | "SoundcoreA3027"
        | "SoundcoreA3028"
        | "SoundcoreA3029"
        | "SoundcoreA3030"
        | "SoundcoreA3031"
        | "SoundcoreA3033"
        | "SoundcoreA3035"
        | "SoundcoreA3040"
        | "SoundcoreA3062"
        | "SoundcoreDevelopment" => DeviceKind::Headphones,
        _ => DeviceKind::Earbuds,
    }
}

pub const RAINBOW: [Color; 7] = [
    Color::from_rgb8(0xFF, 0x4D, 0x5E),
    Color::from_rgb8(0xFF, 0xB0, 0x2E),
    Color::from_rgb8(0xE8, 0xF0, 0x44),
    Color::from_rgb8(0x3D, 0xE0, 0x8A),
    Color::from_rgb8(0x38, 0xB6, 0xFF),
    Color::from_rgb8(0x8E, 0x6B, 0xFF),
    Color::from_rgb8(0xFF, 0x5C, 0xC8),
];

/// How a light effect looks at one moment: how bright it is and how far the ring has turned
#[derive(Clone, Copy, Debug)]
pub struct LightFrame {
    pub level: f32,
    /// in radians
    pub rotation: f32,
}

impl Default for LightFrame {
    fn default() -> Self {
        Self {
            level: 1.0,
            rotation: 0.0,
        }
    }
}

/// An impression of each of the device's light effects. Nothing flashes more than three times a
/// second, which can trigger seizures.
pub fn light_frame(effect: &str, seconds: f32) -> LightFrame {
    let wave = |hertz: f32| ((seconds * hertz * TAU).sin() + 1.0) / 2.0;
    let turning = |degrees_per_second: f32| (seconds * degrees_per_second % 360.0).to_radians();
    let level = |level| LightFrame {
        level,
        ..Default::default()
    };
    match effect {
        "Rainbow" => LightFrame {
            level: 1.0,
            rotation: turning(60.0),
        },
        "Cyclone" => LightFrame {
            level: 1.0,
            rotation: turning(240.0),
        },
        "Flash" => level(0.2 + 0.8 * wave(1.5)),
        "Flame" => level(0.6 + 0.25 * wave(1.3) + 0.15 * wave(2.9)),
        "Lightning" => {
            let phase = seconds % 2.4;
            level(if phase < 0.12 || (0.45..=0.55).contains(&phase) {
                1.0
            } else {
                0.25
            })
        }
        "Energy" => LightFrame {
            level: 0.35 + 0.65 * wave(0.6),
            rotation: turning(30.0),
        },
        "Scan" => LightFrame {
            level: 0.4 + 0.6 * wave(0.6),
            rotation: turning(120.0),
        },
        "Bounce" => level(0.2 + 0.8 * (seconds % 1.2 - 0.6).abs() / 0.6),
        _ => LightFrame::default(),
    }
}

const BODY: Color = Color::from_rgb8(0x3B, 0x3E, 0x48);
const BODY_DARK: Color = Color::from_rgb8(0x17, 0x18, 0x1D);
const DETAIL: Color = Color::from_rgb8(0x6B, 0x6F, 0x7A);

struct DeviceArt {
    kind: DeviceKind,
    /// colors of the device's lights, or empty if they are off or it has none
    glow: Vec<Color>,
    frame: LightFrame,
}

pub fn device_art<'a, M: 'a>(
    kind: DeviceKind,
    glow: Vec<Color>,
    frame: LightFrame,
    height: f32,
) -> Element<'a, M> {
    canvas::Canvas::new(DeviceArt { kind, glow, frame })
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .into()
}

/// Draws on a 200 by 120 grid scaled to fit
struct Painter<'a> {
    frame: &'a mut canvas::Frame<cosmic::Renderer>,
    art: &'a DeviceArt,
    unit: f32,
    origin: Point,
}

impl Painter<'_> {
    fn at(&self, x: f32, y: f32) -> Point {
        Point::new(self.origin.x + x * self.unit, self.origin.y + y * self.unit)
    }

    fn rounded(&mut self, x: f32, y: f32, width: f32, height: f32, radius: f32, color: Color) {
        let path = canvas::Path::rounded_rectangle(
            self.at(x, y),
            Size::new(width * self.unit, height * self.unit),
            (radius * self.unit).into(),
        );
        self.frame.fill(&path, color);
    }

    fn circle(&mut self, x: f32, y: f32, radius: f32, color: Color) {
        let path = canvas::Path::circle(self.at(x, y), radius * self.unit);
        self.frame.fill(&path, color);
    }

    fn arc(&mut self, center: Point, radius: f32, from: f32, to: f32, width: f32, color: Color) {
        let path = canvas::Path::new(|path| {
            path.arc(canvas::path::Arc {
                center,
                radius,
                start_angle: Radians(from),
                end_angle: Radians(to),
            });
        });
        self.frame.stroke(
            &path,
            canvas::Stroke::default()
                .with_color(color)
                .with_width(width),
        );
    }

    /// A ring colored like a sweep through all of the light colors
    fn ring(&mut self, x: f32, y: f32, radius: f32, width: f32, alpha: f32) {
        const SEGMENTS: usize = 60;
        let center = self.at(x, y);
        let mut colors = self.art.glow.clone();
        match colors.as_slice() {
            [] => colors = vec![DETAIL],
            // a single color still needs a darker side to be seen turning
            [only] => colors.push(Color { a: 0.35, ..*only }),
            _ => {}
        }
        for segment in 0..SEGMENTS {
            let position = segment as f32 / SEGMENTS as f32 * colors.len() as f32;
            let from = colors[position as usize % colors.len()];
            let to = colors[(position as usize + 1) % colors.len()];
            let t = position.fract();
            let mix = |a: f32, b: f32| a + (b - a) * t;
            let color = Color {
                r: mix(from.r, to.r),
                g: mix(from.g, to.g),
                b: mix(from.b, to.b),
                a: mix(from.a, to.a) * alpha,
            };
            let start = self.art.frame.rotation + segment as f32 / SEGMENTS as f32 * TAU;
            self.arc(
                center,
                radius * self.unit,
                start,
                start + TAU / SEGMENTS as f32 + 0.02,
                width * self.unit,
                color,
            );
        }
    }

    fn halo(&mut self, x: f32, y: f32, radius: f32) {
        let Some(color) = self.art.glow.first().copied() else {
            return;
        };
        const LAYERS: u8 = 10;
        for layer in 0..LAYERS {
            let color = Color {
                a: 0.045 * self.art.frame.level,
                ..color
            };
            self.circle(
                x,
                y,
                radius * (1.0 - f32::from(layer) / f32::from(LAYERS)),
                color,
            );
        }
    }

    fn speaker(&mut self) {
        self.halo(52.0, 68.0, 52.0);
        self.halo(148.0, 68.0, 52.0);
        // handle
        let handle = canvas::Path::rounded_rectangle(
            self.at(55.0, 12.0),
            Size::new(90.0 * self.unit, 40.0 * self.unit),
            (18.0 * self.unit).into(),
        );
        self.frame.stroke(
            &handle,
            canvas::Stroke::default()
                .with_color(BODY)
                .with_width(8.0 * self.unit),
        );
        self.rounded(14.0, 34.0, 172.0, 72.0, 26.0, BODY);
        for x in [52.0, 148.0] {
            self.circle(x, 70.0, 29.0, BODY_DARK);
            let level = self.art.frame.level;
            self.ring(x, 70.0, 26.0, 4.0, level);
            self.circle(x, 70.0, 17.0, BODY);
            self.circle(x, 70.0, 7.0, BODY_DARK);
        }
        for i in 0..3u8 {
            self.rounded(91.0, 58.0 + f32::from(i) * 11.0, 18.0, 4.0, 2.0, DETAIL);
        }
    }

    fn earbuds(&mut self) {
        for x in [62.0, 138.0] {
            self.rounded(x - 9.0, 56.0, 18.0, 52.0, 9.0, BODY);
            self.circle(x, 45.0, 29.0, BODY_DARK);
            self.circle(x, 45.0, 27.0, BODY);
            self.ring(x, 45.0, 15.0, 3.0, 1.0);
        }
    }

    fn headphones(&mut self) {
        let center = self.at(100.0, 69.0);
        self.arc(center, 52.0 * self.unit, PI, TAU, 11.0 * self.unit, BODY);
        for x in [36.0, 132.0] {
            self.rounded(x, 56.0, 32.0, 54.0, 15.0, BODY);
            self.ring(x + 16.0, 83.0, 9.0, 3.0, 1.0);
        }
    }
}

impl<Message> canvas::Program<Message, cosmic::Theme, cosmic::Renderer> for DeviceArt {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &cosmic::Renderer,
        _theme: &cosmic::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry<cosmic::Renderer>> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let unit = (bounds.width / 200.0).min(bounds.height / 120.0);
        let origin = Point::new(
            (bounds.width - 200.0 * unit) / 2.0,
            (bounds.height - 120.0 * unit) / 2.0,
        );
        let mut painter = Painter {
            frame: &mut frame,
            art: self,
            unit,
            origin,
        };
        match self.kind {
            DeviceKind::Speaker => painter.speaker(),
            DeviceKind::Earbuds => painter.earbuds(),
            DeviceKind::Headphones => painter.headphones(),
        }
        vec![frame.into_geometry()]
    }
}

/// Every color as a segment of a ring, like the lights around a speaker. Selected segments are
/// thicker, and clicking a segment calls `on_toggle` with its index.
struct ColorRing<M> {
    colors: Vec<Color>,
    selected: Vec<usize>,
    on_toggle: Box<dyn Fn(usize) -> M>,
}

pub fn color_ring<'a, M: 'a>(
    colors: Vec<Color>,
    selected: Vec<usize>,
    on_toggle: impl Fn(usize) -> M + 'static,
) -> Element<'a, M> {
    canvas::Canvas::new(ColorRing {
        colors,
        selected,
        on_toggle: Box::new(on_toggle),
    })
    .width(Length::Fixed(160.0))
    .height(Length::Fixed(160.0))
    .into()
}

impl<M> canvas::Program<M, cosmic::Theme, cosmic::Renderer> for ColorRing<M> {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<M>> {
        let canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event else {
            return None;
        };
        let position = cursor.position_in(bounds)?;
        let x = position.x - bounds.width / 2.0;
        let y = position.y - bounds.height / 2.0;
        let distance = x.hypot(y);
        if distance < bounds.width / 2.0 - 36.0 || distance > bounds.width / 2.0 {
            return None;
        }
        // angles are measured clockwise from the top
        let angle = x.atan2(-y).rem_euclid(TAU);
        let index = (angle / TAU * self.colors.len() as f32) as usize;
        Some(canvas::Action::publish((self.on_toggle)(
            index.min(self.colors.len().saturating_sub(1)),
        )))
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &cosmic::Renderer,
        _theme: &cosmic::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry<cosmic::Renderer>> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let sweep = TAU / self.colors.len() as f32;
        let gap = if self.colors.len() > 1 { 0.07 } else { 0.0 };
        for (index, color) in self.colors.iter().enumerate() {
            let start = -PI / 2.0 + index as f32 * sweep;
            let path = canvas::Path::new(|path| {
                path.arc(canvas::path::Arc {
                    center: frame.center(),
                    radius: bounds.width / 2.0 - 16.0,
                    start_angle: Radians(start + gap / 2.0),
                    end_angle: Radians(start + sweep - gap / 2.0),
                });
            });
            let width = if self.selected.contains(&index) {
                28.0
            } else {
                15.0
            };
            frame.stroke(
                &path,
                canvas::Stroke::default()
                    .with_color(*color)
                    .with_width(width),
            );
        }
        vec![frame.into_geometry()]
    }
}
