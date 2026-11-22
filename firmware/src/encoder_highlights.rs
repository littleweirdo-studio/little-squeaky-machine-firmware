use core::sync::atomic::{AtomicU8, Ordering};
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
}

impl EncoderMode {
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
            | GuiMenuOption::MachineMode => [true, true, false, false],
            GuiMenuOption::Delay => [true, true, true, false],
            GuiMenuOption::About | GuiMenuOption::Midi | GuiMenuOption::Patches => [false; 4],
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

pub(crate) fn action_keys_active(mode: EncoderMode, group_selection: bool) -> [bool; 2] {
    match mode {
        EncoderMode::MainMenu => [false, false],
        EncoderMode::PatchBrowser => [true, true],
        EncoderMode::Menu { option, .. } => match option {
            GuiMenuOption::Voices => [group_selection, true],
            GuiMenuOption::Envelope => [group_selection, false],
            GuiMenuOption::Filter | GuiMenuOption::Midi => [true, true],
            GuiMenuOption::Distortion
            | GuiMenuOption::Delay
            | GuiMenuOption::Flanger
            | GuiMenuOption::Bitcrunch
            | GuiMenuOption::LedShow
            | GuiMenuOption::MachineMode => [true, false],
            GuiMenuOption::Mix
            | GuiMenuOption::Routing
            | GuiMenuOption::Lfo1
            | GuiMenuOption::Lfo2
            | GuiMenuOption::About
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
            GuiMenuOption::MachineMode => [Some(Some(switches.surround)), None],
            _ => [None, None],
        },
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
mod tests {
    use super::*;

    #[test]
    fn selected_menus_highlight_their_assigned_encoders() {
        use GuiMenuOption::*;
        for (option, expected) in [
            (Voices, [true, true, true, true]),
            (Filter, [true, true, true, true]),
            (Envelope, [true, true, true, true]),
            (Mix, [true, true, true, true]),
            (Distortion, [true, true, false, false]),
            (Delay, [true, true, true, false]),
            (Flanger, [true, true, true, true]),
            (Bitcrunch, [true, true, false, false]),
            (Routing, [true, true, true, true]),
            (Lfo1, [true, true, true, true]),
            (Lfo2, [true, true, true, true]),
            (LedShow, [true, true, false, false]),
            (About, [false, false, false, false]),
            (MachineMode, [true, true, false, false]),
            (Midi, [false, false, false, false]),
            (Patches, [false, false, false, false]),
        ] {
            let mode = EncoderMode::Menu {
                option,
                tuning: false,
            };
            assert_eq!(active_encoders(mode), expected);
            let actual_colors = encoder_colors(17, mode);
            for encoder in 0..4 {
                assert_eq!(mode.is_active(encoder), expected[usize::from(encoder)]);
                assert_eq!(
                    actual_colors[usize::from(encoder)],
                    if expected[usize::from(encoder)] {
                        led_color(17)
                    } else {
                        RGB8::new(160, 0, 0)
                    }
                );
            }
        }
        assert_eq!(
            active_encoders(EncoderMode::Menu {
                option: Voices,
                tuning: true
            }),
            [true, true, false, false]
        );
        assert_eq!(active_encoders(EncoderMode::MainMenu), [true; 4]);
        assert_eq!(
            active_encoders(EncoderMode::PatchBrowser),
            [false, false, false, true]
        );
    }

    #[test]
    fn encoder_colors_track_menu_and_selected_palette_color() {
        for index in 0..LED_COLORS.len() {
            let active = led_color(index as u8);
            let colors = encoder_colors(index as u8, EncoderMode::PatchBrowser);
            assert_eq!(
                colors,
                [
                    RGB8::new(160, 0, 0),
                    RGB8::new(160, 0, 0),
                    RGB8::new(160, 0, 0),
                    active
                ]
            );
            assert_eq!(
                encoder_colors(index as u8, EncoderMode::MainMenu),
                [active; 4]
            );
        }
    }

    #[test]
    fn midi_and_about_have_no_active_encoders() {
        for option in [GuiMenuOption::Midi, GuiMenuOption::About] {
            let mode = EncoderMode::Menu {
                option,
                tuning: false,
            };
            for encoder in 0..4 {
                assert!(!mode.is_active(encoder));
            }
        }
        let mode = EncoderMode::Menu {
            option: GuiMenuOption::MachineMode,
            tuning: false,
        };
        assert!(mode.is_active(0));
        assert!(mode.is_active(1));
        assert!(!mode.is_active(2));
        assert!(!mode.is_active(3));
        assert!(!mode.is_active(4));
    }

    #[test]
    fn inactive_red_is_visible_at_the_default_brightness() {
        let color = encoder_colors(0, EncoderMode::PatchBrowser)[0];
        let output = smart_leds::brightness(smart_leds::gamma(core::iter::once(color)), 10)
            .next()
            .unwrap();
        assert!(output.r > 0);
        assert_eq!((output.g, output.b), (0, 0));
    }

    #[test]
    fn encoder_led_updates_follow_the_reversed_physical_chain() {
        let active = led_color(17);
        let inactive = RGB8::new(160, 0, 0);
        let bitcrunch = EncoderMode::Menu {
            option: GuiMenuOption::Bitcrunch,
            tuning: false,
        };
        assert_eq!(
            encoder_led_updates(17, bitcrunch),
            [(30, active), (29, active), (28, inactive), (27, inactive)]
        );
        assert_eq!(
            encoder_led_updates(17, EncoderMode::PatchBrowser),
            [(30, inactive), (29, inactive), (28, inactive), (27, active)]
        );
    }

    #[test]
    fn action_keys_follow_menu_and_group_availability() {
        let menu = |option| EncoderMode::Menu {
            option,
            tuning: false,
        };
        assert_eq!(
            action_keys_active(EncoderMode::MainMenu, true),
            [false, false]
        );
        assert_eq!(
            action_keys_active(EncoderMode::PatchBrowser, false),
            [true, true]
        );
        assert_eq!(
            action_keys_active(menu(GuiMenuOption::Voices), false),
            [false, true]
        );
        assert_eq!(
            action_keys_active(menu(GuiMenuOption::Voices), true),
            [true, true]
        );
        assert_eq!(
            action_keys_active(menu(GuiMenuOption::Envelope), false),
            [false, false]
        );
        assert_eq!(
            action_keys_active(menu(GuiMenuOption::Envelope), true),
            [true, false]
        );
        for option in [GuiMenuOption::Filter, GuiMenuOption::Midi] {
            assert_eq!(action_keys_active(menu(option), false), [true, true]);
        }
        for option in [
            GuiMenuOption::Distortion,
            GuiMenuOption::Delay,
            GuiMenuOption::Flanger,
            GuiMenuOption::Bitcrunch,
            GuiMenuOption::LedShow,
            GuiMenuOption::MachineMode,
        ] {
            assert_eq!(action_keys_active(menu(option), false), [true, false]);
        }
        for option in [
            GuiMenuOption::Mix,
            GuiMenuOption::Routing,
            GuiMenuOption::Lfo1,
            GuiMenuOption::Lfo2,
            GuiMenuOption::About,
            GuiMenuOption::Patches,
        ] {
            assert_eq!(action_keys_active(menu(option), true), [false, false]);
        }
    }

    #[test]
    fn toggle_keys_show_their_actual_states() {
        let menu = |option| EncoderMode::Menu {
            option,
            tuning: false,
        };
        let states = EffectSwitchStates::new();
        let mut switches = ActionSwitchStates {
            effect: None,
            usb: true,
            uart: false,
            leds: false,
            surround: true,
        };
        let red = RGB8::new(255, 0, 0);
        let green = RGB8::new(0, 255, 0);
        let black = RGB8::new(0, 0, 0);
        for (option, effect) in [
            (GuiMenuOption::Filter, EffectSwitch::Filter),
            (GuiMenuOption::Distortion, EffectSwitch::Distortion),
            (GuiMenuOption::Delay, EffectSwitch::Delay),
            (GuiMenuOption::Flanger, EffectSwitch::Flanger),
            (GuiMenuOption::Bitcrunch, EffectSwitch::Bitcrunch),
        ] {
            assert_eq!(
                effect_for_mode(menu(option)).map(|value| value as u8),
                Some(effect as u8)
            );
            assert_eq!(states.get(effect), None);
            assert_eq!(
                action_key_colors(17, menu(option), false, &switches)[0],
                black
            );
            for enabled in [false, true, false] {
                states.set(effect, enabled);
                switches.effect = states.get(effect);
                assert_eq!(
                    action_key_colors(17, menu(option), false, &switches)[0],
                    if enabled { green } else { red }
                );
            }
            switches.effect = None;
        }
        assert_eq!(
            action_key_colors(17, menu(GuiMenuOption::Midi), false, &switches),
            [green, red]
        );
        assert_eq!(
            action_key_colors(17, menu(GuiMenuOption::LedShow), false, &switches),
            [red, black]
        );
        assert_eq!(
            action_key_colors(17, menu(GuiMenuOption::MachineMode), false, &switches),
            [green, black]
        );
        assert_eq!(
            action_key_colors(17, menu(GuiMenuOption::Filter), false, &switches)[1],
            led_color(17)
        );
        assert_eq!(
            action_key_colors(17, EncoderMode::PatchBrowser, false, &switches),
            [led_color(17); 2]
        );
    }

    #[test]
    fn octave_shades_are_visible_and_distinct_at_default_brightness() {
        for index in 0..LED_COLORS.len() {
            let mut previous = None;
            for octave in -2..=3 {
                let shade = octave_color(index as u8, octave);
                let selected = led_color(index as u8);
                let distance = |a: u8, b: u8| i32::from(a).abs_diff(i32::from(b)).pow(2);
                assert!(
                    distance(shade.r, selected.r)
                        + distance(shade.g, selected.g)
                        + distance(shade.b, selected.b)
                        >= 20_000,
                    "insufficient contrast for color {index}, octave {octave}"
                );
                let output = smart_leds::brightness(smart_leds::gamma(core::iter::once(shade)), 10)
                    .next()
                    .unwrap();
                assert!(
                    !(output.r > 0 && output.g == 0 && output.b == 0
                        || output.g > 0 && output.r == 0 && output.b == 0),
                    "red or green octave LED for color {index}, octave {octave}"
                );
                let selected_output =
                    smart_leds::brightness(smart_leds::gamma(core::iter::once(selected)), 10)
                        .next()
                        .unwrap();
                assert_ne!(output, RGB8::new(0, 0, 0), "color {index}, octave {octave}");
                assert_ne!(output, selected_output, "color {index}, octave {octave}");
                assert_ne!(Some(output), previous, "color {index}, octave {octave}");
                previous = Some(output);
            }
        }
    }
}
