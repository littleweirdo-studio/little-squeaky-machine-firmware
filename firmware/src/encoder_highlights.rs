use smart_leds::RGB8;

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

fn color_distance(a: RGB8, b: RGB8) -> u32 {
    let red = i32::from(a.r) - i32::from(b.r);
    let green = i32::from(a.g) - i32::from(b.g);
    let blue = i32::from(a.b) - i32::from(b.b);
    (red * red + green * green + blue * blue) as u32
}

pub(crate) fn encoder_colors(index: u8, mode: EncoderMode) -> [RGB8; 4] {
    let base = led_color(index);
    // Keep the contrasting palette color visible even at low global brightness.
    let highlight = LED_COLORS
        .iter()
        .copied()
        .filter(|color| color.r.max(color.g).max(color.b) >= 200)
        .max_by_key(|color| color_distance(base, *color))
        .expect("the LED palette contains bright colors");
    active_encoders(mode).map(|active| if active { highlight } else { base })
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
            assert_eq!(
                active_encoders(EncoderMode::Menu {
                    option,
                    tuning: false
                }),
                expected
            );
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
    fn highlights_use_a_distinct_bright_palette_color_for_every_selection() {
        for index in 0..LED_COLORS.len() {
            let base = led_color(index as u8);
            let colors = encoder_colors(index as u8, EncoderMode::PatchBrowser);
            assert_eq!(colors[..3], [base; 3]);
            assert!(LED_COLORS.contains(&colors[3]));
            assert!(color_distance(base, colors[3]) >= 40_000);
            assert!(colors[3].r.max(colors[3].g).max(colors[3].b) >= 200);
        }
    }
}
