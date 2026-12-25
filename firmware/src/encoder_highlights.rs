use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use little_weirdo::synth::patch::{Patch, SoundSource};
use smart_leds::RGB8;

// Encoder LEDs are ordered right-to-left in the LED chain.
pub(crate) const ENCODER_LED_IDS: [u8; 4] = [30, 29, 28, 27];

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum GuiMenuOption {
    Voices,
    Filter,
    Envelope,
    Mix,
    Distortion,
    Delay,
    Flanger,
    Bitcrunch,
    Routing,
    Lfo1,
    Lfo2,
    LedShow,
    About,
    MachineMode,
    Midi,
    Patches,
    Sensors,
    InputMix,
    NoiseGate,
    Launcher,
}

pub const LED_COLOR_NAMES: [&str; 22] = [
    "Red",
    "Coral",
    "Orange",
    "Gold",
    "Yellow",
    "Lime",
    "Green",
    "Mint",
    "Teal",
    "Turquoise",
    "Cyan",
    "Sky blue",
    "Blue",
    "Indigo",
    "Purple",
    "Lavender",
    "Magenta",
    "Pink",
    "Rose",
    "Crimson",
    "White",
    "Warm white",
];

const LED_COLORS: [RGB8; LED_COLOR_NAMES.len()] = [
    RGB8::new(255, 0, 0),
    RGB8::new(255, 127, 80),
    RGB8::new(255, 96, 0),
    RGB8::new(255, 190, 0),
    RGB8::new(255, 220, 0),
    RGB8::new(128, 255, 0),
    RGB8::new(0, 200, 0),
    RGB8::new(152, 255, 152),
    RGB8::new(0, 128, 128),
    RGB8::new(0, 200, 170),
    RGB8::new(0, 255, 220),
    RGB8::new(80, 190, 255),
    RGB8::new(0, 0, 255),
    RGB8::new(75, 0, 130),
    RGB8::new(128, 0, 255),
    RGB8::new(181, 126, 220),
    RGB8::new(255, 0, 255),
    RGB8::new(255, 20, 147),
    RGB8::new(255, 105, 180),
    RGB8::new(220, 20, 60),
    RGB8::new(255, 255, 255),
    RGB8::new(255, 244, 214),
];

pub(crate) fn led_color(index: u8) -> RGB8 {
    LED_COLORS[usize::from(index)]
}

#[derive(Clone, Copy)]
pub(crate) enum EncoderMode {
    MainMenu,
    PatchBrowser,
    Menu { option: GuiMenuOption, tuning: bool },
    FmMachineMode,
    FmVoiceMain,
    FmVoiceTuning,
    SampleVoices,
}

impl EncoderMode {
    pub(crate) fn for_voice(tuning: bool, fm_enabled: bool, sample_source: bool) -> Self {
        if sample_source {
            Self::SampleVoices
        } else {
            Self::Menu {
                option: GuiMenuOption::Voices,
                tuning,
            }
            .with_fm(fm_enabled)
        }
    }

    pub(crate) fn with_fm(self, enabled: bool) -> Self {
        match (self, enabled) {
            (
                Self::Menu {
                    option: GuiMenuOption::MachineMode,
                    ..
                },
                true,
            ) => Self::FmMachineMode,
            (
                Self::Menu {
                    option: GuiMenuOption::Voices,
                    tuning: false,
                },
                true,
            ) => Self::FmVoiceMain,
            (
                Self::Menu {
                    option: GuiMenuOption::Voices,
                    tuning: true,
                },
                true,
            ) => Self::FmVoiceTuning,
            (Self::FmMachineMode, false) => Self::Menu {
                option: GuiMenuOption::MachineMode,
                tuning: false,
            },
            (Self::FmVoiceMain, false) => Self::Menu {
                option: GuiMenuOption::Voices,
                tuning: false,
            },
            (Self::FmVoiceTuning, false) => Self::Menu {
                option: GuiMenuOption::Voices,
                tuning: true,
            },
            _ => self,
        }
    }

