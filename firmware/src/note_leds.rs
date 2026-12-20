use smart_leds::{RGB8, brightness, colors, gamma};

#[rustfmt::skip]
pub(crate) const REMAP_MIDI: [u8; 25] = [
    99, 00, 08, 09, 17,
    01, 02, 10, 11, 19,
    03, 04, 99, 12, 99,
    99, 05, 13, 14, 18,
    06, 07, 15, 16, 99,
];

#[rustfmt::skip]
pub(crate) const REMAP_MIDI_LED: [u8; 25] = [
    99, 07, 12, 17, 22,
    03, 08, 13, 18, 23,
    04, 09, 99, 19, 24,
    99, 10, 15, 20, 25,
    06, 11, 16, 21, 99,
];

const IDLE_NOTE_BRIGHTNESS_PERCENT: u16 = 10;

fn is_idle_note(logical_id: usize, color: RGB8) -> bool {
    color == colors::BLACK
        && REMAP_MIDI
            .iter()
            .zip(REMAP_MIDI_LED)
            .any(|(&note, id)| note != 99 && usize::from(id) == logical_id)
}

fn dim_channel(channel: u8) -> u8 {
    // Round up so an enabled idle LED stays visible at low global brightness.
    (u16::from(channel) * IDLE_NOTE_BRIGHTNESS_PERCENT).div_ceil(100) as u8
}

pub(crate) fn render_leds(
    data: &[RGB8],
    logical_offset: usize,
    idle_color: RGB8,
    brightness_level: u8,
    enabled: bool,
) -> impl Iterator<Item = RGB8> + '_ {
    let colors = data.iter().copied().enumerate().map(move |(index, color)| {
        if !enabled {
            colors::BLACK
        } else if is_idle_note(index + logical_offset, color) {
            idle_color
        } else {
            color
        }
    });

    brightness(gamma(colors), brightness_level)
        .enumerate()
        .map(move |(index, color)| {
            if enabled && is_idle_note(index + logical_offset, data[index]) {
                RGB8::new(
                    dim_channel(color.r),
                    dim_channel(color.g),
                    dim_channel(color.b),
                )
            } else {
                color
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_note_keys_glow_on_both_board_revisions() {
        let note_ids = [
            3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 15, 16, 17, 18, 19, 20, 21, 22, 23, 25,
        ];
        let data = [colors::BLACK; 35];
        for offset in [0, 2] {
            let rendered: std::vec::Vec<_> =
                render_leds(&data[offset..], offset, colors::RED, 255, true).collect();
            for (index, color) in rendered.into_iter().enumerate() {
                let expected = if note_ids.contains(&(index + offset)) {
                    RGB8::new(26, 0, 0)
                } else {
                    colors::BLACK
                };
                assert_eq!(color, expected, "logical LED {}", index + offset);
            }
        }
    }

    #[test]
    fn idle_notes_glow_and_played_notes_keep_their_existing_color() {
        let mut data = [colors::BLACK; 33];
        data[7 - 2] = colors::GREEN;
        let rendered: std::vec::Vec<_> = render_leds(&data, 2, colors::RED, 255, true).collect();

        assert_eq!(rendered[3 - 2], RGB8::new(26, 0, 0));
        assert_eq!(rendered[7 - 2], RGB8::new(0, 37, 0));
        assert_eq!(rendered[27 - 2], colors::BLACK);

        data[7 - 2] = colors::BLACK;
        let rendered: std::vec::Vec<_> = render_leds(&data, 2, colors::BLUE, 255, true).collect();
        assert_eq!(rendered[7 - 2], RGB8::new(0, 0, 26));
    }

    #[test]
    fn idle_notes_respect_power_and_global_brightness() {
        let data = [colors::BLACK; 35];
        let enabled: std::vec::Vec<_> = render_leds(&data, 0, colors::RED, 10, true).collect();
        let disabled: std::vec::Vec<_> = render_leds(&data, 0, colors::RED, 10, false).collect();
        let dark: std::vec::Vec<_> = render_leds(&data, 0, colors::RED, 0, true).collect();

        assert_eq!(enabled[3], RGB8::new(1, 0, 0));
        assert_eq!(disabled[3], colors::BLACK);
        assert_eq!(dark[3], colors::BLACK);
        assert_eq!(enabled[0], colors::BLACK);
    }
}
