use cosmic::{
    Element,
    iced::{Color, Length, Point, Rectangle, mouse},
    widget::{self, canvas},
};

/// A smooth curve through the equalizer's bands
#[derive(Clone)]
pub struct EqualizerLine {
    min: i16,
    max: i16,
    values: Vec<i16>,
}

impl EqualizerLine {
    pub fn new(min: i16, max: i16, values: Vec<i16>) -> Self {
        Self { min, max, values }
    }

    pub fn view<'a, M: 'a>(self, height: f32) -> Element<'a, M> {
        widget::canvas(self)
            .width(Length::Fill)
            .height(Length::Fixed(height))
            .into()
    }

    fn points(&self, width: f32, height: f32, padding: f32) -> Vec<Point> {
        let range = f32::from(self.max - self.min);
        let last = self.values.len().saturating_sub(1).max(1) as f32;
        self.values
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let x = i as f32 / last * (width - padding * 2.0) + padding;
                let y =
                    (1.0 - f32::from(v - self.min) / range) * (height - padding * 2.0) + padding;
                Point::new(x, y)
            })
            .collect()
    }
}

/// Extends the path through all of the points with a Catmull-Rom spline
fn curve(path: &mut canvas::path::Builder, points: &[Point]) {
    let at = |i: usize| points[i.min(points.len() - 1)];
    for i in 0..points.len() - 1 {
        let (before, from, to, after) = (at(i.saturating_sub(1)), at(i), at(i + 1), at(i + 2));
        path.bezier_curve_to(
            Point::new(
                from.x + (to.x - before.x) / 6.0,
                from.y + (to.y - before.y) / 6.0,
            ),
            Point::new(
                to.x - (after.x - from.x) / 6.0,
                to.y - (after.y - from.y) / 6.0,
            ),
            to,
        );
    }
}

impl<Message> canvas::Program<Message, cosmic::Theme, cosmic::Renderer> for EqualizerLine {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &cosmic::Renderer,
        theme: &cosmic::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry<cosmic::Renderer>> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let points = self.points(bounds.width, bounds.height, 6.0);
        if points.len() < 2 {
            return vec![frame.into_geometry()];
        }
        let accent: Color = theme.cosmic().accent_color().into();
        let middle = bounds.height / 2.0;
        frame.stroke(
            &canvas::Path::line(Point::new(0.0, middle), Point::new(bounds.width, middle)),
            canvas::Stroke::default()
                .with_color(Color {
                    a: 0.15,
                    ..Color::WHITE
                })
                .with_width(1.0),
        );
        let area = canvas::Path::new(|path| {
            path.move_to(Point::new(points[0].x, bounds.height));
            path.line_to(points[0]);
            curve(path, &points);
            path.line_to(Point::new(points[points.len() - 1].x, bounds.height));
            path.close();
        });
        frame.fill(&area, Color { a: 0.18, ..accent });
        let line = canvas::Path::new(|path| {
            path.move_to(points[0]);
            curve(path, &points);
        });
        frame.stroke(
            &line,
            canvas::Stroke::default()
                .with_color(accent)
                .with_width(3.0)
                .with_line_cap(canvas::LineCap::Round),
        );
        vec![frame.into_geometry()]
    }
}
