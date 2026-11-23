use super::*;
use embedded_graphics::{
    Pixel,
    pixelcolor::BinaryColor,
    prelude::{DrawTarget, OriginDimensions, Size},
};
use little_weirdo_gui::{DrawItem, NO_MENU_EVENT, about::About};

struct CheckedDisplay;

impl OriginDimensions for CheckedDisplay {
    fn size(&self) -> Size {
        Size::new(128, 64)
    }
}

impl DrawTarget for CheckedDisplay {
    type Color = BinaryColor;
    type Error = core::convert::Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        for Pixel(point, _) in pixels {
            assert!(
                (0..128).contains(&point.x) && (0..64).contains(&point.y),
                "{point:?}"
            );
        }
        Ok(())
    }
}

#[test]
fn about_displays_the_complete_factory_identifier_and_version_within_the_screen() {
    let text = about_text(&[0x01, 0x23, 0x45, 0x67, 0x89, 0xab], "1.1.2");
    assert!(text.starts_with("ID:0123456789AB "));
    assert!(text.contains("Machine v1.1.2"));
    About::new(text, NO_MENU_EVENT.clone())
        .draw(&mut CheckedDisplay)
        .unwrap();
}
