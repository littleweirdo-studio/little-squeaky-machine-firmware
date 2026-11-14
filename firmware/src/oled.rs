extern crate alloc;
use alloc::string::String;
use alloc::string::ToString;
use alloc::{format, vec, vec::Vec};
use embassy_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
// use embassy_futures::join::join;
use embassy_futures::select::{Either, select};
use embassy_time::{Duration, Instant, Timer};
use embedded_graphics::Drawable;
use embedded_graphics::mono_font::{MonoTextStyle, ascii::FONT_4X6, ascii::FONT_6X10};
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::{DrawTarget, Point, Size};
use embedded_graphics::primitives::{
    Circle, Line, PrimitiveStyle, Rectangle, RoundedRectangle, StyledDrawable,
};
use embedded_graphics::text::Text;
use embedded_graphics_unicodefonts::MONO_6X10;
use esp_alloc as _;
use esp_backtrace as _;
use esp_hal::peripherals::Peripherals;
// use esp_println::println;
use esp_storage::FlashStorage;
use little_weirdo_filesystem::WeirdoFileSystem;
use little_weirdo_gui::about::About;
use little_weirdo_gui::{
    DrawItem, Event, NAVIGATION_SIGNAL, NO_ACTIVITY_EVENT, NO_MENU_EVENT, Navigatable,
    display::VerticalOffsetTarget,
    encoder_display::EncoderDisplay,
    menu::{Menu, MenuIcon},
    splash::Splash,
};
use ssd1306::prelude::DisplayRotation;
use ssd1306::size::DisplaySize128x64;
use ssd1306::{I2CDisplayInterface, Ssd1306Async};

use crate::I2c1Bus;
use crate::VERSION;
use crate::led::INITIAL_BRIGHTNESS;
use crate::mapping::{
    CHORD_CHANGED_EVENT_IDENTIFIER, CHORD_NAMES, CUTOFF_CHANGED_EVENT_IDENTIFIER,
    DELAY_CHANGED_EVENT_IDENTIFIER, DELAY_MODE_EVENT_ID, ENCODER_USED_EVENT_IDENTIFIER,
    ENVELOPE_CHANGED_EVENT_IDENTIFIER, ENVELOPE_MENU_OPTION_INDEX, ENVELOPE_MODE_EVENT_ID,
    FILTER_CHANGED_EVENT_IDENTIFIER, FILTER_MENU_OPTION_INDEX, FILTER_MODE_EVENT_ID,
    FM_CHANGED_EVENT_IDENTIFIER, FM_MODE_EVENT_ID, GUI_MENU_BUTTON_EVENT_IDENTIFIER,
    GUI_MENU_OPTION_SELECTED_EVENT_IDENTIFIER, GUI_MENU_ROTATION_EVENT_IDENTIFIER,
    INITIAL_ENVELOPE_VALUES, INITIAL_KEYPAD_OCTAVE_SHIFT, INITIAL_LED_COLOR_INDEX, INITIAL_VOLUME,
    KEYPAD_OCTAVE_CHANGED_EVENT_IDENTIFIER, LED_COLOR_NAMES, LED_SHOW_CHANGED_EVENT_IDENTIFIER,
    LED_SHOW_MENU_OPTION_INDEX, MIDI_CHANGED_EVENT_IDENTIFIER, MIDI_MENU_OPTION_INDEX,
    MIX_CHANGED_EVENT_IDENTIFIER, MIX_MENU_OPTION_INDEX, OVERDRIVE_CHANGED_EVENT_IDENTIFIER,
    OVERDRIVE_MODE_EVENT_ID, PATCH_SELECTION_EVENT_IDENTIFIER, PATCHES_MENU_OPTION_INDEX,
    VOICE_PARAMETERS_CHANGED_EVENT_IDENTIFIER, VOLUME_CHANGED_EVENT_IDENTIFIER,
    WAVEFORM_CHANGED_EVENT_IDENTIFIER, envelope_time_ms,
};
use crate::synth::SoundBank;

const WAVEFORM_SAMPLE_COUNT: usize = 600;
const WAVEFORM_BYTE_COUNT: usize = WAVEFORM_SAMPLE_COUNT * 2;
const WAVEFORM_NAMES_KEY: u32 = 600;
const WELCOME_SCREEN_DURATION: Duration = Duration::from_secs(3);
const OCTAVE_OVERLAY_DURATION: Duration = Duration::from_millis(800);
const ABOUT_MENU_OPTION_INDEX: usize = 14;
const ABOUT_TEXT: &str =
    "LttL Hi SQυεΛκY Things Machine v1.0 ♫ §QυεΛΛΛΛκκ Cαη ħαρρεη α⊥ αηψ тıмε! ©'26 HST∞LAB ♥♪♥";
const SCREEN_TRANSITION_OFFSETS: [i32; 8] = [-64, -48, -32, -16, -6, 1, -2, 0];
const SCREEN_TRANSITION_FRAME_DURATION: Duration = Duration::from_millis(18);
const GUI_MENU_OPTIONS: [(&str, MenuIcon); 16] = [
    ("VOICES 1..8", MenuIcon::Voices),
    ("SOUND MIX", MenuIcon::Mix),
    ("FX DISTORTION", MenuIcon::Distortion),
    ("FX DELAY", MenuIcon::Delay),
    ("FX FLANGER", MenuIcon::Flanger),
    ("FX BITCRUNCH", MenuIcon::Bitbrunch),
    ("FILTER", MenuIcon::Filter),
    ("ENVELOPES 1..8", MenuIcon::Envelope),
    ("ROUTING", MenuIcon::Routing),
    ("LFO 1&2", MenuIcon::LFO),
    ("LFO 3&4", MenuIcon::LFO),
    ("MIDI", MenuIcon::Midi),
    ("LED SHOW", MenuIcon::Led),
    ("PATCHES", MenuIcon::Patch),
    ("MACHINE INFO", MenuIcon::Information),
    ("MACHINE MODE", MenuIcon::Piano),
];
const LOGO: &[u8; 512] = include_bytes!("data/logo.img");

fn create_gui_menu() -> Menu {
    let mut menu = Menu::new(
        NO_MENU_EVENT.clone(),
        NO_ACTIVITY_EVENT.clone(),
        MenuIcon::Sine,
    );
    for (title, icon) in GUI_MENU_OPTIONS {
        menu.add(
            title.to_string(),
            icon,
            NO_MENU_EVENT.clone(),
            Event {
                event_identifier: GUI_MENU_OPTION_SELECTED_EVENT_IDENTIFIER,
                id: 0,
                value: 0,
            },
        );
    }
    menu
}

fn create_patch_menu(filesystem: &mut WeirdoFileSystem<FlashStorage>, patch_count: usize) -> Menu {
    let mut menu = Menu::new(
        NO_MENU_EVENT.clone(),
        NO_ACTIVITY_EVENT.clone(),
        MenuIcon::Patch,
    );
    for index in 0..patch_count {
        let patch_index = index as u8;
        let name = read_patch_name(filesystem, patch_index)
            .unwrap_or_else(|| format!("Patch {}", index + 1));
        menu.add(
            format!("{}", name),
            MenuIcon::Patch,
            NO_MENU_EVENT.clone(),
            Event {
                event_identifier: GUI_MENU_OPTION_SELECTED_EVENT_IDENTIFIER,
                id: 0,
                value: 0,
            },
        );
    }
    menu
}

