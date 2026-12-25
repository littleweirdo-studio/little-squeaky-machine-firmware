use super::*;
use crate::display_diff::Screen;
use embedded_graphics::image::GetPixel;

#[test]
fn tilt_axis_bars_reflect_readings_and_show_unavailable_axes() {
    let mut display = Screen::new();
    draw_tilt_axes(&mut display, [Some(0), Some(127)]).unwrap();
    assert_eq!(display.pixel(Point::new(30, 54)), Some(BinaryColor::Off));
    assert_eq!(display.pixel(Point::new(90, 54)), Some(BinaryColor::On));

    let mut reversed = Screen::new();
    draw_tilt_axes(&mut reversed, [Some(127), Some(0)]).unwrap();
    assert_eq!(reversed.pixel(Point::new(30, 54)), Some(BinaryColor::On));
    assert_eq!(reversed.pixel(Point::new(90, 54)), Some(BinaryColor::Off));

    let mut empty = Screen::new();
    draw_tilt_axes(&mut empty, [Some(0), Some(0)]).unwrap();
    let mut unavailable = Screen::new();
    draw_tilt_axes(&mut unavailable, [None, None]).unwrap();
    for (start, end) in [(19, 60), (79, 120)] {
        assert!((start..end).any(|x| {
            (53..58).any(|y| {
                let point = Point::new(x, y);
                unavailable.pixel(point) != empty.pixel(point)
            })
        }));
    }
}
