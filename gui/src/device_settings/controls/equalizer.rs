use cosmic::{
    Element,
    iced::{Length, alignment},
    widget,
};
use openscq30_lib::settings::Equalizer;

use crate::equalizer_line::EqualizerLine;

/// The curve of the current values with an upright slider under it for each band
pub fn equalizer<'a, M>(
    setting: &'a Equalizer,
    value: &'a [i16],
    on_change: impl Fn(u8, i16) -> M + 'static + Clone,
) -> Element<'a, M>
where
    M: Clone + 'static,
{
    let format_db = |value: i16| {
        let divisor = 10f64.powi(setting.fraction_digits.into());
        format!(
            "{:.*}",
            setting.fraction_digits.max(0) as usize,
            f64::from(value) / divisor
        )
    };
    let bands = setting
        .band_hz
        .iter()
        .copied()
        .enumerate()
        .map(|(i, hz)| {
            let band_value = value
                .get(i)
                .copied()
                .unwrap_or((setting.min + setting.max) / 2);
            let on_change = on_change.clone();
            widget::column![
                widget::text::caption(format_db(band_value)),
                widget::vertical_slider(setting.min..=setting.max, band_value, move |new_value| {
                    on_change(i as u8, new_value)
                })
                .height(160),
                widget::text::caption(if hz >= 1000 {
                    format!("{}k", f32::from(hz) / 1000.0)
                } else {
                    hz.to_string()
                }),
            ]
            .spacing(8)
            .align_x(alignment::Horizontal::Center)
            .width(Length::FillPortion(1))
            .into()
        })
        .collect::<Vec<_>>();
    widget::column![
        EqualizerLine::new(setting.min, setting.max, value.to_vec()).view(90.0),
        widget::row(bands).spacing(4),
    ]
    .spacing(12)
    .padding([8, 16])
    .into()
}
