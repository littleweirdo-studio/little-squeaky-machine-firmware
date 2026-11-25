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
    for ((label, x), reading) in [("X", 8), ("Y", 68)].into_iter().zip(readings) {
        let y = 52;
        Text::new(label, Point::new(x, y + 6), style).draw(display)?;
        Rectangle::new(Point::new(x + 10, y), Size::new(43, 7))
            .draw_styled(&PrimitiveStyle::with_stroke(BinaryColor::On, 1), display)?;
        if let Some(value) = reading {
            let width = u32::from(value.min(127)) * 41 / 127;
            if width > 0 {
                Rectangle::new(Point::new(x + 11, y + 1), Size::new(width, 5))
                    .draw_styled(&PrimitiveStyle::with_fill(BinaryColor::On), display)?;
            }
        } else {
            Text::new("--", Point::new(x + 13, y + 6), style).draw(display)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../tests/unit/sensor_display_tests.rs"]
mod tests;