    pub(crate) fn is_active(self, encoder: u8) -> bool {
        active_encoders(self)
            .get(usize::from(encoder))
            .copied()
            .unwrap_or(false)
    }
}

fn active_encoders(mode: EncoderMode) -> [bool; 4] {
    match mode {
        EncoderMode::MainMenu => [true; 4],
        EncoderMode::PatchBrowser => [false, false, false, true],
        EncoderMode::SampleVoices => [false; 4],
        EncoderMode::FmMachineMode => [false, true, false, false],
        EncoderMode::FmVoiceMain | EncoderMode::FmVoiceTuning => [true; 4],
        EncoderMode::Menu { option, tuning } => match option {
            GuiMenuOption::Voices if tuning => [true, true, false, false],
            GuiMenuOption::Voices
            | GuiMenuOption::Filter
            | GuiMenuOption::Envelope
            | GuiMenuOption::Mix
            | GuiMenuOption::Flanger
            | GuiMenuOption::Routing
            | GuiMenuOption::Lfo1
            | GuiMenuOption::Lfo2 => [true; 4],
            GuiMenuOption::Distortion
            | GuiMenuOption::Bitcrunch
            | GuiMenuOption::LedShow
            | GuiMenuOption::MachineMode
            | GuiMenuOption::Sensors => [true, true, false, false],
            GuiMenuOption::Delay => [true, true, true, false],
            GuiMenuOption::NoiseGate => [true, false, false, false],
            GuiMenuOption::InputMix => [true, true, true, INPUT_MICROPHONE.load(Ordering::Acquire)],
            GuiMenuOption::About | GuiMenuOption::Midi | GuiMenuOption::Patches
            | GuiMenuOption::Launcher => [false; 4],
        },
    }
}

pub(crate) fn encoder_colors(index: u8, mode: EncoderMode) -> [RGB8; 4] {
    let active_color = led_color(index);
    let inactive_color = RGB8::new(160, 0, 0);
    active_encoders(mode).map(|active| if active { active_color } else { inactive_color })
}

pub(crate) fn encoder_led_updates(index: u8, mode: EncoderMode) -> [(u8, RGB8); 4] {
    let colors = encoder_colors(index, mode);
    core::array::from_fn(|encoder| (ENCODER_LED_IDS[encoder], colors[encoder]))
}

#[derive(Clone, Copy)]
#[repr(u8)]
pub(crate) enum EffectSwitch {
    Filter,
    Distortion,
    Delay,
    Flanger,
    Bitcrunch,
}

pub(crate) struct EffectSwitchStates([AtomicU8; 5]);

impl EffectSwitchStates {
    pub(crate) const fn new() -> Self {
        Self([const { AtomicU8::new(0) }; 5])
    }

    pub(crate) fn set(&self, effect: EffectSwitch, enabled: bool) {
        self.0[effect as usize].store(if enabled { 2 } else { 1 }, Ordering::Release);
    }

