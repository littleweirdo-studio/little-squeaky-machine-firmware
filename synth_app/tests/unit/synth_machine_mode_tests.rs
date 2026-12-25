use super::{SynthMode, step_machine_mode};

#[test]
fn mode_selection_cycles_in_both_directions() {
    let modes = [
        SynthMode::Mono,
        SynthMode::BiPoly,
        SynthMode::QuadPoly,
        SynthMode::OctoPoly,
    ];
    for (index, mode) in modes.iter().enumerate() {
        assert_eq!(
            step_machine_mode(*mode, true),
            modes[(index + 1) % modes.len()]
        );
        assert_eq!(
            step_machine_mode(*mode, false),
            modes[(index + modes.len() - 1) % modes.len()]
        );
    }
}
