extern crate alloc;
use crate::shared_flash::SharedFlash;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::string::ToString;
use alloc::{format, vec, vec::Vec};
use embassy_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
use embassy_futures::select::{Either, select};
use embassy_time::{Duration, Instant, Timer};
use embedded_graphics::Drawable;
use embedded_graphics::image::Image;
use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::{DrawTarget, Point, Size};
use embedded_graphics::primitives::{
    Line, PrimitiveStyle, Rectangle, RoundedRectangle, StyledDrawable,
};
use embedded_graphics::text::Text;
use embedded_graphics_unicodefonts::MONO_6X10;
use embedded_graphics_unicodefonts::MONO_7X14_BOLD;
use embedded_graphics_unicodefonts::MONO_8X13;
use embedded_icon::mdi::size24px::AirFilter;
use embedded_icon::mdi::size24px::GestureTap;
use embedded_icon::mdi::size24px::MicrophoneVariant;
use embedded_icon::{
    NewIcon,
    mdi::size24px::{
        AccessPoint, Blur, ChartBoxOutline, HeatWave, Keyboard, LedStrip, LockPattern, MidiPort,
        Numeric0Box, Numeric1Box, Numeric2Box, Numeric3Box, Numeric4Box, Numeric5Box, Numeric6Box,
        Numeric7Box, Numeric8Box, Numeric9Box, Piano, SawtoothWave, SineWave, SourceBranch,
        TuneVertical, Wave,
    },
};
use esp_alloc as _;
use esp_backtrace as _;
use little_weirdo::{
    effects::{
        filter::{FilterSlope, KindOfFilter, shelf_gain_db},
        overdrive::KindOfOverdrive,
    },
    synth::{
        control::VoiceGroup,
        noise::NoiseKind,
        patch::{Patch, SynthMode},
    },
};
use little_weirdo_filesystem::WeirdoFileSystem;
use little_weirdo_gui::about::About;
use little_weirdo_gui::{
    DrawItem, Event, NAVIGATION_SIGNAL, NO_ACTIVITY_EVENT, NO_MENU_EVENT, Navigatable,
    encoder_display::EncoderDisplay,
    menu::{Menu, MenuIcon},
    splash::Splash,
};
use ssd1306::prelude::DisplayRotation;
use ssd1306::size::DisplaySize128x64;
use ssd1306::{I2CDisplayInterface, Ssd1306Async};

use crate::I2c1Bus;
use crate::VERSION;
use crate::dac_volume::{INITIAL_DAC_VOLUME, dac_volume_percentage};
use crate::display_diff::{DisplayDiff, Screen};
use crate::led::INITIAL_BRIGHTNESS;
use crate::mapping::{
    ABOUT_MENU_OPTION_INDEX, BITCRUNCH_CHANGED_EVENT_IDENTIFIER, BITCRUNCH_MENU_OPTION_INDEX,
    BITCRUNCH_MODE_EVENT_ID, CHORD_CHANGED_EVENT_IDENTIFIER, CUTOFF_CHANGED_EVENT_IDENTIFIER,
    DELAY_CHANGED_EVENT_IDENTIFIER, DELAY_MODE_EVENT_ID, ENCODER_USED_EVENT_IDENTIFIER,
    ENVELOPE_CHANGED_EVENT_IDENTIFIER, ENVELOPE_MENU_OPTION_INDEX, ENVELOPE_MODE_EVENT_ID,
    ENVELOPE_SHAPE_EVENT_ID, FILTER_CHANGED_EVENT_IDENTIFIER, FILTER_MENU_OPTION_INDEX,
    FILTER_MODE_EVENT_ID, FLANGER_CHANGED_EVENT_IDENTIFIER, FLANGER_MENU_OPTION_INDEX,
    FLANGER_MODE_EVENT_ID, FM_CHANGED_EVENT_IDENTIFIER, FM_MODE_EVENT_ID,
    FM_WAVEFORM_SELECTION_EVENT_ID, GUI_MENU_BUTTON_EVENT_IDENTIFIER,
    GUI_MENU_OPTION_SELECTED_EVENT_IDENTIFIER, GUI_MENU_OPTIONS,
    GUI_MENU_ROTATION_EVENT_IDENTIFIER, GuiMenuOption, INITIAL_ENVELOPE_VALUES,
    INITIAL_KEYPAD_OCTAVE_SHIFT, INITIAL_LED_COLOR_INDEX, INITIAL_VOLUME, INPUT_MIX_BIAS_EVENT_ID,
    INPUT_MIX_CHANGED_EVENT_IDENTIFIER, INPUT_MIX_GAIN_EVENT_ID, INPUT_MIX_GAIN_STAGE_EVENT_ID,
    INPUT_MIX_MENU_OPTION_INDEX, INPUT_MIX_MODE_EVENT_ID, INPUT_MIX_SOURCE_EVENT_ID,
    INPUT_MIX_STATUS_EVENT_ID, KEYPAD_OCTAVE_CHANGED_EVENT_IDENTIFIER, LED_COLOR_NAMES,
    LED_SHOW_CHANGED_EVENT_IDENTIFIER, LED_SHOW_MENU_OPTION_INDEX, LFO_CHANGED_EVENT_IDENTIFIER,
    LFO1_MENU_OPTION_INDEX, LFO2_MENU_OPTION_INDEX, MACHINE_MODE_CHANGED_EVENT_IDENTIFIER,
    LAUNCHER_ERROR_EVENT_IDENTIFIER, MACHINE_MODE_MENU_OPTION_INDEX, MIDI_CHANGED_EVENT_IDENTIFIER,
    MIDI_MENU_OPTION_INDEX, MIX_CHANGED_EVENT_IDENTIFIER, MIX_MENU_OPTION_INDEX,
    NOISE_GATE_CHANGED_EVENT_IDENTIFIER, NOISE_GATE_MENU_OPTION_INDEX,
    OVERDRIVE_CHANGED_EVENT_IDENTIFIER, OVERDRIVE_MODE_EVENT_ID,
    PATCH_SAVE_EVENT_IDENTIFIER, PATCH_SAVE_STARTED_EVENT_IDENTIFIER, PATCHES_MENU_OPTION_INDEX,
    ROUTING_CHANGED_EVENT_IDENTIFIER, ROUTING_MENU_OPTION_INDEX, SENSOR_CHORD_MODE_EVENT,
    SENSOR_MENU_OPTION_INDEX, SENSOR_ROUTE_EVENT, SENSOR_SETTINGS_CHANGED_EVENT_IDENTIFIER,
    SENSOR_TILT_STATE_EVENT, SENSOR_TILT_UNAVAILABLE_EVENT, SENSOR_TILT_X_EVENT,
    SENSOR_TILT_Y_EVENT, SENSOR_TOUCH_STATE_EVENT, SURROUND_CHANGED_EVENT_IDENTIFIER,
    VOICE_PAGE_CHANGED_EVENT_IDENTIFIER, VOICE_PARAMETERS_CHANGED_EVENT_IDENTIFIER,
    VOICE_TUNING_CHANGED_EVENT_IDENTIFIER, VOLUME_CHANGED_EVENT_IDENTIFIER,
    WAVEFORM_CHANGED_EVENT_IDENTIFIER, envelope_time_ms,
};
use crate::notifications::{PATCH_DISPLAY_CHANNEL, PATCH_DISPLAY_EVENT_IDENTIFIER};
use crate::progress_bar::percentage_bar;
use crate::sensor_control::TiltRoute;
use crate::synth::SoundBank;
use crate::touch_matrix::ChordMode;
use crate::voice_selection::EnvelopeMode;

const WAVEFORM_SAMPLE_COUNT: usize = 600;
const WAVEFORM_BYTE_COUNT: usize = WAVEFORM_SAMPLE_COUNT * 2;
const WAVEFORM_NAMES_KEY: u32 = crate::soundbank_layout::WAVEFORM_NAMES_KEY;
const WELCOME_SCREEN_DURATION: Duration = Duration::from_secs(3);
const OCTAVE_OVERLAY_DURATION: Duration = Duration::from_millis(800);
const CHORD_MODE_OVERLAY_DURATION: Duration = Duration::from_millis(800);
const PATCH_NOTICE_DURATION: Duration = Duration::from_millis(1600);

#[derive(Clone, Copy)]
enum GuiMenuIcon {
    None,
    Envelope,
    Bitcrunch,
    Flanger,
    Delay,
    Filter,
    Distortion,
    Mix,
    Input,
    NoiseGate,
    Voices,
    Piano,
    Routing,
    Lfo,
    Midi,
    Led,
    Information,
    Patch,
    PatchNumber(u8),
    Sensor,
}

impl MenuIcon for GuiMenuIcon {
    fn draw<D>(&self, target: &mut D, position: Point) -> Result<(), D::Error>
    where
        D: DrawTarget<Color = BinaryColor>,
    {
        match self {
            Self::None => Ok(()),
            Self::Envelope => {
                Image::new(&ChartBoxOutline::new(BinaryColor::Off), position).draw(target)
            }
            Self::Sensor => Image::new(&GestureTap::new(BinaryColor::Off), position).draw(target),
            Self::Bitcrunch | Self::Filter => {
                Image::new(&Wave::new(BinaryColor::Off), position).draw(target)
            }
            Self::Flanger => Image::new(&Blur::new(BinaryColor::Off), position).draw(target),
            Self::Delay => Image::new(&AccessPoint::new(BinaryColor::Off), position).draw(target),
            Self::Distortion => Image::new(&HeatWave::new(BinaryColor::Off), position).draw(target),
            Self::Mix => Image::new(&TuneVertical::new(BinaryColor::Off), position).draw(target),
            Self::Input => {
                Image::new(&MicrophoneVariant::new(BinaryColor::Off), position).draw(target)
            }
            Self::NoiseGate => Image::new(&AirFilter::new(BinaryColor::Off), position).draw(target),
            Self::Voices => Image::new(&SawtoothWave::new(BinaryColor::Off), position).draw(target),
            Self::Piano => Image::new(&Piano::new(BinaryColor::Off), position).draw(target),
            Self::Lfo => Image::new(&SineWave::new(BinaryColor::Off), position).draw(target),
            Self::Routing => {
                Image::new(&SourceBranch::new(BinaryColor::Off), position).draw(target)
            }
            Self::Midi => Image::new(&MidiPort::new(BinaryColor::Off), position).draw(target),
            Self::Led => Image::new(&LedStrip::new(BinaryColor::Off), position).draw(target),
            Self::Information => {
                Image::new(&Keyboard::new(BinaryColor::Off), position).draw(target)
            }
            Self::Patch => Image::new(&LockPattern::new(BinaryColor::Off), position).draw(target),
            Self::PatchNumber(0) => {
                Image::new(&Numeric0Box::new(BinaryColor::Off), position).draw(target)
            }
            Self::PatchNumber(1) => {
                Image::new(&Numeric1Box::new(BinaryColor::Off), position).draw(target)
            }
            Self::PatchNumber(2) => {
                Image::new(&Numeric2Box::new(BinaryColor::Off), position).draw(target)
            }
            Self::PatchNumber(3) => {
                Image::new(&Numeric3Box::new(BinaryColor::Off), position).draw(target)
            }
            Self::PatchNumber(4) => {
                Image::new(&Numeric4Box::new(BinaryColor::Off), position).draw(target)
            }
            Self::PatchNumber(5) => {
                Image::new(&Numeric5Box::new(BinaryColor::Off), position).draw(target)
            }
            Self::PatchNumber(6) => {
                Image::new(&Numeric6Box::new(BinaryColor::Off), position).draw(target)
            }
            Self::PatchNumber(7) => {
                Image::new(&Numeric7Box::new(BinaryColor::Off), position).draw(target)
            }
            Self::PatchNumber(8) => {
                Image::new(&Numeric8Box::new(BinaryColor::Off), position).draw(target)
            }
            Self::PatchNumber(9) => {
                Image::new(&Numeric9Box::new(BinaryColor::Off), position).draw(target)
            }
            Self::PatchNumber(_) => Ok(()),
        }
    }
}
const LOGO: &[u8; 512] = include_bytes!("data/logo.img");

fn gui_menu_item(option: GuiMenuOption) -> (&'static str, GuiMenuIcon) {
    match option {
        GuiMenuOption::Voices => ("VOICES", GuiMenuIcon::Voices),
        GuiMenuOption::Patches => ("PATCHES", GuiMenuIcon::Patch),
        GuiMenuOption::Filter => ("FILTER", GuiMenuIcon::Filter),
        GuiMenuOption::LedShow => ("LED SHOW", GuiMenuIcon::Led),
        GuiMenuOption::About => ("ABOUT", GuiMenuIcon::Information),
        GuiMenuOption::Launcher => ("APP LAUNCHER", GuiMenuIcon::Information),
        GuiMenuOption::MachineMode => ("SYNTH MODE", GuiMenuIcon::Piano),
        GuiMenuOption::Midi => ("MIDI", GuiMenuIcon::Midi),
        GuiMenuOption::Sensors => ("TOUCH & TILT", GuiMenuIcon::Sensor),
        GuiMenuOption::Distortion => ("FX DISTORTION", GuiMenuIcon::Distortion),
        GuiMenuOption::Delay => ("FX DELAY", GuiMenuIcon::Delay),
        GuiMenuOption::Flanger => ("FX FLANGER", GuiMenuIcon::Flanger),
        GuiMenuOption::Bitcrunch => ("FX BITCRUNCH", GuiMenuIcon::Bitcrunch),
        GuiMenuOption::NoiseGate => ("FX NOISE GATE", GuiMenuIcon::NoiseGate),
        GuiMenuOption::Lfo2 => ("LFO 3&4", GuiMenuIcon::Lfo),
        GuiMenuOption::Lfo1 => ("LFO 1&2", GuiMenuIcon::Lfo),
        GuiMenuOption::Routing => ("LFO ROUTING", GuiMenuIcon::Routing),
        GuiMenuOption::Mix => ("SOUND MIX", GuiMenuIcon::Mix),
        GuiMenuOption::InputMix => ("INPUT MIX", GuiMenuIcon::Input),
        GuiMenuOption::Envelope => ("ENVELOPES", GuiMenuIcon::Envelope),
    }
}

