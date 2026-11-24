use core::sync::atomic::{AtomicBool, Ordering};
use embassy_futures::select::{Either, select};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use esp_hal::{
    peripherals::Peripherals,
    system::{Cpu, CpuControl},
};
use esp_println::println;
use esp_storage::FlashStorage;
use little_weirdo::sequencer::MAX_AMOUNT_OF_PATTERNS;
use little_weirdo_filesystem::WeirdoFileSystem;
use little_weirdo_gui::{Event, MAPPING_SIGNAL, NAVIGATION_SIGNAL};
use midi_msg::Channel;
use smart_leds::colors;

use crate::{
    MIDI_MESSAGE_CHANNEL, PATCH_SAVE_DMA_PAUSE_CHANNEL, PATCH_SAVE_DMA_PAUSED_CHANNEL,
    PATCH_SAVE_DMA_RESUME_CHANNEL, PATCH_SAVE_DMA_RESUMED_CHANNEL, PATCH_SAVE_REQUEST_CHANNEL,
    PATCH_SAVE_RESULT_CHANNEL,
    codec::{CODEC_SIGNAL, CodecEvent},
    dac_volume::{INITIAL_DAC_VOLUME, step_dac_volume},
    encoder,
    encoder_highlights::{
        ActionSwitchStates, EffectSwitch, EffectSwitchStates, EncoderMode, action_key_colors,
        action_keys_active, effect_for_mode, encoder_led_updates, led_color, octave_color,
    },
    keyboard_input,
    led::{
        INITIAL_BRIGHTNESS, LED_BRIGHTNESS_CHANNEL, LED_MESSAGE_CHANNEL, LED_POWER_CHANNEL,
        LedMessage,
    },
    sensor_control::{TiltRoute, normalize_tilt, step_chord_mode},
    synth::{PatchSaveResult, SoundBank},
    touch_input::{TOUCH_BUTTON_EVENT_DOWN, TOUCH_BUTTON_EVENT_UP},
    touch_matrix,
    voice_selection::{EnvelopeCommand, VOICE_PAGE_KEY_ID, VoicePage},
};

pub use crate::encoder_highlights::{GuiMenuOption, LED_COLOR_NAMES};

pub const CHORD_CHANGED_EVENT_IDENTIFIER: u8 = 248;
pub const SENSOR_SETTINGS_CHANGED_EVENT_IDENTIFIER: u8 = 220;
pub const TILT_SENSOR_EVENT_IDENTIFIER: u8 = 221;
pub const KEYPAD_OCTAVE_CHANGED_EVENT_IDENTIFIER: u8 = 243;
pub const ENCODER_USED_EVENT_IDENTIFIER: u8 = 242;
pub const PATCH_SELECTION_EVENT_IDENTIFIER: u8 = 241;
pub const PATCH_SAVE_STARTED_EVENT_IDENTIFIER: u8 = 228;
pub const ROUTING_CHANGED_EVENT_IDENTIFIER: u8 = 227;
pub const LFO_CHANGED_EVENT_IDENTIFIER: u8 = 226;
pub const MACHINE_MODE_CHANGED_EVENT_IDENTIFIER: u8 = 225;
pub const SURROUND_CHANGED_EVENT_IDENTIFIER: u8 = 222;
pub const VOICE_PAGE_CHANGED_EVENT_IDENTIFIER: u8 = 224;
pub const VOICE_TUNING_CHANGED_EVENT_IDENTIFIER: u8 = 223;
pub const PATCH_SAVE_EVENT_IDENTIFIER: u8 = 229;
pub const GUI_MENU_BUTTON_EVENT_IDENTIFIER: u8 = 240;
pub const GUI_MENU_ROTATION_EVENT_IDENTIFIER: u8 = 239;
pub const GUI_MENU_OPTION_SELECTED_EVENT_IDENTIFIER: u8 = 238;
// Keep this order as the source of truth for both menu display and event routing.
pub const GUI_MENU_OPTIONS: &[GuiMenuOption] = &[
    GuiMenuOption::Voices,
    GuiMenuOption::Patches,
    GuiMenuOption::MachineMode,
    GuiMenuOption::Midi,
    GuiMenuOption::Sensors,
    GuiMenuOption::LedShow,
    GuiMenuOption::About,
    GuiMenuOption::Distortion,
    GuiMenuOption::Bitcrunch,
    GuiMenuOption::Flanger,
    GuiMenuOption::Delay,
    GuiMenuOption::Routing,
    GuiMenuOption::Lfo2,
    GuiMenuOption::Lfo1,
    GuiMenuOption::Mix,
    GuiMenuOption::Filter,
    GuiMenuOption::Envelope,
];

const fn gui_menu_option_index(option: GuiMenuOption) -> usize {
    let mut index = 0;
    while index < GUI_MENU_OPTIONS.len() {
        if GUI_MENU_OPTIONS[index] as u8 == option as u8 {
            return index;
        }
        index += 1;
    }
    GUI_MENU_OPTIONS.len()
}

pub const ABOUT_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::About);
pub const MIDI_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::Midi);
pub const MACHINE_MODE_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::MachineMode);
pub const PATCHES_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::Patches);
pub const SENSOR_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::Sensors);
pub const MIDI_CHANGED_EVENT_IDENTIFIER: u8 = 232;
pub const MIDI_USB_KEY_ID: u8 = FM_KEY_ID;
pub const MIDI_UART_KEY_ID: u8 = FILTER_SLOPE_KEY_ID;
pub const VOICE_PARAMETERS_CHANGED_EVENT_IDENTIFIER: u8 = 235;
pub const VOICE_WAVEFORM_CONTROL: u8 = 104;
pub const VOICE_GLIDE_CONTROL: u8 = 105;
pub const VOICE_NOISE_CONTROL: u8 = 106;
pub const VOICE_GAIN_CONTROL: u8 = 107;
pub const VOICE_STATUS_CONTROL: u8 = 108;
pub const VOICE_SELECT_CONTROL: u8 = 87;
pub const VOICE_TUNING_CONTROL: u8 = 89;
pub const PATCH_SAVE_INDEX_HIGH_CONTROL: u8 = 98;
pub const PATCH_SAVE_CONTROL: u8 = 99;
pub const LED_SHOW_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::LedShow);
pub const LED_SHOW_CHANGED_EVENT_IDENTIFIER: u8 = 234;
pub const MIX_CHANGED_EVENT_IDENTIFIER: u8 = 233;
pub const MIX_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::Mix);
pub const MIX_GAIN_CONTROL: u8 = 100;
pub const MIX_PAN_CONTROL: u8 = 101;
pub const MIX_REFRESH_CONTROL: u8 = 102;
pub const INITIAL_LED_COLOR_INDEX: u8 = 17;
pub const ENVELOPE_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::Envelope);
pub const OVERDRIVE_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::Distortion);
pub const DELAY_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::Delay);
pub const FLANGER_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::Flanger);
pub const BITCRUNCH_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::Bitcrunch);
pub const FILTER_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::Filter);
pub const ROUTING_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::Routing);
pub const LFO1_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::Lfo1);
pub const LFO2_MENU_OPTION_INDEX: usize = gui_menu_option_index(GuiMenuOption::Lfo2);
pub const LFO1_WAVEFORM_CONTROL: u8 = 70;
pub const LFO1_TIME_CONTROL: u8 = 71;
pub const LFO2_WAVEFORM_CONTROL: u8 = 72;
pub const LFO2_TIME_CONTROL: u8 = 73;
pub const LFO_STATUS_CONTROL: u8 = 74;
pub const LFO3_WAVEFORM_CONTROL: u8 = 75;
pub const LFO3_TIME_CONTROL: u8 = 76;
pub const LFO4_WAVEFORM_CONTROL: u8 = 77;
pub const LFO4_TIME_CONTROL: u8 = 78;
pub const MACHINE_MODE_CONTROL: u8 = 60;
pub const MACHINE_MODE_STATUS_CONTROL: u8 = 61;
pub const MACHINE_FM_TOGGLE_CONTROL: u8 = 62;
const MACHINE_MODE_SURROUND_KEY_ID: u8 = FM_KEY_ID;
const MACHINE_MODE_SURROUND_ENCODER_ID: u8 = 1;
const SURROUND_ENABLED_EVENT_ID: u8 = 0;
const SURROUND_DEPTH_EVENT_ID: u8 = 1;
const MIN_SURROUND_DEPTH: u8 = 1;
const MAX_SURROUND_DEPTH: u8 = 7;
pub const TILT_FILTER_CONTROL: u8 = 111;
pub const TILT_PITCH_CONTROL: u8 = 112;
pub const SENSOR_TOUCH_STATE_EVENT: u8 = 0;
pub const SENSOR_TILT_STATE_EVENT: u8 = 1;
pub const SENSOR_ROUTE_EVENT: u8 = 2;
pub const SENSOR_CHORD_MODE_EVENT: u8 = 3;
pub const SENSOR_TILT_X_EVENT: u8 = 4;
pub const SENSOR_TILT_Y_EVENT: u8 = 5;
pub const SENSOR_TILT_UNAVAILABLE_EVENT: u8 = 6;
static TOUCH_SENSOR_ENABLED: AtomicBool = AtomicBool::new(true);
static TILT_SENSOR_ENABLED: AtomicBool = AtomicBool::new(false);

fn step_surround_depth(depth: u8, clockwise: bool) -> u8 {
    let depth = depth.clamp(MIN_SURROUND_DEPTH, MAX_SURROUND_DEPTH);
    if clockwise {
        depth.saturating_add(1).min(MAX_SURROUND_DEPTH)
    } else {
        depth.saturating_sub(1).max(MIN_SURROUND_DEPTH)
    }
}
pub const ROUTING_FILTER_CONTROL: u8 = 80;
pub const ROUTING_FREQ_CONTROL: u8 = 81;
pub const ROUTING_AMOUNT_CONTROL: u8 = 82;
pub const ROUTING_BALANCE_CONTROL: u8 = 83;
pub const ROUTING_STATUS_CONTROL: u8 = 84;
pub const CHORD_NAMES: [&str; 8] = [
    "Major",
    "Minor",
    "Diminished",
    "Augmented",
    "Suspended 2",
    "Suspended 4",
    "Major 7",
    "Minor 7",
];

fn handle_flanger_submenu(event: &Event) -> Option<(u8, u8)> {
    let value = (event.value == encoder::ENCODER_CLOCKWISE) as u8;
    match event.id {
        0 => Some((FLANGER_BASE_DELAY_CONTROL, value)),
        1 => Some((FLANGER_DEPTH_CONTROL, value)),
        2 => Some((FLANGER_RATE_CONTROL, value)),
        3 => Some((FLANGER_MIX_CONTROL, value)),
        _ => None,
    }
}

fn handle_bitcrunch_submenu(event: &Event) -> Option<(u8, u8)> {
    let value = (event.value == encoder::ENCODER_CLOCKWISE) as u8;
    match event.id {
        0 => Some((BITCRUNCH_QUANTIZE_STEP_CONTROL, value)),
        1 => Some((BITCRUNCH_SAMPLE_HOLD_INTERVAL_CONTROL, value)),
        _ => None,
    }
}

