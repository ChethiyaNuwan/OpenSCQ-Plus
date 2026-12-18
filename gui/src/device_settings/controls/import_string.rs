use std::borrow::Cow;

use cosmic::{Element, widget};

pub fn import_string<'a, M>(
    name: Cow<'a, str>,
    text: Cow<'a, str>,
    on_input: impl Fn(String) -> M + 'static,
    on_submit: impl Fn(String) -> M + 'static,
) -> Element<'a, M>
where
    M: Clone + 'static,
{
    widget::column![
        widget::text::body(name),
        widget::text_input("", text)
            .on_input(on_input)
            .on_submit(on_submit),
    ]
    .spacing(8)
    .padding([4, 16])
    .into()
}