    pub(crate) fn get(&self, effect: EffectSwitch) -> Option<bool> {
        match self.0[effect as usize].load(Ordering::Acquire) {
            0 => None,
            1 => Some(false),
            2 => Some(true),
            _ => unreachable!("invalid effect switch state"),
        }
    }
}

    pub(crate) static EFFECT_SWITCH_STATES: EffectSwitchStates = EffectSwitchStates::new();
    pub(crate) static EFFECT_SWITCH_CHANGED: Signal<CriticalSectionRawMutex, ()> = Signal::new();
    pub(crate) static FM_ENABLED: AtomicBool = AtomicBool::new(false);
    static INPUT_MICROPHONE: AtomicBool = AtomicBool::new(true);
    pub(crate) static SAMPLE_SOURCE_ACTIVE: AtomicBool = AtomicBool::new(false);
    static SWITCH_REVISIONS: [AtomicU32; 6] = [const { AtomicU32::new(0) }; 6];

    pub(crate) fn update_input_microphone(microphone: bool) {
        if INPUT_MICROPHONE.swap(microphone, Ordering::AcqRel) != microphone {
            EFFECT_SWITCH_CHANGED.signal(());
        }
    }

    pub(crate) fn update_sample_source(source: SoundSource) {
        SAMPLE_SOURCE_ACTIVE.store(matches!(source, SoundSource::Samples(_)), Ordering::Release);
        EFFECT_SWITCH_CHANGED.signal(());
    }

    pub(crate) fn update_fm_enabled(enabled: bool) {
        critical_section::with(|_| {
            SWITCH_REVISIONS[5].fetch_add(1, Ordering::Relaxed);
            FM_ENABLED.store(enabled, Ordering::Release);
            EFFECT_SWITCH_CHANGED.signal(());
        });
    }

    pub(crate) fn update_effect_switch(effect: EffectSwitch, enabled: bool) {
        critical_section::with(|_| {
            SWITCH_REVISIONS[effect as usize].fetch_add(1, Ordering::Relaxed);
            EFFECT_SWITCH_STATES.set(effect, enabled);
            EFFECT_SWITCH_CHANGED.signal(());
        });
    }

    pub(crate) fn reserve_patch_switch_revisions() -> [u32; 6] {
        critical_section::with(|_| {
            core::array::from_fn(|index| {
                SWITCH_REVISIONS[index]
                    .fetch_add(1, Ordering::Relaxed)
                    .wrapping_add(1)
            })
        })
    }

    pub(crate) fn apply_patch_switches(patch: &Patch, revisions: [u32; 6]) {
        let (internal_filter, external_filter) = patch.filter_configs();
        let effects = [
            (
                EffectSwitch::Filter,
                if patch.external_filter {
                    external_filter.enabled
                } else {
                    internal_filter.enabled
                },
            ),
            (EffectSwitch::Distortion, patch.overdrive_config.enabled),
            (EffectSwitch::Delay, patch.delay_config.enabled),
            (EffectSwitch::Flanger, patch.flanger_config.enabled),
            (EffectSwitch::Bitcrunch, patch.bitcrunch_config.enabled),
        ];
        critical_section::with(|_| {
            let mut changed = false;
            for (effect, enabled) in effects {
                let index = effect as usize;
                if SWITCH_REVISIONS[index].load(Ordering::Relaxed) == revisions[index] {
                    EFFECT_SWITCH_STATES.set(effect, enabled);
                    changed = true;
                }
            }
            if SWITCH_REVISIONS[5].load(Ordering::Relaxed) == revisions[5] {
                FM_ENABLED.store(patch.fm_config.enabled, Ordering::Release);
                changed = true;
            }
            if changed {
                EFFECT_SWITCH_CHANGED.signal(());
            }
        });
    }

pub(crate) fn action_keys_active(mode: EncoderMode, group_selection: bool) -> [bool; 2] {
    match mode {
        EncoderMode::MainMenu => [false, false],
        EncoderMode::PatchBrowser => [true, true],
        EncoderMode::SampleVoices => [false; 2],
        EncoderMode::FmMachineMode => [true, true],
        EncoderMode::FmVoiceMain | EncoderMode::FmVoiceTuning => [true, true],
        EncoderMode::Menu { option, .. } => match option {
            GuiMenuOption::Voices => [group_selection, true],
            GuiMenuOption::Envelope => [group_selection, true],
            GuiMenuOption::Filter | GuiMenuOption::Midi | GuiMenuOption::NoiseGate => [true, true],
            GuiMenuOption::InputMix => [INPUT_MICROPHONE.load(Ordering::Acquire), false],
            GuiMenuOption::Distortion
            | GuiMenuOption::Delay
            | GuiMenuOption::Flanger
            | GuiMenuOption::Bitcrunch
            | GuiMenuOption::LedShow => [true, false],
            GuiMenuOption::Sensors | GuiMenuOption::MachineMode => [true, true],
            GuiMenuOption::Mix
            | GuiMenuOption::Routing
            | GuiMenuOption::Lfo1
            | GuiMenuOption::Lfo2
            | GuiMenuOption::About
            | GuiMenuOption::Launcher
            | GuiMenuOption::Patches => [false, false],
        },
    }
}

