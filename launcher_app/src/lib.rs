#![cfg_attr(not(test), no_std)]
#![cfg(test)]

extern crate alloc;

mod boot_selection;
mod launcher_menu;
mod launcher_splash;

mod display_diff {
    use embedded_graphics::{
        framebuffer::{Framebuffer, buffer_size},
        pixelcolor::{
            BinaryColor,
            raw::{LittleEndian, RawU1},
        },
    };

    pub(crate) type Screen = Framebuffer<
        BinaryColor,
        RawU1,
        LittleEndian,
        128,
        64,
        { buffer_size::<BinaryColor>(128, 64) },
    >;
}
