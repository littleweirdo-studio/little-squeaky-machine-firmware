use super::*;
use embedded_graphics::mock_display::MockDisplay;

#[test]
fn tilt_axis_bars_reflect_readings_and_show_unavailable_axes() {
    let mut display = MockDisplay::new();
    display.set_allow_out_of_bounds_drawing(true);
    draw_tilt_axes(&mut display, [Some(0), Some(127)]).unwrap();
    assert_eq!(display.get_pixel(Point::new(30, 49)), None);
    assert_eq!(display.get_pixel(Point::new(30, 58)), Some(BinaryColor::On));

    let mut unavailable = MockDisplay::new();
    unavailable.set_allow_out_of_bounds_drawing(true);
    draw_tilt_axes(&mut unavailable, [None, None]).unwrap();
    assert_ne!(display, unavailable);
}
