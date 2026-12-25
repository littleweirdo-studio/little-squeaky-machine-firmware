use alloc::string::String;

pub(crate) fn percentage_bar(value: u8) -> String {
    let fill_steps = (value.min(100) as usize * 40 + 50) / 100;
    let fill_levels = [' ', '⢀', '⣀', '⣄', '⣤', '⣴', '⣶', '⣾', '⣿'];
    let mut bar = String::new();
    for character_index in 0..5 {
        let character_fill = fill_steps.saturating_sub(character_index * 8).min(8);
        bar.push(fill_levels[character_fill]);
    }
    bar
}