fn create_gui_menu() -> Menu<GuiMenuIcon> {
    let mut menu = Menu::new(NO_MENU_EVENT.clone(), NO_ACTIVITY_EVENT.clone(), None);
    for &option in GUI_MENU_OPTIONS {
        let (title, icon) = gui_menu_item(option);
        menu.add(
            title.into(),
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

fn create_patch_menu(
    filesystem: &mut WeirdoFileSystem<SharedFlash>,
    patch_count: usize,
) -> Menu<GuiMenuIcon> {
    let mut menu = Menu::new(NO_MENU_EVENT.clone(), NO_ACTIVITY_EVENT.clone(), None);
    for index in 0..patch_count {
        let name = read_patch_name(filesystem, index as u8)
            .unwrap_or_else(|| format!("Patch {}", index + 1));
        if index < 100 {
            menu.add_with_icons(
                name.chars().take(12).collect::<String>(),
                GuiMenuIcon::PatchNumber((index / 10) as u8),
                GuiMenuIcon::PatchNumber((index % 10) as u8),
                NO_MENU_EVENT.clone(),
                NO_ACTIVITY_EVENT.clone(),
            );
        } else {
            menu.add(
                format!("{} {}", index, name.chars().take(13).collect::<String>()),
                GuiMenuIcon::None,
                NO_MENU_EVENT.clone(),
                NO_ACTIVITY_EVENT.clone(),
            );
        }
    }
    menu
}

fn read_patch(filesystem: &mut WeirdoFileSystem<SharedFlash>, index: u8) -> Option<Patch> {
    let key = index as u32;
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
    match Patch::from_postcard(&buffer[..bytes_read]) {
        Ok(patch) => Some(patch),
        Err(error) => {
            esp_println::println!("failed to decode patch {}: {:?}", index, error);
            None
        }
    }
}

fn read_patch_name(filesystem: &mut WeirdoFileSystem<SharedFlash>, index: u8) -> Option<String> {
    read_patch(filesystem, index).map(|patch| patch.name)
}

fn read_waveform_samples(
    filesystem: &mut WeirdoFileSystem<SharedFlash>,
    index: u16,
    waveform_bytes: &mut [u8; WAVEFORM_BYTE_COUNT],
) -> Option<[i16; WAVEFORM_SAMPLE_COUNT]> {
    match filesystem.read_key_value(200 + u32::from(index), waveform_bytes) {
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

fn octave_range(octave_shift: i8) -> String {
    let first_octave = octave_shift + 3;
    format!("⇒ C{}-G{} ♥♫", first_octave, first_octave + 1)
}

fn routing_amount_bar(amount: u16) -> String {
    percentage_bar((amount.min(300) / 3) as u8)
}

#[cfg(test)]
#[path = "../tests/unit/oled_routing_display_tests.rs"]
mod routing_display_tests;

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

fn draw_bitcrunch<D>(
    display: &mut D,
    enabled: Option<bool>,
    quantize_step: Option<u16>,
    sample_hold_interval: Option<u8>,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let enabled_text = match enabled {
        Some(true) => "●",
        Some(false) | None => "○",
    };
    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new(
        &format!("■ BITCRUNCH ■{}■", enabled_text),
        Point::new(7, 16),
        text_style,
    )
    .draw(display)?;
    let quantize_step = quantize_step
        .map(|value| format!("{}", value))
        .unwrap_or_else(|| "--".to_string());
    let sample_hold_interval = sample_hold_interval
        .map(|value| format!("{}", value))
        .unwrap_or_else(|| "--".to_string());
    EncoderDisplay::new(
        1,
        Some("QuaNTiZe"),
        Some(quantize_step.as_str()),
        Point::new(7, 27),
    )
    .draw(display)?;
    EncoderDisplay::new(
        2,
        Some("HolD"),
        Some(sample_hold_interval.as_str()),
        Point::new(7, 37),
    )
    .draw(display)?;
    EncoderDisplay::new(3, Some("■x■"), None, Point::new(7, 47)).draw(display)?;
    EncoderDisplay::new(4, Some("■x■"), None, Point::new(7, 57)).draw(display)?;
    draw_screen_border(display)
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

    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new("CONTROLS", Point::new(7, 12), text_style).draw(display)?;
    EncoderDisplay::new(
        0,
        Some("Volume"),
        Some(&percentage_bar(volume_percent as u8)),
        Point::new(7, 23),
    )
    .draw(display)?;
    EncoderDisplay::new(1, Some("Waveform"), None, Point::new(7, 33)).draw(display)?;
    EncoderDisplay::new(
        2,
        Some("Octave"),
        Some(&octave_range(octave_shift)),
        Point::new(7, 43),
    )
    .draw(display)?;
    EncoderDisplay::new(
        3,
        Some("Cutoff"),
        Some(&percentage_bar(cutoff_percent as u8)),
        Point::new(7, 53),
    )
    .draw(display)?;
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
    EncoderDisplay::new(1, Some("TImE"), Some(&time_text), Point::new(7, 27)).draw(display)?;
    EncoderDisplay::new(2, Some("MiX"), Some(&mix_text), Point::new(7, 37)).draw(display)?;
    EncoderDisplay::new(3, Some("FeedBacK"), Some(&feedback_text), Point::new(7, 47))
        .draw(display)?;
    EncoderDisplay::new(4, Some("■x■"), None, Point::new(7, 57)).draw(display)?;
    draw_screen_border(display)
}

fn draw_envelope<D>(
    display: &mut D,
    values: &[u8; 4],
    selected: Option<VoiceGroup>,
    mode: EnvelopeMode,
) -> Result<(), D::Error>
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
    let sustain_y = if mode.reversed() {
        plot_top + (values[2] as i32 * (baseline - plot_top) / 100)
    } else {
        baseline - (values[2] as i32 * (baseline - plot_top) / 100)
    };
    let (start_y, peak_y) = if mode.reversed() {
        (plot_top, baseline)
    } else {
        (baseline, plot_top)
    };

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
    let mut draw_phase = |x0: i32, y0: i32, x1: i32, y1: i32| -> Result<(), D::Error> {
        let mut previous = Point::new(x0, y0);
        for x in x0 + 1..=x1 {
            let progress = ((x - x0) as u32 * 65_536) / (x1 - x0) as u32;
            let shaped = mode.curve().shape_q16(progress) as i32;
            let point = Point::new(x, y0 + (y1 - y0) * shaped / 65_536);
            Line::new(previous, point).draw_styled(&line_style, display)?;
            previous = point;
        }
        Ok(())
    };
    draw_phase(plot_left, start_y, attack_end, peak_y)?;
    draw_phase(attack_end, peak_y, decay_end, sustain_y)?;
    draw_phase(sustain_end, sustain_y, release_end, start_y)?;
    Line::new(
        Point::new(decay_end, sustain_y),
        Point::new(sustain_end, sustain_y),
    )
    .draw_styled(&line_style, display)?;

    let title = match selected {
        Some(VoiceGroup::First) => "■ ENV 1 ■",
        Some(VoiceGroup::Second) => "■ ENV 2 ■",
        Some(VoiceGroup::BiFirst) => "■ ENV 1 ■",
        Some(VoiceGroup::BiSecond) => "■ ENV 2 ■",
        Some(VoiceGroup::BiThird) => "■ ENV 3 ■",
        Some(VoiceGroup::BiFourth) => "■ ENV 4 ■",
        Some(VoiceGroup::MonoFirst) => "■ ENV 1 ■",
        Some(VoiceGroup::MonoSecond) => "■ ENV 2 ■",
        Some(VoiceGroup::MonoThird) => "■ ENV 3 ■",
        Some(VoiceGroup::MonoFourth) => "■ ENV 4 ■",
        Some(VoiceGroup::MonoFifth) => "■ ENV 5 ■",
        Some(VoiceGroup::MonoSixth) => "■ ENV 6 ■",
        Some(VoiceGroup::MonoSeventh) => "■ ENV 7 ■",
        Some(VoiceGroup::MonoEighth) => "■ ENV 8 ■",
        _ => "■ ENV ■",
    };
    Text::new(
        &format!(
            "{} {} {} ■",
            title,
            if mode.reversed() { "REV" } else { "NORM" },
            if mode.curve() == little_weirdo::synth::envelope::EnvelopeCurve::Linear {
                "LIN"
            } else {
                "LOG"
            }
        ),
        Point::new(7, 12),
        text_style,
    )
    .draw(display)?;
    EncoderDisplay::new(1, None, Some(&format_time(attack_ms)), Point::new(7, 49)).draw(display)?;
    EncoderDisplay::new(2, None, Some(&format_time(decay_ms)), Point::new(70, 49)).draw(display)?;
    EncoderDisplay::new(3, None, Some(&percentage_bar(values[2])), Point::new(7, 59))
        .draw(display)?;
    EncoderDisplay::new(4, None, Some(&format_time(release_ms)), Point::new(70, 59))
        .draw(display)?;
    draw_screen_border(display)
}

fn draw_filter<D>(display: &mut D, parameters: FilterParameters) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let internal_text = if parameters.internal_enabled == Some(true) {
        "●"
    } else {
        "○"
    };
    let external_text = if parameters.external_enabled == Some(true) {
        "●"
    } else {
        "○"
    };
    let cutoff_text = parameters
        .cutoff
        .map(u16_progress_bar)
        .unwrap_or_else(|| "--".to_string());
    let shelf = matches!(parameters.kind, Some(4 | 5));
    let resonance_text = parameters
        .resonance
        .map(|value| {
            if shelf {
                format!("{:+}dB", shelf_gain_db(value))
            } else {
                u16_progress_bar(value)
            }
        })
        .unwrap_or_else(|| "--".to_string());
    let kind_text = match parameters.kind {
        Some(0) => "Low-pass",
        Some(1) => "High-pass",
        Some(2) => "Band-pass",
        Some(3) => "Notch",
        Some(4) => "Low shelf",
        Some(5) => "High shelf",
        _ => "○",
    };
    let slope_text = match parameters.slope {
        Some(0) => "12",
        Some(1) => "24",
        _ => "○",
    };
    let source_text = match parameters.source {
        Some(false) => "Internal",
        Some(true) => "External",
        None => "--",
    };

    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new(
        &format!(
            "■ FILTER ■I{}■X{}■{}■",
            internal_text, external_text, slope_text
        ),
        Point::new(7, 16),
        text_style,
    )
    .draw(display)?;
    EncoderDisplay::new(1, Some("Cutoff"), Some(&cutoff_text), Point::new(7, 27)).draw(display)?;
    EncoderDisplay::new(
        2,
        Some(if shelf { "Gain" } else { "Resonance" }),
        Some(&resonance_text),
        Point::new(7, 37),
    )
    .draw(display)?;
    EncoderDisplay::new(3, Some("Kind"), Some(kind_text), Point::new(7, 47)).draw(display)?;
    EncoderDisplay::new(4, Some("Source"), Some(source_text), Point::new(7, 57)).draw(display)?;

    draw_screen_border(display)
}

fn draw_routing<D>(display: &mut D, values: &[Option<u16>; 4]) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new("■ ~ LFO ROUTING ■", Point::new(7, 16), style).draw(display)?;
    for (index, label) in [" ⇒ FilTR", " ⇒ FreQ", "FreQ AmT", "FilTR AmT"]
        .iter()
        .enumerate()
    {
        let value = match (index, values[index]) {
            (_, None) => "--".to_string(),
            (2, Some(amount)) => routing_amount_bar(amount),
            (3, Some(amount)) => percentage_bar(amount.min(100) as u8),
            (_, Some(0)) => "Off".to_string(),
            (_, Some(source @ 1..=4)) => format!("~ {}", source),
            _ => "?".to_string(),
        };
        EncoderDisplay::new(
            index as u8 + 1,
            Some(*label),
            Some(&value),
            Point::new(7, 27 + index as i32 * 10),
        )
        .draw(display)?;
    }
    draw_screen_border(display)
}

fn draw_synth_mode<D>(
    display: &mut D,
    mode: Option<SynthMode>,
    surround_enabled: bool,
    surround_depth: u8,
    fm_enabled: bool,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new("■ SYNTH MODE ■", Point::new(7, 16), style).draw(display)?;
    let name = match mode {
        Some(SynthMode::Mono) => "MoNo",
        Some(SynthMode::BiPoly) => "BiPo",
        Some(SynthMode::QuadPoly) => "QuaD",
        Some(SynthMode::OctoPoly) => "OctO",
        None => "--",
    };
    let mode_text = if fm_enabled {
        format!("FM")
    } else {
        format!("{name}")
    };
    EncoderDisplay::new(1, Some("Synth"), Some(&mode_text), Point::new(13, 27)).draw(display)?;
    let surround = if surround_enabled { "●" } else { "○" };
    Text::new(
        &format!("■⠁⇒ ■Surround ╸■{surround}■"),
        Point::new(7, 37),
        style,
    )
    .draw(display)?;
    EncoderDisplay::new(
        2,
        Some("Depth"),
        Some(&format!("{surround_depth}")),
        Point::new(13, 47),
    )
    .draw(display)?;

    let fm = if fm_enabled { "●" } else { "○" };
    Text::new(&format!("■⠃⇒ ■FM ╸■{fm}■"), Point::new(7, 57), style).draw(display)?;
    draw_screen_border(display)
}

fn draw_sensors<D>(
    display: &mut D,
    touch_enabled: bool,
    chord_mode: ChordMode,
    tilt_enabled: bool,
    tilt_route: TiltRoute,
    tilt_readings: [Option<u8>; 2],
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new("■ TOUCH & TILT ■", Point::new(7, 10), style).draw(display)?;
    let touch = if touch_enabled { "●" } else { "○" };
    let tilt = if tilt_enabled { "●" } else { "○" };
    EncoderDisplay::new(1, Some("Chord"), Some(chord_mode.name()), Point::new(7, 22))
        .draw(display)?;
    EncoderDisplay::new(2, Some("Route"), Some(tilt_route.name()), Point::new(7, 32))
        .draw(display)?;
    Text::new(
        &format!("Touch:{touch}   Tilt:{tilt}"),
        Point::new(7, 43),
        style,
    )
    .draw(display)?;
    crate::sensor_display::draw_tilt_axes(display, tilt_readings)?;
    draw_screen_border(display)
}

fn draw_flanger<D>(
    display: &mut D,
    enabled: Option<bool>,
    base_delay_ms: Option<u16>,
    depth_ms: Option<u16>,
    rate_hz: Option<u16>,
    mix_percentage: Option<u8>,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let enabled_text = match enabled {
        Some(true) => "●",
        Some(false) | None => "○",
    };
    let base_delay_text = base_delay_ms
        .map(|value| format!("{value}ms"))
        .unwrap_or_else(|| "--".to_string());
    let depth_text = depth_ms
        .map(|value| format!("{value}ms"))
        .unwrap_or_else(|| "--".to_string());
    let rate_text = rate_hz
        .map(|value| format!("{value}Hz"))
        .unwrap_or_else(|| "--".to_string());
    let mix_text = mix_percentage
        .map(percentage_bar)
        .unwrap_or_else(|| "--".to_string());

    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new(
        &format!("■ FLANGER ■{}■", enabled_text),
        Point::new(7, 16),
        text_style,
    )
    .draw(display)?;
    EncoderDisplay::new(1, Some("Delay"), Some(&base_delay_text), Point::new(7, 27))
        .draw(display)?;
    EncoderDisplay::new(2, Some("Depth"), Some(&depth_text), Point::new(7, 37)).draw(display)?;
    EncoderDisplay::new(3, Some("Rate"), Some(&rate_text), Point::new(7, 47)).draw(display)?;
    EncoderDisplay::new(4, Some("Mix"), Some(&mix_text), Point::new(7, 57)).draw(display)?;
    draw_screen_border(display)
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
        Some("GloWWWW!"),
        Some(&percentage_bar(brightness_percent as u8)),
        Point::new(7, 27),
    )
    .draw(display)?;
    EncoderDisplay::new(
        2,
        Some("ColOrs"),
        Some(LED_COLOR_NAMES[color_index as usize]),
        Point::new(7, 37),
    )
    .draw(display)?;
    EncoderDisplay::new(3, Some("■x■"), None, Point::new(7, 47)).draw(display)?;
    EncoderDisplay::new(4, Some("■x■"), None, Point::new(7, 57)).draw(display)?;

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

fn draw_mix<D>(
    display: &mut D,
    headphone_volume: u8,
    dac_volume: u8,
    parameters: MixParameters,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let headphone_percent = (headphone_volume.min(127) as u16 * 100 / 127) as u8;
    let digital_gain = parameters
        .digital_gain
        .map(|gain| format!("{gain}%"))
        .unwrap_or_else(|| "--".to_string());
    let pan = parameters
        .pan
        .map(pan_bar)
        .unwrap_or_else(|| "--".to_string());

    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new("■ SOUND MIX ■", Point::new(7, 16), text_style).draw(display)?;
    EncoderDisplay::new(
        1,
        Some("HP"),
        Some(&percentage_bar(headphone_percent)),
        Point::new(7, 27),
    )
    .draw(display)?;
    EncoderDisplay::new(2, Some("Gain"), Some(&digital_gain), Point::new(7, 37)).draw(display)?;
    EncoderDisplay::new(
        3,
        Some("Volume"),
        Some(&percentage_bar(dac_volume_percentage(dac_volume))),
        Point::new(7, 47),
    )
    .draw(display)?;
    EncoderDisplay::new(4, Some("Pan"), Some(&pan), Point::new(7, 57)).draw(display)?;
    draw_screen_border(display)
}

fn draw_input_mix<D>(display: &mut D, parameters: InputMixParameters) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    let title = match parameters.status {
        None => "■ INPUT WAIT ■",
        Some(0) => "■ INPUT MIX ■",
        Some(_) => "■ INPUT ERROR ■",
    };
    Text::new(title, Point::new(7, 16), style).draw(display)?;
    let mode = match parameters.mode {
        Some(0) => "Off",
        Some(1) => "SW No FX",
        Some(2) => "Codec",
        Some(3) => "SW Effects",
        _ => "--",
    };
    let source = match parameters.source {
        Some(0) => "Mic",
        Some(1) => "Line",
        _ => "--",
    };
    let gain_stage = match (parameters.source, parameters.gain_stage) {
        (Some(0), Some(0)) => "Pre[1]",
        (Some(0), Some(1)) => "ADC[1]",
        (Some(1), _) => "ADC",
        _ => "Gain",
    };
    let gain = input_mix_gain_text(parameters.gain);
    EncoderDisplay::new(1, Some("Mode"), Some(mode), Point::new(7, 27)).draw(display)?;
    EncoderDisplay::new(2, Some("Source"), Some(source), Point::new(7, 37)).draw(display)?;
    EncoderDisplay::new(3, Some(gain_stage), Some(&gain), Point::new(7, 47)).draw(display)?;
    if parameters.source == Some(0) {
        let bias = input_mix_bias_text(parameters.bias);
        EncoderDisplay::new(4, Some("Bias"), Some(&bias), Point::new(7, 57)).draw(display)?;
    } else {
        EncoderDisplay::new(4, None, None, Point::new(7, 57)).draw(display)?;
    }
    draw_screen_border(display)
}

fn draw_noise_gate<D>(display: &mut D, config: Option<u16>) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new("■ NOISE GATE ■", Point::new(7, 16), style).draw(display)?;
    let status = |bit| match config {
        Some(value) if value & bit != 0 => "On",
        Some(_) => "Off",
        None => "--",
    };
    let threshold = config
        .map(|value| format!("-{} dBFS", value >> 2))
        .unwrap_or_else(|| "--".to_string());
    EncoderDisplay::new(1, Some("Thresh"), Some(&threshold), Point::new(7, 27)).draw(display)?;
    Text::new(
        &format!("[1] Input: {}", status(1)),
        Point::new(7, 40),
        style,
    )
    .draw(display)?;
    Text::new(
        &format!("[2] Synth: {}", status(2)),
        Point::new(7, 51),
        style,
    )
    .draw(display)?;
    draw_screen_border(display)
}