fn draw_screen<D>(
    display: &mut D,
    welcome_visible: bool,
    gui_menu: Option<&Menu>,
    display_setting: &Option<DisplaySetting>,
    volume: u8,
    keypad_octave_shift: i8,
    cutoff: u8,
    voice_parameters: VoiceParameters,
    mix_parameters: MixParameters,
    filter_parameters: FilterParameters,
    waveform_names: Option<&[String]>,
    envelope_values: &[u8; 4],
    overdrive_enabled: Option<bool>,
    overdrive_kind: Option<u8>,
    overdrive_threshold: Option<u16>,
    delay_enabled: Option<bool>,
    delay_time_ms: Option<u16>,
    delay_mix_percentage: Option<u8>,
    delay_feedback_percentage: Option<u8>,
    fm_carrier_waveform: Option<u8>,
    fm_modulator_waveform: Option<u8>,
    fm_ratio: Option<u8>,
    fm_depth_hz: Option<u16>,
    voice_waveform_samples: Option<&[i16; WAVEFORM_SAMPLE_COUNT]>,
) where
    D: DrawTarget<Color = BinaryColor>,
{
    if welcome_visible {
        let _ = draw_welcome(display);
        return;
    }

    if let Some(menu) = gui_menu {
        let _ = menu.draw(display);
        return;
    }

    match display_setting {
        Some(DisplaySetting::Waveform { name, samples }) => {
            // let _ = EncoderDisplay::new(1, "Waveform", None, Point::new(7, 15)).draw(display);
            let text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
            let _ = Text::new(name, Point::new(7, 15), text_style).draw(display);
            let _ = draw_waveform(display, samples);
            let _ = draw_screen_border(display);
        }
        Some(DisplaySetting::Controls) => {
            let _ = draw_controls(display, volume, keypad_octave_shift, cutoff);
        }
        Some(DisplaySetting::Voices) => {
            let _ = draw_voice_parameters(
                display,
                voice_parameters,
                waveform_names,
                voice_waveform_samples,
            );
        }
        Some(DisplaySetting::Mix) => {
            let _ = draw_mix(display, volume, mix_parameters);
        }
        Some(DisplaySetting::About(about)) => {
            let _ = about.draw(display);
        }
        Some(DisplaySetting::Chord(name)) => {
            let text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
            let _ = Text::new("CHORD", Point::new(48, 22), text_style).draw(display);
            let _ = Text::new(name, Point::new(48, 40), text_style).draw(display);
            let _ = draw_screen_border(display);
        }
        Some(DisplaySetting::Patch {
            name,
            index,
            browsing,
        }) => {
            let text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
            let _ = Text::new("PATCH SELECT", Point::new(7, 16), text_style).draw(display);
            let _ = Text::new(name, Point::new(7, 31), text_style).draw(display);
            let _ = Text::new(
                &format!("Patch {}", *index as u16 + 1),
                Point::new(7, 45),
                text_style,
            )
            .draw(display);
            let footer = if *browsing {
                "Press 0 to load"
            } else {
                "Patch loaded"
            };
            let _ = Text::new(footer, Point::new(7, 56), text_style).draw(display);
            let _ = draw_screen_border(display);
        }
        Some(DisplaySetting::Envelope) => {
            let _ = draw_envelope(display, envelope_values);
        }
        Some(DisplaySetting::Overdrive) => {
            let _ = draw_overdrive(
                display,
                overdrive_enabled,
                overdrive_kind,
                overdrive_threshold,
            );
        }
        Some(DisplaySetting::Filter) => {
            let _ = draw_filter(display, filter_parameters);
        }
        Some(DisplaySetting::Delay) => {
            let _ = draw_delay(
                display,
                delay_enabled,
                delay_time_ms,
                delay_mix_percentage,
                delay_feedback_percentage,
            );
        }
        Some(DisplaySetting::LedShow {
            brightness,
            color_index,
            enabled,
        }) => {
            let _ = draw_led_show(display, *brightness, *color_index, *enabled);
        }
        Some(DisplaySetting::Midi {
            usb_enabled,
            uart_enabled,
        }) => {
            let _ = draw_midi(display, *usb_enabled, *uart_enabled);
        }
        Some(DisplaySetting::Fm) => {
            let carrier_waveform_text = fm_carrier_waveform
                .map(|value| format!("{}", value))
                .unwrap_or_else(|| "--".to_string());
            let modulator_waveform_text = fm_modulator_waveform
                .map(|value| format!("{}", value))
                .unwrap_or_else(|| "--".to_string());
            let ratio_text = fm_ratio
                .map(|value| format!("{}x", value.max(1)))
                .unwrap_or_else(|| "--".to_string());
            let depth_text = fm_depth_hz
                .map(|value| format!("{}", value))
                .unwrap_or_else(|| "--".to_string());
            let text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
            let _ = Text::new("FM SYNTH", Point::new(7, 16), text_style).draw(display);
            let _ = EncoderDisplay::new(
                0,
                "Carrier",
                Some(&carrier_waveform_text),
                Point::new(7, 27),
            )
            .draw(display);
            let _ = EncoderDisplay::new(
                1,
                "Mod Wave",
                Some(&modulator_waveform_text),
                Point::new(7, 37),
            )
            .draw(display);
            let _ =
                EncoderDisplay::new(2, "Ratio", Some(&ratio_text), Point::new(7, 47)).draw(display);
            let _ =
                EncoderDisplay::new(3, "Depth", Some(&depth_text), Point::new(7, 57)).draw(display);
            let _ = draw_screen_border(display);
        }
        None => {
            let _ = draw_controls(display, volume, keypad_octave_shift, cutoff);
        }
    }
}

fn read_patch_name(filesystem: &mut WeirdoFileSystem<FlashStorage>, index: u8) -> Option<String> {
    let key = 100 + index as u32;
    let size = match filesystem.size_of_key_value(key) {
        Ok(size) if size > 0 => size as usize,
        Ok(_) => {
            esp_println::println!("patch {} is empty in the soundbank", index);
            return None;
        }
        Err(error) => {
            esp_println::println!("failed to locate patch {}: {:?}", index, error);
            return None;
        }
    };
    let mut buffer = vec![0u8; size];
    let bytes_read = match filesystem.read_key_value(key, &mut buffer) {
        Ok(bytes_read) => bytes_read as usize,
        Err(error) => {
            esp_println::println!("failed to read patch {}: {:?}", index, error);
            return None;
        }
    };
    match postcard::from_bytes::<little_weirdo::synth::patch::Patch>(&buffer[..bytes_read]) {
        Ok(patch) => Some(patch.name),
        Err(error) => {
            esp_println::println!("failed to decode patch {}: {:?}", index, error);
            None
        }
    }
}

