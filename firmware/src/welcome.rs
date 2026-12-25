use embedded_graphics::{
    Drawable,
    mono_font::MonoTextStyle,
    pixelcolor::BinaryColor,
    prelude::{DrawTarget, Point, Size},
    primitives::{PrimitiveStyle, Rectangle, RoundedRectangle, StyledDrawable},
    text::Text,
};
use embedded_graphics_unicodefonts::MONO_6X10;
use little_weirdo_gui::{DrawItem, splash::Splash};

pub const WELCOME_SCREEN_SECONDS: u64 = 1;
const LOGO: &[u8; 512] = include_bytes!("data/logo.img");

pub fn draw_welcome<D>(display: &mut D, version: &str, id: &str) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    Splash::new(embedded_graphics::image::ImageRaw::new(LOGO, 64)).draw(display)?;
    let style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new(version, Point::new(8, 45), style).draw(display)?;
       Text::new(id, Point::new(8, 55), style).draw(display)?;
    draw_screen_border(display)
}

pub fn draw_screen_border<D>(display: &mut D) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let style = PrimitiveStyle::with_stroke(BinaryColor::On, 1);
    RoundedRectangle::with_equal_corners(
        Rectangle::new(Point::new(0, 0), Size::new(128, 64)),
        Size::new(5, 5),
    )
    .draw_styled(&style, display)
}
