#![cfg(test)]

extern crate alloc;

use core::sync::atomic::AtomicBool;

static USB_MIDI_ENABLED: AtomicBool = AtomicBool::new(false);
static UART_MIDI_ENABLED: AtomicBool = AtomicBool::new(false);

#[path = "../../../src/midi_output.rs"]
mod midi_output;

#[path = "../../../src/midi_input.rs"]
mod midi_input;

#[path = "../../../src/filter_control.rs"]
mod filter_control;

#[path = "../../../src/dac_volume.rs"]
mod dac_volume;

#[path = "../../../src/voice_selection.rs"]
mod voice_selection;

#[path = "../../../src/display_diff.rs"]
mod display_diff;