fn read_waveform_samples(
    filesystem: &mut WeirdoFileSystem<FlashStorage>,
    index: u8,
    waveform_bytes: &mut [u8; WAVEFORM_BYTE_COUNT],
) -> Option<[i16; WAVEFORM_SAMPLE_COUNT]> {
    match filesystem.read_key_value(700 + index as u32, waveform_bytes) {
        Ok(bytes_read) if bytes_read as usize >= WAVEFORM_BYTE_COUNT => {
            let mut samples = [0i16; WAVEFORM_SAMPLE_COUNT];
            for (sample, bytes) in samples.iter_mut().zip(waveform_bytes.chunks_exact(2)) {
                *sample = i16::from_le_bytes([bytes[0], bytes[1]]);
            }
            Some(samples)
        }
        Ok(bytes_read) => {
            esp_println::println!("waveform {} has only {} sample bytes", index, bytes_read);
            None
        }
        Err(error) => {
            esp_println::println!("failed to read waveform {}: {:?}", index, error);
            None
        }
    }
}

fn draw_screen_border<D>(display: &mut D) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let line_style = PrimitiveStyle::with_stroke(BinaryColor::On, 1);
    RoundedRectangle::with_equal_corners(
        Rectangle::new(Point::new(0, 0), Size::new(128, 64)),
        Size::new(5, 5),
    )
    .draw_styled(&line_style, display)
}

fn octave_range(octave_shift: i8) -> String {
    let first_octave = octave_shift + 3;
    format!("C{}-G{}", first_octave, first_octave + 1)
}

fn draw_octave_overlay<D>(display: &mut D, octave_shift: i8) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let bounds = Rectangle::new(Point::new(24, 21), Size::new(80, 24));
    bounds.draw_styled(&PrimitiveStyle::with_fill(BinaryColor::Off), display)?;
    bounds.draw_styled(
        &PrimitiveStyle::with_stroke(BinaryColor::On, 1),
        display,
    )?;
    let text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    Text::new(
        &octave_range(octave_shift),
        Point::new(34, 37),
        text_style,
    )
    .draw(display)
    .map(|_| ())
}

