use std::borrow::Cow;

use cosmic::{Element, iced::alignment, widget};
use openscq30_lib::settings;

pub fn i32_range<'a, M>(
    name: Cow<'a, str>,
    range: settings::Range<i32>,
    value: i32,
    on_change: impl Fn(i32) -> M + 'a,
) -> Element<'a, M>
where
    M: Clone + 'static,
{
    // the name is above the slider so that it is never squeezed out of sight
    widget::column![
        widget::text::body(name),
        widget::row![
            widget::text::body(value.to_string()).width(40),
            widget::slider(range.range, value, on_change).step(range.step),
        ]
        .align_y(alignment::Vertical::Center),
    ]
    .spacing(8)
    .padding([4, 16])
    .into()
}