pub(crate) struct ActionSwitchStates {
    pub(crate) effect: Option<bool>,
    pub(crate) usb: bool,
    pub(crate) uart: bool,
    pub(crate) leds: bool,
    pub(crate) surround: bool,
    pub(crate) fm: bool,
    pub(crate) touch_enabled: bool,
    pub(crate) tilt_enabled: bool,
    pub(crate) noise_gate: [Option<bool>; 2],
}

pub(crate) fn action_key_colors(
    index: u8,
    mode: EncoderMode,
    group_selection: bool,
    switches: &ActionSwitchStates,
) -> [RGB8; 2] {
    let active = action_keys_active(mode, group_selection);
    let switch_colors = match mode {
        EncoderMode::Menu { option, .. } => match option {
            GuiMenuOption::Filter
            | GuiMenuOption::Distortion
            | GuiMenuOption::Delay
            | GuiMenuOption::Flanger
            | GuiMenuOption::Bitcrunch => [Some(switches.effect), None],
            GuiMenuOption::Midi => [Some(Some(switches.usb)), Some(Some(switches.uart))],
            GuiMenuOption::LedShow => [Some(Some(switches.leds)), None],
            GuiMenuOption::MachineMode => [Some(Some(switches.surround)), Some(Some(switches.fm))],
            GuiMenuOption::Sensors => [
                Some(Some(switches.touch_enabled)),
                Some(Some(switches.tilt_enabled)),
            ],
            GuiMenuOption::NoiseGate => switches.noise_gate.map(Some),
            _ => [None, None],
        },
        EncoderMode::FmMachineMode => [Some(Some(switches.surround)), Some(Some(switches.fm))],
        _ => [None, None],
    };
    let mut colors = active.map(|enabled| {
        if enabled {
            led_color(index)
        } else {
            RGB8::new(0, 0, 0)
        }
    });
    for (color, state) in colors.iter_mut().zip(switch_colors) {
        if let Some(state) = state {
            *color = match state {
                Some(true) => RGB8::new(0, 255, 0),
                Some(false) => RGB8::new(255, 0, 0),
                None => RGB8::new(0, 0, 0),
            };
        }
    }
    colors
}

pub(crate) fn effect_for_mode(mode: EncoderMode) -> Option<EffectSwitch> {
    match mode {
        EncoderMode::Menu { option, .. } => match option {
            GuiMenuOption::Filter => Some(EffectSwitch::Filter),
            GuiMenuOption::Distortion => Some(EffectSwitch::Distortion),
            GuiMenuOption::Delay => Some(EffectSwitch::Delay),
            GuiMenuOption::Flanger => Some(EffectSwitch::Flanger),
            GuiMenuOption::Bitcrunch => Some(EffectSwitch::Bitcrunch),
            _ => None,
        },
        _ => None,
    }
}

pub(crate) fn octave_color(index: u8, octave: i8) -> RGB8 {
    let level = match octave {
        -2 => 155,
        -1 => 175,
        0 => 195,
        1 => 215,
        2 => 235,
        3 => 255,
        _ => unreachable!("octave shift must be in range"),
    };
    let selected = led_color(index);
    let candidates = [
        RGB8::new(0, 0, 255),
        RGB8::new(255, 255, 0),
        RGB8::new(255, 0, 255),
        RGB8::new(0, 255, 255),
    ];
    let distance = |candidate: &RGB8| {
        let square = |a: u8, b: u8| i32::from(a).abs_diff(i32::from(b)).pow(2);
        square(candidate.r, selected.r)
            + square(candidate.g, selected.g)
            + square(candidate.b, selected.b)
    };
    let color = candidates.into_iter().max_by_key(distance).unwrap();
    let scale = |channel: u8| (u16::from(channel) * level / 255) as u8;
    RGB8::new(scale(color.r), scale(color.g), scale(color.b))
}

#[cfg(test)]
#[path = "../tests/unit/encoder_highlights_tests.rs"]
mod tests;

