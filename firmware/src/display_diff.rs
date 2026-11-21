use embedded_graphics::{
    Pixel,
    framebuffer::{Framebuffer, buffer_size},
    pixelcolor::{
        BinaryColor,
        raw::{LittleEndian, RawU1},
    },
    prelude::{DrawTarget, Point},
};

const WIDTH: usize = 128;
const HEIGHT: usize = 64;
const BUFFER_SIZE: usize = buffer_size::<BinaryColor>(WIDTH, HEIGHT);

pub(crate) type Screen = Framebuffer<BinaryColor, RawU1, LittleEndian, WIDTH, HEIGHT, BUFFER_SIZE>;

pub(crate) struct DisplayDiff {
    previous: [u8; BUFFER_SIZE],
    initialized: bool,
}

impl DisplayDiff {
    pub(crate) fn new() -> Self {
        Self {
            previous: [0; BUFFER_SIZE],
            initialized: false,
        }
    }

    pub(crate) fn draw<D: DrawTarget<Color = BinaryColor>>(
        &self,
        screen: &Screen,
        target: &mut D,
    ) -> Result<(), D::Error> {
        let pixels = screen
            .data()
            .iter()
            .zip(&self.previous)
            .enumerate()
            .flat_map(|(index, (&current, &previous))| {
                let changed = if self.initialized {
                    current ^ previous
                } else {
                    u8::MAX
                };
                (0..8).filter_map(move |bit| {
                    let mask = 0x80 >> bit;
                    if changed & mask == 0 {
                        return None;
                    }
                    let x = (index % (WIDTH / 8)) * 8 + bit;
                    let y = index / (WIDTH / 8);
                    Some(Pixel(
                        Point::new(x as i32, y as i32),
                        if current & mask == 0 {
                            BinaryColor::Off
                        } else {
                            BinaryColor::On
                        },
                    ))
                })
            });
        target.draw_iter(pixels)
    }

    pub(crate) fn mark_flushed(&mut self, screen: &Screen) {
        self.previous.copy_from_slice(screen.data());
        self.initialized = true;
    }