enum DisplaySetting {
    Waveform {
        name: String,
        samples: [i16; WAVEFORM_SAMPLE_COUNT],
    },
    Controls,
    Voices,
    Mix,
    About(About),
    Chord(&'static str),
    Patch {
        name: String,
        index: u8,
        browsing: bool,
    },
    Envelope,
    Overdrive,
    Filter,
    Delay,
    LedShow {
        brightness: u8,
        color_index: u8,
        enabled: bool,
    },
    Midi {
        usb_enabled: bool,
        uart_enabled: bool,
    },
    Fm,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DisplayScreenKind {
    Waveform,
    Controls,
    Voices,
    Mix,
    About,
    Chord,
    PatchBrowser,
    Envelope,
    Overdrive,
    Filter,
    Delay,
    LedShow,
    Midi,
    Fm,
}

#[derive(Clone, Copy, Default)]
struct VoiceParameters {
    waveform: Option<u8>,
    glide_time: Option<u8>,
    noise: Option<u8>,
    gain: Option<u8>,
}

#[derive(Clone, Copy, Default)]
struct MixParameters {
    main_gain: Option<u8>,
    pan: Option<i8>,
}

#[derive(Clone, Copy, Default)]
struct FilterParameters {
    enabled: Option<bool>,
    cutoff: Option<u16>,
    resonance: Option<u16>,
    kind: Option<u8>,
    slope: Option<u8>,
}

fn display_screen_kind(setting: Option<&DisplaySetting>) -> DisplayScreenKind {
    match setting {
        Some(DisplaySetting::Waveform { .. }) => DisplayScreenKind::Waveform,
        Some(DisplaySetting::Controls) | None => DisplayScreenKind::Controls,
        Some(DisplaySetting::Voices) => DisplayScreenKind::Voices,
        Some(DisplaySetting::Mix) => DisplayScreenKind::Mix,
        Some(DisplaySetting::About(_)) => DisplayScreenKind::About,
        Some(DisplaySetting::Chord(_)) => DisplayScreenKind::Chord,
        Some(DisplaySetting::Patch { .. }) => DisplayScreenKind::PatchBrowser,
        Some(DisplaySetting::Envelope) => DisplayScreenKind::Envelope,
        Some(DisplaySetting::Overdrive) => DisplayScreenKind::Overdrive,
        Some(DisplaySetting::Filter) => DisplayScreenKind::Filter,
        Some(DisplaySetting::Delay) => DisplayScreenKind::Delay,
        Some(DisplaySetting::LedShow { .. }) => DisplayScreenKind::LedShow,
        Some(DisplaySetting::Midi { .. }) => DisplayScreenKind::Midi,
        Some(DisplaySetting::Fm) => DisplayScreenKind::Fm,
    }
}

fn is_patch_screen(setting: Option<&DisplaySetting>) -> bool {
    matches!(setting, Some(DisplaySetting::Patch { .. }))
}

fn draw_controls<D>(
    display: &mut D,
    volume: u8,
    octave_shift: i8,
    cutoff: u8,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let volume_percent = volume.min(127) as u16 * 100 / 127;
    let cutoff_percent = cutoff.min(127) as u16 * 100 / 127;

    let text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    Text::new("CONTROLS", Point::new(7, 12), text_style).draw(display)?;
    EncoderDisplay::new(
        0,
        "Volume",
        Some(&percentage_bar(volume_percent as u8)),
        Point::new(7, 23),
    )
    .draw(display)?;
    EncoderDisplay::new(1, "Waveform", None, Point::new(7, 33)).draw(display)?;
    EncoderDisplay::new(
        2,
        "Octave",
        Some(&octave_range(octave_shift)),
        Point::new(7, 43),
    )
    .draw(display)?;
    EncoderDisplay::new(
        3,
        "Cutoff",
        Some(&percentage_bar(cutoff_percent as u8)),
        Point::new(7, 53),
    )
    .draw(display)?;
    draw_screen_border(display)
}

fn draw_mix<D>(
    display: &mut D,
    headphone_volume: u8,
    parameters: MixParameters,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let headphone_percent = (headphone_volume.min(127) as u16 * 100 / 127) as u8;
    let main_gain = parameters
        .main_gain
        .map(percentage_bar)
        .unwrap_or_else(|| "--".to_string());
    let pan = parameters
        .pan
        .map(pan_bar)
        .unwrap_or_else(|| "--".to_string());

    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new("■ SOUND MIX ■", Point::new(7, 16), text_style).draw(display)?;
    EncoderDisplay::new(
        1,
        "HP",
        Some(&percentage_bar(headphone_percent)),
        Point::new(7, 27),
    )
    .draw(display)?;
    EncoderDisplay::new(2, "Main", Some(&main_gain), Point::new(7, 37)).draw(display)?;
    EncoderDisplay::new(3, "■x■", None, Point::new(7, 47)).draw(display)?;
    EncoderDisplay::new(4, "Pan", Some(&pan), Point::new(7, 57)).draw(display)?;
    draw_screen_border(display)
}

fn percentage_bar(value: u8) -> String {
    let fill_steps = (value.min(100) as usize * 40 + 50) / 100;
    let fill_levels = [' ', '⢀', '⣀', '⣄', '⣤', '⣴', '⣶', '⣾', '⣿'];
    let mut bar = String::new();
    for character_index in 0..5 {
        let character_fill = fill_steps.saturating_sub(character_index * 8).min(8);
        bar.push(fill_levels[character_fill]);
    }
    bar
}

fn pan_bar(value: i8) -> String {
    let bar = percentage_bar(value.clamp(-100, 100).unsigned_abs());
    if value < 0 {
        format!("{}│     ", bar.chars().rev().collect::<String>())
    } else {
        format!("     │{bar}")
    }
}

fn u16_progress_bar(value: u16) -> String {
    let percentage = (value as u32 * 100 + u16::MAX as u32 / 2) / u16::MAX as u32;
    percentage_bar(percentage as u8)
}

fn draw_led_show<D>(
    display: &mut D,
    brightness: u8,
    color_index: u8,
    enabled: bool,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    let brightness_percent = (brightness as u16 * 100 + 127) / 255;
    Text::new(
        &format!("■ LED SHOW ■{}■", if enabled { "●" } else { "○" }),
        Point::new(7, 16),
        text_style,
    )
    .draw(display)?;
    EncoderDisplay::new(
        1,
        "Br",
        Some(&percentage_bar(brightness_percent as u8)),
        Point::new(7, 27),
    )
    .draw(display)?;
    EncoderDisplay::new(
        2,
        "Cr",
        Some(LED_COLOR_NAMES[color_index as usize]),
        Point::new(7, 37),
    )
    .draw(display)?;
    EncoderDisplay::new(3, "■x■", None, Point::new(7, 47)).draw(display)?;
    EncoderDisplay::new(4, "■x■", None, Point::new(7, 57)).draw(display)?;

    draw_screen_border(display)
}

fn draw_midi<D>(display: &mut D, usb_enabled: bool, uart_enabled: bool) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{


    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new("■ MIDI ■", Point::new(7, 16), text_style).draw(display)?;
    Text::new(
        &format!("⠁⇒ ■USB╸■{}■", if usb_enabled { "●" } else { "○" }),
        Point::new(7, 27),
        text_style,
    )
    .draw(display)?;
    Text::new(
        &format!("⠃⇒ ■UART╸■{}■", if uart_enabled { "●" } else { "○" }),
        Point::new(7, 37),
        text_style,
    )
    .draw(display)?;
    draw_screen_border(display)
}

fn draw_voice_parameters<D>(
    display: &mut D,
    parameters: VoiceParameters,
    waveform_names: Option<&[String]>,
    waveform_samples: Option<&[i16; WAVEFORM_SAMPLE_COUNT]>,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let waveform_fallback = parameters.waveform.map(|index| format!("Wave {index}"));
    let waveform = parameters
        .waveform
        .and_then(|index| waveform_names?.get(index as usize))
        .map(|name| name.chars().take(11).collect::<String>())
        .unwrap_or_else(|| waveform_fallback.unwrap_or_else(|| "--".to_string()));
    let glide_time = parameters
        .glide_time
        .map(|value| {
            if value == 0 {
                "Off".to_string()
            } else {
                format!("{value}")
            }
        })
        .unwrap_or_else(|| "--".to_string());
    let noise = match parameters.noise {
        Some(0) => "Off",
        Some(1) => "White",
        Some(2) => "Pink",
        Some(3) => "Brown",
        _ => "--",
    };
    let gain = parameters
        .gain
        .map(percentage_bar)
        .unwrap_or_else(|| "--".to_string());

    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    let waveform_label = parameters
        .waveform
        .map(|index| format!("#{index}"))
        .unwrap_or_else(|| "".to_string());
    Text::new("■ VOICES ■", Point::new(7, 12), text_style).draw(display)?;
    if let Some(samples) = waveform_samples {
        draw_waveform_in_area(display, samples, 7, 114, 28, 10)?;
    } else {
        Text::new("Waveform unavailable", Point::new(25, 30), text_style).draw(display)?;
    }
    EncoderDisplay::new(1, "Wv", Some(&waveform_label), Point::new(7, 49)).draw(display)?;
    EncoderDisplay::new(2, "Gl", Some(&glide_time), Point::new(64, 49)).draw(display)?;
    EncoderDisplay::new(3, "Ns", Some(noise), Point::new(7, 59)).draw(display)?;
    EncoderDisplay::new(4, "Gn", Some(&gain), Point::new(64, 59)).draw(display)?;
    draw_screen_border(display)
}

fn draw_welcome<D>(display: &mut D) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let mut logo_splash = Splash::new(embedded_graphics::image::ImageRaw::new(LOGO, 64));

    logo_splash.draw(display)?;

    let text_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    Text::new("lsm", Point::new(8, 45), text_style).draw(display)?;
    Text::new(&format!("v_{}", VERSION), Point::new(8, 55), text_style).draw(display)?;

    draw_screen_border(display)
}

fn draw_envelope<D>(display: &mut D, values: &[u8; 4]) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    let attack_ms = envelope_time_ms(values[0]);
    let decay_ms = envelope_time_ms(values[1]);
    let release_ms = envelope_time_ms(values[3]);
    let format_time = |time_ms: u16| {
        if time_ms < 1000 {
            format!("{time_ms}ms")
        } else {
            format!("{}.{:01}s", time_ms / 1000, time_ms % 1000 / 100)
        }
    };
    let plot_left = 10;
    let plot_right = 118;
    let plot_top = 17;
    let baseline = 39;
    let sustain_y = baseline - (values[2] as i32 * (baseline - plot_top) / 100);

    let attack = attack_ms as u32;
    let decay = decay_ms as u32;
    let release = release_ms as u32;
    let total_time = attack + decay + release;
    let segment_minimum_width = 5;
    let sustain_width = 20;
    let adjustable_width =
        (plot_right - plot_left - segment_minimum_width * 3 - sustain_width) as u32;
    let attack_extra = adjustable_width * attack / total_time;
    let decay_extra = adjustable_width * decay / total_time;
    let release_extra = adjustable_width - attack_extra - decay_extra;
    let attack_width = segment_minimum_width + attack_extra as i32;
    let decay_width = segment_minimum_width + decay_extra as i32;
    let release_width = segment_minimum_width + release_extra as i32;

    let attack_end = plot_left + attack_width;
    let decay_end = attack_end + decay_width;
    let sustain_end = decay_end + sustain_width;
    let release_end = sustain_end + release_width;
    let line_style = PrimitiveStyle::with_stroke(BinaryColor::On, 1);
    Line::new(
        Point::new(plot_left, baseline),
        Point::new(attack_end, plot_top),
    )
    .draw_styled(&line_style, display)?;
    Line::new(
        Point::new(attack_end, plot_top),
        Point::new(decay_end, sustain_y),
    )
    .draw_styled(&line_style, display)?;
    Line::new(
        Point::new(decay_end, sustain_y),
        Point::new(sustain_end, sustain_y),
    )
    .draw_styled(&line_style, display)?;
    Line::new(
        Point::new(sustain_end, sustain_y),
        Point::new(release_end, baseline),
    )
    .draw_styled(&line_style, display)?;

