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
}