    pub(crate) fn invalidate(&mut self) {
        self.initialized = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_graphics::{
        Drawable,
        mock_display::MockDisplay,
        mono_font::{MonoTextStyle, ascii::FONT_6X10},
        prelude::DrawTarget,
        text::Text,
    };
    use embedded_hal_async::i2c::{ErrorKind, ErrorType, I2c, Operation};
    use ssd1306::{
        I2CDisplayInterface, Ssd1306Async, prelude::DisplayRotation, size::DisplaySize128x64,
    };
    use std::{
        cell::Cell,
        future::Future,
        rc::Rc,
        task::{Context, Poll, Waker},
    };

    struct CountBytes(Rc<Cell<usize>>);

    impl ErrorType for CountBytes {
        type Error = ErrorKind;
    }

    impl I2c for CountBytes {
        async fn transaction(
            &mut self,
            _: u8,
            operations: &mut [Operation<'_>],
        ) -> Result<(), Self::Error> {
            for operation in operations {
                match operation {
                    Operation::Write(bytes) => self.0.set(self.0.get() + bytes.len()),
                    Operation::Read(_) => panic!("unexpected display read"),
                }
            }
            Ok(())
        }
    }

    fn run<F: Future>(future: F) -> F::Output {
        let mut future = std::boxed::Box::pin(future);
        match future
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        {
            Poll::Ready(value) => value,
            Poll::Pending => panic!("mock I2C should complete immediately"),
        }
    }

    #[test]
    fn redraws_only_changed_pixels_and_clears_old_ones() {
        let mut screen = Screen::new();
        let mut diff = DisplayDiff::new();
        let mut initial = MockDisplay::new();
        initial.set_allow_out_of_bounds_drawing(true);
        screen.set_pixel(Point::new(13, 9), BinaryColor::On);
        diff.draw(&screen, &mut initial).unwrap();
        diff.mark_flushed(&screen);

        let mut unchanged = MockDisplay::new();
        diff.draw(&screen, &mut unchanged).unwrap();
        assert_eq!(unchanged.affected_area().size.width, 0);

        screen.set_pixel(Point::new(13, 9), BinaryColor::Off);
        screen.set_pixel(Point::new(15, 9), BinaryColor::On);
        let mut changed = MockDisplay::new();
        diff.draw(&screen, &mut changed).unwrap();
        assert_eq!(changed.get_pixel(Point::new(13, 9)), Some(BinaryColor::Off));
        assert_eq!(changed.get_pixel(Point::new(15, 9)), Some(BinaryColor::On));
        assert_eq!(changed.get_pixel(Point::new(14, 9)), None);
        assert_eq!(changed.affected_area().size.width, 3);

        let mut retry = MockDisplay::new();
        diff.draw(&screen, &mut retry).unwrap();
        assert_eq!(retry.get_pixel(Point::new(13, 9)), Some(BinaryColor::Off));
        assert_eq!(retry.get_pixel(Point::new(15, 9)), Some(BinaryColor::On));

        diff.invalidate();
        let mut recovered = MockDisplay::new();
        recovered.set_allow_out_of_bounds_drawing(true);
        screen.set_pixel(Point::new(13, 9), BinaryColor::On);
        diff.draw(&screen, &mut recovered).unwrap();
        assert_eq!(
            recovered.get_pixel(Point::new(13, 9)),
            Some(BinaryColor::On)
        );

        diff.mark_flushed(&screen);
        screen.clear(BinaryColor::Off).unwrap();
        let mut cleared = MockDisplay::new();
        diff.draw(&screen, &mut cleared).unwrap();
        assert_eq!(cleared.get_pixel(Point::new(15, 9)), Some(BinaryColor::Off));
    }

    #[test]
    fn small_display_change_transfers_less_data_over_shared_i2c() {
        let bytes = Rc::new(Cell::new(0));
        let interface = I2CDisplayInterface::new(CountBytes(bytes.clone()));
        let mut display =
            Ssd1306Async::new(interface, DisplaySize128x64, DisplayRotation::Rotate180)
                .into_buffered_graphics_mode();
        let mut screen = Screen::new();
        let mut diff = DisplayDiff::new();

        diff.draw(&screen, &mut display).unwrap();
        run(display.flush()).unwrap();
        let full_frame_bytes = bytes.replace(0);
        diff.mark_flushed(&screen);

        screen.set_pixel(Point::new(13, 9), BinaryColor::On);
        diff.draw(&screen, &mut display).unwrap();
        run(display.flush()).unwrap();
        let changed_bytes = bytes.replace(0);
        std::println!("display I2C bytes: full={full_frame_bytes}, one pixel={changed_bytes}");
        assert!(full_frame_bytes >= 1024);
        assert!(changed_bytes > 0 && changed_bytes < full_frame_bytes / 10);

        diff.mark_flushed(&screen);
        diff.draw(&screen, &mut display).unwrap();
        run(display.flush()).unwrap();
        assert_eq!(bytes.get(), 0);
    }

    #[test]
    fn filter_value_redraw_uses_less_than_half_a_full_frame() {
        let bytes = Rc::new(Cell::new(0));
        let interface = I2CDisplayInterface::new(CountBytes(bytes.clone()));
        let mut display =
            Ssd1306Async::new(interface, DisplaySize128x64, DisplayRotation::Rotate180)
                .into_buffered_graphics_mode();
        let mut screen = Screen::new();
        let mut diff = DisplayDiff::new();
        let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

        Text::new("Filter", Point::new(7, 16), style)
            .draw(&mut screen)
            .unwrap();
        Text::new("Cutoff [###---]", Point::new(7, 27), style)
            .draw(&mut screen)
            .unwrap();
        diff.draw(&screen, &mut display).unwrap();
        run(display.flush()).unwrap();
        let full_frame_bytes = bytes.replace(0);
        diff.mark_flushed(&screen);

        screen.clear(BinaryColor::Off).unwrap();
        Text::new("Filter", Point::new(7, 16), style)
            .draw(&mut screen)
            .unwrap();
        Text::new("Cutoff [####--]", Point::new(7, 27), style)
            .draw(&mut screen)
            .unwrap();
        diff.draw(&screen, &mut display).unwrap();
        run(display.flush()).unwrap();
        assert!(bytes.get() < full_frame_bytes / 2);
    }

    #[test]
    fn incremental_updates_match_the_full_frame_at_screen_edges() {
        let mut screen = Screen::new();
        let mut target = Screen::new();
        let mut diff = DisplayDiff::new();
        screen.set_pixel(Point::new(127, 63), BinaryColor::On);
        diff.draw(&screen, &mut target).unwrap();
        assert_eq!(target.data(), screen.data());
        diff.mark_flushed(&screen);

        screen.set_pixel(Point::new(127, 63), BinaryColor::Off);
        screen.set_pixel(Point::new(0, 0), BinaryColor::On);
        diff.draw(&screen, &mut target).unwrap();
        assert_eq!(target.data(), screen.data());
    }
}
