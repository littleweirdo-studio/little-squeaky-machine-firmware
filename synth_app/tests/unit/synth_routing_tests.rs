use super::{step_lfo_amount, step_lfo_source};

#[test]
fn source_cycles_through_off_and_all_lfos() {
    let mut source = -1;
    for expected in [0, 1, 2, 3, -1] {
        source = step_lfo_source(source, true);
        assert_eq!(source, expected);
    }
    for expected in [3, 2, 1, 0, -1] {
        source = step_lfo_source(source, false);
        assert_eq!(source, expected);
    }
}

#[test]
fn amount_covers_zero_to_three_hundred_hz() {
    let mut amount = 0;
    assert_eq!(step_lfo_amount(amount, false), 0);
    for percentage in 1..=100 {
        amount = step_lfo_amount(amount, true);
        assert_eq!(amount, percentage * 3);
    }
    assert_eq!(step_lfo_amount(amount, true), 300);
    assert_eq!(step_lfo_amount(amount, false), 297);
    assert_eq!(step_lfo_amount(1, false), 0);
}
