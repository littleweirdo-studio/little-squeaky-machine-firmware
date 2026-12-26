#![cfg_attr(not(test), no_std)]
#![cfg(test)]

extern crate alloc;

use core::sync::atomic::AtomicBool;

static USB_MIDI_ENABLED: AtomicBool = AtomicBool::new(false);
static UART_MIDI_ENABLED: AtomicBool = AtomicBool::new(false);

mod about_display;
mod audio_input;
mod codec_filter_updates;
mod dac_volume;
mod display_diff;
mod encoder_highlights;
mod filter_control;
mod midi_input;
mod midi_output;
mod mix_control;
mod noise_gate_control;
mod note_leds;
mod patch_load;
mod routing_control;
mod sensor_control;
mod sensor_display;
mod synth_update_queue;
mod touch_matrix;
mod voice_selection;