fn input_mix_bias_text(bias: Option<u16>) -> String {
    bias.map(|mv| format!("{}.{:02}V", mv / 1000, (mv % 1000) / 10))
        .unwrap_or_else(|| "--".to_string())
}

fn input_mix_gain_text(gain: Option<u16>) -> String {
    gain.map(|value| format!("{}.{} dB", value / 2, (value % 2) * 5))
        .unwrap_or_else(|| "--".to_string())
}

fn draw_octave_overlay<D>(display: &mut D, octave_shift: i8) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let line_style = PrimitiveStyle::with_fill(BinaryColor::On);
    RoundedRectangle::with_equal_corners(
        Rectangle::new(Point::new(0, 0), Size::new(128, 25)),
        Size::new(5, 5),
    )
    .draw_styled(&line_style, display)?;
    let text_style = MonoTextStyle::new(&MONO_8X13, BinaryColor::Off);
    Text::new(&octave_range(octave_shift), Point::new(7, 16), text_style)
        .draw(display)
        .map(|_| ())
}

fn draw_chord_mode_overlay<D>(display: &mut D, chord_mode: ChordMode) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let line_style = PrimitiveStyle::with_fill(BinaryColor::On);
    RoundedRectangle::with_equal_corners(
        Rectangle::new(Point::new(0, 0), Size::new(128, 25)),
        Size::new(5, 5),
    )
    .draw_styled(&line_style, display)?;

    let text_style = MonoTextStyle::new(&MONO_8X13, BinaryColor::Off);
    Text::new(
        &chord_mode.name().to_uppercase(),
        Point::new(7, 16),
        text_style,
    )
    .draw(display)
    .map(|_| ())
}

#[derive(Clone, Copy)]
enum PatchNoticeAction {
    Loaded,
    Saving,
    Saved,
    SaveFailed,
    LauncherFailed,
}

struct PatchNotice {
    name: String,
    patch_index: u8,
    action: PatchNoticeAction,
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
    EncoderDisplay::new(1, Some("Kind"), Some(kind_text), Point::new(7, 27)).draw(display)?;
    EncoderDisplay::new(
        2,
        Some("Threshold"),
        Some(&threshold_text),
        Point::new(7, 37),
    )
    .draw(display)?;
    EncoderDisplay::new(3, Some("■x■"), None, Point::new(7, 47)).draw(display)?;
    EncoderDisplay::new(4, Some("■x■"), None, Point::new(7, 57)).draw(display)?;

    draw_screen_border(display)
}

fn draw_patch_notice<D>(display: &mut D, notice: &PatchNotice) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let bounds = Rectangle::new(Point::new(0, 0), Size::new(128, 64));
    bounds.draw_styled(&PrimitiveStyle::with_fill(BinaryColor::Off), display)?;
    bounds.draw_styled(&PrimitiveStyle::with_stroke(BinaryColor::On, 1), display)?;
    let message = match notice.action {
        PatchNoticeAction::Loaded => "LOADED",
        PatchNoticeAction::Saving => "SAVE",
        PatchNoticeAction::Saved => "SAVED",
        PatchNoticeAction::SaveFailed => "FAILED",
        PatchNoticeAction::LauncherFailed => {
            let style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
            Text::new("APP LAUNCHER", Point::new(8, 24), style).draw(display)?;
            Text::new("RESTART FAILED", Point::new(8, 43), style).draw(display)?;
            return Ok(());
        }
    };
    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new(&format!("■ PATCH ■"), Point::new(5, 10), text_style).draw(display)?;

    Text::new(&format!(" {} ■", message), Point::new(5, 58), text_style).draw(display)?;

    RoundedRectangle::with_equal_corners(
        Rectangle::new(Point::new(0, 16), Size::new(128, 30)),
        Size::new(8, 8),
    )
    .draw_styled(&PrimitiveStyle::with_fill(BinaryColor::On), display)?;
    let selected_text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::Off);
    if notice.patch_index < 100 {
        GuiMenuIcon::PatchNumber(notice.patch_index / 10).draw(display, Point::new(5, 19))?;
        GuiMenuIcon::PatchNumber(notice.patch_index % 10).draw(display, Point::new(27, 19))?;
        let name: String = notice.name.chars().take(11).collect();
        Text::new(&name, Point::new(53, 34), selected_text_style).draw(display)?;
    } else {
        let title: String = format!("{} {}", notice.patch_index, notice.name)
            .chars()
            .take(20)
            .collect();
        Text::new(&title, Point::new(8, 34), selected_text_style).draw(display)?;
    }
    Ok(())
}

