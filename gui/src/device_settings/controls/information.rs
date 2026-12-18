use std::borrow::Cow;

use cosmic::{
    Element,
    iced::{Length, alignment, core::text::Wrapping},
    widget,
};

pub fn information<'a, M>(name: Cow<'a, str>, text: Cow<'a, str>, on_copy: M) -> Element<'a, M>
where
    M: Clone + 'static,
{
    // the name is above the value so that it is never squeezed out of sight
    widget::row![
        widget::column![
            widget::text::body(name),
            widget::text::caption(text).wrapping(Wrapping::WordOrGlyph),
        ]
        .spacing(4)
        .width(Length::Fill),
        widget::button::icon(widget::icon::from_name("edit-copy-symbolic")).on_press(on_copy),
    ]
    .align_y(alignment::Vertical::Center)
    .spacing(8)
    .padding([4, 16])
    .into()
}
