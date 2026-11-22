use super::{apply_mix_pan, balance_lfo_active};

#[test]
fn routed_lfo_preserves_stereo_and_off_restores_manual_pan() {
    let synth_output = [1200, 300];
    for source in 0..=3 {
        assert_eq!(
            apply_mix_pan(
                synth_output[0],
                synth_output[1],
                -50,
                balance_lfo_active(source)
            ),
            synth_output
        );
    }
    assert_eq!(
        apply_mix_pan(
            synth_output[0],
            synth_output[1],
            -50,
            balance_lfo_active(-1)
        ),
        [1200, 600]
    );
    assert_eq!(apply_mix_pan(-300, -1200, 50, false), [-600, -1200]);
}