enum DisplaySetting {
    Waveform {
        name: String,
        samples: Box<[i16; WAVEFORM_SAMPLE_COUNT]>,
    },
    Controls,
    Voices,
    LfoPair {
        first: usize,
    },
    Mix,
    InputMix,
    NoiseGate,
    About(About),
    Envelope,
    Overdrive,
    Filter,
    Routing,
    MachineMode,
    Sensors,
    Delay,
    Flanger,
    Bitcrunch,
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

#[derive(Clone, Copy, Default)]
struct VoiceParameters {
    selected: Option<VoiceGroup>,
    fm_selection: crate::voice_selection::FmWaveformSelection,
    waveform: Option<u16>,
    glide_time: Option<u8>,
    noise: Option<u8>,
    gain: Option<u8>,
    detune: Option<i8>,
    freq_detune: Option<i8>,
}

#[derive(Clone, Copy, Default)]
struct MixParameters {
    digital_gain: Option<u16>,
    pan: Option<i8>,
}

#[derive(Clone, Copy, Default)]
struct InputMixParameters {
    mode: Option<u16>,
    source: Option<u16>,
    gain: Option<u16>,
    gain_stage: Option<u16>,
    bias: Option<u16>,
    status: Option<u16>,
}

impl InputMixParameters {
    fn update(&mut self, id: u8, value: u16) {
        match id {
            INPUT_MIX_MODE_EVENT_ID => self.mode = (value != u16::MAX).then_some(value),
            INPUT_MIX_SOURCE_EVENT_ID => self.source = (value != u16::MAX).then_some(value),
            INPUT_MIX_GAIN_EVENT_ID => self.gain = (value != u16::MAX).then_some(value),
            INPUT_MIX_GAIN_STAGE_EVENT_ID => self.gain_stage = (value != u16::MAX).then_some(value),
            INPUT_MIX_BIAS_EVENT_ID => self.bias = (value != u16::MAX).then_some(value),
            INPUT_MIX_STATUS_EVENT_ID => self.status = Some(value),
            _ => {}
        }
    }
}

#[derive(Clone, Copy, Default)]
struct FilterParameters {
    enabled: Option<bool>,
    internal_enabled: Option<bool>,
    external_enabled: Option<bool>,
    cutoff: Option<u16>,
    resonance: Option<u16>,
    kind: Option<u8>,
    slope: Option<u8>,
    source: Option<bool>,
}

#[derive(Default)]
struct MenuState {
    gui_open: bool,
    gui_selected_index: usize,
    patch_browsing: bool,
    patch_selected_index: usize,
}

struct DisplayState {
    setting: Option<DisplaySetting>,
    volume: u8,
    dac_volume: u8,
    keypad_octave_shift: i8,
    chord_mode: ChordMode,
    touch_sensor_enabled: bool,
    tilt_sensor_enabled: bool,
    touch_chord_mode: ChordMode,
    tilt_route: TiltRoute,
    tilt_readings: [Option<u8>; 2],
    cutoff: u8,
    voice_parameters: VoiceParameters,
    voice_tuning_page: bool,
    mix_parameters: MixParameters,
    input_mix_parameters: InputMixParameters,
    noise_gate_config: Option<u16>,
    filter_parameters: FilterParameters,
    routing_values: [Option<u16>; 4],
    machine_mode: Option<SynthMode>,
    surround_enabled: bool,
    surround_depth: u8,
    lfo_waveforms: [Option<u16>; 4],
    lfo_times: [Option<u16>; 4],
    lfo_waveform_samples: [Option<[i16; WAVEFORM_SAMPLE_COUNT]>; 2],
    envelope_values: [u8; 4],
    envelope_selected: Option<VoiceGroup>,
    envelope_edit_mode: bool,
    envelope_shape: EnvelopeMode,
    filter_active: bool,
    overdrive_active: bool,
    overdrive_enabled: Option<bool>,
    overdrive_kind: Option<u8>,
    overdrive_threshold: Option<u16>,
    delay_edit_mode: bool,
    delay_enabled: Option<bool>,
    delay_time_ms: Option<u16>,
    delay_mix_percentage: Option<u8>,
    delay_feedback_percentage: Option<u8>,
    flanger_active: bool,
    flanger_enabled: Option<bool>,
    flanger_base_delay_ms: Option<u16>,
    flanger_depth_ms: Option<u16>,
    flanger_rate_hz: Option<u16>,
    flanger_mix_percentage: Option<u8>,
    bitcrunch_active: bool,
    bitcrunch_enabled: Option<bool>,
    bitcrunch_quantize_step: Option<u16>,
    bitcrunch_sample_hold_interval: Option<u8>,
    fm_edit_mode: bool,
    fm_enabled: bool,
    fm_carrier_waveform: Option<u16>,
    fm_modulator_waveform: Option<u16>,
    fm_ratio: Option<u8>,
    fm_depth_hz: Option<u16>,
    voice_waveform_samples: Option<[i16; WAVEFORM_SAMPLE_COUNT]>,
    patch: Option<Patch>,
}

impl DisplayState {
    fn new() -> Self {
        Self {
            setting: None,
            volume: INITIAL_VOLUME,
            dac_volume: INITIAL_DAC_VOLUME,
            keypad_octave_shift: INITIAL_KEYPAD_OCTAVE_SHIFT,
            chord_mode: ChordMode::None,
            touch_sensor_enabled: true,
            tilt_sensor_enabled: false,
            touch_chord_mode: ChordMode::None,
            tilt_route: TiltRoute::Off,
            tilt_readings: [None; 2],
            cutoff: 64,
            voice_parameters: VoiceParameters::default(),
            voice_tuning_page: false,
            mix_parameters: MixParameters::default(),
            input_mix_parameters: InputMixParameters::default(),
            noise_gate_config: None,
            filter_parameters: FilterParameters::default(),
            routing_values: [None; 4],
            machine_mode: None,
            surround_enabled: true,
            surround_depth: 3,
            lfo_waveforms: [None; 4],
            lfo_times: [None; 4],
            lfo_waveform_samples: [None; 2],
            envelope_values: INITIAL_ENVELOPE_VALUES,
            envelope_selected: None,
            envelope_edit_mode: false,
            envelope_shape: EnvelopeMode::default(),
            filter_active: false,
            overdrive_active: false,
            overdrive_enabled: None,
            overdrive_kind: None,
            overdrive_threshold: None,
            delay_edit_mode: false,
            delay_enabled: None,
            delay_time_ms: None,
            delay_mix_percentage: None,
            delay_feedback_percentage: None,
            flanger_active: false,
            flanger_enabled: None,
            flanger_base_delay_ms: None,
            flanger_depth_ms: None,
            flanger_rate_hz: None,
            flanger_mix_percentage: None,
            bitcrunch_active: false,
            bitcrunch_enabled: None,
            bitcrunch_quantize_step: None,
            bitcrunch_sample_hold_interval: None,
            fm_edit_mode: false,
            fm_enabled: false,
            fm_carrier_waveform: None,
            fm_modulator_waveform: None,
            fm_ratio: None,
            fm_depth_hz: None,
            voice_waveform_samples: None,
            patch: None,
        }
    }

    fn load_patch(&mut self, mut patch: Patch) {
        patch.normalize_filter_configs();
        self.noise_gate_config = Some(crate::noise_gate_control::encode(patch.noise_gate));
        self.voice_parameters.fm_selection = Default::default();
        let voice = patch.voices[0];
        let group = crate::voice_selection::VoiceSelection::default().group(&patch);
        self.voice_parameters.selected = (group != VoiceGroup::All).then_some(group);
        self.voice_parameters.waveform = Some(if patch.fm_config.enabled {
            u16::from(patch.waveform_banks.fm_carrier) * 100
                + u16::from(patch.fm_config.carrier_waveform)
        } else {
            u16::from(patch.waveform_banks.voices[0]) * 100 + u16::from(voice.soundbank_index)
        });
        self.voice_parameters.glide_time = Some(if voice.glide { voice.glide_rate } else { 0 });
        self.voice_parameters.noise = Some(match voice.noise {
            NoiseKind::None => 0,
            NoiseKind::White => 1,
            NoiseKind::Pink => 2,
            NoiseKind::Brown => 3,
        });
        self.voice_parameters.gain = Some(patch.mixer_config.gain_voices[0]);
        self.voice_parameters.detune = Some(voice.detune);
        self.voice_parameters.freq_detune = Some(voice.freq_detune);
        self.mix_parameters.digital_gain = Some(patch.digital_gain);
        self.mix_parameters.pan = Some(patch.mixer_config.balance);

        let filter = if patch.external_filter {
            patch
                .external_filter_config
                .expect("normalized external filter")
        } else {
            patch.filter_config
        };
        self.filter_parameters = FilterParameters {
            enabled: Some(filter.enabled),
            internal_enabled: Some(patch.filter_config.enabled),
            external_enabled: Some(
                patch
                    .external_filter_config
                    .expect("normalized external filter")
                    .enabled,
            ),
            cutoff: Some(filter.cutoff_frequency),
            resonance: Some(filter.resonance),
            kind: Some(match filter.kind_of_filter {
                KindOfFilter::Low => 0,
                KindOfFilter::High => 1,
                KindOfFilter::Band => 2,
                KindOfFilter::Notch => 3,
                KindOfFilter::LowShelf => 4,
                KindOfFilter::HighShelf => 5,
            }),
            slope: Some(match filter.slope {
                FilterSlope::Db12 => 0,
                FilterSlope::Db24 => 1,
            }),
            source: Some(patch.external_filter),
        };
        self.cutoff = (filter.cutoff_frequency as u32 * 127 / u16::MAX as u32) as u8;
        let routing = patch.routering_config;
        self.routing_values = [
            Some((routing.lfo_to_filter as i16 + 1) as u16),
            Some((routing.lfo_to_freq as i16 + 1) as u16),
            Some(routing.lfo_to_freq_amount),
            Some(u16::from(patch.lfo_to_filter_amount)),
        ];
        self.fm_enabled = patch.fm_config.enabled;
        self.machine_mode = Some(if self.fm_enabled {
            SynthMode::QuadPoly
        } else {
            patch.synth_config.mode
        });
        for index in 0..4 {
            self.lfo_waveforms[index] = Some(
                u16::from(patch.waveform_banks.lfos[index]) * 100
                    + u16::from(patch.lfos[index].soundbank_index),
            );
            self.lfo_times[index] = Some(patch.lfos[index].time);
        }
        self.lfo_waveform_samples = [None; 2];

        self.envelope_selected = (group != VoiceGroup::All).then_some(group);
        self.envelope_values = crate::voice_selection::envelope_values(
            crate::voice_selection::routed_envelope(&patch, group),
        );
        self.envelope_shape = crate::voice_selection::routed_envelope_mode(&patch, group);

        self.overdrive_enabled = Some(patch.overdrive_config.enabled);
        self.overdrive_kind = Some(match patch.overdrive_config.kind {
            KindOfOverdrive::Hard => 0,
            KindOfOverdrive::Soft => 1,
            KindOfOverdrive::Softer => 2,
        });
        self.overdrive_threshold = Some(patch.overdrive_config.threshold);
        self.delay_enabled = Some(patch.delay_config.enabled);
        self.delay_time_ms = Some(patch.delay_config.delay_time);
        self.delay_mix_percentage = Some(patch.delay_config.mix_percentage);
        self.delay_feedback_percentage = Some(patch.delay_config.feedback_percentage);
        self.flanger_enabled = Some(patch.flanger_config.enabled);
        self.flanger_base_delay_ms = Some(patch.flanger_config.base_delay_time_ms);
        self.flanger_depth_ms = Some(patch.flanger_config.depth_ms);
        self.flanger_rate_hz = Some(patch.flanger_config.rate_hz);
        self.flanger_mix_percentage = Some(patch.flanger_config.mix_percentage);
        self.bitcrunch_enabled = Some(patch.bitcrunch_config.enabled);
        self.bitcrunch_quantize_step = Some(patch.bitcrunch_config.quantize_step);
        self.bitcrunch_sample_hold_interval = Some(patch.bitcrunch_config.sample_hold_interval);
        self.fm_carrier_waveform = Some(
            u16::from(patch.waveform_banks.fm_carrier) * 100
                + u16::from(patch.fm_config.carrier_waveform),
        );
        self.fm_modulator_waveform = Some(
            u16::from(patch.waveform_banks.fm_modulator) * 100
                + u16::from(patch.fm_config.modulator_waveform),
        );
        self.fm_ratio = Some(patch.fm_config.modulator_ratio);
        self.fm_depth_hz = Some(patch.fm_config.modulation_depth_hz);
        self.patch = Some(patch);
    }

