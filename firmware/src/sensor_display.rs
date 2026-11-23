use embedded_graphics::{
    Drawable,
    mono_font::{MonoTextStyle, ascii::FONT_5X7},
    pixelcolor::BinaryColor,
    prelude::{DrawTarget, Point, Size},
    primitives::{PrimitiveStyle, Rectangle, StyledDrawable},
    text::Text,
};

pub(crate) fn draw_tilt_axes<D>(display: &mut D, readings: [Option<u8>; 2]) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let style = MonoTextStyle::new(&FONT_5X7, BinaryColor::On);
    for (index, reading) in readings.into_iter().enumerate() {
        let y = 47 + index as i32 * 9;
        Text::new(
            if index == 0 { "X" } else { "Y" },
            Point::new(8, y + 6),
            style,
        )
        .draw(display)?;
        Rectangle::new(Point::new(20, y), Size::new(100, 7))
            .draw_styled(&PrimitiveStyle::with_stroke(BinaryColor::On, 1), display)?;
        if let Some(value) = reading {
            let width = u32::from(value.min(127)) * 98 / 127;
            if width > 0 {
                Rectangle::new(Point::new(21, y + 1), Size::new(width, 5))
                    .draw_styled(&PrimitiveStyle::with_fill(BinaryColor::On), display)?;
            }
        } else {
            Text::new("--", Point::new(23, y + 6), style).draw(display)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../tests/unit/sensor_display_tests.rs"]
mod tests;