    Text::new("■ ADSR ■ ⠁⠃⠇⡇ ■", Point::new(7, 12), text_style).draw(display)?;
    EncoderDisplay::new(1, "Attack", Some(&format_time(attack_ms)), Point::new(7, 49))
        .draw(display)?;
    EncoderDisplay::new(2, "Decay", Some(&format_time(decay_ms)), Point::new(70, 49))
        .draw(display)?;
    EncoderDisplay::new(
        3,
        "Sustain",
        Some(&percentage_bar(values[2])),
        Point::new(7, 59),
    )
    .draw(display)?;
    EncoderDisplay::new(
        4,
        "Release",
        Some(&format_time(release_ms)),
        Point::new(70, 59),
    )
    .draw(display)?;
    draw_screen_border(display)
}

fn draw_overdrive<D>(
    display: &mut D,
    enabled: Option<bool>,
    kind: Option<u8>,
    threshold: Option<u16>,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let enabled_text = match enabled {
          Some(true) => "●",
        Some(false) => "○",
        None => "○",
    };
    let kind_text = match kind {
        Some(0) => "Hard",
        Some(1) => "Soft",
        Some(2) => "Softer",
        _ => "--",
    };
    let threshold_text = threshold
        .map(|value| format!("{}", value))
        .unwrap_or_else(|| "--".to_string());

    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new(
        &format!("■ DISTORTION ■{}■", enabled_text),
        Point::new(7, 16),
        text_style,
    )
    .draw(display)?;
    EncoderDisplay::new(1, "Kind", Some(kind_text), Point::new(7, 27)).draw(display)?;
    EncoderDisplay::new(2, "Threshold", Some(&threshold_text), Point::new(7, 37)).draw(display)?;
    EncoderDisplay::new(3, "■x■", None, Point::new(7, 47)).draw(display)?;
    EncoderDisplay::new(4, "■x■", None, Point::new(7, 57)).draw(display)?;

    draw_screen_border(display)
}

fn draw_filter<D>(display: &mut D, parameters: FilterParameters) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let enabled_text = match parameters.enabled {
         Some(true) => "●",
        Some(false) => "○",
        None => "○",
    };
    let cutoff_text = parameters
        .cutoff
        .map(u16_progress_bar)
        .unwrap_or_else(|| "--".to_string());
    let resonance_text = parameters
        .resonance
        .map(u16_progress_bar)
        .unwrap_or_else(|| "--".to_string());
    let kind_text = match parameters.kind {
        Some(0) => "Low-pass",
        Some(1) => "High-pass",
        Some(2) => "Band-pass",
        Some(3) => "Notch",
        _ => "○",
    };
    let slope_text = match parameters.slope {
        Some(0) => "12dB",
        Some(1) => "24dB",
        _ => "○",
    };

    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new(
        &format!("■ FILTER ■{}■{}■", enabled_text, slope_text),
        Point::new(7, 16),
        text_style,
    )
    .draw(display)?;
    EncoderDisplay::new(1, "Cutoff", Some(&cutoff_text), Point::new(7, 27)).draw(display)?;
    EncoderDisplay::new(2, "Resonance", Some(&resonance_text), Point::new(7, 37)).draw(display)?;
    EncoderDisplay::new(3, "Kind", Some(kind_text), Point::new(7, 47)).draw(display)?;
    EncoderDisplay::new(4, "■x■", None, Point::new(7, 57)).draw(display)?;

    draw_screen_border(display)
}

fn draw_delay<D>(
    display: &mut D,
    enabled: Option<bool>,
    time_ms: Option<u16>,
    mix_percentage: Option<u8>,
    feedback_percentage: Option<u8>,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let enabled_text = match enabled {
        Some(true) => "●",
        Some(false) => "○",
        None => "○",
    };
    let time_text = time_ms
        .map(|value| format!("{}ms", value))
        .unwrap_or_else(|| "--".to_string());
    let mix_text = mix_percentage
        .map(percentage_bar)
        .unwrap_or_else(|| "--".to_string());
    let feedback_text = feedback_percentage
        .map(percentage_bar)
        .unwrap_or_else(|| "--".to_string());

    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new(
        &format!("■ DELAY ■{}■", enabled_text),
        Point::new(7, 16),
        text_style,
    )
    .draw(display)?;
    EncoderDisplay::new(1, "TImE", Some(&time_text), Point::new(7, 27)).draw(display)?;
    EncoderDisplay::new(2, "MiX", Some(&mix_text), Point::new(7, 37)).draw(display)?;
    EncoderDisplay::new(3, "FeedBacK", Some(&feedback_text), Point::new(7, 47)).draw(display)?;
    EncoderDisplay::new(4, "■x■", None, Point::new(7, 57)).draw(display)?;
    draw_screen_border(display)
}

fn draw_waveform<D>(display: &mut D, samples: &[i16; WAVEFORM_SAMPLE_COUNT]) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    draw_waveform_in_area(display, samples, 7, 114, 39, 19)
}

