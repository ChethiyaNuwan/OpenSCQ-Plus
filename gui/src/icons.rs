use cosmic::widget::icon::Handle;

pub fn openscq30() -> Handle {
    cosmic::widget::icon::from_raster_bytes(include_bytes!("../resources/icon.png")).symbolic(false)
}
