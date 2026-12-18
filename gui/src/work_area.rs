//! The part of the Windows screen the taskbar leaves free, so that the main window opens inside it

use cosmic::iced::{Point, Rectangle, Size};
use windows::Win32::{
    Foundation::RECT,
    UI::{
        HiDpi::GetDpiForSystem,
        WindowsAndMessaging::{
            SPI_GETWORKAREA, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
        },
    },
};

const MARGIN: f32 = 12.0;

/// In logical pixels, which is what window sizes are given in
fn work_area() -> Option<Rectangle> {
    let mut area = RECT::default();
    // SAFETY: SPI_GETWORKAREA writes a RECT, which outlives the call
    unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&raw mut area).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .inspect_err(|err| tracing::warn!("failed to get the work area: {err:?}"))
    .ok()?;
    // Windows scales both the same way, whether or not the process has been made aware of the DPI
    // SAFETY: takes nothing
    let scale = unsafe { GetDpiForSystem() } as f32 / 96.0;
    let logical = |pixels: i32| pixels as f32 / scale;
    Some(Rectangle::new(
        Point::new(logical(area.left), logical(area.top)),
        Size::new(
            logical(area.right - area.left),
            logical(area.bottom - area.top),
        ),
    ))
}

/// The wanted size, or less if there is no room for it
pub fn fit(wanted: Size) -> Size {
    work_area().map_or(wanted, |area| fit_in(area, wanted))
}

/// Where a window of the wanted size has to be to lie in the middle
pub fn centered(wanted: Size) -> Option<Point> {
    work_area().map(|area| centered_in(area, wanted))
}

fn fit_in(area: Rectangle, wanted: Size) -> Size {
    Size::new(
        wanted.width.min(area.width - 2.0 * MARGIN),
        wanted.height.min(area.height - 2.0 * MARGIN),
    )
}

fn centered_in(area: Rectangle, wanted: Size) -> Point {
    let size = fit_in(area, wanted);
    Point::new(
        area.x + (area.width - size.width) / 2.0,
        area.y + (area.height - size.height) / 2.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_stays_above_the_taskbar() {
        // 1920x1080 at 125%, with the taskbar at the bottom
        let area = Rectangle::new(Point::ORIGIN, Size::new(1536.0, 816.0));
        let wanted = Size::new(720.0, 860.0);
        let size = fit_in(area, wanted);
        assert_eq!(size, Size::new(720.0, 792.0));
        assert_eq!(centered_in(area, wanted), Point::new(408.0, 12.0));
    }

    #[test]
    fn window_keeps_its_size_where_there_is_room() {
        let area = Rectangle::new(Point::new(0.0, 48.0), Size::new(2560.0, 1392.0));
        let wanted = Size::new(720.0, 860.0);
        assert_eq!(fit_in(area, wanted), wanted);
        assert_eq!(centered_in(area, wanted), Point::new(920.0, 314.0));
    }
}
