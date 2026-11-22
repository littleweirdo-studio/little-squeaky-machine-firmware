use alloc::string::String;

const DISPLAY_COLUMNS: usize = 21;

pub fn fit_line(text: &str) -> String {
    if text.chars().count() <= DISPLAY_COLUMNS {
        return text.into();
    }
    let mut shortened: String = text.chars().take(DISPLAY_COLUMNS - 1).collect();
    shortened.push('~');
    shortened
}

pub fn progress_percentage(completed: usize, total: usize) -> u8 {
    assert!(total > 0 && completed <= total);
    (completed * 100 / total) as u8
}