fn lfo_menu_control(pair: u8, encoder: u8) -> Option<u8> {
    match (pair, encoder) {
        (0, 0) => Some(LFO1_WAVEFORM_CONTROL),
        (0, 1) => Some(LFO1_TIME_CONTROL),
        (0, 2) => Some(LFO2_WAVEFORM_CONTROL),
        (0, 3) => Some(LFO2_TIME_CONTROL),
        (1, 0) => Some(LFO3_WAVEFORM_CONTROL),
        (1, 1) => Some(LFO3_TIME_CONTROL),
        (1, 2) => Some(LFO4_WAVEFORM_CONTROL),
        (1, 3) => Some(LFO4_TIME_CONTROL),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../tests/unit/mapping_lfo_menu_tests.rs"]
mod lfo_menu_tests;

#[cfg(test)]
#[path = "../tests/unit/mapping_surround_control_tests.rs"]
mod surround_control_tests;

fn menu_action_key_is_active(
    key_id: u8,
    gui_menu_open: bool,
    patch_selection_mode: bool,
    menu_option_selected: bool,
    led_show_menu_active: bool,
    filter_menu_active: bool,
    overdrive_menu_active: bool,
    delay_menu_active: bool,
    flanger_menu_active: bool,
    bitcrunch_menu_active: bool,
    midi_menu_active: bool,
    sensor_menu_active: bool,
) -> bool {
    if patch_selection_mode {
        return matches!(key_id, FM_KEY_ID | PATCH_SAVE_KEY_ID);
    }

    if gui_menu_open || !menu_option_selected {
        return false;
    }

    if led_show_menu_active {
        key_id == FM_KEY_ID
    } else if filter_menu_active {
        matches!(key_id, FILTER_ENABLE_KEY_ID | FILTER_SLOPE_KEY_ID)
    } else if overdrive_menu_active
        || delay_menu_active
        || flanger_menu_active
        || bitcrunch_menu_active
    {
        key_id == FM_KEY_ID
    } else if midi_menu_active {
        matches!(key_id, MIDI_USB_KEY_ID | MIDI_UART_KEY_ID)
    } else if sensor_menu_active {
        matches!(key_id, FM_KEY_ID | OVERDRIVE_KEY_ID)
    } else {
        false
    }
}

async fn set_encoder_led_colors(color_index: u8, mode: EncoderMode) {
    for (id, color) in encoder_led_updates(color_index, mode) {
        LED_MESSAGE_CHANNEL.send(LedMessage { color, id }).await;
    }
}

static EFFECT_SWITCH_STATES: EffectSwitchStates = EffectSwitchStates::new();
static EFFECT_SWITCH_CHANGED: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static FM_ENABLED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

pub(crate) fn update_fm_enabled(enabled: bool) {
    FM_ENABLED.store(enabled, Ordering::Release);
    EFFECT_SWITCH_CHANGED.signal(());
}

async fn notify_sensor_setting(id: u8, value: u16) {
    NAVIGATION_SIGNAL
        .send(Event {
            event_identifier: SENSOR_SETTINGS_CHANGED_EVENT_IDENTIFIER,
            id,
            value,
        })
        .await;
}

pub(crate) fn update_effect_switch(effect: EffectSwitch, enabled: bool) {
    EFFECT_SWITCH_STATES.set(effect, enabled);
    EFFECT_SWITCH_CHANGED.signal(());
}

fn action_key_highlighted(key_id: u8, mode: EncoderMode) -> bool {
    let index = match key_id {
        FM_KEY_ID => 0,
        OVERDRIVE_KEY_ID => 1,
        _ => return false,
    };
    action_keys_active(
        mode,
        crate::GROUP_ENVELOPE_ENABLED.load(core::sync::atomic::Ordering::Acquire),
    )[index]
}

async fn set_action_key_led_colors(
    color_index: u8,
    mode: EncoderMode,
    leds_enabled: bool,
    surround_enabled: bool,
) {
    let switches = ActionSwitchStates {
        effect: effect_for_mode(mode).and_then(|effect| EFFECT_SWITCH_STATES.get(effect)),
        usb: crate::USB_MIDI_ENABLED.load(core::sync::atomic::Ordering::Acquire),
        uart: crate::UART_MIDI_ENABLED.load(core::sync::atomic::Ordering::Acquire),
        leds: leds_enabled,
        surround: surround_enabled,
        fm: FM_ENABLED.load(Ordering::Acquire),
        touch_enabled: TOUCH_SENSOR_ENABLED.load(Ordering::Acquire),
        tilt_enabled: TILT_SENSOR_ENABLED.load(Ordering::Acquire),
    };
    let key_colors = action_key_colors(
        color_index,
        mode,
        crate::GROUP_ENVELOPE_ENABLED.load(core::sync::atomic::Ordering::Acquire),
        &switches,
    );
    for (id, color) in [FM_KEY_LED_ID, OVERDRIVE_KEY_LED_ID]
        .into_iter()
        .zip(key_colors)
    {
        LED_MESSAGE_CHANNEL.send(LedMessage { color, id }).await;
    }
}

async fn set_octave_led_colors(color_index: u8, octave: i8) {
    let color = octave_color(color_index, octave);
    for id in [DELAY_KEY_LED_ID, ENVELOPE_KEY_LED_ID] {
        LED_MESSAGE_CHANNEL.send(LedMessage { color, id }).await;
    }
}

// Touch pads 0..7 select major, minor, diminished, augmented, sus2, sus4, maj7, and min7.
const CHORD_INTERVALS: [&[u8]; 8] = [
    &[0, 4, 7],
    &[0, 3, 7],
    &[0, 3, 6],
    &[0, 4, 8],
    &[0, 2, 7],
    &[0, 5, 7],
    &[0, 4, 7, 11],
    &[0, 3, 7, 10],
];

#[derive(Clone, Copy, Default)]
struct ActiveNotes {
    notes: [u8; 4],
    len: usize,
}

#[rustfmt::skip]
const REMAP_MIDI: [u8; 25] = [
    99, 00, 08, 09, 17, //00..04
    01, 02, 10, 11, 19, //05..09
    03, 04, 99, 12, 99, //10..14
    99, 05, 13, 14, 18, //15..19
    06, 07, 15, 16, 99, //20..24
];

#[rustfmt::skip]
const REMAP_MIDI_LED: [u8; 25] = [
    99, 07, 12, 17, 22, //00..04
    03, 08, 13, 18, 23, //05..09
    04, 09, 99, 19, 24, //10..14
    99, 10, 15, 20, 25, //15..19
    06, 11, 16, 21, 99, //20..24
];

#[rustfmt::skip]
const REMAP_SEQ: [u8; 25] = [
    00, 01, 02, 03, 04, 
    08, 09, 10, 11, 12, 
    05, 06, 07, 99, 99, 
    13, 14, 15, 99, 99, 
    99, 99, 99, 99, 99,
];

const VEL: u8 = 70;
const MIN_KEYPAD_OCTAVE_SHIFT: i8 = -2;
const MAX_KEYPAD_OCTAVE_SHIFT: i8 = 3;
pub const INITIAL_VOLUME: u8 = 50;
pub const INITIAL_KEYPAD_OCTAVE_SHIFT: i8 = 0;

const DEBUG: bool = false;

fn load_patch_count(filesystem: &mut WeirdoFileSystem<FlashStorage>) -> Option<u16> {
    let mut settings_buffer = [0u8; 512];
    let bytes_read = match filesystem.read_key_value(0, &mut settings_buffer) {
        Ok(bytes_read) => bytes_read as usize,
        Err(error) => {
            println!(
                "failed to read soundbank settings for patch selection: {:?}",
                error
            );
            return None;
        }
    };

    match postcard::from_bytes::<SoundBank>(&settings_buffer[..bytes_read]) {
        Ok(sound_bank) => Some(sound_bank.amount_of_patches),
        Err(error) => {
            println!(
                "failed to decode soundbank settings for patch selection: {:?}",
                error
            );
            None
        }
    }
}

fn save_patch_to_flash(
    filesystem: &mut WeirdoFileSystem<FlashStorage>,
    cpu_control: &mut CpuControl<'_>,
    patch_index: u16,
    patch_count: u16,
    mut patch: little_weirdo::synth::patch::Patch,
    buffer: &mut [u8],
) -> Option<little_weirdo::synth::patch::Patch> {
    if patch_index >= patch_count {
        println!("patch save rejected: index {} is out of range", patch_index);
        return None;
    }

    let key = 100 + patch_index as u32;
    let patch_size = match filesystem.size_of_key_value(key) {
        Ok(size) if size > 0 => size as usize,
        Ok(_) => {
            println!("patch save rejected: patch {} is missing", patch_index);
            return None;
        }
        Err(error) => {
            println!(
                "patch save failed to locate patch {}: {:?}",
                patch_index, error
            );
            return None;
        }
    };
    if patch_size > buffer.len() {
        println!(
            "patch save failed: patch {} is too large to read",
            patch_index
        );
        return None;
    }

    let bytes_read = match filesystem.read_key_value(key, buffer) {
        Ok(size) => size as usize,
        Err(error) => {
            println!(
                "patch save failed to read patch {}: {:?}",
                patch_index, error
            );
            return None;
        }
    };
    let target_patch =
        match little_weirdo::synth::patch::Patch::from_postcard(&buffer[..bytes_read]) {
            Ok(patch) => patch,
            Err(error) => {
                println!(
                    "patch save failed to decode patch {}: {:?}",
                    patch_index, error
                );
                return None;
            }
        };
    patch.name = target_patch.name;

    let serialized = match postcard::to_slice(&patch, buffer) {
        Ok(bytes) => bytes,
        Err(error) => {
            println!(
                "patch save failed to serialize patch {}: {:?}",
                patch_index, error
            );
            return None;
        }
    };

    println!(
        "patch save {}: pausing synth core for flash write",
        patch_index
    );
    unsafe { cpu_control.park_core(Cpu::AppCpu) };
    let write_result = filesystem.replace_key_value(key, serialized);
    cpu_control.unpark_core(Cpu::AppCpu);
    println!("patch save {}: synth core resumed", patch_index);
    if let Err(error) = write_result {
        println!(
            "patch save failed to replace patch {}: {:?}",
            patch_index, error
        );
        return None;
    }

    Some(patch)
}

// defined events
pub const WAVEFORM_CHANGED_EVENT_IDENTIFIER: u8 = 250;
//
pub const VOLUME_CHANGED_EVENT_IDENTIFIER: u8 = 249;
pub const CUTOFF_CHANGED_EVENT_IDENTIFIER: u8 = 244;
//
pub const ENVELOPE_CHANGED_EVENT_IDENTIFIER: u8 = 247;
pub const ENVELOPE_CONTROL: u8 = 88;
pub const ENVELOPE_MODE_EVENT_ID: u8 = 4;
pub const ENVELOPE_REVERSE_EVENT_ID: u8 = 5;
pub const ENVELOPE_KEY_ID: u8 = 14;
const KEYPAD_OCTAVE_DOWN_KEY_ID: u8 = DELAY_KEY_ID;
pub const INITIAL_ENVELOPE_VALUES: [u8; 4] = [20, 20, 80, 20];
pub fn envelope_time_ms(value: u8) -> u16 {
    crate::voice_selection::envelope_time_ms(value)
}
//
pub const OVERDRIVE_CHANGED_EVENT_IDENTIFIER: u8 = 246;
pub const OVERDRIVE_MODE_EVENT_ID: u8 = 3;
pub const OVERDRIVE_KEY_ID: u8 = 15;
pub const OVERDRIVE_ENABLE_CONTROL: u8 = 110;
pub const OVERDRIVE_KIND_CONTROL: u8 = 111;
pub const OVERDRIVE_THRESHOLD_CONTROL: u8 = 112;
pub const OVERDRIVE_STATUS_CONTROL: u8 = 113;
//
pub const DELAY_CHANGED_EVENT_IDENTIFIER: u8 = 245;
pub const DELAY_MODE_EVENT_ID: u8 = 5;
pub const DELAY_ENABLE_CONTROL: u8 = 114;
pub const DELAY_TIME_CONTROL: u8 = 115;
pub const DELAY_MIX_CONTROL: u8 = 116;
pub const DELAY_FEEDBACK_CONTROL: u8 = 117;
pub const DELAY_STATUS_CONTROL: u8 = 118;
pub const FLANGER_CHANGED_EVENT_IDENTIFIER: u8 = 231;
pub const FLANGER_MODE_EVENT_ID: u8 = 8;
pub const FLANGER_ENABLE_CONTROL: u8 = 90;
pub const FLANGER_BASE_DELAY_CONTROL: u8 = 91;
pub const FLANGER_DEPTH_CONTROL: u8 = 92;
pub const FLANGER_RATE_CONTROL: u8 = 93;
pub const FLANGER_MIX_CONTROL: u8 = 94;
pub const FLANGER_STATUS_CONTROL: u8 = 95;
pub const BITCRUNCH_ENABLE_CONTROL: u8 = 96;
pub const BITCRUNCH_STATUS_CONTROL: u8 = 97;
pub const BITCRUNCH_QUANTIZE_STEP_CONTROL: u8 = 85;
pub const BITCRUNCH_SAMPLE_HOLD_INTERVAL_CONTROL: u8 = 86;
pub const BITCRUNCH_CHANGED_EVENT_IDENTIFIER: u8 = 230;
pub const BITCRUNCH_MODE_EVENT_ID: u8 = 9;
const KEYPAD_OCTAVE_UP_KEY_ID: u8 = ENVELOPE_KEY_ID;
//
pub const FM_CHANGED_EVENT_IDENTIFIER: u8 = 236;
pub const FM_WAVEFORM_CONTROL: u8 = 119;
pub const FM_RATIO_CONTROL: u8 = 120;
pub const FM_DEPTH_CONTROL: u8 = 121;
pub const FM_STATUS_CONTROL: u8 = 122;
pub const FM_CARRIER_WAVEFORM_CONTROL: u8 = 123;
pub const FM_MODE_EVENT_ID: u8 = 6;
pub const FM_WAVEFORM_SELECTION_EVENT_ID: u8 = 4;
pub const FM_KEY_ID: u8 = 0;
pub const PATCH_SAVE_KEY_ID: u8 = FILTER_SLOPE_KEY_ID;
pub const FM_KEY_LED_ID: u8 = 2;
//
pub const FILTER_CHANGED_EVENT_IDENTIFIER: u8 = 237;
pub const FILTER_MODE_EVENT_ID: u8 = 7;
pub const FILTER_STATUS_CONTROL: u8 = 103;
pub const FILTER_ENABLE_CONTROL: u8 = 109;
pub const FILTER_CUTOFF_CONTROL: u8 = 124;
pub const FILTER_RESONANCE_CONTROL: u8 = 125;
pub const FILTER_KIND_CONTROL: u8 = 126;
pub const FILTER_SLOPE_CONTROL: u8 = 127;
pub const FILTER_SOURCE_CONTROL: u8 = 79;
pub const FILTER_ENABLE_KEY_ID: u8 = FM_KEY_ID;
pub const FILTER_SLOPE_KEY_ID: u8 = 15;

// led assignment
pub const TOUCH_MODE_CONTROL: u8 = 110;

// led assignment
pub const PATCH_KEY_LED_ID: u8 = 2;
pub const OVERDRIVE_KEY_LED_ID: u8 = 5;
pub const DELAY_KEY_ID: u8 = 12;
pub const DELAY_KEY_LED_ID: u8 = 14;
pub const ENVELOPE_KEY_LED_ID: u8 = 24;
pub const GPIO0_MENU_LED_ID: u8 = 26;

fn handle_overdrive_submenu(event: &Event) -> Option<(u8, u8)> {
    let value = (event.value == encoder::ENCODER_CLOCKWISE) as u8;
    match event.id {
        0 => Some((OVERDRIVE_KIND_CONTROL, value)),
        1 => Some((OVERDRIVE_THRESHOLD_CONTROL, value)),
        _ => None,
    }
}

fn handle_delay_submenu(event: &Event) -> Option<(u8, u8)> {
    let value = (event.value == encoder::ENCODER_CLOCKWISE) as u8;
    match event.id {
        0 => Some((DELAY_ENABLE_CONTROL, 0)),
        1 => Some((DELAY_TIME_CONTROL, value)),
        2 => Some((DELAY_MIX_CONTROL, value)),
        3 => Some((DELAY_FEEDBACK_CONTROL, value)),
        _ => None,
    }
}

fn handle_filter_submenu(event: &Event) -> Option<(u8, u8)> {
    let value = (event.value == encoder::ENCODER_CLOCKWISE) as u8;
    match event.id {
        0 => Some((FILTER_CUTOFF_CONTROL, value)),
        1 => Some((FILTER_RESONANCE_CONTROL, value)),
        2 => Some((FILTER_KIND_CONTROL, value)),
        3 => Some((FILTER_SOURCE_CONTROL, value)),
        _ => None,
    }
}

fn handle_main_menu_filter(event: &Event) -> Option<(u8, u8)> {
    let control = match event.id {
        1 => FILTER_CUTOFF_CONTROL,
        2 => FILTER_RESONANCE_CONTROL,
        _ => return None,
    };
    Some((control, (event.value == encoder::ENCODER_CLOCKWISE) as u8))
}

#[cfg(test)]
#[path = "../tests/unit/mapping_filter_menu_tests.rs"]
mod filter_menu_tests;

async fn change_headphone_volume(volume: &mut u8, clockwise: bool) {
    *volume = if clockwise {
        volume.saturating_add(5).min(127)
    } else {
        volume.saturating_sub(5)
    };
    CODEC_SIGNAL.send(CodecEvent::ChangeVolume(*volume)).await;
    NAVIGATION_SIGNAL
        .send(Event {
            event_identifier: VOLUME_CHANGED_EVENT_IDENTIFIER,
            id: 0,
            value: u16::from(*volume),
        })
        .await;
}

fn handle_delay_menu_submenu(event: &Event) -> Option<(u8, u8)> {
    let value = (event.value == encoder::ENCODER_CLOCKWISE) as u8;
    match event.id {
        0 => Some((DELAY_TIME_CONTROL, value)),
        1 => Some((DELAY_MIX_CONTROL, value)),
        2 => Some((DELAY_FEEDBACK_CONTROL, value)),
        _ => None,
    }
}

fn handle_fm_submenu(event: &Event) -> Option<(u8, u8)> {
    let value = (event.value == encoder::ENCODER_CLOCKWISE) as u8;
    match event.id {
        0 => Some((FM_CARRIER_WAVEFORM_CONTROL, value)),
        1 => Some((FM_WAVEFORM_CONTROL, value)),
        2 => Some((FM_RATIO_CONTROL, value)),
        3 => Some((FM_DEPTH_CONTROL, value)),
        _ => None,
    }
}

#[embassy_executor::task]
pub async fn mapping_task() {
    let sender = crate::LocalMidiPublisher(MIDI_MESSAGE_CHANNEL.publisher().unwrap());
    let peripherals = unsafe { Peripherals::steal() };
    let mut cpu_control = CpuControl::new(peripherals.CPU_CTRL);
    let storage = unsafe { FlashStorage::new(peripherals.FLASH).multicore_ignore() };
    let mut filesystem: WeirdoFileSystem<FlashStorage> =
        WeirdoFileSystem::new(storage, 0x00220000, 0x100000);
    let mut patch_save_buffer = [0u8; 512];
    //C4
    let base = 36;
    let mut keypad_octave_shift = INITIAL_KEYPAD_OCTAVE_SHIFT;
    let synth_active = true;
    let seq_active = false;

    let mut volume = INITIAL_VOLUME;
    let mut dac_volume = INITIAL_DAC_VOLUME;
    let mut voice: u8 = 0;
    let mut cutoff: u8 = 64;
    let mut envelope_edit_mode = false;
    let mut overdrive_edit_mode = false;
    let mut delay_edit_mode = false;
    let mut fm_edit_mode = false;
    let patch_count = load_patch_count(&mut filesystem)
        .map(usize::from)
        .unwrap_or(0)
        .min(u8::MAX as usize + 1);
    let mut patch_selection_mode = false;
    let mut suppress_key_release = None;
    let mut menu_option_selected = false;
    let mut voice_parameters_active = false;
    let mut voice_page = VoicePage::default();
    let mut suppress_voice_page_release = false;
    let mut overdrive_menu_active = false;
    let mut delay_menu_active = false;
    let mut flanger_menu_active = false;
    let mut bitcrunch_menu_active = false;
    let mut filter_menu_active = false;
    let mut routing_menu_active = false;
    let mut sensor_menu_active = false;
    let mut touch_enabled = true;
    let mut tilt_enabled = false;
    let mut tilt_route = TiltRoute::Off;
    let mut tilt_readings: [Option<u8>; 2] = [None; 2];
    let mut machine_mode_menu_active = false;
    let mut surround_enabled = true;
    let mut surround_depth = MAX_SURROUND_DEPTH;
    let mut lfo_menu_pair: Option<u8> = None;
    let mut mix_menu_active = false;
    let mut led_show_menu_active = false;
    let mut midi_menu_active = false;
    let mut envelope_menu_active = false;
    let mut led_brightness = INITIAL_BRIGHTNESS;
    let mut led_color_index = INITIAL_LED_COLOR_INDEX;
    let mut leds_enabled = true;
    let mut note_led_color = led_color(led_color_index);
    let mut gui_menu_open = true;
    let mut encoder_mode = EncoderMode::MainMenu;
    let mut selected_patch = 0u8;
    if patch_count == 0 {
        println!("patch selection unavailable: no patches found in soundbank");
    }
    set_encoder_led_colors(led_color_index, encoder_mode).await;
    set_action_key_led_colors(
        led_color_index,
        encoder_mode,
        leds_enabled,
        surround_enabled,
    )
    .await;
    set_octave_led_colors(led_color_index, keypad_octave_shift).await;

    let mut lane = 0;
    let mut pattern = 0;
    let mut selected_chord: Option<usize> = None;
    let mut active_notes: [Option<ActiveNotes>; 25] = [None; 25];
    let mut selected_chord_mode = touch_matrix::ChordMode::None;
    TOUCH_SENSOR_ENABLED.store(touch_enabled, Ordering::Release);
    TILT_SENSOR_ENABLED.store(tilt_enabled, Ordering::Release);

    loop {
        let event: Event = match select(
            MAPPING_SIGNAL.receive(),
            select(
                PATCH_SAVE_REQUEST_CHANNEL.receive(),
                EFFECT_SWITCH_CHANGED.wait(),
            ),
        )
        .await
        {
            Either::First(event) => event,
            Either::Second(Either::Second(())) => {
                encoder_mode = encoder_mode.with_fm(FM_ENABLED.load(Ordering::Acquire));
                set_encoder_led_colors(led_color_index, encoder_mode).await;
                set_action_key_led_colors(
                    led_color_index,
                    encoder_mode,
                    leds_enabled,
                    surround_enabled,
                )
                .await;
                continue;
            }
            Either::Second(Either::First(request)) => {
                let patch_index = request.patch_index;
                // Pause DMA before parking the synth core so its streams can be restarted cleanly.
                PATCH_SAVE_DMA_PAUSE_CHANNEL.send(()).await;
                PATCH_SAVE_DMA_PAUSED_CHANNEL.receive().await;
                let patch = save_patch_to_flash(
                    &mut filesystem,
                    &mut cpu_control,
                    patch_index,
                    patch_count as u16,
                    request.patch,
                    &mut patch_save_buffer,
                );
                PATCH_SAVE_DMA_RESUME_CHANNEL.send(()).await;
                if !PATCH_SAVE_DMA_RESUMED_CHANNEL.receive().await {
                    println!("I2S DMA did not restart after patch save");
                }
                let succeeded = patch.is_some();
                if PATCH_SAVE_RESULT_CHANNEL
                    .try_send(PatchSaveResult { patch_index, patch })
                    .is_err()
                {
                    println!("patch save result dropped: synth queue full");
                }
                if NAVIGATION_SIGNAL
                    .try_send(Event {
                        event_identifier: PATCH_SAVE_EVENT_IDENTIFIER,
                        id: patch_index as u8,
                        value: succeeded as u16,
                    })
                    .is_err()
                {
                    println!("patch save display event dropped: navigation queue full");
                }
                continue;
            }
        };
        if DEBUG {
            println!(
                "event {:?} = {:?}, lengt = {:?} ",
                event.event_identifier,
                event.id,
                MAPPING_SIGNAL.len()
            );
        };
        match event.event_identifier {
            // Hardware menu button: toggles the GUI menu or exits patch selection.
            keyboard_input::GPIO0_MENU_BUTTON_PRESSED => {
                if patch_selection_mode {
                    patch_selection_mode = false;
                    menu_option_selected = false;
                    suppress_key_release = Some(event.id);
                    gui_menu_open = true;
                    LED_MESSAGE_CHANNEL
                        .send(LedMessage {
                            color: colors::BLACK,
                            id: PATCH_KEY_LED_ID,
                        })
                        .await;
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: GUI_MENU_BUTTON_EVENT_IDENTIFIER,
                            id: 0,
                            value: 1,
                        })
                        .await;
                } else {
                    gui_menu_open = !gui_menu_open;
                    if gui_menu_open {
                        led_show_menu_active = false;
                        envelope_menu_active = false;
                        mix_menu_active = false;
                        routing_menu_active = false;
                        machine_mode_menu_active = false;
                        lfo_menu_pair = None;
                        midi_menu_active = false;
                        if envelope_edit_mode {
                            envelope_edit_mode = false;
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: ENVELOPE_CHANGED_EVENT_IDENTIFIER,
                                    id: ENVELOPE_MODE_EVENT_ID,
                                    value: 0,
                                })
                                .await;
                        }
                        if filter_menu_active {
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: FILTER_CHANGED_EVENT_IDENTIFIER,
                                    id: FILTER_MODE_EVENT_ID,
                                    value: 0,
                                })
                                .await;
                        }
                        if overdrive_menu_active {
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: OVERDRIVE_CHANGED_EVENT_IDENTIFIER,
                                    id: OVERDRIVE_MODE_EVENT_ID,
                                    value: overdrive_edit_mode as u16,
                                })
                                .await;
                        }
                        if delay_menu_active {
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: DELAY_CHANGED_EVENT_IDENTIFIER,
                                    id: DELAY_MODE_EVENT_ID,
                                    value: 0,
                                })
                                .await;
                        }
                        if flanger_menu_active {
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: FLANGER_CHANGED_EVENT_IDENTIFIER,
                                    id: FLANGER_MODE_EVENT_ID,
                                    value: 0,
                                })
                                .await;
                        }
                        if bitcrunch_menu_active {
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: BITCRUNCH_CHANGED_EVENT_IDENTIFIER,
                                    id: BITCRUNCH_MODE_EVENT_ID,
                                    value: 0,
                                })
                                .await;
                        }
                        overdrive_menu_active = false;
                        delay_menu_active = false;
                        flanger_menu_active = false;
                        bitcrunch_menu_active = false;
                        filter_menu_active = false;
                        sensor_menu_active = false;
                    }
                    LED_MESSAGE_CHANNEL
                        .send(LedMessage {
                            color: if gui_menu_open {
                                colors::BLUE
                            } else {
                                colors::BLACK
                            },
                            id: GPIO0_MENU_LED_ID,
                        })
                        .await;
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: GUI_MENU_BUTTON_EVENT_IDENTIFIER,
                            id: 0,
                            value: gui_menu_open as u16,
                        })
                        .await;
                }
                if gui_menu_open {
                    encoder_mode = EncoderMode::MainMenu;
                    set_encoder_led_colors(led_color_index, encoder_mode).await;
                    set_action_key_led_colors(
                        led_color_index,
                        encoder_mode,
                        leds_enabled,
                        surround_enabled,
                    )
                    .await;
                }
            }
            // GUI selection: activates the highlighted menu option or commits a patch choice.
            GUI_MENU_OPTION_SELECTED_EVENT_IDENTIFIER => {
                let Some(&selected_menu) = GUI_MENU_OPTIONS.get(event.id as usize) else {
                    println!("selected menu index {} is out of range", event.id);
                    continue;
                };
                menu_option_selected = true;
                voice_parameters_active = event.id == 0;
                voice_page = VoicePage::default();
                mix_menu_active = event.id as usize == MIX_MENU_OPTION_INDEX;
                let selecting_envelope = event.id as usize == ENVELOPE_MENU_OPTION_INDEX;
                if envelope_edit_mode && !selecting_envelope {
                    envelope_edit_mode = false;
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: ENVELOPE_CHANGED_EVENT_IDENTIFIER,
                            id: ENVELOPE_MODE_EVENT_ID,
                            value: 0,
                        })
                        .await;
                }
                envelope_menu_active = selecting_envelope;
                if filter_menu_active && event.id as usize != FILTER_MENU_OPTION_INDEX {
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: FILTER_CHANGED_EVENT_IDENTIFIER,
                            id: FILTER_MODE_EVENT_ID,
                            value: 0,
                        })
                        .await;
                }
                if overdrive_menu_active && event.id as usize != OVERDRIVE_MENU_OPTION_INDEX {
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: OVERDRIVE_CHANGED_EVENT_IDENTIFIER,
                            id: OVERDRIVE_MODE_EVENT_ID,
                            value: overdrive_edit_mode as u16,
                        })
                        .await;
                }
                if delay_menu_active && event.id as usize != DELAY_MENU_OPTION_INDEX {
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: DELAY_CHANGED_EVENT_IDENTIFIER,
                            id: DELAY_MODE_EVENT_ID,
                            value: 0,
                        })
                        .await;
                }
                if flanger_menu_active && event.id as usize != FLANGER_MENU_OPTION_INDEX {
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: FLANGER_CHANGED_EVENT_IDENTIFIER,
                            id: FLANGER_MODE_EVENT_ID,
                            value: 0,
                        })
                        .await;
                }
                if bitcrunch_menu_active && event.id as usize != BITCRUNCH_MENU_OPTION_INDEX {
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: BITCRUNCH_CHANGED_EVENT_IDENTIFIER,
                            id: BITCRUNCH_MODE_EVENT_ID,
                            value: 0,
                        })
                        .await;
                }
                overdrive_menu_active = event.id as usize == OVERDRIVE_MENU_OPTION_INDEX;
                delay_menu_active = event.id as usize == DELAY_MENU_OPTION_INDEX;
                flanger_menu_active = event.id as usize == FLANGER_MENU_OPTION_INDEX;
                bitcrunch_menu_active = event.id as usize == BITCRUNCH_MENU_OPTION_INDEX;
                filter_menu_active = event.id as usize == FILTER_MENU_OPTION_INDEX;
                routing_menu_active = event.id as usize == ROUTING_MENU_OPTION_INDEX;
                sensor_menu_active = event.id as usize == SENSOR_MENU_OPTION_INDEX;
                machine_mode_menu_active = event.id as usize == MACHINE_MODE_MENU_OPTION_INDEX;
                if fm_edit_mode && (machine_mode_menu_active || voice_parameters_active) {
                    fm_edit_mode = false;
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: FM_CHANGED_EVENT_IDENTIFIER,
                            id: FM_MODE_EVENT_ID,
                            value: 0,
                        })
                        .await;
                }
                lfo_menu_pair = match event.id as usize {
                    LFO1_MENU_OPTION_INDEX => Some(0),
                    LFO2_MENU_OPTION_INDEX => Some(1),
                    _ => None,
                };
                led_show_menu_active = event.id as usize == LED_SHOW_MENU_OPTION_INDEX;
                midi_menu_active = event.id as usize == MIDI_MENU_OPTION_INDEX;
                if event.id as usize == PATCHES_MENU_OPTION_INDEX && patch_count > 0 {
                    patch_selection_mode = true;
                    gui_menu_open = true;
                    LED_MESSAGE_CHANNEL
                        .send(LedMessage {
                            color: colors::BLACK,
                            id: PATCH_KEY_LED_ID,
                        })
                        .await;
                    LED_MESSAGE_CHANNEL
                        .send(LedMessage {
                            color: colors::BLUE,
                            id: GPIO0_MENU_LED_ID,
                        })
                        .await;
                }
                encoder_mode = if patch_selection_mode {
                    EncoderMode::PatchBrowser
                } else {
                    EncoderMode::Menu {
                        option: selected_menu,
                        tuning: false,
                    }
                }
                .with_fm(FM_ENABLED.load(Ordering::Acquire));
                set_encoder_led_colors(led_color_index, encoder_mode).await;
                set_action_key_led_colors(
                    led_color_index,
                    encoder_mode,
                    leds_enabled,
                    surround_enabled,
                )
                .await;
                NAVIGATION_SIGNAL
                    .send(Event {
                        event_identifier: GUI_MENU_OPTION_SELECTED_EVENT_IDENTIFIER,
                        id: event.id,
                        value: if event.id as usize == PATCHES_MENU_OPTION_INDEX {
                            if patch_count == 0 {
                                u16::MAX
                            } else {
                                selected_patch as u16
                            }
                        } else {
                            event.value
                        },
                    })
                    .await;
                if envelope_menu_active {
                    envelope_edit_mode = true;
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: ENVELOPE_CHANGED_EVENT_IDENTIFIER,
                            id: ENVELOPE_MODE_EVENT_ID,
                            value: 1,
                        })
                        .await;
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: ENVELOPE_CONTROL,
                                    value: EnvelopeCommand::Refresh.value(),
                                },
                            },
                        })
                        .await;
                }
                if voice_parameters_active {
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: FM_STATUS_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: VOICE_STATUS_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                }
                if mix_menu_active {
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: MIX_REFRESH_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                }
                if routing_menu_active {
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: ROUTING_STATUS_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                }
                if machine_mode_menu_active {
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: MACHINE_MODE_STATUS_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                }
                if sensor_menu_active {
                    notify_sensor_setting(SENSOR_TOUCH_STATE_EVENT, u16::from(touch_enabled)).await;
                    notify_sensor_setting(SENSOR_TILT_STATE_EVENT, u16::from(tilt_enabled)).await;
                    notify_sensor_setting(SENSOR_ROUTE_EVENT, tilt_route as u16).await;
                    notify_sensor_setting(
                        SENSOR_CHORD_MODE_EVENT,
                        selected_chord_mode as u8 as u16,
                    )
                    .await;
                    if tilt_readings.iter().all(Option::is_none) {
                        notify_sensor_setting(SENSOR_TILT_UNAVAILABLE_EVENT, 0).await;
                    } else {
                        for (axis, reading) in tilt_readings.iter().enumerate() {
                            if let Some(value) = reading {
                                notify_sensor_setting(
                                    SENSOR_TILT_X_EVENT + axis as u8,
                                    u16::from(*value),
                                )
                                .await;
                            }
                        }
                    }
                }
                if let Some(pair) = lfo_menu_pair {
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: LFO_STATUS_CONTROL,
                                    value: pair,
                                },
                            },
                        })
                        .await;
                }
                if overdrive_menu_active {
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: OVERDRIVE_CHANGED_EVENT_IDENTIFIER,
                            id: OVERDRIVE_MODE_EVENT_ID,
                            value: 1,
                        })
                        .await;
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: OVERDRIVE_STATUS_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                }
                if delay_menu_active {
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: DELAY_CHANGED_EVENT_IDENTIFIER,
                            id: DELAY_MODE_EVENT_ID,
                            value: 1,
                        })
                        .await;
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: DELAY_STATUS_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                }
                if flanger_menu_active {
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: FLANGER_CHANGED_EVENT_IDENTIFIER,
                            id: FLANGER_MODE_EVENT_ID,
                            value: 1,
                        })
                        .await;
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: FLANGER_STATUS_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                }
                if bitcrunch_menu_active {
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: BITCRUNCH_CHANGED_EVENT_IDENTIFIER,
                            id: BITCRUNCH_MODE_EVENT_ID,
                            value: 1,
                        })
                        .await;
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: BITCRUNCH_STATUS_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                }
                if led_show_menu_active {
                    LED_POWER_CHANNEL.send(leds_enabled).await;
                    for (id, value) in [
                        (0, led_brightness as u16),
                        (1, led_color_index as u16),
                        (2, leds_enabled as u16),
                    ] {
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: LED_SHOW_CHANGED_EVENT_IDENTIFIER,
                                id,
                                value,
                            })
                            .await;
                    }
                }
                if filter_menu_active {
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: FILTER_CHANGED_EVENT_IDENTIFIER,
                            id: FILTER_MODE_EVENT_ID,
                            value: 1,
                        })
                        .await;
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: FILTER_STATUS_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                }
            }
            TILT_SENSOR_EVENT_IDENTIFIER => {
                if event.id == 2 {
                    tilt_readings = [None; 2];
                    if sensor_menu_active {
                        notify_sensor_setting(SENSOR_TILT_UNAVAILABLE_EVENT, 0).await;
                    }
                    continue;
                }
                let Some(reading) = tilt_readings.get_mut(usize::from(event.id)) else {
                    println!("invalid tilt sensor axis {}", event.id);
                    continue;
                };
                let raw = event.value as i16;
                let value = normalize_tilt(raw);
                if *reading != Some(value) {
                    *reading = Some(value);
                    if sensor_menu_active {
                        notify_sensor_setting(SENSOR_TILT_X_EVENT + event.id, u16::from(value))
                            .await;
                    }
                }
                if let Some(value) = tilt_route.routed_value(tilt_enabled, event.id, raw) {
                    let control = if tilt_route.controls_filter() {
                        TILT_FILTER_CONTROL
                    } else {
                        TILT_PITCH_CONTROL
                    };
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC { control, value },
                            },
                        })
                        .await;
                }
            }
            // Touch press: select a chord mode (0-7) or deselect (press again).
            TOUCH_BUTTON_EVENT_DOWN if touch_enabled && (event.id as usize) < 8 => {
                let new_mode = touch_matrix::ChordMode::from_touch_button(event.id);
                if selected_chord_mode == new_mode {
                    selected_chord_mode = touch_matrix::ChordMode::None;
                    if DEBUG {
                        esp_println::println!("Chord mode deselected");
                    }
                } else {
                    selected_chord_mode = new_mode;
                    if DEBUG {
                        esp_println::println!("Chord mode: {}", new_mode.name());
                    }
                }
                NAVIGATION_SIGNAL
                    .send(Event {
                        event_identifier: CHORD_CHANGED_EVENT_IDENTIFIER,
                        id: selected_chord_mode as u8,
                        value: 0,
                    })
                    .await;
                notify_sensor_setting(SENSOR_CHORD_MODE_EVENT, selected_chord_mode as u8 as u16)
                    .await;
            }
            // Touch release: ignored, mode selection is handled on press.
            TOUCH_BUTTON_EVENT_UP if touch_enabled && (event.id as usize) < 8 => {
                // Mode remains active until another button is pressed or released
            }
            /*
                        EventType::PotMeterChange => {
                            //println!("potmeter changed = {}, {}", event.id, event.value );
                            if event.id == 0 {
                                if last_value_pot0 != event.value
                                    && (event.value as i16 - last_value_pot0 as i16).abs() > MARGIN
                                {
                                    last_value_pot0 = event.value;

                                    NAVIGATION_SIGNAL
                                        .send(KeyEvent {
                                            event: EventType::PotMeterChange,
                                            id: 0,
                                            value: event.value,
                                        })
                                        .await;

                                    CODEC_SIGNAL
                                        .send(CodecEvent::ChangeVolume(event.value as u8))
                                        .await;
                                }
                            }
                            if event.id == 1 {
                                if last_value_pot1 != event.value
                                    && (event.value as i16 - last_value_pot1 as i16).abs() > MARGIN
                                {
                                    last_value_pot1 = event.value;
                                    NAVIGATION_SIGNAL
                                        .send(KeyEvent {
                                            event: EventType::PotMeterChange,
                                            id: 1,
                                            value: event.value,
                                        })
                                        .await;
                                    let message = midi_msg::MidiMsg::ChannelVoice {
                                        channel: if synth_active {
                                            Channel::Ch1
                                        } else {
                                            Channel::Ch2
                                        },
                                        msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                            control: midi_msg::ControlChange::AttackTime(event.value as u8),
                                        },
                                    };

                                    sender.publish(message).await;
                                }
                            }
                            if event.id == 2 {
                                if last_value_pot2 != event.value
                                    && (event.value as i16 - last_value_pot2 as i16).abs() > MARGIN
                                {
                                    last_value_pot2 = event.value;
                                    NAVIGATION_SIGNAL
                                        .send(KeyEvent {
                                            event: EventType::PotMeterChange,
                                            id: 2,
                                            value: event.value,
                                        })
                                        .await;
                                    if seq_active {
                                        SEQUENCE_KEY_CHANNEL
                                            .send(KeyEvent {
                                                event: EventType::ChangeSeqBPM,
                                                id: 0,
                                                value: event.value,
                                            })
                                            .await;
                                    }
                                    let message = midi_msg::MidiMsg::ChannelVoice {
                                        channel: if synth_active {
                                            Channel::Ch1
                                        } else {
                                            Channel::Ch2
                                        },
                                        msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                            control: midi_msg::ControlChange::DecayTime(event.value as u8),
                                        },
                                    };

                                    sender.publish(message).await;
                                }
                            }
                            if event.id == 3 {
                                if last_value_pot3 != event.value
                                    && (event.value as i16 - last_value_pot3 as i16).abs() > MARGIN
                                {
                                    last_value_pot3 = event.value;
                                    NAVIGATION_SIGNAL
                                        .send(KeyEvent {
                                            event: EventType::PotMeterChange,
                                            id: 3,
                                            value: event.value,
                                        })
                                        .await;

                                    let message = midi_msg::MidiMsg::ChannelVoice {
                                        channel: if synth_active {
                                            Channel::Ch1
                                        } else {
                                            Channel::Ch2
                                        },
                                        msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                            control: midi_msg::ControlChange::ReleaseTime(event.value as u8),
                                        },
                                    };

                                    sender.publish(message).await;
                                }
                            }
                        }
                        EventType::DrumModeActive => {
                            //println!("drum activated");
                            synth_active = false;
                            base = 35;
                        }
                        EventType::SynthModeActive => {
                            //println!("synth activated");
                            synth_active = true;
                        }
                        EventType::SequencerModeActive => {
                            seq_active = true;
                            let seq_task = sequence_task().unwrap();
                            SendSpawner::for_current_executor().await.spawn(seq_task);
                        }
                        EventType::PatchSelect => {
                            //println!("patch activated = {}", event.id);
                            let message = midi_msg::MidiMsg::ChannelVoice {
                                channel: if synth_active {
                                    Channel::Ch1
                                } else {
                                    Channel::Ch2
                                },
                                msg: midi_msg::ChannelVoiceMsg::ProgramChange { program: event.id },
                            };

                            sender.publish(message).await;
                        }
            */
            // Encoder rotation: routes knob turns to menu navigation or the active parameter.
            encoder::ENCODER_EVENT_ROTATION => {
                if event.id >= 4 {
                    println!("invalid encoder index {}", event.id);
                    continue;
                }
                NAVIGATION_SIGNAL
                    .send(Event {
                        event_identifier: ENCODER_USED_EVENT_IDENTIFIER,
                        id: event.id,
                        value: event.value,
                    })
                    .await;
                if !encoder_mode.is_active(event.id) {
                    continue;
                }
                if patch_selection_mode {
                    if event.id == 3 && patch_count > 0 {
                        selected_patch = if event.value == encoder::ENCODER_CLOCKWISE {
                            if selected_patch == 0 {
                                (patch_count - 1) as u8
                            } else {
                                selected_patch - 1
                            }
                        } else {
                            ((selected_patch as usize + 1) % patch_count) as u8
                        };
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: GUI_MENU_ROTATION_EVENT_IDENTIFIER,
                                id: event.id,
                                value: event.value,
                            })
                            .await;
                    }
                    continue;
                } else if gui_menu_open {
                    match event.id {
                        0 => {
                            change_headphone_volume(
                                &mut volume,
                                event.value == encoder::ENCODER_CLOCKWISE,
                            )
                            .await;
                        }
                        1 | 2 => {
                            if let Some((control, value)) = handle_main_menu_filter(&event) {
                                sender
                                    .publish(midi_msg::MidiMsg::ChannelVoice {
                                        channel: Channel::Ch1,
                                        msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                            control: midi_msg::ControlChange::CC { control, value },
                                        },
                                    })
                                    .await;
                            }
                        }
                        3 => {
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: GUI_MENU_ROTATION_EVENT_IDENTIFIER,
                                    id: event.id,
                                    value: event.value,
                                })
                                .await;
                        }
                        _ => {}
                    }
                    continue;
                } else if sensor_menu_active {
                    match event.id {
                        0 => {
                            selected_chord_mode = step_chord_mode(
                                selected_chord_mode,
                                event.value == encoder::ENCODER_CLOCKWISE,
                            );
                            notify_sensor_setting(
                                SENSOR_CHORD_MODE_EVENT,
                                selected_chord_mode as u8 as u16,
                            )
                            .await;
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: CHORD_CHANGED_EVENT_IDENTIFIER,
                                    id: selected_chord_mode as u8,
                                    value: 0,
                                })
                                .await;
                        }
                        1 => {
                            let next_route =
                                tilt_route.step(event.value == encoder::ENCODER_CLOCKWISE);
                            if tilt_route.controls_pitch() && !next_route.controls_pitch() {
                                sender
                                    .publish(midi_msg::MidiMsg::ChannelVoice {
                                        channel: Channel::Ch1,
                                        msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                            control: midi_msg::ControlChange::CC {
                                                control: TILT_PITCH_CONTROL,
                                                value: 64,
                                            },
                                        },
                                    })
                                    .await;
                            }
                            tilt_route = next_route;
                            notify_sensor_setting(SENSOR_ROUTE_EVENT, tilt_route as u16).await;
                        }
                        _ => {}
                    }
                    continue;
                } else if led_show_menu_active {
                    match event.id {
                        0 => {
                            led_brightness = if event.value == encoder::ENCODER_CLOCKWISE {
                                led_brightness.saturating_add(5)
                            } else {
                                led_brightness.saturating_sub(5)
                            };
                            LED_BRIGHTNESS_CHANNEL.send(led_brightness).await;
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: LED_SHOW_CHANGED_EVENT_IDENTIFIER,
                                    id: 0,
                                    value: led_brightness as u16,
                                })
                                .await;
                        }
                        1 => {
                            led_color_index = if event.value == encoder::ENCODER_CLOCKWISE {
                                (led_color_index + 1) % LED_COLOR_NAMES.len() as u8
                            } else {
                                (led_color_index + LED_COLOR_NAMES.len() as u8 - 1)
                                    % LED_COLOR_NAMES.len() as u8
                            };
                            note_led_color = led_color(led_color_index);
                            set_encoder_led_colors(led_color_index, encoder_mode).await;
                            set_action_key_led_colors(
                                led_color_index,
                                encoder_mode,
                                leds_enabled,
                                surround_enabled,
                            )
                            .await;
                            set_octave_led_colors(led_color_index, keypad_octave_shift).await;
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: LED_SHOW_CHANGED_EVENT_IDENTIFIER,
                                    id: 1,
                                    value: led_color_index as u16,
                                })
                                .await;
                        }
                        _ => {}
                    }
                } else if mix_menu_active {
                    match event.id {
                        0 => {
                            change_headphone_volume(
                                &mut volume,
                                event.value == encoder::ENCODER_CLOCKWISE,
                            )
                            .await;
                        }
                        2 => {
                            dac_volume = step_dac_volume(
                                dac_volume,
                                event.value == encoder::ENCODER_CLOCKWISE,
                            );
                            CODEC_SIGNAL
                                .send(CodecEvent::ChangeDacVolume(dac_volume))
                                .await;
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: MIX_CHANGED_EVENT_IDENTIFIER,
                                    id: 2,
                                    value: u16::from(dac_volume),
                                })
                                .await;
                        }
                        1 | 3 => {
                            let control = if event.id == 1 {
                                MIX_GAIN_CONTROL
                            } else {
                                MIX_PAN_CONTROL
                            };
                            sender
                                .publish(midi_msg::MidiMsg::ChannelVoice {
                                    channel: Channel::Ch1,
                                    msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                        control: midi_msg::ControlChange::CC {
                                            control,
                                            value: (event.value == encoder::ENCODER_CLOCKWISE)
                                                as u8,
                                        },
                                    },
                                })
                                .await;
                        }
                        _ => {}
                    }
                } else if machine_mode_menu_active {
                    match event.id {
                        0 => {
                            sender
                                .publish(midi_msg::MidiMsg::ChannelVoice {
                                    channel: Channel::Ch1,
                                    msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                        control: midi_msg::ControlChange::CC {
                                            control: MACHINE_MODE_CONTROL,
                                            value: (event.value == encoder::ENCODER_CLOCKWISE)
                                                as u8,
                                        },
                                    },
                                })
                                .await;
                        }
                        MACHINE_MODE_SURROUND_ENCODER_ID => {
                            surround_depth = step_surround_depth(
                                surround_depth,
                                event.value == encoder::ENCODER_CLOCKWISE,
                            );
                            CODEC_SIGNAL
                                .send(CodecEvent::SetSurroundDepth(surround_depth))
                                .await;
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: SURROUND_CHANGED_EVENT_IDENTIFIER,
                                    id: SURROUND_DEPTH_EVENT_ID,
                                    value: u16::from(surround_depth),
                                })
                                .await;
                        }
                        _ => {}
                    }
                } else if let Some(pair) = lfo_menu_pair {
                    let Some(control) = lfo_menu_control(pair, event.id) else {
                        continue;
                    };
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control,
                                    value: (event.value == encoder::ENCODER_CLOCKWISE) as u8,
                                },
                            },
                        })
                        .await;
                } else if routing_menu_active {
                    let control = match event.id {
                        0 => ROUTING_FILTER_CONTROL,
                        1 => ROUTING_FREQ_CONTROL,
                        2 => ROUTING_AMOUNT_CONTROL,
                        3 => ROUTING_BALANCE_CONTROL,
                        _ => continue,
                    };
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control,
                                    value: (event.value == encoder::ENCODER_CLOCKWISE) as u8,
                                },
                            },
                        })
                        .await;
                } else if voice_parameters_active {
                    let (control, value) = match voice_page {
                        VoicePage::Main => {
                            let control = match event.id {
                                0 => VOICE_WAVEFORM_CONTROL,
                                1 => VOICE_GLIDE_CONTROL,
                                2 => VOICE_NOISE_CONTROL,
                                3 => VOICE_GAIN_CONTROL,
                                _ => continue,
                            };
                            (control, event.value as u8)
                        }
                        VoicePage::Tuning => {
                            let clockwise = event.value == encoder::ENCODER_CLOCKWISE;
                            match voice_page.tuning_action(
                                event.id,
                                clockwise,
                                FM_ENABLED.load(Ordering::Acquire),
                            ) {
                                Some(crate::voice_selection::VoiceTuningAction::Tune(value)) => {
                                    (VOICE_TUNING_CONTROL, value)
                                }
                                Some(crate::voice_selection::VoiceTuningAction::FmRatio(
                                    direction,
                                )) => (FM_RATIO_CONTROL, u8::from(direction)),
                                Some(crate::voice_selection::VoiceTuningAction::FmDepth(
                                    direction,
                                )) => (FM_DEPTH_CONTROL, u8::from(direction)),
                                None => continue,
                            }
                        }
                    };
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC { control, value },
                            },
                        })
                        .await;
                } else if overdrive_menu_active {
                    if let Some((control, value)) = handle_overdrive_submenu(&event) {
                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: Channel::Ch1,
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::CC { control, value },
                                },
                            })
                            .await;
                    }
                } else if delay_menu_active {
                    if let Some((control, value)) = handle_delay_menu_submenu(&event) {
                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: Channel::Ch1,
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::CC { control, value },
                                },
                            })
                            .await;
                    }
                } else if flanger_menu_active {
                    if let Some((control, value)) = handle_flanger_submenu(&event) {
                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: Channel::Ch1,
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::CC { control, value },
                                },
                            })
                            .await;
                    }
                } else if bitcrunch_menu_active {
                    if let Some((control, value)) = handle_bitcrunch_submenu(&event) {
                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: Channel::Ch1,
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::CC { control, value },
                                },
                            })
                            .await;
                    }
                } else if filter_menu_active {
                    if let Some((control, value)) = handle_filter_submenu(&event) {
                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: Channel::Ch1,
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::CC { control, value },
                                },
                            })
                            .await;
                    }
                } else if envelope_edit_mode {
                    if event.id < 4 {
                        let command = EnvelopeCommand::Adjust {
                            parameter: event.id,
                            clockwise: event.value == encoder::ENCODER_CLOCKWISE,
                        };
                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: if synth_active {
                                    Channel::Ch1
                                } else {
                                    Channel::Ch2
                                },
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::CC {
                                        control: ENVELOPE_CONTROL,
                                        value: command.value(),
                                    },
                                },
                            })
                            .await;
                    }
                } else if overdrive_edit_mode {
                    if let Some((control, value)) = handle_overdrive_submenu(&event) {
                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: Channel::Ch1,
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::CC { control, value },
                                },
                            })
                            .await;
                    }
                } else if delay_edit_mode {
                    if let Some((control, value)) = handle_delay_submenu(&event) {
                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: Channel::Ch1,
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::CC { control, value },
                                },
                            })
                            .await;
                    }
                } else if fm_edit_mode {
                    if let Some((control, value)) = handle_fm_submenu(&event) {
                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: Channel::Ch1,
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::CC { control, value },
                                },
                            })
                            .await;
                    }
                } else {
                    //enc 0
                    if event.id == 0 {
                        change_headphone_volume(
                            &mut volume,
                            event.value == encoder::ENCODER_CLOCKWISE,
                        )
                        .await;
                    }

                    //enc 1
                    if event.id == 1 {
                        if event.value == encoder::ENCODER_CLOCKWISE {
                            //TODO: read max from filesystem once
                            voice = voice.saturating_add(1).min(87);
                        } else {
                            voice = voice.saturating_sub(1);
                        }

                        let message = midi_msg::MidiMsg::ChannelVoice {
                            channel: if synth_active {
                                Channel::Ch1
                            } else {
                                Channel::Ch2
                            },
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::SoundControl2(voice),
                            },
                        };

                        sender.publish(message).await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: WAVEFORM_CHANGED_EVENT_IDENTIFIER,
                                id: voice,
                                value: voice as u16,
                            })
                            .await;
                    }

                    //enc 2
                    if event.id == 2 {
                        let next_shift = if event.value == encoder::ENCODER_CLOCKWISE {
                            keypad_octave_shift
                                .saturating_add(1)
                                .min(MAX_KEYPAD_OCTAVE_SHIFT)
                        } else {
                            keypad_octave_shift
                                .saturating_sub(1)
                                .max(MIN_KEYPAD_OCTAVE_SHIFT)
                        };

                        if next_shift != keypad_octave_shift {
                            keypad_octave_shift = next_shift;
                            set_octave_led_colors(led_color_index, keypad_octave_shift).await;
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: KEYPAD_OCTAVE_CHANGED_EVENT_IDENTIFIER,
                                    id: 0,
                                    value: keypad_octave_shift as u8 as u16,
                                })
                                .await;
                        }
                    }

                    //enc 3
                    if event.id == 3 {
                        cutoff = if event.value == encoder::ENCODER_CLOCKWISE {
                            cutoff.saturating_add(1).min(127)
                        } else {
                            cutoff.saturating_sub(1)
                        };

                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: if synth_active {
                                    Channel::Ch1
                                } else {
                                    Channel::Ch2
                                },
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::SoundControl1(cutoff),
                                },
                            })
                            .await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: CUTOFF_CHANGED_EVENT_IDENTIFIER,
                                id: 0,
                                value: cutoff as u16,
                            })
                            .await;
                    }
                }
            }
            // Key press: handles octave shifts, mode/effect toggles, and note-on or sequencer actions.
            keyboard_input::KEYPAD_EVENT_DOWN => {
                if machine_mode_menu_active && event.id == OVERDRIVE_KEY_ID {
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: MACHINE_FM_TOGGLE_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                    suppress_key_release = Some(event.id);
                    continue;
                }
                if machine_mode_menu_active && event.id == MACHINE_MODE_SURROUND_KEY_ID {
                    surround_enabled = !surround_enabled;
                    set_action_key_led_colors(
                        led_color_index,
                        encoder_mode,
                        leds_enabled,
                        surround_enabled,
                    )
                    .await;
                    CODEC_SIGNAL
                        .send(CodecEvent::SetSurroundEnabled(surround_enabled))
                        .await;
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: SURROUND_CHANGED_EVENT_IDENTIFIER,
                            id: SURROUND_ENABLED_EVENT_ID,
                            value: u16::from(surround_enabled),
                        })
                        .await;
                    suppress_key_release = Some(event.id);
                    continue;
                }
                if sensor_menu_active && matches!(event.id, FM_KEY_ID | OVERDRIVE_KEY_ID) {
                    if event.id == FM_KEY_ID {
                        touch_enabled = !touch_enabled;
                        TOUCH_SENSOR_ENABLED.store(touch_enabled, Ordering::Release);
                        if !touch_enabled {
                            selected_chord_mode = touch_matrix::ChordMode::None;
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: CHORD_CHANGED_EVENT_IDENTIFIER,
                                    id: selected_chord_mode as u8,
                                    value: 0,
                                })
                                .await;
                            notify_sensor_setting(
                                SENSOR_CHORD_MODE_EVENT,
                                selected_chord_mode as u8 as u16,
                            )
                            .await;
                        }
                        notify_sensor_setting(SENSOR_TOUCH_STATE_EVENT, u16::from(touch_enabled))
                            .await;
                    } else {
                        tilt_enabled = !tilt_enabled;
                        TILT_SENSOR_ENABLED.store(tilt_enabled, Ordering::Release);
                        if !tilt_enabled && tilt_route.controls_pitch() {
                            sender
                                .publish(midi_msg::MidiMsg::ChannelVoice {
                                    channel: Channel::Ch1,
                                    msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                        control: midi_msg::ControlChange::CC {
                                            control: TILT_PITCH_CONTROL,
                                            value: 64,
                                        },
                                    },
                                })
                                .await;
                        }
                        notify_sensor_setting(SENSOR_TILT_STATE_EVENT, u16::from(tilt_enabled))
                            .await;
                    }
                    set_action_key_led_colors(
                        led_color_index,
                        encoder_mode,
                        leds_enabled,
                        surround_enabled,
                    )
                    .await;
                    suppress_key_release = Some(event.id);
                    continue;
                }
                if voice_page.handle_key_down(event.id, voice_parameters_active, gui_menu_open) {
                    suppress_voice_page_release = true;
                    encoder_mode = EncoderMode::Menu {
                        option: GuiMenuOption::Voices,
                        tuning: voice_page == VoicePage::Tuning,
                    }
                    .with_fm(FM_ENABLED.load(Ordering::Acquire));
                    set_encoder_led_colors(led_color_index, encoder_mode).await;
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: VOICE_PAGE_CHANGED_EVENT_IDENTIFIER,
                            id: 0,
                            value: u16::from(voice_page == VoicePage::Tuning),
                        })
                        .await;
                    continue;
                }
                if envelope_edit_mode
                    && envelope_menu_active
                    && event.id == OVERDRIVE_KEY_ID
                    && !gui_menu_open
                {
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: ENVELOPE_CONTROL,
                                    value: EnvelopeCommand::ToggleReverse.value(),
                                },
                            },
                        })
                        .await;
                    suppress_key_release = Some(event.id);
                    continue;
                }
                if envelope_edit_mode
                    && event.id == FM_KEY_ID
                    && !gui_menu_open
                    && crate::GROUP_ENVELOPE_ENABLED.load(core::sync::atomic::Ordering::Acquire)
                {
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: ENVELOPE_CONTROL,
                                    value: EnvelopeCommand::Select.value(),
                                },
                            },
                        })
                        .await;
                    suppress_key_release = Some(event.id);
                    continue;
                }
                if voice_parameters_active && event.id == FM_KEY_ID && !gui_menu_open {
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: VOICE_SELECT_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                    suppress_key_release = Some(event.id);
                    continue;
                }
                if patch_selection_mode && !seq_active && synth_active {
                    match event.id {
                        FM_KEY_ID => {
                            sender
                                .publish(midi_msg::MidiMsg::ChannelVoice {
                                    channel: Channel::Ch1,
                                    msg: midi_msg::ChannelVoiceMsg::ProgramChange {
                                        program: selected_patch,
                                    },
                                })
                                .await;
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: PATCH_SELECTION_EVENT_IDENTIFIER,
                                    id: selected_patch,
                                    value: 2,
                                })
                                .await;
                            patch_selection_mode = false;
                            menu_option_selected = false;
                            suppress_key_release = Some(event.id);
                            encoder_mode = EncoderMode::MainMenu;
                            set_encoder_led_colors(led_color_index, encoder_mode).await;
                            set_action_key_led_colors(
                                led_color_index,
                                encoder_mode,
                                leds_enabled,
                                surround_enabled,
                            )
                            .await;
                            continue;
                        }
                        PATCH_SAVE_KEY_ID => {
                            NAVIGATION_SIGNAL
                                .send(Event {
                                    event_identifier: PATCH_SAVE_STARTED_EVENT_IDENTIFIER,
                                    id: selected_patch,
                                    value: 0,
                                })
                                .await;
                            sender
                                .publish(midi_msg::MidiMsg::ChannelVoice {
                                    channel: Channel::Ch1,
                                    msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                        control: midi_msg::ControlChange::CC {
                                            control: PATCH_SAVE_INDEX_HIGH_CONTROL,
                                            value: selected_patch >> 7,
                                        },
                                    },
                                })
                                .await;
                            sender
                                .publish(midi_msg::MidiMsg::ChannelVoice {
                                    channel: Channel::Ch1,
                                    msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                        control: midi_msg::ControlChange::CC {
                                            control: PATCH_SAVE_CONTROL,
                                            value: selected_patch & 0x7F,
                                        },
                                    },
                                })
                                .await;
                            patch_selection_mode = false;
                            menu_option_selected = false;
                            suppress_key_release = Some(event.id);
                            encoder_mode = EncoderMode::MainMenu;
                            set_encoder_led_colors(led_color_index, encoder_mode).await;
                            set_action_key_led_colors(
                                led_color_index,
                                encoder_mode,
                                leds_enabled,
                                surround_enabled,
                            )
                            .await;
                            continue;
                        }
                        _ => {}
                    }
                }

                if matches!(
                    event.id,
                    KEYPAD_OCTAVE_DOWN_KEY_ID | KEYPAD_OCTAVE_UP_KEY_ID
                ) {
                    let next_shift = if event.id == KEYPAD_OCTAVE_DOWN_KEY_ID {
                        keypad_octave_shift
                            .saturating_sub(1)
                            .max(MIN_KEYPAD_OCTAVE_SHIFT)
                    } else {
                        keypad_octave_shift
                            .saturating_add(1)
                            .min(MAX_KEYPAD_OCTAVE_SHIFT)
                    };
                    if next_shift != keypad_octave_shift {
                        keypad_octave_shift = next_shift;
                        set_octave_led_colors(led_color_index, keypad_octave_shift).await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: KEYPAD_OCTAVE_CHANGED_EVENT_IDENTIFIER,
                                id: 0,
                                value: keypad_octave_shift as u8 as u16,
                            })
                            .await;
                    }
                    continue;
                }

                if REMAP_MIDI[event.id as usize] == 99
                    && !menu_action_key_is_active(
                        event.id,
                        gui_menu_open,
                        patch_selection_mode,
                        menu_option_selected,
                        led_show_menu_active,
                        filter_menu_active,
                        overdrive_menu_active,
                        delay_menu_active,
                        flanger_menu_active,
                        bitcrunch_menu_active,
                        midi_menu_active,
                        sensor_menu_active,
                    )
                {
                    continue;
                }

                let mut remap = if event.id == FM_KEY_ID {
                    99
                } else {
                    REMAP_MIDI[event.id as usize]
                };
                let mut led_remap = REMAP_MIDI_LED[event.id as usize];

                if midi_menu_active
                    && !seq_active
                    && synth_active
                    && matches!(event.id, MIDI_USB_KEY_ID | MIDI_UART_KEY_ID)
                {
                    let (enabled, option_id) = if event.id == MIDI_USB_KEY_ID {
                        let enabled =
                            !crate::USB_MIDI_ENABLED.load(core::sync::atomic::Ordering::Acquire);
                        crate::USB_MIDI_ENABLED
                            .store(enabled, core::sync::atomic::Ordering::Release);
                        if !enabled {
                            crate::midi_output::USB_OUT.clear();
                        }
                        (enabled, 0)
                    } else {
                        let enabled =
                            !crate::UART_MIDI_ENABLED.load(core::sync::atomic::Ordering::Acquire);
                        crate::UART_MIDI_ENABLED
                            .store(enabled, core::sync::atomic::Ordering::Release);
                        if !enabled {
                            crate::midi_output::UART_OUT.clear();
                        }
                        (enabled, 1)
                    };
                    set_action_key_led_colors(
                        led_color_index,
                        encoder_mode,
                        leds_enabled,
                        surround_enabled,
                    )
                    .await;
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: MIDI_CHANGED_EVENT_IDENTIFIER,
                            id: option_id,
                            value: enabled as u16,
                        })
                        .await;
                    continue;
                }

                if seq_active {
                    remap = REMAP_SEQ[event.id as usize];
                }

                if filter_menu_active && !voice_parameters_active && !seq_active && synth_active {
                    let control = (event.id == FILTER_SLOPE_KEY_ID).then_some(FILTER_SLOPE_CONTROL);
                    if let Some(control) = control {
                        remap = 99;
                        led_remap = 99;
                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: Channel::Ch1,
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::CC { control, value: 0 },
                                },
                            })
                            .await;
                    }
                }
                if voice_parameters_active && remap == 99 {
                    led_remap = 99;
                }

                if event.id == ENVELOPE_KEY_ID
                    && !envelope_menu_active
                    && !voice_parameters_active
                    && !filter_menu_active
                    && !seq_active
                    && synth_active
                {
                    envelope_edit_mode = !envelope_edit_mode;
                    if envelope_edit_mode && overdrive_edit_mode {
                        overdrive_edit_mode = false;
                        LED_MESSAGE_CHANNEL
                            .send(LedMessage {
                                color: colors::BLACK,
                                id: OVERDRIVE_KEY_LED_ID,
                            })
                            .await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: OVERDRIVE_CHANGED_EVENT_IDENTIFIER,
                                id: OVERDRIVE_MODE_EVENT_ID,
                                value: overdrive_menu_active as u16,
                            })
                            .await;
                    }
                    if envelope_edit_mode && delay_edit_mode {
                        delay_edit_mode = false;
                        LED_MESSAGE_CHANNEL
                            .send(LedMessage {
                                color: colors::BLACK,
                                id: DELAY_KEY_LED_ID,
                            })
                            .await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: DELAY_CHANGED_EVENT_IDENTIFIER,
                                id: DELAY_MODE_EVENT_ID,
                                value: 0,
                            })
                            .await;
                    }
                    if envelope_edit_mode && fm_edit_mode {
                        fm_edit_mode = false;
                        LED_MESSAGE_CHANNEL
                            .send(LedMessage {
                                color: colors::BLACK,
                                id: FM_KEY_LED_ID,
                            })
                            .await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: FM_CHANGED_EVENT_IDENTIFIER,
                                id: FM_MODE_EVENT_ID,
                                value: 0,
                            })
                            .await;
                    }
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: ENVELOPE_CHANGED_EVENT_IDENTIFIER,
                            id: ENVELOPE_MODE_EVENT_ID,
                            value: envelope_edit_mode as u16,
                        })
                        .await;
                    if envelope_edit_mode {
                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: Channel::Ch1,
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::CC {
                                        control: ENVELOPE_CONTROL,
                                        value: EnvelopeCommand::Refresh.value(),
                                    },
                                },
                            })
                            .await;
                    }
                }

                if event.id == OVERDRIVE_KEY_ID
                    && !voice_parameters_active
                    && !filter_menu_active
                    && !seq_active
                    && synth_active
                {
                    overdrive_edit_mode = !overdrive_edit_mode;
                    if overdrive_edit_mode && envelope_edit_mode {
                        envelope_edit_mode = false;
                        LED_MESSAGE_CHANNEL
                            .send(LedMessage {
                                color: colors::BLACK,
                                id: ENVELOPE_KEY_LED_ID,
                            })
                            .await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: ENVELOPE_CHANGED_EVENT_IDENTIFIER,
                                id: ENVELOPE_MODE_EVENT_ID,
                                value: 0,
                            })
                            .await;
                    }
                    if overdrive_edit_mode && delay_edit_mode {
                        delay_edit_mode = false;
                        LED_MESSAGE_CHANNEL
                            .send(LedMessage {
                                color: colors::BLACK,
                                id: DELAY_KEY_LED_ID,
                            })
                            .await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: DELAY_CHANGED_EVENT_IDENTIFIER,
                                id: DELAY_MODE_EVENT_ID,
                                value: 0,
                            })
                            .await;
                    }
                    if overdrive_edit_mode && fm_edit_mode {
                        fm_edit_mode = false;
                        LED_MESSAGE_CHANNEL
                            .send(LedMessage {
                                color: colors::BLACK,
                                id: FM_KEY_LED_ID,
                            })
                            .await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: FM_CHANGED_EVENT_IDENTIFIER,
                                id: FM_MODE_EVENT_ID,
                                value: 0,
                            })
                            .await;
                    }
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: OVERDRIVE_CHANGED_EVENT_IDENTIFIER,
                            id: OVERDRIVE_MODE_EVENT_ID,
                            value: (overdrive_edit_mode || overdrive_menu_active) as u16,
                        })
                        .await;
                    if overdrive_edit_mode {
                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: Channel::Ch1,
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::CC {
                                        control: OVERDRIVE_STATUS_CONTROL,
                                        value: 0,
                                    },
                                },
                            })
                            .await;
                    }
                }

                if event.id == DELAY_KEY_ID
                    && !voice_parameters_active
                    && !filter_menu_active
                    && !seq_active
                    && synth_active
                {
                    delay_edit_mode = !delay_edit_mode;
                    if delay_edit_mode && envelope_edit_mode {
                        envelope_edit_mode = false;
                        LED_MESSAGE_CHANNEL
                            .send(LedMessage {
                                color: colors::BLACK,
                                id: ENVELOPE_KEY_LED_ID,
                            })
                            .await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: ENVELOPE_CHANGED_EVENT_IDENTIFIER,
                                id: ENVELOPE_MODE_EVENT_ID,
                                value: 0,
                            })
                            .await;
                    }
                    if delay_edit_mode && overdrive_edit_mode {
                        overdrive_edit_mode = false;
                        LED_MESSAGE_CHANNEL
                            .send(LedMessage {
                                color: colors::BLACK,
                                id: OVERDRIVE_KEY_LED_ID,
                            })
                            .await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: OVERDRIVE_CHANGED_EVENT_IDENTIFIER,
                                id: OVERDRIVE_MODE_EVENT_ID,
                                value: overdrive_menu_active as u16,
                            })
                            .await;
                    }
                    if delay_edit_mode && fm_edit_mode {
                        fm_edit_mode = false;
                        LED_MESSAGE_CHANNEL
                            .send(LedMessage {
                                color: colors::BLACK,
                                id: FM_KEY_LED_ID,
                            })
                            .await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: FM_CHANGED_EVENT_IDENTIFIER,
                                id: FM_MODE_EVENT_ID,
                                value: 0,
                            })
                            .await;
                    }
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: DELAY_CHANGED_EVENT_IDENTIFIER,
                            id: DELAY_MODE_EVENT_ID,
                            value: delay_edit_mode as u16,
                        })
                        .await;
                    if delay_edit_mode {
                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: Channel::Ch1,
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::CC {
                                        control: DELAY_STATUS_CONTROL,
                                        value: 0,
                                    },
                                },
                            })
                            .await;
                    }
                }

                if event.id == FM_KEY_ID && led_show_menu_active && !seq_active && synth_active {
                    leds_enabled = !leds_enabled;
                    set_action_key_led_colors(
                        led_color_index,
                        encoder_mode,
                        leds_enabled,
                        surround_enabled,
                    )
                    .await;
                    LED_POWER_CHANNEL.send(leds_enabled).await;
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: LED_SHOW_CHANGED_EVENT_IDENTIFIER,
                            id: 2,
                            value: leds_enabled as u16,
                        })
                        .await;
                } else if event.id == FILTER_ENABLE_KEY_ID
                    && filter_menu_active
                    && !voice_parameters_active
                    && !seq_active
                    && synth_active
                {
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: FILTER_ENABLE_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                } else if event.id == FM_KEY_ID
                    && overdrive_menu_active
                    && !voice_parameters_active
                    && !seq_active
                    && synth_active
                {
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: OVERDRIVE_ENABLE_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                } else if event.id == FM_KEY_ID
                    && delay_menu_active
                    && !voice_parameters_active
                    && !seq_active
                    && synth_active
                {
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: DELAY_ENABLE_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                } else if event.id == FM_KEY_ID
                    && flanger_menu_active
                    && !voice_parameters_active
                    && !seq_active
                    && synth_active
                {
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: FLANGER_ENABLE_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                } else if event.id == FM_KEY_ID
                    && bitcrunch_menu_active
                    && !voice_parameters_active
                    && !seq_active
                    && synth_active
                {
                    sender
                        .publish(midi_msg::MidiMsg::ChannelVoice {
                            channel: Channel::Ch1,
                            msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                control: midi_msg::ControlChange::CC {
                                    control: BITCRUNCH_ENABLE_CONTROL,
                                    value: 0,
                                },
                            },
                        })
                        .await;
                } else if event.id == FM_KEY_ID
                    && !voice_parameters_active
                    && !seq_active
                    && synth_active
                {
                    fm_edit_mode = !fm_edit_mode;
                    if fm_edit_mode && envelope_edit_mode {
                        envelope_edit_mode = false;
                        LED_MESSAGE_CHANNEL
                            .send(LedMessage {
                                color: colors::BLACK,
                                id: ENVELOPE_KEY_LED_ID,
                            })
                            .await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: ENVELOPE_CHANGED_EVENT_IDENTIFIER,
                                id: ENVELOPE_MODE_EVENT_ID,
                                value: 0,
                            })
                            .await;
                    }
                    if fm_edit_mode && overdrive_edit_mode {
                        overdrive_edit_mode = false;
                        LED_MESSAGE_CHANNEL
                            .send(LedMessage {
                                color: colors::BLACK,
                                id: OVERDRIVE_KEY_LED_ID,
                            })
                            .await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: OVERDRIVE_CHANGED_EVENT_IDENTIFIER,
                                id: OVERDRIVE_MODE_EVENT_ID,
                                value: overdrive_menu_active as u16,
                            })
                            .await;
                    }
                    if fm_edit_mode && delay_edit_mode {
                        delay_edit_mode = false;
                        LED_MESSAGE_CHANNEL
                            .send(LedMessage {
                                color: colors::BLACK,
                                id: DELAY_KEY_LED_ID,
                            })
                            .await;
                        NAVIGATION_SIGNAL
                            .send(Event {
                                event_identifier: DELAY_CHANGED_EVENT_IDENTIFIER,
                                id: DELAY_MODE_EVENT_ID,
                                value: 0,
                            })
                            .await;
                    }
                    NAVIGATION_SIGNAL
                        .send(Event {
                            event_identifier: FM_CHANGED_EVENT_IDENTIFIER,
                            id: FM_MODE_EVENT_ID,
                            value: fm_edit_mode as u16,
                        })
                        .await;
                    if fm_edit_mode {
                        sender
                            .publish(midi_msg::MidiMsg::ChannelVoice {
                                channel: Channel::Ch1,
                                msg: midi_msg::ChannelVoiceMsg::ControlChange {
                                    control: midi_msg::ControlChange::CC {
                                        control: FM_STATUS_CONTROL,
                                        value: 0,
                                    },
                                },
                            })
                            .await;
                    }
                }

                if remap != 99 {
                    if !seq_active {
                        let intervals = selected_chord_mode.intervals();
                        let mut notes = ActiveNotes::default();
                        for (index, interval) in intervals.iter().enumerate() {
                            let note = ((base as i16 + remap as i16 + *interval as i16)
                                + keypad_octave_shift as i16 * 12)
                                as u8;
                            notes.notes[index] = note;
                            notes.len += 1;
                            let message = midi_msg::MidiMsg::ChannelVoice {
                                channel: if synth_active {
                                    Channel::Ch1
                                } else {
                                    Channel::Ch2
                                },
                                msg: midi_msg::ChannelVoiceMsg::NoteOn {
                                    note,
                                    velocity: VEL,
                                },
                            };
                            crate::midi_output::send_local_note(&message);
                            sender.publish(message).await;
                        }
                        active_notes[event.id as usize] = Some(notes);
                    } else {
                        /*    SEQUENCE_KEY_CHANNEL
                        .send(KeyEvent {
                            event: EventType::ChangeSeqKey,
                            id: remap,
                            value: lane,
                        })
                        .await;*/
                    }
                } else if event.id != FM_KEY_ID && !voice_parameters_active {
                    println!("no node {}", event.id);
                    match event.id {
                        13
                            if seq_active
                                && pattern > 0 => {
                                    pattern -= 1;
                                    println!("pattern {}", pattern);
                                    /*
                                    SEQUENCE_KEY_CHANNEL
                                        .send(KeyEvent {
                                            event: EventType::ChangeSeqPattern,
                                            id: 0,
                                            value: pattern,
                                        })
                                        .await;*/
                                }
                        14
                            //if synth_active { base += 12; }
                            if seq_active
                                && pattern < (MAX_AMOUNT_OF_PATTERNS - 1) as u16 => {
                                    pattern += 1;
                                    println!("pattern {}", pattern);
                                    /*
                                    SEQUENCE_KEY_CHANNEL
                                        .send(KeyEvent {
                                            event: EventType::ChangeSeqPattern,
                                            id: 0,
                                            value: pattern,
                                        })
                                        .await;
                                    */
                                }
                        18
                            if seq_active => {
                                /*
                                SEQUENCE_KEY_CHANNEL
                                    .send(KeyEvent {
                                        event: EventType::PlayActiveLaneNoteSeq,
                                        id: 0,
                                        value: 0,
                                    })
                                    .await;
                                */
                            }
                        23
                            if seq_active => {
                                /*
                                SEQUENCE_KEY_CHANNEL
                                    .send(KeyEvent {
                                        event: EventType::StartStopSeqPattern,
                                        id: 0,
                                        value: 0,
                                    })
                                    .await;
                                */
                            }

                            //TILT_SIGNAL.send(EventType::TiltNoteDown).await;
                        19 => {
                            /*
                            NAVIGATION_SIGNAL
                                .send(KeyEvent {
                                    event: EventType::MenuLeft,
                                    id: 0,
                                    value: 0,
                                })
                                .await;
                            */
                            //TILT_SIGNAL.send(EventType::TiltNoteDown).await;
                        }
                        //C2
                        20
                            //   base = 36;
                            if seq_active
                                && lane > 0 => {
                                    lane -= 1;
                                    /*
                                    SEQUENCE_KEY_CHANNEL
                                        .send(KeyEvent {
                                            event: EventType::ChangeSeqLane,
                                            id: 0,
                                            value: lane,
                                        })
                                        .await;
                                    */
                                }
                            /*
                            NAVIGATION_SIGNAL
                                .send(KeyEvent {
                                    event: EventType::MenuUp,
                                    id: 0,
                                    value: 0,
                                })
                                .await;
                            */
                        //C3
                        21 => {
                            //    base = 48;
                            /*
                            NAVIGATION_SIGNAL
                                .send(KeyEvent {
                                    event: EventType::MenuRight,
                                    id: 0,
                                    value: 0,
                                })
                                .await;
                             */
                        }
                        //C4
                        22 => {
                            // base = 60;
                            /*
                            if seq_active {
                                if lane < (AMOUNT_OF_LANES - 1) as u16 {
                                    lane = lane + 1;
                                    SEQUENCE_KEY_CHANNEL
                                        .send(KeyEvent {
                                            event: EventType::ChangeSeqLane,
                                            id: 0,
                                            value: lane,
                                        })
                                        .await;
                                }
                            }

                            NAVIGATION_SIGNAL
                                .send(KeyEvent {
                                    event: EventType::MenuDown,
                                    id: 0,
                                    value: 0,
                                })
                                .await;
                            */
                        }
                        _ => {}
                    }
                };
                if !seq_active {
                    if !voice_parameters_active && !filter_menu_active && !led_show_menu_active {
                        if event.id == ENVELOPE_KEY_ID {
                            led_remap = ENVELOPE_KEY_LED_ID;
                        } else if event.id == OVERDRIVE_KEY_ID {
                            led_remap = OVERDRIVE_KEY_LED_ID;
                        } else if event.id == DELAY_KEY_ID {
                            led_remap = DELAY_KEY_LED_ID;
                        } else if event.id == FM_KEY_ID {
                            led_remap = FM_KEY_LED_ID;
                        }
                    }
                    if bitcrunch_menu_active && event.id == FM_KEY_ID {
                        led_remap = 99;
                    }
                    if action_key_highlighted(event.id, encoder_mode) {
                        led_remap = 99;
                    }
                    if led_remap != 99 {
                        LED_MESSAGE_CHANNEL
                            .send(LedMessage {
                                color: if !voice_parameters_active
                                    && !filter_menu_active
                                    && !led_show_menu_active
                                    && event.id == ENVELOPE_KEY_ID
                                {
                                    if envelope_edit_mode {
                                        colors::BLUE
                                    } else {
                                        colors::BLACK
                                    }
                                } else if !voice_parameters_active
                                    && !filter_menu_active
                                    && !led_show_menu_active
                                    && event.id == OVERDRIVE_KEY_ID
                                {
                                    if overdrive_edit_mode {
                                        colors::BLUE
                                    } else {
                                        colors::BLACK
                                    }
                                } else if !voice_parameters_active
                                    && !filter_menu_active
                                    && !led_show_menu_active
                                    && event.id == DELAY_KEY_ID
                                {
                                    if delay_edit_mode {
                                        colors::BLUE
                                    } else {
                                        colors::BLACK
                                    }
                                } else if !voice_parameters_active
                                    && !filter_menu_active
                                    && !led_show_menu_active
                                    && event.id == FM_KEY_ID
                                {
                                    if fm_edit_mode {
                                        colors::BLUE
                                    } else {
                                        colors::BLACK
                                    }
                                } else {
                                    note_led_color
                                },
                                id: led_remap,
                            })
                            .await;
                    }
                }
            }

            // Key release: sends note-off and clears the corresponding key/effect LED.
            keyboard_input::KEYPAD_EVENT_UP => {
                if event.id == VOICE_PAGE_KEY_ID && suppress_voice_page_release {
                    suppress_voice_page_release = false;
                    continue;
                }
                if suppress_key_release == Some(event.id) {
                    suppress_key_release = None;
                    continue;
                }
                if REMAP_MIDI[event.id as usize] == 99
                    && !menu_action_key_is_active(
                        event.id,
                        gui_menu_open,
                        patch_selection_mode,
                        menu_option_selected,
                        led_show_menu_active,
                        filter_menu_active,
                        overdrive_menu_active,
                        delay_menu_active,
                        flanger_menu_active,
                        bitcrunch_menu_active,
                        midi_menu_active,
                        sensor_menu_active,
                    )
                {
                    continue;
                }

                let mut remap = if event.id == FM_KEY_ID {
                    99
                } else {
                    REMAP_MIDI[event.id as usize]
                };
                let mut led_remap = REMAP_MIDI_LED[event.id as usize];
                if midi_menu_active && matches!(event.id, MIDI_USB_KEY_ID | MIDI_UART_KEY_ID) {
                    remap = 99;
                    led_remap = 99;
                }
                if filter_menu_active
                    && !seq_active
                    && matches!(event.id, FILTER_ENABLE_KEY_ID | FILTER_SLOPE_KEY_ID)
                {
                    remap = 99;
                    led_remap = 99;
                }
                if led_show_menu_active && event.id == FM_KEY_ID {
                    remap = 99;
                    led_remap = 99;
                }
                if flanger_menu_active && event.id == FM_KEY_ID {
                    remap = 99;
                    led_remap = 99;
                }
                if bitcrunch_menu_active && event.id == FM_KEY_ID {
                    led_remap = 99;
                }
                if voice_parameters_active && remap == 99 {
                    led_remap = 99;
                }
                if event.id == ENVELOPE_KEY_ID
                    && !seq_active
                    && !voice_parameters_active
                    && !filter_menu_active
                    && !led_show_menu_active
                {
                    led_remap = ENVELOPE_KEY_LED_ID;
                } else if event.id == OVERDRIVE_KEY_ID
                    && !seq_active
                    && !voice_parameters_active
                    && !filter_menu_active
                    && !led_show_menu_active
                {
                    led_remap = OVERDRIVE_KEY_LED_ID;
                } else if event.id == DELAY_KEY_ID
                    && !seq_active
                    && !voice_parameters_active
                    && !filter_menu_active
                    && !led_show_menu_active
                {
                    led_remap = DELAY_KEY_LED_ID;
                } else if event.id == FM_KEY_ID
                    && !seq_active
                    && !voice_parameters_active
                    && !filter_menu_active
                    && !led_show_menu_active
                    && !flanger_menu_active
                    && !bitcrunch_menu_active
                {
                    led_remap = FM_KEY_LED_ID;
                }
                if action_key_highlighted(event.id, encoder_mode) {
                    led_remap = 99;
                }

                if remap != 99 {
                    let notes = active_notes[event.id as usize].take().unwrap_or_else(|| {
                        let mut notes = ActiveNotes::default();
                        notes.notes[0] =
                            ((base as i16 + remap as i16) + keypad_octave_shift as i16 * 12) as u8;
                        notes.len = 1;
                        notes
                    });
                    for note in notes.notes.into_iter().take(notes.len) {
                        let message = midi_msg::MidiMsg::ChannelVoice {
                            channel: if synth_active {
                                Channel::Ch1
                            } else {
                                Channel::Ch2
                            },
                            msg: midi_msg::ChannelVoiceMsg::NoteOff {
                                note,
                                velocity: VEL,
                            },
                        };
                        crate::midi_output::send_local_note(&message);
                        sender.publish(message).await;
                    }
                } else {
                    // println!("event {:?}", event.id);
                    if event.id == 23 {
                        // TILT_SIGNAL.send(EventType::TiltNoteUp).await;
                    }
                };
                if !seq_active && led_remap != 99 {
                    let keep_edit_led = (event.id == ENVELOPE_KEY_ID && envelope_edit_mode)
                        || (event.id == OVERDRIVE_KEY_ID && overdrive_edit_mode)
                        || (event.id == DELAY_KEY_ID && delay_edit_mode);
                    let keep_edit_led = keep_edit_led || (event.id == FM_KEY_ID && fm_edit_mode);
                    if !keep_edit_led {
                        LED_MESSAGE_CHANNEL
                            .send(LedMessage {
                                color: colors::BLACK,
                                id: led_remap,
                                //brightness: BRIGTHNESS,
                            })
                            .await;
                    }
                }
            }
            // Ignore event kinds that are not handled by this mapping task.
            _e => {
                /*
                NAVIGATION_SIGNAL
                    .send(KeyEvent {
                        event: e,
                        id: 0,
                        value: 0,
                    })
                    .await;
                  */
            }
        }
    }
}
