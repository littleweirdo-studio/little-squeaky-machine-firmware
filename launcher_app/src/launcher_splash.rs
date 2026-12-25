use embedded_graphics::{
    Drawable,
    pixelcolor::BinaryColor,
    prelude::{DrawTarget, Point, Primitive, Size},
    primitives::{PrimitiveStyleBuilder, Rectangle},
};

pub fn draw_indicators<D>(display: &mut D, available: &[bool]) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    for (index, found) in available.iter().enumerate() {
        let style = PrimitiveStyleBuilder::new()
            .stroke_color(BinaryColor::On)
            .stroke_width(1)
            .fill_color(if *found {
                BinaryColor::On
            } else {
                BinaryColor::Off
            })
            .build();
        Rectangle::new(Point::new(108, 8 + index as i32 * 8), Size::new(5, 5))
            .into_styled(style)
            .draw(display)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display_diff::Screen;

    #[test]
    fn indicators_show_each_available_image() {
        let mut display = Screen::new();
        draw_indicators(&mut display, &[true, false, true, false, false, true]).unwrap();

        for (y, expected) in [
            (10, true),
            (18, false),
            (26, true),
            (34, false),
            (42, false),
            (50, true),
        ] {
            let pixel_is_on = display.data()[y * 16 + 110 / 8] & (0x80 >> (110 % 8)) != 0;
            assert_eq!(pixel_is_on, expected);
        }
    }
}
