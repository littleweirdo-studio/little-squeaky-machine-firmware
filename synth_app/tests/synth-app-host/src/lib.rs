#![cfg(test)]

extern crate alloc;

use core::sync::atomic::AtomicBool;

static USB_MIDI_ENABLED: AtomicBool = AtomicBool::new(false);
static UART_MIDI_ENABLED: AtomicBool = AtomicBool::new(false);

#[path = "../../../src/app_image.rs"]
mod app_image;

#[path = "../../../src/boot_selection.rs"]
mod boot_selection;

#[path = "../../../../example_app/src/boot_selection.rs"]
mod example_boot_selection;

#[path = "../../../../wifi_app/src/http.rs"]
mod wifi_http;

#[path = "../../../../wifi_app/src/image.rs"]
mod wifi_image;

#[path = "../../../../wifi_app/src/upload.rs"]
mod wifi_upload;

#[path = "../../../../wifi_app/src/soundbank.rs"]
mod soundbank;

#[path = "../../../../wifi_app/src/credentials.rs"]
mod wifi_credentials;

#[path = "../../../../wifi_app/src/key_input.rs"]
mod wifi_key_input;

#[path = "../../../../wifi_app/src/patch_upload.rs"]
mod patch_upload;

#[path = "../../../../soundbank/src/layout.rs"]
mod soundbank_layout;

#[path = "../../../../launcher_app/src/launcher_menu.rs"]
mod launcher_menu;

#[path = "../../../../launcher_app/src/launcher_splash.rs"]
mod launcher_splash;

#[path = "../../../src/audio_input.rs"]
mod audio_input;

#[path = "../../../src/codec_filter_updates.rs"]
mod codec_filter_updates;

#[path = "../../../src/synth_update_queue.rs"]
mod synth_update_queue;

#[path = "../../../src/about_display.rs"]
mod about_display;

#[path = "../../../src/midi_output.rs"]
mod midi_output;

#[path = "../../../src/midi_input.rs"]
mod midi_input;

#[path = "../../../src/patch_load.rs"]
mod patch_load;

#[path = "../../../src/filter_control.rs"]
mod filter_control;

#[path = "../../../src/dac_volume.rs"]
mod dac_volume;

#[path = "../../../src/encoder_highlights.rs"]
mod encoder_highlights;

#[path = "../../../src/note_leds.rs"]
mod note_leds;

#[path = "../../../src/mix_control.rs"]
mod mix_control;

#[path = "../../../src/noise_gate_control.rs"]
mod noise_gate_control;

#[path = "../../../src/routing_control.rs"]
mod routing_control;

#[path = "../../../src/voice_selection.rs"]
mod voice_selection;

#[path = "../../../src/display_diff.rs"]
mod display_diff;

#[path = "../../../src/touch_matrix.rs"]
mod touch_matrix;

#[path = "../../../src/sensor_control.rs"]
mod sensor_control;

#[path = "../../../src/sensor_display.rs"]
mod sensor_display;