    fn apply_event_to_patch(&mut self, event: &Event) {
        let Some(patch) = self.patch.as_mut() else {
            return;
        };
        let value = event.value;

        match event.event_identifier {
            NOISE_GATE_CHANGED_EVENT_IDENTIFIER => {
                patch.noise_gate.input_enabled = value & 1 != 0;
                patch.noise_gate.synth_enabled = value & 2 != 0;
                patch.noise_gate.threshold_db = (value >> 2).min(90) as u8;
            }
            VOICE_PARAMETERS_CHANGED_EVENT_IDENTIFIER => match event.id {
                0 if !patch.fm_config.enabled && value < 500 => {
                    for (index, voice) in patch.voices.iter_mut().enumerate() {
                        voice.soundbank_index = (value % 100) as u8;
                        patch.waveform_banks.voices[index] = (value / 100) as u8;
                    }
                }
                1 => {
                    for voice in &mut patch.voices {
                        voice.glide_rate = value.min(u8::MAX as u16) as u8;
                        voice.glide = value != 0;
                    }
                }
                2 => {
                    let noise = match value.min(3) {
                        1 => NoiseKind::White,
                        2 => NoiseKind::Pink,
                        3 => NoiseKind::Brown,
                        _ => NoiseKind::None,
                    };
                    for voice in &mut patch.voices {
                        voice.noise = noise;
                    }
                }
                3 => {
                    patch.mixer_config.gain_voices.fill(value.min(100) as u8);
                }
                _ => {}
            },
            MACHINE_MODE_CHANGED_EVENT_IDENTIFIER if event.id == 1 => {
                patch.fm_config.enabled = value != 0;
            }
            MIX_CHANGED_EVENT_IDENTIFIER => match event.id {
                1 => patch.digital_gain = value,
                3 => patch.mixer_config.balance = (value as i16 as i8).clamp(-100, 100),
                _ => {}
            },
            ROUTING_CHANGED_EVENT_IDENTIFIER => match event.id {
                0 if value <= 4 => patch.routering_config.lfo_to_filter = value as i8 - 1,
                1 if value <= 4 => patch.routering_config.lfo_to_freq = value as i8 - 1,
                2 => patch.routering_config.lfo_to_freq_amount = value,
                3 => patch.lfo_to_filter_amount = value.min(100) as u8,
                _ => {}
            },
            LFO_CHANGED_EVENT_IDENTIFIER => match event.id {
                0 | 2 | 4 | 6 if value < 500 => {
                    let index = (event.id / 2) as usize;
                    patch.lfos[index].soundbank_index = (value % 100) as u8;
                    patch.waveform_banks.lfos[index] = (value / 100) as u8;
                }
                1 | 3 | 5 | 7 => patch.lfos[(event.id / 2) as usize].time = value,
                _ => {}
            },
            ENVELOPE_CHANGED_EVENT_IDENTIFIER if event.id < 4 => {
                for envelope in &mut patch.envelops {
                    match event.id {
                        0 => envelope.attack_time = envelope_time_ms(value.min(127) as u8),
                        1 => envelope.decay_time = envelope_time_ms(value.min(127) as u8),
                        2 => envelope.sustain_level = value.min(100) as i16,
                        3 => envelope.release_time = envelope_time_ms(value.min(127) as u8),
                        _ => {}
                    }
                }
            }
            FILTER_CHANGED_EVENT_IDENTIFIER => {
                if event.id == 5 {
                    patch.external_filter = value != 0;
                } else if event.id == 6 {
                    patch.filter_config.enabled = value != 0;
                } else if event.id == 8 {
                    patch
                        .external_filter_config
                        .as_mut()
                        .expect("normalized external filter")
                        .enabled = value != 0;
                } else {
                    let filter = if patch.external_filter {
                        patch
                            .external_filter_config
                            .as_mut()
                            .expect("normalized external filter")
                    } else {
                        &mut patch.filter_config
                    };
                    match event.id {
                        0 => filter.enabled = value != 0,
                        1 => filter.cutoff_frequency = value,
                        2 => filter.resonance = value,
                        3 => {
                            filter.kind_of_filter = match value.min(5) {
                                1 => KindOfFilter::High,
                                2 => KindOfFilter::Band,
                                3 => KindOfFilter::Notch,
                                4 => KindOfFilter::LowShelf,
                                5 => KindOfFilter::HighShelf,
                                _ => KindOfFilter::Low,
                            };
                        }
                        4 => {
                            filter.slope = if value == 0 {
                                FilterSlope::Db12
                            } else {
                                FilterSlope::Db24
                            };
                        }
                        _ => {}
                    }
                }
            }
            OVERDRIVE_CHANGED_EVENT_IDENTIFIER => match event.id {
                0 => patch.overdrive_config.enabled = value != 0,
                1 => {
                    patch.overdrive_config.kind = match value.min(2) {
                        1 => KindOfOverdrive::Soft,
                        2 => KindOfOverdrive::Softer,
                        _ => KindOfOverdrive::Hard,
                    };
                }
                2 => patch.overdrive_config.threshold = value,
                _ => {}
            },
            DELAY_CHANGED_EVENT_IDENTIFIER => match event.id {
                0 => patch.delay_config.enabled = value != 0,
                1 => patch.delay_config.delay_time = value,
                2 => patch.delay_config.mix_percentage = value.min(100) as u8,
                3 => patch.delay_config.feedback_percentage = value.min(100) as u8,
                _ => {}
            },
            FLANGER_CHANGED_EVENT_IDENTIFIER => match event.id {
                0 => patch.flanger_config.enabled = value != 0,
                1 => patch.flanger_config.base_delay_time_ms = value,
                2 => patch.flanger_config.depth_ms = value,
                3 => patch.flanger_config.rate_hz = value,
                4 => patch.flanger_config.mix_percentage = value.min(100) as u8,
                _ => {}
            },
            BITCRUNCH_CHANGED_EVENT_IDENTIFIER => match event.id {
                0 => patch.bitcrunch_config.enabled = value != 0,
                1 => patch.bitcrunch_config.quantize_step = value,
                2 => patch.bitcrunch_config.sample_hold_interval = value.min(u8::MAX as u16) as u8,
                _ => {}
            },
            FM_CHANGED_EVENT_IDENTIFIER => match event.id {
                0 if value < 500 => {
                    patch.fm_config.carrier_waveform = (value % 100) as u8;
                    patch.waveform_banks.fm_carrier = (value / 100) as u8;
                }
                1 if value < 500 => {
                    patch.fm_config.modulator_waveform = (value % 100) as u8;
                    patch.waveform_banks.fm_modulator = (value / 100) as u8;
                }
                2 => patch.fm_config.modulator_ratio = value.min(u8::MAX as u16) as u8,
                3 => patch.fm_config.modulation_depth_hz = value,
                _ => {}
            },
            _ => {}
        }
    }
}

fn draw_screen<D>(
    display: &mut D,
    welcome_visible: bool,
    gui_menu: Option<&Menu<GuiMenuIcon>>,
    state: &DisplayState,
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

    match &state.setting {
        Some(DisplaySetting::Waveform { name, samples }) => {
            let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
            let _ = Text::new(name, Point::new(7, 15), text_style).draw(display);
            let _ = draw_waveform(display, samples.as_ref());
            let _ = draw_screen_border(display);
        }
        Some(DisplaySetting::Controls) => {
            let _ = draw_controls(
                display,
                state.volume,
                state.keypad_octave_shift,
                state.cutoff,
            );
        }
        Some(DisplaySetting::Voices) => {
            if crate::encoder_highlights::SAMPLE_SOURCE_ACTIVE
                .load(core::sync::atomic::Ordering::Acquire)
            {
                let style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
                let _ = Text::new("VOICE PARAMETERS", Point::new(7, 18), style).draw(display);
                let _ = Text::new("Not available for", Point::new(7, 35), style).draw(display);
                let _ = Text::new("sample patches", Point::new(7, 47), style).draw(display);
                let _ = draw_screen_border(display);
            } else if state.voice_tuning_page {
                let _ = draw_voice_tuning(
                    display,
                    state.voice_parameters,
                    state.fm_enabled,
                    state.fm_ratio,
                    state.fm_depth_hz,
                );
            } else {
                let _ = draw_voice_parameters(
                    display,
                    state.voice_parameters,
                    state.voice_waveform_samples.as_ref(),
                    state.fm_enabled,
                );
            }
        }
        Some(DisplaySetting::LfoPair { first }) => {
            let _ = draw_lfo_pair(display, state, *first);
        }
        Some(DisplaySetting::Mix) => {
            let _ = draw_mix(
                display,
                state.volume,
                state.dac_volume,
                state.mix_parameters,
            );
        }
        Some(DisplaySetting::InputMix) => {
            let _ = draw_input_mix(display, state.input_mix_parameters);
        }
        Some(DisplaySetting::NoiseGate) => {
            let _ = draw_noise_gate(display, state.noise_gate_config);
        }
        Some(DisplaySetting::About(about)) => {
            let _ = about.draw(display);
        }
        Some(DisplaySetting::Envelope) => {
            let _ = draw_envelope(
                display,
                &state.envelope_values,
                state.envelope_selected,
                state.envelope_shape,
            );
        }
        Some(DisplaySetting::Overdrive) => {
            let _ = draw_overdrive(
                display,
                state.overdrive_enabled,
                state.overdrive_kind,
                state.overdrive_threshold,
            );
        }
        Some(DisplaySetting::Filter) => {
            let _ = draw_filter(display, state.filter_parameters);
        }
        Some(DisplaySetting::Routing) => {
            let _ = draw_routing(display, &state.routing_values);
        }
        Some(DisplaySetting::MachineMode) => {
            let _ = draw_synth_mode(
                display,
                state.machine_mode,
                state.surround_enabled,
                state.surround_depth,
                state.fm_enabled,
            );
        }
        Some(DisplaySetting::Sensors) => {
            let _ = draw_sensors(
                display,
                state.touch_sensor_enabled,
                state.touch_chord_mode,
                state.tilt_sensor_enabled,
                state.tilt_route,
                state.tilt_readings,
            );
        }
        Some(DisplaySetting::Delay) => {
            let _ = draw_delay(
                display,
                state.delay_enabled,
                state.delay_time_ms,
                state.delay_mix_percentage,
                state.delay_feedback_percentage,
            );
        }
        Some(DisplaySetting::Flanger) => {
            let _ = draw_flanger(
                display,
                state.flanger_enabled,
                state.flanger_base_delay_ms,
                state.flanger_depth_ms,
                state.flanger_rate_hz,
                state.flanger_mix_percentage,
            );
        }
        Some(DisplaySetting::Bitcrunch) => {
            let _ = draw_bitcrunch(
                display,
                state.bitcrunch_enabled,
                state.bitcrunch_quantize_step,
                state.bitcrunch_sample_hold_interval,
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
            let carrier_waveform_text = state
                .fm_carrier_waveform
                .map(|value| format!("{}:{:02}", value / 100, value % 100))
                .unwrap_or_else(|| "--".to_string());
            let modulator_waveform_text = state
                .fm_modulator_waveform
                .map(|value| format!("{}:{:02}", value / 100, value % 100))
                .unwrap_or_else(|| "--".to_string());
            let ratio_text = state
                .fm_ratio
                .map(|value| format!("{}x", value.max(1)))
                .unwrap_or_else(|| "--".to_string());
            let depth_text = state
                .fm_depth_hz
                .map(|value| format!("{}", value))
                .unwrap_or_else(|| "--".to_string());
            let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
            let _ = Text::new("FM SYNTH", Point::new(7, 16), text_style).draw(display);
            let _ = EncoderDisplay::new(
                0,
                Some("Carrier"),
                Some(&carrier_waveform_text),
                Point::new(7, 27),
            )
            .draw(display);
            let _ = EncoderDisplay::new(
                1,
                Some("Mod Wave"),
                Some(&modulator_waveform_text),
                Point::new(7, 37),
            )
            .draw(display);
            let _ = EncoderDisplay::new(2, Some("Ratio"), Some(&ratio_text), Point::new(7, 47))
                .draw(display);
            let _ = EncoderDisplay::new(3, Some("Depth"), Some(&depth_text), Point::new(7, 57))
                .draw(display);
            let _ = draw_screen_border(display);
        }
        None => {
            let _ = draw_controls(
                display,
                state.volume,
                state.keypad_octave_shift,
                state.cutoff,
            );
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

fn draw_voice_parameters<D>(
    display: &mut D,
    parameters: VoiceParameters,
    waveform_samples: Option<&[i16; WAVEFORM_SAMPLE_COUNT]>,
    fm_enabled: bool,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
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
        .map(|index| format!("{}:{:02}", index / 100, index % 100))
        .unwrap_or_else(|| "".to_string());
    let title = if fm_enabled {
        match parameters.fm_selection {
            crate::voice_selection::FmWaveformSelection::Carrier => "■ FM CARRIER ■",
            crate::voice_selection::FmWaveformSelection::Modulator => "■ FM MODULATOR ■",
        }
    } else {
        match parameters.selected {
            Some(VoiceGroup::First) => "■ VOICE 1 ■",
            Some(VoiceGroup::Second) => "■ VOICE 2 ■",
            Some(VoiceGroup::BiFirst) => "■ VOICE 1 ■",
            Some(VoiceGroup::BiSecond) => "■ VOICE 2 ■",
            Some(VoiceGroup::BiThird) => "■ VOICE 3 ■",
            Some(VoiceGroup::BiFourth) => "■ VOICE 4 ■",
            Some(VoiceGroup::MonoFirst) => "■ VOICE 1 ■",
            Some(VoiceGroup::MonoSecond) => "■ VOICE 2 ■",
            Some(VoiceGroup::MonoThird) => "■ VOICE 3 ■",
            Some(VoiceGroup::MonoFourth) => "■ VOICE 4 ■",
            Some(VoiceGroup::MonoFifth) => "■ VOICE 5 ■",
            Some(VoiceGroup::MonoSixth) => "■ VOICE 6 ■",
            Some(VoiceGroup::MonoSeventh) => "■ VOICE 7 ■",
            Some(VoiceGroup::MonoEighth) => "■ VOICE 8 ■",
            _ => "■ VOICES ■",
        }
    };
    Text::new(title, Point::new(7, 12), text_style).draw(display)?;
    if let Some(samples) = waveform_samples {
        draw_waveform_in_area(display, samples, 7, 114, 28, 10)?;
    } else {
        Text::new("Waveform unavailable", Point::new(25, 30), text_style).draw(display)?;
    }
    EncoderDisplay::new(1, Some("W"), Some(&waveform_label), Point::new(7, 49)).draw(display)?;
    EncoderDisplay::new(2, Some("G"), Some(&glide_time), Point::new(64, 49)).draw(display)?;
    EncoderDisplay::new(3, None, Some(noise), Point::new(7, 59)).draw(display)?;
    EncoderDisplay::new(4, None, Some(&gain), Point::new(64, 59)).draw(display)?;
    draw_screen_border(display)
}

fn draw_voice_tuning<D>(
    display: &mut D,
    parameters: VoiceParameters,
    fm_enabled: bool,
    fm_ratio: Option<u8>,
    fm_depth_hz: Option<u16>,
) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    let title = if fm_enabled {
        match parameters.fm_selection {
            crate::voice_selection::FmWaveformSelection::Carrier => "FM TUNE 2/2 [C]",
            crate::voice_selection::FmWaveformSelection::Modulator => "FM TUNE 2/2 [M]",
        }
    } else {
        match parameters.selected {
            Some(VoiceGroup::First | VoiceGroup::BiFirst | VoiceGroup::MonoFirst) => {
                "■ VOICE 1 ■ TUNE ■"
            }
            Some(VoiceGroup::Second | VoiceGroup::BiSecond | VoiceGroup::MonoSecond) => {
                "■ VOICE 2 ■ TUNE ■"
            }
            Some(VoiceGroup::BiThird | VoiceGroup::MonoThird) => "■ VOICE 3 ■ TUNE ■",
            Some(VoiceGroup::BiFourth | VoiceGroup::MonoFourth) => "■ VOICE 4 ■ TUNE ■",
            Some(VoiceGroup::MonoFifth) => "■ VOICE 5 ■ TUNE ■",
            Some(VoiceGroup::MonoSixth) => "■ VOICE 6 ■ TUNE ■",
            Some(VoiceGroup::MonoSeventh) => "■ VOICE 7 ■ TUNE ■",
            Some(VoiceGroup::MonoEighth) => "■ VOICE 8 ■ TUNE ■",
            _ => "■ VOICE ■ TUNE ■",
        }
    };
    Text::new(title, Point::new(7, 12), style).draw(display)?;
    let detune = parameters
        .detune
        .map(|value| format!("{value:+} st"))
        .unwrap_or_else(|| "--".to_string());
    let frequency = parameters
        .freq_detune
        .map(|value| format!("{value:+} Hz"))
        .unwrap_or_else(|| "--".to_string());
    if fm_enabled {
        let ratio = fm_ratio
            .map(|value| format!("{value}x"))
            .unwrap_or_else(|| "--".to_string());
        let depth = fm_depth_hz
            .map(|value| format!("{value}Hz"))
            .unwrap_or_else(|| "--".to_string());
        for (encoder, value, y) in [
            (1, format!("Det {detune}"), 23),
            (2, format!("Freq {frequency}"), 33),
            (3, format!("Ratio {ratio}"), 43),
            (4, format!("Depth {depth}"), 53),
        ] {
            EncoderDisplay::new(encoder, Some(""), Some(&value), Point::new(7, y)).draw(display)?;
        }
        return draw_screen_border(display);
    }
    Text::new("Detune", Point::new(7, 25), style).draw(display)?;
    EncoderDisplay::new(1, Some("Detune"), Some(&detune), Point::new(7, 36)).draw(display)?;
    Text::new("Freq detune", Point::new(7, 47), style).draw(display)?;
    EncoderDisplay::new(2, Some("Freq detune"), Some(&frequency), Point::new(7, 58))
        .draw(display)?;
    draw_screen_border(display)
}

fn lfo_time_text(time: Option<u16>) -> String {
    match time {
        None => "--".to_string(),
        Some(0) => "Off".to_string(),
        Some(time) => format!("{}.{:02}s", time / 100, time % 100),
    }
}

#[cfg(test)]
#[path = "../tests/unit/oled_lfo_display_tests.rs"]
mod lfo_display_tests;

fn draw_lfo_pair<D>(display: &mut D, state: &DisplayState, first: usize) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new(
        &format!("■ LFO~{}  LFO~{} ■", first + 1, first + 2),
        Point::new(7, 12),
        style,
    )
    .draw(display)?;
    for (index, left) in [7, 67].into_iter().enumerate() {
        if let Some(samples) = &state.lfo_waveform_samples[index] {
            draw_waveform_in_area(display, samples, left, 50, 26, 8)?;
        } else {
            Text::new("--", Point::new(left + 18, 30), style).draw(display)?;
        }
        let time_encoder = if index == 0 { "⠃" } else { "⡇" };
        Text::new(
            &format!(
                "{time_encoder}⇒ ■{}╸",
                lfo_time_text(state.lfo_times[first + index])
            ),
            Point::new(left, 58),
            style,
        )
        .draw(display)?;
        let waveform_encoder = if index == 0 { "⠁" } else { "⠇" };
        let waveform = state.lfo_waveforms[first + index]
            .map(|value| format!("{}:{:02}", value / 100, value % 100))
            .unwrap_or_else(|| "--".to_string());
        Text::new(
            &format!("{waveform_encoder}⇒ ■{waveform}╸"),
            Point::new(left, 46),
            style,
        )
        .draw(display)?;
    }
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

fn draw_welcome<D>(display: &mut D) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let logo_splash = Splash::new(embedded_graphics::image::ImageRaw::new(LOGO, 64));

    logo_splash.draw(display)?;

    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new(VERSION, Point::new(8, 55), text_style).draw(display)?;

    draw_screen_border(display)
}

fn draw_loading_percentage<D>(display: &mut D, progress: u8) -> Result<(), D::Error>
where
    D: DrawTarget<Color = BinaryColor>,
{
    let text_style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    Text::new(&format!("{progress:>3}%"), Point::new(98, 55), text_style).draw(display)?;
    Ok(())
}

fn soundbank_load_percentage() -> u8 {
    let total = crate::SOUNDBANK_SAMPLE_COUNT.load(core::sync::atomic::Ordering::Acquire);
    if total == 0 {
        return 0;
    }
    let loaded = crate::SOUNDBANK_SAMPLES_LOADED
        .load(core::sync::atomic::Ordering::Relaxed)
        .min(total);
    (loaded * 100 / total) as u8
}

#[embassy_executor::task]
pub async fn oled_task(i2c_bus: &'static I2c1Bus, storage: SharedFlash) {
    let i2c_dev = I2cDevice::new(i2c_bus);

    let interface = I2CDisplayInterface::new(i2c_dev);
    let mut display = Ssd1306Async::new(interface, DisplaySize128x64, DisplayRotation::Rotate180)
        .into_buffered_graphics_mode();

    let _ = display
        .init_with_addr_mode(ssd1306::command::AddrMode::Horizontal)
        .await;
    let _ = display.clear(BinaryColor::Off);
    let _ = draw_welcome(&mut display);
    if !crate::SOUNDBANK_READY.load(core::sync::atomic::Ordering::Acquire) {
        let progress = soundbank_load_percentage();
        let _ = draw_loading_percentage(&mut display, progress);
    }
    let _ = display.flush().await;

    Timer::after(Duration::from_millis(1000)).await;

    let mut filesystem: WeirdoFileSystem<SharedFlash> = WeirdoFileSystem::new(
        storage,
        crate::soundbank_layout::SOUNDBANK_OFFSET,
        crate::soundbank_layout::SOUNDBANK_SIZE,
    );

    let mut buf = vec![0u8; 256];

    let len = filesystem
        .read_key_value(
            crate::soundbank_layout::SOUNDBANK_SETTINGS_KEY,
            buf.as_mut_slice(),
        )
        .expect("failed to read soundbank settings") as usize;
    let sound_bank: SoundBank =
        postcard::from_bytes(&buf[..len]).expect("invalid soundbank settings");
    assert!(
        sound_bank.is_valid(),
        "invalid or unsupported soundbank; rebuild and reflash"
    );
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
    let patch_count = (sound_bank.amount_of_patches as usize).min(u8::MAX as usize + 1);

    let mut welcome_visible = true;
    let welcome_deadline = Instant::now() + WELCOME_SCREEN_DURATION;
    let mut gui_menu = create_gui_menu();
    let mut patch_menu = create_patch_menu(&mut filesystem, patch_count);
    let mut menu_state = MenuState {
        gui_open: true,
        ..MenuState::default()
    };
    let mut state = DisplayState::new();
    let mut waveform_bytes = [0u8; WAVEFORM_BYTE_COUNT];
    let mut octave_overlay_deadline = None;
    let mut chord_mode_overlay_deadline = None;
    let mut patch_notice: Option<PatchNotice> = None;
    let mut patch_notice_deadline = None;
    let mut screen = Screen::new();
    let mut display_diff = DisplayDiff::new();
    loop {
        if octave_overlay_deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            octave_overlay_deadline = None;
        }
        if chord_mode_overlay_deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            chord_mode_overlay_deadline = None;
        }
        if patch_notice_deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            patch_notice_deadline = None;
            patch_notice = None;
        }
        let visible_menu = if menu_state.patch_browsing {
            &patch_menu
        } else {
            &gui_menu
        };
        let _ = screen.clear(BinaryColor::Off);
        let soundbank_loading = !crate::SOUNDBANK_READY.load(core::sync::atomic::Ordering::Acquire);
        if soundbank_loading {
            let _ = draw_welcome(&mut screen);
            let _ = draw_loading_percentage(&mut screen, soundbank_load_percentage());
        } else {
            draw_screen(
                &mut screen,
                welcome_visible,
                menu_state.gui_open.then_some(visible_menu),
                &state,
            );
        }

        if let Some(notice) = patch_notice.as_ref() {
            let _ = draw_patch_notice(&mut screen, notice);
        }
        if octave_overlay_deadline.is_some() {
            let _ = draw_octave_overlay(&mut screen, state.keypad_octave_shift);
        }
        if chord_mode_overlay_deadline.is_some() {
            let _ = draw_chord_mode_overlay(&mut screen, state.chord_mode);
        }
        let _ = display_diff.draw(&screen, &mut display);
        let display_retry_deadline = match display.flush().await {
            Ok(()) => {
                display_diff.mark_flushed(&screen);
                None
            }
            Err(error) => {
                esp_println::println!("display update failed: {:?}", error);
                display_diff.invalidate();
                Some(Instant::now() + Duration::from_millis(100))
            }
        };
        let mut events: [Option<Event>; 50] = core::array::from_fn(|_| None);
        let mut wait_deadline = if soundbank_loading {
            Some(Instant::now() + Duration::from_millis(100))
        } else {
            welcome_visible.then_some(welcome_deadline)
        };
        for deadline in [
            octave_overlay_deadline,
            chord_mode_overlay_deadline,
            patch_notice_deadline,
            display_retry_deadline,
        ]
        .into_iter()
        .flatten()
        {
            if wait_deadline.is_none_or(|current| deadline < current) {
                wait_deadline = Some(deadline);
            }
        }
        if let Some(wait_deadline) = wait_deadline {
            match select(NAVIGATION_SIGNAL.receive(), Timer::at(wait_deadline)).await {
                Either::First(event) => events[0] = Some(event),
                Either::Second(()) => {
                    let now = Instant::now();
                    if now >= welcome_deadline {
                        welcome_visible = false;
                    }
                    if octave_overlay_deadline.is_some_and(|deadline| now >= deadline) {
                        octave_overlay_deadline = None;
                    }
                    if chord_mode_overlay_deadline.is_some_and(|deadline| now >= deadline) {
                        chord_mode_overlay_deadline = None;
                    }
                    if patch_notice_deadline.is_some_and(|deadline| now >= deadline) {
                        patch_notice_deadline = None;
                        patch_notice = None;
                    }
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

        let mut about_selected = false;
        for event in events[..event_count].iter().flatten() {
            // Any encoder activity dismisses the welcome screen without changing the display mode.
            if event.event_identifier == ENCODER_USED_EVENT_IDENTIFIER {
                welcome_visible = false;
                continue;
            }
            match event.event_identifier {
                // Menu button opens or closes the main menu.
                GUI_MENU_BUTTON_EVENT_IDENTIFIER => {
                    menu_state.gui_open = event.value != 0;
                    if menu_state.gui_open {
                        welcome_visible = false;
                        menu_state.patch_browsing = false;
                    } else {
                        gui_menu.select();
                        about_selected = menu_state.gui_selected_index == ABOUT_MENU_OPTION_INDEX;
                    }
                }
                // Rotation scrolls the active patch list or main menu.
                GUI_MENU_ROTATION_EVENT_IDENTIFIER => {
                    if menu_state.gui_open {
                        if menu_state.patch_browsing {
                            if patch_count > 0 {
                                menu_state.patch_selected_index = if event.value == 1 {
                                    if menu_state.patch_selected_index == 0 {
                                        patch_count - 1
                                    } else {
                                        menu_state.patch_selected_index - 1
                                    }
                                } else {
                                    (menu_state.patch_selected_index + 1) % patch_count
                                };
                                let _ =
                                    patch_menu.set_selected_index(menu_state.patch_selected_index);
                            }
                        } else if event.value == 1 {
                            gui_menu.prev();
                            menu_state.gui_selected_index = if menu_state.gui_selected_index == 0 {
                                GUI_MENU_OPTIONS.len() - 1
                            } else {
                                menu_state.gui_selected_index - 1
                            };
                        } else {
                            gui_menu.next();
                            menu_state.gui_selected_index =
                                (menu_state.gui_selected_index + 1) % GUI_MENU_OPTIONS.len();
                        }
                    }
                }
                // A main-menu selection changes screens or starts patch selection.
                GUI_MENU_OPTION_SELECTED_EVENT_IDENTIFIER => {
                    if event.id as usize >= GUI_MENU_OPTIONS.len()
                        || !gui_menu.set_selected_index(event.id as usize)
                    {
                        esp_println::println!("selected menu index {} is out of range", event.id);
                    } else {
                        menu_state.gui_selected_index = event.id as usize;
                        about_selected |= menu_state.gui_selected_index == ABOUT_MENU_OPTION_INDEX;
                        match menu_state.gui_selected_index {
                            0 => {
                                state.voice_tuning_page = false;
                                state.setting = Some(DisplaySetting::Voices);
                            }
                            MIX_MENU_OPTION_INDEX => state.setting = Some(DisplaySetting::Mix),
                            INPUT_MIX_MENU_OPTION_INDEX => {
                                state.setting = Some(DisplaySetting::InputMix)
                            }
                            NOISE_GATE_MENU_OPTION_INDEX => {
                                state.setting = Some(DisplaySetting::NoiseGate)
                            }
                            FILTER_MENU_OPTION_INDEX => {
                                state.setting = Some(DisplaySetting::Filter)
                            }
                            LFO1_MENU_OPTION_INDEX | LFO2_MENU_OPTION_INDEX => {
                                let first =
                                    if menu_state.gui_selected_index == LFO1_MENU_OPTION_INDEX {
                                        0
                                    } else {
                                        2
                                    };
                                state.lfo_waveform_samples = [None; 2];
                                state.setting = Some(DisplaySetting::LfoPair { first });
                            }
                            ROUTING_MENU_OPTION_INDEX => {
                                state.setting = Some(DisplaySetting::Routing)
                            }
                            MACHINE_MODE_MENU_OPTION_INDEX => {
                                state.setting = Some(DisplaySetting::MachineMode)
                            }
                            SENSOR_MENU_OPTION_INDEX => {
                                state.setting = Some(DisplaySetting::Sensors)
                            }
                            ENVELOPE_MENU_OPTION_INDEX => {
                                state.setting = Some(DisplaySetting::Envelope)
                            }
                            FLANGER_MENU_OPTION_INDEX => {
                                state.setting = Some(DisplaySetting::Flanger)
                            }
                            BITCRUNCH_MENU_OPTION_INDEX => {
                                state.setting = Some(DisplaySetting::Bitcrunch)
                            }
                            LED_SHOW_MENU_OPTION_INDEX => {
                                state.setting = Some(DisplaySetting::LedShow {
                                    brightness: INITIAL_BRIGHTNESS,
                                    color_index: INITIAL_LED_COLOR_INDEX,
                                    enabled: true,
                                })
                            }
                            MIDI_MENU_OPTION_INDEX => {
                                state.setting = Some(DisplaySetting::Midi {
                                    usb_enabled: crate::USB_MIDI_ENABLED
                                        .load(core::sync::atomic::Ordering::Acquire),
                                    uart_enabled: crate::UART_MIDI_ENABLED
                                        .load(core::sync::atomic::Ordering::Acquire),
                                })
                            }
                            PATCHES_MENU_OPTION_INDEX => {
                                if event.value == u16::MAX || patch_count == 0 {
                                    esp_println::println!(
                                        "synth patch selection unavailable: no patches found"
                                    );
                                    menu_state.patch_browsing = false;
                                } else {
                                    menu_state.patch_selected_index =
                                        (event.value as usize).min(patch_count - 1);
                                    let _ = patch_menu
                                        .set_selected_index(menu_state.patch_selected_index);
                                    menu_state.patch_browsing = true;
                                }
                                menu_state.gui_open = true;
                                state.setting = Some(DisplaySetting::Controls);
                            }
                            ABOUT_MENU_OPTION_INDEX => {}
                            _ => state.setting = Some(DisplaySetting::Controls),
                        }
                    }
                }
                ROUTING_CHANGED_EVENT_IDENTIFIER => {
                    if let Some(value) = state.routing_values.get_mut(event.id as usize) {
                        *value = Some(event.value);
                    } else {
                        esp_println::println!("unknown routing parameter index {}", event.id);
                    }
                }
                MACHINE_MODE_CHANGED_EVENT_IDENTIFIER => match event.id {
                    0 => match event.value {
                        1 => state.machine_mode = Some(SynthMode::Mono),
                        2 => state.machine_mode = Some(SynthMode::BiPoly),
                        4 => state.machine_mode = Some(SynthMode::QuadPoly),
                        8 => state.machine_mode = Some(SynthMode::OctoPoly),
                        _ => esp_println::println!("unknown machine mode {}", event.value),
                    },
                    1 => state.fm_enabled = event.value != 0,
                    _ => esp_println::println!("unknown machine mode event {}", event.id),
                },
                SURROUND_CHANGED_EVENT_IDENTIFIER => match event.id {
                    0 => state.surround_enabled = event.value != 0,
                    1 if (1..=7).contains(&event.value) => {
                        state.surround_depth = event.value as u8;
                    }
                    _ => esp_println::println!(
                        "invalid surround display event {}: {}",
                        event.id,
                        event.value
                    ),
                },
                LFO_CHANGED_EVENT_IDENTIFIER => match event.id {
                    0 | 2 | 4 | 6 if event.value < 500 => {
                        let index = (event.id / 2) as usize;
                        let waveform = event.value;
                        state.lfo_waveforms[index] = Some(waveform);
                        if let Some(DisplaySetting::LfoPair { first }) = &state.setting {
                            if index >= *first && index < *first + 2 {
                                state.lfo_waveform_samples[index - *first] = read_waveform_samples(
                                    &mut filesystem,
                                    waveform,
                                    &mut waveform_bytes,
                                );
                            }
                        }
                    }
                    1 | 3 | 5 | 7 => state.lfo_times[(event.id / 2) as usize] = Some(event.value),
                    _ => esp_println::println!(
                        "invalid LFO display event {}: {}",
                        event.id,
                        event.value
                    ),
                },
                // LED-show and MIDI events update settings displayed on their respective screens.
                LED_SHOW_CHANGED_EVENT_IDENTIFIER => {
                    if let Some(DisplaySetting::LedShow {
                        brightness,
                        color_index,
                        enabled,
                    }) = state.setting.as_mut()
                    {
                        match event.id {
                            0 => *brightness = event.value.min(u8::MAX as u16) as u8,
                            1 => {
                                *color_index =
                                    (event.value as u8).min(LED_COLOR_NAMES.len() as u8 - 1)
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
                    }) = state.setting.as_mut()
                    {
                        match event.id {
                            0 => *usb_enabled = event.value != 0,
                            1 => *uart_enabled = event.value != 0,
                            _ => esp_println::println!("unknown MIDI transport index {}", event.id),
                        }
                    }
                }
                SENSOR_SETTINGS_CHANGED_EVENT_IDENTIFIER => match event.id {
                    SENSOR_TOUCH_STATE_EVENT => state.touch_sensor_enabled = event.value != 0,
                    SENSOR_TILT_STATE_EVENT => state.tilt_sensor_enabled = event.value != 0,
                    SENSOR_ROUTE_EVENT => {
                        state.tilt_route = match event.value {
                            0 => TiltRoute::Off,
                            1 => TiltRoute::XFilter,
                            2 => TiltRoute::YFilter,
                            3 => TiltRoute::XPitch,
                            4 => TiltRoute::YPitch,
                            _ => {
                                esp_println::println!("unknown tilt route {}", event.value);
                                continue;
                            }
                        }
                    }
                    SENSOR_CHORD_MODE_EVENT if event.value <= u8::MAX as u16 => {
                        state.touch_chord_mode = ChordMode::from_touch_button(event.value as u8);
                    }
                    SENSOR_TILT_X_EVENT | SENSOR_TILT_Y_EVENT if event.value <= 127 => {
                        state.tilt_readings[usize::from(event.id - SENSOR_TILT_X_EVENT)] =
                            Some(event.value as u8);
                    }
                    SENSOR_TILT_UNAVAILABLE_EVENT => state.tilt_readings = [None; 2],
                    _ => esp_println::println!("unknown sensor setting index {}", event.id),
                },
                // Voice and mix events refresh the parameter summaries shown on those screens.
                VOICE_PAGE_CHANGED_EVENT_IDENTIFIER => {
                    state.voice_tuning_page = event.value != 0;
                }
                VOICE_TUNING_CHANGED_EVENT_IDENTIFIER => {
                    match crate::voice_selection::decode_parameter_event(event.id) {
                        Some((group, parameter @ 0..=1)) => {
                            state.voice_parameters.selected = match group {
                                VoiceGroup::All => None,
                                _ => Some(group),
                            };
                            let Some(value) = crate::voice_selection::decode_tuning(event.value)
                            else {
                                esp_println::println!("invalid voice tuning value {}", event.value);
                                continue;
                            };
                            if parameter == 0 {
                                state.voice_parameters.detune = Some(value);
                            } else {
                                state.voice_parameters.freq_detune = Some(value);
                            }
                        }
                        _ => esp_println::println!("unknown voice tuning index {}", event.id),
                    }
                }
                VOICE_PARAMETERS_CHANGED_EVENT_IDENTIFIER => {
                    let value = event.value.min(u8::MAX as u16) as u8;
                    let (group, parameter) =
                        match crate::voice_selection::decode_parameter_event(event.id) {
                            Some(event) => event,
                            None => {
                                esp_println::println!("unknown voice parameter index {}", event.id);
                                continue;
                            }
                        };
                    state.voice_parameters.selected = match group {
                        VoiceGroup::All => None,
                        _ => Some(group),
                    };
                    match parameter {
                        0 => {
                            state.voice_parameters.waveform = Some(event.value);
                            state.voice_waveform_samples = read_waveform_samples(
                                &mut filesystem,
                                event.value,
                                &mut waveform_bytes,
                            );
                        }
                        1 => state.voice_parameters.glide_time = Some(value),
                        2 => state.voice_parameters.noise = Some(value),
                        3 => state.voice_parameters.gain = Some(value),
                        _ => unreachable!(),
                    }
                }
                MIX_CHANGED_EVENT_IDENTIFIER => match event.id {
                    1 => state.mix_parameters.digital_gain = Some(event.value),
                    2 if (u16::from(INITIAL_DAC_VOLUME)..=u16::from(u8::MAX))
                        .contains(&event.value) =>
                    {
                        state.dac_volume = event.value as u8;
                    }
                    3 => {
                        state.mix_parameters.pan = Some((event.value as i16 as i8).clamp(-100, 100))
                    }
                    _ => esp_println::println!("unknown mix parameter index {}", event.id),
                },
                INPUT_MIX_CHANGED_EVENT_IDENTIFIER => {
                    state.input_mix_parameters.update(event.id, event.value);
                }
                NOISE_GATE_CHANGED_EVENT_IDENTIFIER => {
                    state.noise_gate_config = Some(event.value);
                }
                // Waveform events carry samples; draw them inline on the voice screen or as a preview.
                WAVEFORM_CHANGED_EVENT_IDENTIFIER => {
                    if let Some(samples) =
                        read_waveform_samples(&mut filesystem, event.value, &mut waveform_bytes)
                    {
                        if matches!(state.setting, Some(DisplaySetting::Voices)) {
                            state.voice_waveform_samples = Some(samples);
                        } else {
                            let name = waveform_names
                                .as_ref()
                                .and_then(|names| names.get(event.value as usize))
                                .cloned()
                                .unwrap_or_else(|| format!("Wave {}", event.id));
                            state.setting = Some(DisplaySetting::Waveform {
                                name,
                                samples: Box::new(samples),
                            });
                        }
                    }
                }
                PATCH_DISPLAY_EVENT_IDENTIFIER => {
                    let Ok(update) = PATCH_DISPLAY_CHANNEL.try_receive() else {
                        esp_println::println!("patch display update missing");
                        continue;
                    };
                    let name = update.local.then(|| update.patch.name.clone());
                    state.load_patch(update.patch);
                    state.voice_waveform_samples =
                        state.voice_parameters.waveform.and_then(|index| {
                            read_waveform_samples(&mut filesystem, index, &mut waveform_bytes)
                        });
                    if let Some(name) = name {
                        welcome_visible = false;
                        menu_state.patch_browsing = false;
                        patch_notice = Some(PatchNotice {
                            name,
                            patch_index: update.program,
                            action: PatchNoticeAction::Loaded,
                        });
                        patch_notice_deadline = Some(Instant::now() + PATCH_NOTICE_DURATION);
                        state.setting = Some(DisplaySetting::Controls);
                    }
                }
                PATCH_SAVE_STARTED_EVENT_IDENTIFIER => {
                    menu_state.patch_browsing = false;
                    let name = read_patch_name(&mut filesystem, event.id)
                        .unwrap_or_else(|| format!("Patch {}", event.id as u16 + 1));
                    patch_notice = Some(PatchNotice {
                        name,
                        patch_index: event.id,
                        action: PatchNoticeAction::Saving,
                    });
                    patch_notice_deadline = Some(Instant::now() + PATCH_NOTICE_DURATION);
                    state.setting = Some(DisplaySetting::Controls);
                }
                PATCH_SAVE_EVENT_IDENTIFIER => {
                    menu_state.patch_browsing = false;
                    let name = read_patch_name(&mut filesystem, event.id)
                        .unwrap_or_else(|| format!("Patch {}", event.id as u16 + 1));
                    patch_notice = Some(PatchNotice {
                        name,
                        patch_index: event.id,
                        action: if event.value != 0 {
                            PatchNoticeAction::Saved
                        } else {
                            PatchNoticeAction::SaveFailed
                        },
                    });
                    patch_notice_deadline = Some(Instant::now() + PATCH_NOTICE_DURATION);
                    state.setting = Some(DisplaySetting::Controls);
                }
                LAUNCHER_ERROR_EVENT_IDENTIFIER => {
                    patch_notice = Some(PatchNotice {
                        name: String::new(),
                        patch_index: 0,
                        action: PatchNoticeAction::LauncherFailed,
                    });
                    patch_notice_deadline = Some(Instant::now() + PATCH_NOTICE_DURATION);
                }
                // Global controls keep their own display values; chord and octave events are overlays.
                VOLUME_CHANGED_EVENT_IDENTIFIER => {
                    state.volume = event.value.min(127) as u8;
                    if !matches!(state.setting, Some(DisplaySetting::Mix)) {
                        state.setting = Some(DisplaySetting::Controls);
                    }
                }
                CUTOFF_CHANGED_EVENT_IDENTIFIER => {
                    state.cutoff = event.value.min(127) as u8;
                    state.setting = Some(DisplaySetting::Controls);
                }
                KEYPAD_OCTAVE_CHANGED_EVENT_IDENTIFIER => {
                    state.keypad_octave_shift = event.value as u8 as i8;
                    octave_overlay_deadline = Some(Instant::now() + OCTAVE_OVERLAY_DURATION);
                }
                CHORD_CHANGED_EVENT_IDENTIFIER => {
                    state.chord_mode = match event.id {
                        0 => ChordMode::Major,
                        1 => ChordMode::Minor,
                        2 => ChordMode::Diminished,
                        3 => ChordMode::Augmented,
                        4 => ChordMode::Sus2,
                        5 => ChordMode::Sus4,
                        6 => ChordMode::Maj7,
                        7 => ChordMode::Min7,
                        _ => ChordMode::None,
                    };
                    chord_mode_overlay_deadline =
                        Some(Instant::now() + CHORD_MODE_OVERLAY_DURATION);
                }
                // Envelope mode toggles the screen; IDs 0-3 update attack, decay, sustain, release.
                ENVELOPE_CHANGED_EVENT_IDENTIFIER => {
                    if event.id == ENVELOPE_MODE_EVENT_ID {
                        state.envelope_edit_mode = event.value != 0;
                        state.setting = if state.envelope_edit_mode {
                            Some(DisplaySetting::Envelope)
                        } else {
                            None
                        };
                    } else if event.id == ENVELOPE_SHAPE_EVENT_ID {
                        if let Some(mode) = EnvelopeMode::from_value(event.value) {
                            state.envelope_shape = mode;
                        } else {
                            esp_println::println!("unknown envelope shape {}", event.value);
                        }
                    } else if let Some((group, parameter)) =
                        crate::voice_selection::decode_parameter_event(event.id)
                    {
                        state.envelope_selected = match group {
                            VoiceGroup::All => None,
                            _ => Some(group),
                        };
                        state.envelope_values[usize::from(parameter)] =
                            event.value.min(if parameter == 2 { 100 } else { 127 }) as u8;
                        if state.envelope_edit_mode {
                            state.setting = Some(DisplaySetting::Envelope);
                        }
                    } else {
                        esp_println::println!("unknown envelope parameter index {}", event.id);
                    }
                }
                // Filter mode toggles the screen; IDs 0-5 update enable, cutoff, resonance, kind, slope, source.
                FILTER_CHANGED_EVENT_IDENTIFIER => match event.id {
                    FILTER_MODE_EVENT_ID => {
                        state.filter_active = event.value != 0;
                        state.setting = if state.filter_active {
                            Some(DisplaySetting::Filter)
                        } else {
                            None
                        };
                    }
                    0 => {
                        state.filter_parameters.enabled = Some(event.value != 0);
                        match state.filter_parameters.source {
                            Some(false) => {
                                state.filter_parameters.internal_enabled = Some(event.value != 0)
                            }
                            Some(true) => {
                                state.filter_parameters.external_enabled = Some(event.value != 0)
                            }
                            None => {}
                        }
                        if state.filter_active {
                            state.setting = Some(DisplaySetting::Filter);
                        }
                    }
                    1 => {
                        state.filter_parameters.cutoff = Some(event.value);
                        if state.filter_active {
                            state.setting = Some(DisplaySetting::Filter);
                        }
                    }
                    2 => {
                        state.filter_parameters.resonance = Some(event.value);
                        if state.filter_active {
                            state.setting = Some(DisplaySetting::Filter);
                        }
                    }
                    3 => {
                        state.filter_parameters.kind = Some(event.value.min(5) as u8);
                        if state.filter_active {
                            state.setting = Some(DisplaySetting::Filter);
                        }
                    }
                    4 => {
                        state.filter_parameters.slope = Some(event.value.min(1) as u8);
                        if state.filter_active {
                            state.setting = Some(DisplaySetting::Filter);
                        }
                    }
                    5 => {
                        state.filter_parameters.source = Some(event.value != 0);
                        if state.filter_active {
                            state.setting = Some(DisplaySetting::Filter);
                        }
                    }
                    6 => state.filter_parameters.internal_enabled = Some(event.value != 0),
                    8 => state.filter_parameters.external_enabled = Some(event.value != 0),
                    _ => {}
                },
                // Overdrive mode toggles the screen; IDs 0-2 update enable, kind, and threshold.
                OVERDRIVE_CHANGED_EVENT_IDENTIFIER => match event.id {
                    OVERDRIVE_MODE_EVENT_ID => {
                        state.overdrive_active = event.value != 0;
                        state.setting = if state.overdrive_active {
                            Some(DisplaySetting::Overdrive)
                        } else {
                            None
                        };
                    }
                    0 => {
                        state.overdrive_enabled = Some(event.value != 0);
                        if state.overdrive_active {
                            state.setting = Some(DisplaySetting::Overdrive);
                        }
                    }
                    1 => {
                        state.overdrive_kind = Some(event.value.min(2) as u8);
                        if state.overdrive_active {
                            state.setting = Some(DisplaySetting::Overdrive);
                        }
                    }
                    2 => {
                        state.overdrive_threshold = Some(event.value);
                        if state.overdrive_active {
                            state.setting = Some(DisplaySetting::Overdrive);
                        }
                    }
                    _ => {}
                },
                // Delay mode toggles the screen; IDs 0-3 update enable, time, mix, and feedback.
                DELAY_CHANGED_EVENT_IDENTIFIER => match event.id {
                    DELAY_MODE_EVENT_ID => {
                        state.delay_edit_mode = event.value != 0;
                        state.setting = if state.delay_edit_mode {
                            Some(DisplaySetting::Delay)
                        } else {
                            None
                        };
                    }
                    0 => {
                        state.delay_enabled = Some(event.value != 0);
                        if state.delay_edit_mode {
                            state.setting = Some(DisplaySetting::Delay);
                        }
                    }
                    1 => {
                        state.delay_time_ms = Some(event.value);
                        if state.delay_edit_mode {
                            state.setting = Some(DisplaySetting::Delay);
                        }
                    }
                    2 => {
                        state.delay_mix_percentage = Some(event.value.min(100) as u8);
                        if state.delay_edit_mode {
                            state.setting = Some(DisplaySetting::Delay);
                        }
                    }
                    3 => {
                        state.delay_feedback_percentage = Some(event.value.min(100) as u8);
                        if state.delay_edit_mode {
                            state.setting = Some(DisplaySetting::Delay);
                        }
                    }
                    _ => {}
                },
                // Flanger mode toggles the screen; IDs 0-4 update enable, delay, depth, rate, and mix.
                FLANGER_CHANGED_EVENT_IDENTIFIER => match event.id {
                    FLANGER_MODE_EVENT_ID => {
                        state.flanger_active = event.value != 0;
                        state.setting = if state.flanger_active {
                            Some(DisplaySetting::Flanger)
                        } else {
                            None
                        };
                    }
                    0 => {
                        state.flanger_enabled = Some(event.value != 0);
                        if state.flanger_active {
                            state.setting = Some(DisplaySetting::Flanger);
                        }
                    }
                    1 => {
                        state.flanger_base_delay_ms = Some(event.value);
                        if state.flanger_active {
                            state.setting = Some(DisplaySetting::Flanger);
                        }
                    }
                    2 => {
                        state.flanger_depth_ms = Some(event.value);
                        if state.flanger_active {
                            state.setting = Some(DisplaySetting::Flanger);
                        }
                    }
                    3 => {
                        state.flanger_rate_hz = Some(event.value);
                        if state.flanger_active {
                            state.setting = Some(DisplaySetting::Flanger);
                        }
                    }
                    4 => {
                        state.flanger_mix_percentage = Some(event.value.min(100) as u8);
                        if state.flanger_active {
                            state.setting = Some(DisplaySetting::Flanger);
                        }
                    }
                    _ => {}
                },
                // Bitcrunch mode shows its screen; IDs 0-2 update enabled and parameters.
                BITCRUNCH_CHANGED_EVENT_IDENTIFIER => match event.id {
                    BITCRUNCH_MODE_EVENT_ID => {
                        state.bitcrunch_active = event.value != 0;
                        state.setting = if state.bitcrunch_active {
                            Some(DisplaySetting::Bitcrunch)
                        } else {
                            None
                        };
                    }
                    0 => {
                        state.bitcrunch_enabled = Some(event.value != 0);
                        if state.bitcrunch_active {
                            state.setting = Some(DisplaySetting::Bitcrunch);
                        }
                    }
                    1 => {
                        state.bitcrunch_quantize_step = Some(event.value);
                        if state.bitcrunch_active {
                            state.setting = Some(DisplaySetting::Bitcrunch);
                        }
                    }
                    2 => {
                        state.bitcrunch_sample_hold_interval =
                            Some(event.value.min(u8::MAX as u16) as u8);
                        if state.bitcrunch_active {
                            state.setting = Some(DisplaySetting::Bitcrunch);
                        }
                    }
                    _ => {}
                },
                // FM mode toggles the screen; IDs 0-3 update carrier, modulator, ratio, and depth.
                FM_CHANGED_EVENT_IDENTIFIER => match event.id {
                    FM_WAVEFORM_SELECTION_EVENT_ID => {
                        state.voice_parameters.fm_selection = match event.value {
                            0 => crate::voice_selection::FmWaveformSelection::Carrier,
                            1 => crate::voice_selection::FmWaveformSelection::Modulator,
                            _ => {
                                esp_println::println!(
                                    "invalid FM waveform selection {}",
                                    event.value
                                );
                                continue;
                            }
                        };
                    }
                    FM_MODE_EVENT_ID => {
                        state.fm_edit_mode = event.value != 0;
                        state.setting = if state.fm_edit_mode {
                            Some(DisplaySetting::Fm)
                        } else {
                            None
                        };
                    }
                    0 => {
                        state.fm_carrier_waveform = Some(event.value);
                        if state.fm_edit_mode {
                            state.setting = Some(DisplaySetting::Fm);
                        }
                    }
                    1 => {
                        state.fm_modulator_waveform = Some(event.value);
                        if state.fm_edit_mode {
                            state.setting = Some(DisplaySetting::Fm);
                        }
                    }
                    2 => {
                        state.fm_ratio = Some(event.value.min(u8::MAX as u16) as u8);
                        if state.fm_edit_mode {
                            state.setting = Some(DisplaySetting::Fm);
                        }
                    }
                    3 => {
                        state.fm_depth_hz = Some(event.value);
                        if state.fm_edit_mode {
                            state.setting = Some(DisplaySetting::Fm);
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
            state.apply_event_to_patch(event);
        }
        if about_selected {
            let mac = esp_hal::efuse::base_mac_address();
            let mac_bytes: &[u8; 6] = mac
                .as_bytes()
                .try_into()
                .expect("ESP32 base MAC address has six bytes");
            state.setting = Some(DisplaySetting::About(About::new(
                crate::about_display::about_text(mac_bytes, VERSION),
                NO_MENU_EVENT.clone(),
            )));
        }
    }
}
