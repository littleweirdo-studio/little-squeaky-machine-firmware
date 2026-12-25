extern crate alloc;

#[path = "../src/display_text.rs"]
mod display_text;
#[path = "../../synth_app/src/progress_bar.rs"]
mod progress_bar;

use display_text::{fit_line, progress_percentage};
use progress_bar::percentage_bar;

#[test]
fn clips_long_lines_to_the_oled_width_without_splitting_unicode() {
    assert_eq!(fit_line("short"), "short");
    assert_eq!(fit_line("123456789012345678901"), "123456789012345678901");
    assert_eq!(fit_line("12345678901234567890⣿x"), "12345678901234567890~");
}

#[test]
fn progress_uses_completed_workloads_and_the_firmware_bar() {
    assert_eq!(progress_percentage(0, 31), 0);
    assert_eq!(progress_percentage(15, 31), 48);
    assert_eq!(progress_percentage(31, 31), 100);
    assert_eq!(percentage_bar(0), "     ");
    assert_eq!(percentage_bar(50), "⣿⣿⣤  ");
    assert_eq!(percentage_bar(100), "⣿⣿⣿⣿⣿");
}
