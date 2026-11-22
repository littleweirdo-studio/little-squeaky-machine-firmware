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
#[path = "../tests/unit/display_diff_tests.rs"]
mod tests;