fn draw_waveform_in_area<D>(
    display: &mut D,
    samples: &[i16; WAVEFORM_SAMPLE_COUNT],
    plot_left: i32,
    plot_width: i32,
    center_y: i32,
    amplitude_height: i32,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let max_amplitude = samples
        .iter()
        .map(|sample| (*sample as i32).abs())
        .max()
        .unwrap_or(1)
        .max(1);
    let line_style = PrimitiveStyle::with_stroke(BinaryColor::On, 1);

    Line::new(
        Point::new(plot_left, center_y),
        Point::new(plot_left + plot_width, center_y),
    )
    .draw_styled(&line_style, display)?;

    for x in 0..plot_width {
        let sample_index = x as usize * (WAVEFORM_SAMPLE_COUNT - 1) / plot_width as usize;
        let next_sample_index =
            (x as usize + 1) * (WAVEFORM_SAMPLE_COUNT - 1) / plot_width as usize;
        let y = center_y - (samples[sample_index] as i32 * amplitude_height / max_amplitude);
        let next_y =
            center_y - (samples[next_sample_index] as i32 * amplitude_height / max_amplitude);
        let plot_x = plot_left + x;
        Line::new(Point::new(plot_x, y), Point::new(plot_x + 1, next_y))
            .draw_styled(&line_style, display)?;
    }

    Ok(())
}
#[embassy_executor::task]
pub async fn oled_task(i2c_bus: &'static I2c1Bus) {
    let i2c_dev = I2cDevice::new(i2c_bus);

    let interface = I2CDisplayInterface::new(i2c_dev);
    let mut display = Ssd1306Async::new(interface, DisplaySize128x64, DisplayRotation::Rotate180)
        .into_buffered_graphics_mode();

    let _ = display
        .init_with_addr_mode(ssd1306::command::AddrMode::Horizontal)
        .await;

    let _ = display.flush().await;

    Timer::after(Duration::from_millis(1000)).await;

    let storage;
    unsafe {
        let peripherals: Peripherals = Peripherals::steal();
        storage = FlashStorage::new(peripherals.FLASH);
    }

    let mut filesystem: WeirdoFileSystem<FlashStorage> =
        WeirdoFileSystem::new(storage, 0x00220000, 0x100000);

    //get settings

    let mut buf = vec![0u8; 256];

    let _ = filesystem.read_key_value(000, buf.as_mut_slice());
    let sound_bank: SoundBank = postcard::from_bytes(&buf).unwrap();
    let waveform_names = match filesystem.size_of_key_value(WAVEFORM_NAMES_KEY) {
        Ok(size) if size > 0 => {
            let mut names_buffer = vec![0u8; size as usize];
            match filesystem.read_key_value(WAVEFORM_NAMES_KEY, &mut names_buffer) {
                Ok(bytes_read) => {
                    match postcard::from_bytes::<Vec<String>>(&names_buffer[..bytes_read as usize])
                    {
                        Ok(names) => Some(names),
                        Err(error) => {
                            esp_println::println!("failed to decode waveform names: {:?}", error);
                            None
                        }
                    }
                }
                Err(error) => {
                    esp_println::println!("failed to read waveform names: {:?}", error);
                    None
                }
            }
        }
        Ok(_) => {
            esp_println::println!("waveform names are missing from the soundbank");
            None
        }
        Err(error) => {
            esp_println::println!("failed to locate waveform names: {:?}", error);
            None
        }
    };
    let patch_menu_count = (sound_bank.amount_of_patches as usize).min(u8::MAX as usize + 1);
    let mut patch_menu = create_patch_menu(&mut filesystem, patch_menu_count);

    let mut welcome_visible = true;
    let welcome_deadline = Instant::now() + WELCOME_SCREEN_DURATION;
    let mut gui_menu = create_gui_menu();
    let mut gui_menu_open = true;
    let mut gui_menu_selected_index = 0;
    let mut patch_menu_active = false;
    let mut patch_menu_selected_index = 0;
    let mut display_setting = None;
    let mut volume = INITIAL_VOLUME;
    let mut keypad_octave_shift = INITIAL_KEYPAD_OCTAVE_SHIFT;
    let mut cutoff = 64;
    let mut voice_parameters = VoiceParameters::default();
    let mut mix_parameters = MixParameters::default();
    let mut filter_parameters = FilterParameters::default();
    let mut envelope_values = INITIAL_ENVELOPE_VALUES;
    let mut envelope_edit_mode = false;
    let mut filter_active = false;
    let mut overdrive_active = false;
    let mut overdrive_enabled = None;
    let mut overdrive_kind = None;
    let mut overdrive_threshold = None;
    let mut delay_edit_mode = false;
    let mut fm_edit_mode = false;
    let mut delay_enabled = None;
    let mut delay_time_ms = None;
    let mut delay_mix_percentage = None;
    let mut delay_feedback_percentage = None;
    let mut fm_carrier_waveform = None;
    let mut fm_modulator_waveform = None;
    let mut fm_ratio = None;
    let mut fm_depth_hz = None;
    let mut waveform_bytes = [0u8; WAVEFORM_BYTE_COUNT];
    let mut voice_waveform_samples = None;
    let mut octave_overlay_deadline = None;
    let mut screen_transition = false;
    loop {
        if octave_overlay_deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            octave_overlay_deadline = None;
        }
        if core::mem::take(&mut screen_transition) {
            for offset in SCREEN_TRANSITION_OFFSETS {
                let _ = display.clear(BinaryColor::Off);
                let mut offset_display = VerticalOffsetTarget::new(&mut display, offset);
                draw_screen(
                    &mut offset_display,
                    welcome_visible,
                    if patch_menu_active {
                        Some(&patch_menu)
                    } else {
                        gui_menu_open.then_some(&gui_menu)
                    },
                    &display_setting,
                    volume,
                    keypad_octave_shift,
                    cutoff,
                    voice_parameters,
                    mix_parameters,
                    filter_parameters,
                    waveform_names.as_deref(),
                    &envelope_values,
                    overdrive_enabled,
                    overdrive_kind,
                    overdrive_threshold,
                    delay_enabled,
                    delay_time_ms,
                    delay_mix_percentage,
                    delay_feedback_percentage,
                    fm_carrier_waveform,
                    fm_modulator_waveform,
                    fm_ratio,
                    fm_depth_hz,
                    voice_waveform_samples.as_ref(),
                );
                if octave_overlay_deadline.is_some() {
                    let _ = draw_octave_overlay(&mut offset_display, keypad_octave_shift);
                }
                let _ = display.flush().await;
                Timer::after(SCREEN_TRANSITION_FRAME_DURATION).await;
            }
        } else {
            let _ = display.clear(BinaryColor::Off);
            draw_screen(
                &mut display,
                welcome_visible,
                if patch_menu_active {
                    Some(&patch_menu)
                } else {
                    gui_menu_open.then_some(&gui_menu)
                },
                &display_setting,
                volume,
                keypad_octave_shift,
                cutoff,
                voice_parameters,
                mix_parameters,
                filter_parameters,
                waveform_names.as_deref(),
                &envelope_values,
                overdrive_enabled,
                overdrive_kind,
                overdrive_threshold,
                delay_enabled,
                delay_time_ms,
                delay_mix_percentage,
                delay_feedback_percentage,
                fm_carrier_waveform,
                fm_modulator_waveform,
                fm_ratio,
                fm_depth_hz,
                voice_waveform_samples.as_ref(),
            );
            if octave_overlay_deadline.is_some() {
                let _ = draw_octave_overlay(&mut display, keypad_octave_shift);
            }
            let _ = display.flush().await;
        }
        let mut events: [Option<Event>; 50] = core::array::from_fn(|_| None);
        if welcome_visible {
            let wait_deadline = octave_overlay_deadline
                .map(|overlay_deadline| overlay_deadline.min(welcome_deadline))
                .unwrap_or(welcome_deadline);
            match select(
                NAVIGATION_SIGNAL.receive(),
                Timer::at(wait_deadline),
            )
            .await
            {
                Either::First(event) => events[0] = Some(event),
                Either::Second(()) => {
                    let now = Instant::now();
                    if now >= welcome_deadline {
                        welcome_visible = false;
                        screen_transition = true;
                    }
                    if octave_overlay_deadline.is_some_and(|deadline| now >= deadline) {
                        octave_overlay_deadline = None;
                    }
                    continue;
                }
            }
        } else if let Some(overlay_deadline) = octave_overlay_deadline {
            match select(
                NAVIGATION_SIGNAL.receive(),
                Timer::at(overlay_deadline),
            )
            .await
            {
                Either::First(event) => events[0] = Some(event),
                Either::Second(()) => {
                    octave_overlay_deadline = None;
                    continue;
                }
            }
        } else {
            events[0] = Some(NAVIGATION_SIGNAL.receive().await);
        }
        let mut event_count = 1;
        while event_count < events.len() {
            match NAVIGATION_SIGNAL.try_receive() {
                Ok(event) => {
                    events[event_count] = Some(event);
                    event_count += 1;
                }
                Err(_) => break,
            }
        }

        let was_welcome_visible = welcome_visible;
        let previous_screen = display_screen_kind(display_setting.as_ref());
        let previous_gui_menu_open = gui_menu_open;
        let previous_patch_menu_active = patch_menu_active;
        let mut about_selected = false;
        for event in events[..event_count].iter().flatten() {
            if event.event_identifier == ENCODER_USED_EVENT_IDENTIFIER {
                welcome_visible = false;
                continue;
            }
            match event.event_identifier {
                GUI_MENU_BUTTON_EVENT_IDENTIFIER => {
                    if patch_menu_active {
                        patch_menu.select();
                    } else {
                        gui_menu_open = event.value != 0;
                        if gui_menu_open {
                            welcome_visible = false;
                        } else {
                            gui_menu.select();
                            about_selected = gui_menu_selected_index == ABOUT_MENU_OPTION_INDEX;
                        }
                    }
                }
                GUI_MENU_ROTATION_EVENT_IDENTIFIER => {
                    if patch_menu_active {
                        if patch_menu_count > 0 {
                            patch_menu_selected_index = if event.value == 1 {
                                if patch_menu_selected_index == 0 {
                                    patch_menu_count - 1
                                } else {
                                    patch_menu_selected_index - 1
                                }
                            } else {
                                (patch_menu_selected_index + 1) % patch_menu_count
                            };
                            let _ = patch_menu.set_selected_index(patch_menu_selected_index);
                        }
                    } else if gui_menu_open {
                        if event.value == 1 {
                            gui_menu.prev();
                            gui_menu_selected_index = if gui_menu_selected_index == 0 {
                                GUI_MENU_OPTIONS.len() - 1
                            } else {
                                gui_menu_selected_index - 1
                            };
                        } else {
                            gui_menu.next();
                            gui_menu_selected_index =
                                (gui_menu_selected_index + 1) % GUI_MENU_OPTIONS.len();
                        }
                    }
                }
                GUI_MENU_OPTION_SELECTED_EVENT_IDENTIFIER => {
                    if patch_menu_active {
                        esp_println::println!("unexpected patch menu selection event {}", event.id);
                    } else {
                        if event.id as usize >= GUI_MENU_OPTIONS.len()
                            || !gui_menu.set_selected_index(event.id as usize)
                        {
                            esp_println::println!(
                                "selected menu index {} is out of range",
                                event.id
                            );
                        } else {
                            gui_menu_selected_index = event.id as usize;
                            about_selected |= gui_menu_selected_index == ABOUT_MENU_OPTION_INDEX;
                            match gui_menu_selected_index {
                                0 => display_setting = Some(DisplaySetting::Voices),
                                MIX_MENU_OPTION_INDEX => {
                                    display_setting = Some(DisplaySetting::Mix)
                                }
                                FILTER_MENU_OPTION_INDEX => {
                                    display_setting = Some(DisplaySetting::Filter)
                                }
                                ENVELOPE_MENU_OPTION_INDEX => {
                                    display_setting = Some(DisplaySetting::Envelope)
                                }
                                LED_SHOW_MENU_OPTION_INDEX => {
                                    display_setting = Some(DisplaySetting::LedShow {
                                        brightness: INITIAL_BRIGHTNESS,
                                        color_index: INITIAL_LED_COLOR_INDEX,
                                        enabled: true,
                                    })
                                }
                                MIDI_MENU_OPTION_INDEX => {
                                    display_setting = Some(DisplaySetting::Midi {
                                        usb_enabled: crate::USB_MIDI_ENABLED
                                            .load(core::sync::atomic::Ordering::Acquire),
                                        uart_enabled: crate::UART_MIDI_ENABLED
                                            .load(core::sync::atomic::Ordering::Acquire),
                                    })
                                }
                                PATCHES_MENU_OPTION_INDEX => {
                                    if event.value == u16::MAX || patch_menu_count == 0 {
                                        esp_println::println!(
                                            "synth patch selection unavailable: no patches found"
                                        );
                                        display_setting = Some(DisplaySetting::Controls);
                                    } else {
                                        patch_menu_selected_index =
                                            (event.value as usize).min(patch_menu_count - 1);
                                        let _ = patch_menu
                                            .set_selected_index(patch_menu_selected_index);
                                        patch_menu_active = true;
                                    }
                                }
                                ABOUT_MENU_OPTION_INDEX => {}
                                _ => display_setting = Some(DisplaySetting::Controls),
                            }
                        }
                    }
                }
                LED_SHOW_CHANGED_EVENT_IDENTIFIER => {
                    if let Some(DisplaySetting::LedShow {
                        brightness,
                        color_index,
                        enabled,
                    }) = display_setting.as_mut()
                    {
                        match event.id {
                            0 => *brightness = event.value.min(u8::MAX as u16) as u8,
                            1 => {
                                *color_index = (event.value as u8)
                                    .min(LED_COLOR_NAMES.len() as u8 - 1)
                            }
                            2 => *enabled = event.value != 0,
                            _ => esp_println::println!(
                                "unknown LED show parameter index {}",
                                event.id
                            ),
                        }
                    }
                }
                MIDI_CHANGED_EVENT_IDENTIFIER => {
                    if let Some(DisplaySetting::Midi {
                        usb_enabled,
                        uart_enabled,
                    }) = display_setting.as_mut()
                    {
                        match event.id {
                            0 => *usb_enabled = event.value != 0,
                            1 => *uart_enabled = event.value != 0,
                            _ => esp_println::println!("unknown MIDI transport index {}", event.id),
                        }
                    }
                }
                VOICE_PARAMETERS_CHANGED_EVENT_IDENTIFIER => {
                    let value = event.value.min(u8::MAX as u16) as u8;
                    match event.id {
                        0 => {
                            voice_parameters.waveform = Some(value);
                            voice_waveform_samples =
                                read_waveform_samples(&mut filesystem, value, &mut waveform_bytes);
                        }
                        1 => voice_parameters.glide_time = Some(value),
                        2 => voice_parameters.noise = Some(value),
                        3 => voice_parameters.gain = Some(value),
                        _ => esp_println::println!("unknown voice parameter index {}", event.id),
                    }
                }
                MIX_CHANGED_EVENT_IDENTIFIER => match event.id {
                    1 => mix_parameters.main_gain = Some(event.value.min(100) as u8),
                    3 => mix_parameters.pan = Some((event.value as i16 as i8).clamp(-100, 100)),
                    _ => esp_println::println!("unknown mix parameter index {}", event.id),
                },
                WAVEFORM_CHANGED_EVENT_IDENTIFIER => {
                    if let Some(samples) =
                        read_waveform_samples(&mut filesystem, event.id, &mut waveform_bytes)
                    {
                        if matches!(display_setting, Some(DisplaySetting::Voices)) {
                            voice_waveform_samples = Some(samples);
                        } else {
                            let name = waveform_names
                                .as_ref()
                                .and_then(|names| names.get(event.id as usize))
                                .cloned()
                                .unwrap_or_else(|| format!("Wave {}", event.id));
                            display_setting = Some(DisplaySetting::Waveform { name, samples });
                        }
                    }
                }
                PATCH_SELECTION_EVENT_IDENTIFIER => {
                    if event.id as u16 >= sound_bank.amount_of_patches {
                        esp_println::println!(
                            "patch selection index {} is outside the soundbank",
                            event.id
                        );
                        continue;
                    }
                    if event.value != 1 && event.value != 2 {
                        esp_println::println!("invalid patch selection state {}", event.value);
                        continue;
                    }

                    welcome_visible = false;
                    if event.value == 2 {
                        patch_menu_active = false;
                    }
                    let name = read_patch_name(&mut filesystem, event.id)
                        .unwrap_or_else(|| format!("Patch {}", event.id as u16 + 1));
                    display_setting = Some(DisplaySetting::Patch {
                        name,
                        index: event.id,
                        browsing: event.value == 1,
                    });
                }
                VOLUME_CHANGED_EVENT_IDENTIFIER => {
                    volume = event.value.min(127) as u8;
                    if !matches!(display_setting, Some(DisplaySetting::Mix))
                        && !is_patch_screen(display_setting.as_ref())
                    {
                        display_setting = Some(DisplaySetting::Controls);
                    }
                }
                CUTOFF_CHANGED_EVENT_IDENTIFIER => {
                    cutoff = event.value.min(127) as u8;
                    if !is_patch_screen(display_setting.as_ref()) {
                        display_setting = Some(DisplaySetting::Controls);
                    }
                }
                CHORD_CHANGED_EVENT_IDENTIFIER => {
                    let name = CHORD_NAMES
                        .get(event.id as usize)
                        .copied()
                        .unwrap_or("No chord");
                    display_setting = Some(DisplaySetting::Chord(name));
                }
                KEYPAD_OCTAVE_CHANGED_EVENT_IDENTIFIER => {
                    keypad_octave_shift = event.value as u8 as i8;
                    octave_overlay_deadline = Some(Instant::now() + OCTAVE_OVERLAY_DURATION);
                }
                ENVELOPE_CHANGED_EVENT_IDENTIFIER => {
                    if event.id == ENVELOPE_MODE_EVENT_ID {
                        envelope_edit_mode = event.value != 0;
                        display_setting = if envelope_edit_mode {
                            Some(DisplaySetting::Envelope)
                        } else {
                            None
                        };
                    } else if let Some(value) = envelope_values.get_mut(event.id as usize) {
                        *value = event.value.min(if event.id == 2 { 100 } else { 127 }) as u8;
                        if envelope_edit_mode {
                            display_setting = Some(DisplaySetting::Envelope);
                        }
                    }
                }
                FILTER_CHANGED_EVENT_IDENTIFIER => match event.id {
                    FILTER_MODE_EVENT_ID => {
                        filter_active = event.value != 0;
                        display_setting = if filter_active {
                            Some(DisplaySetting::Filter)
                        } else {
                            None
                        };
                    }
                    0 => {
                        filter_parameters.enabled = Some(event.value != 0);
                        if filter_active {
                            display_setting = Some(DisplaySetting::Filter);
                        }
                    }
                    1 => {
                        filter_parameters.cutoff = Some(event.value);
                        if filter_active {
                            display_setting = Some(DisplaySetting::Filter);
                        }
                    }
                    2 => {
                        filter_parameters.resonance = Some(event.value);
                        if filter_active {
                            display_setting = Some(DisplaySetting::Filter);
                        }
                    }
                    3 => {
                        filter_parameters.kind = Some(event.value.min(3) as u8);
                        if filter_active {
                            display_setting = Some(DisplaySetting::Filter);
                        }
                    }
                    4 => {
                        filter_parameters.slope = Some(event.value.min(1) as u8);
                        if filter_active {
                            display_setting = Some(DisplaySetting::Filter);
                        }
                    }
                    _ => {}
                },
                OVERDRIVE_CHANGED_EVENT_IDENTIFIER => match event.id {
                    OVERDRIVE_MODE_EVENT_ID => {
                        overdrive_active = event.value != 0;
                        display_setting = if overdrive_active {
                            Some(DisplaySetting::Overdrive)
                        } else {
                            None
                        };
                    }
                    0 => {
                        overdrive_enabled = Some(event.value != 0);
                        if overdrive_active {
                            display_setting = Some(DisplaySetting::Overdrive);
                        }
                    }
                    1 => {
                        overdrive_kind = Some(event.value.min(2) as u8);
                        if overdrive_active {
                            display_setting = Some(DisplaySetting::Overdrive);
                        }
                    }
                    2 => {
                        overdrive_threshold = Some(event.value);
                        if overdrive_active {
                            display_setting = Some(DisplaySetting::Overdrive);
                        }
                    }
                    _ => {}
                },
                DELAY_CHANGED_EVENT_IDENTIFIER => match event.id {
                    DELAY_MODE_EVENT_ID => {
                        delay_edit_mode = event.value != 0;
                        display_setting = if delay_edit_mode {
                            Some(DisplaySetting::Delay)
                        } else {
                            None
                        };
                    }
                    0 => {
                        delay_enabled = Some(event.value != 0);
                        if delay_edit_mode {
                            display_setting = Some(DisplaySetting::Delay);
                        }
                    }
                    1 => {
                        delay_time_ms = Some(event.value);
                        if delay_edit_mode {
                            display_setting = Some(DisplaySetting::Delay);
                        }
                    }
                    2 => {
                        delay_mix_percentage = Some(event.value.min(100) as u8);
                        if delay_edit_mode {
                            display_setting = Some(DisplaySetting::Delay);
                        }
                    }
                    3 => {
                        delay_feedback_percentage = Some(event.value.min(100) as u8);
                        if delay_edit_mode {
                            display_setting = Some(DisplaySetting::Delay);
                        }
                    }
                    _ => {}
                },
                FM_CHANGED_EVENT_IDENTIFIER => match event.id {
                    FM_MODE_EVENT_ID => {
                        fm_edit_mode = event.value != 0;
                        display_setting = if fm_edit_mode {
                            Some(DisplaySetting::Fm)
                        } else {
                            None
                        };
                    }
                    0 => {
                        fm_carrier_waveform = Some(event.value.min(u8::MAX as u16) as u8);
                        if fm_edit_mode {
                            display_setting = Some(DisplaySetting::Fm);
                        }
                    }
                    1 => {
                        fm_modulator_waveform = Some(event.value.min(u8::MAX as u16) as u8);
                        if fm_edit_mode {
                            display_setting = Some(DisplaySetting::Fm);
                        }
                    }
                    2 => {
                        fm_ratio = Some(event.value.min(u8::MAX as u16) as u8);
                        if fm_edit_mode {
                            display_setting = Some(DisplaySetting::Fm);
                        }
                    }
                    3 => {
                        fm_depth_hz = Some(event.value);
                        if fm_edit_mode {
                            display_setting = Some(DisplaySetting::Fm);
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        if about_selected {
            display_setting = Some(DisplaySetting::About(About::new(
                ABOUT_TEXT.to_string(),
                NO_MENU_EVENT.clone(),
            )));
        }
        screen_transition = (was_welcome_visible != welcome_visible)
            || previous_screen != display_screen_kind(display_setting.as_ref())
            || previous_gui_menu_open != gui_menu_open
            || previous_patch_menu_active != patch_menu_active;
    }
}
