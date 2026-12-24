extern crate std;

use super::*;
use core::{
    future::Future,
    task::{Context, Poll},
};
use driver_sgtl5000::registers::*;
use embedded_hal_async::i2c::{ErrorKind, ErrorType, Operation};
use little_weirdo::synth::{
    data::{
        patches::{BoxedPatch, BoxedPatches},
        waveforms::{BoxedWaveform, BoxedWaveforms},
    },
    patch::Patch,
};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    rc::Rc,
    sync::Arc,
    task::{Wake, Waker},
    vec::Vec,
};

#[derive(Default)]
struct State {
    registers: BTreeMap<u16, u16>,
    writes: Vec<(u16, u16)>,
    calls: usize,
    fail_on: Option<usize>,
}

struct MockI2c(Rc<RefCell<State>>);

impl ErrorType for MockI2c {
    type Error = ErrorKind;
}

impl I2c for MockI2c {
    async fn transaction(
        &mut self,
        address: u8,
        operations: &mut [Operation<'_>],
    ) -> Result<(), Self::Error> {
        assert_eq!(address, SGTL5000_I2C_ADDR_CS_LOW);
        let mut state = self.0.borrow_mut();
        state.calls += 1;
        if state.fail_on == Some(state.calls) {
            return Err(ErrorKind::Bus);
        }
        match operations {
            [Operation::Write(bytes)] => {
                let register = u16::from_be_bytes([bytes[0], bytes[1]]);
                let value = u16::from_be_bytes([bytes[2], bytes[3]]);
                state.registers.insert(register, value);
                state.writes.push((register, value));
            }
            [Operation::Write(bytes), Operation::Read(buffer)] => {
                let register = u16::from_be_bytes([bytes[0], bytes[1]]);
                buffer.copy_from_slice(
                    &state
                        .registers
                        .get(&register)
                        .copied()
                        .unwrap_or(0)
                        .to_be_bytes(),
                );
            }
            _ => panic!("unexpected I2C operation"),
        }
        Ok(())
    }
}

struct NoopWake;
impl Wake for NoopWake {
    fn wake(self: Arc<Self>) {}
}

fn run<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(NoopWake));
    let mut context = Context::from_waker(&waker);
    let mut future = std::boxed::Box::pin(future);
    match future.as_mut().poll(&mut context) {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("mock I2C unexpectedly blocked"),
    }
}

#[test]
fn each_mode_selects_adc_capture_and_only_codec_mode_enables_hardware_mix() {
    for mode in [
        InputMix::Off,
        InputMix::SoftwareNoEffects,
        InputMix::SoftwareEffects,
        InputMix::Codec,
    ] {
        let state = Rc::new(RefCell::new(State::default()));
        {
            let mut state = state.borrow_mut();
            state.registers.insert(CHIP_SSS_CTRL, 0x4373);
            state.registers.insert(CHIP_I2S_CTRL, 0x0030);
            state.registers.insert(DAP_CONTROL, 0x0091);
        }
        let mut codec = SGTL5000::new(MockI2c(Rc::clone(&state)));
        run(configure_codec(&mut codec, mode)).unwrap();
        let state = state.borrow();

        assert_eq!(state.registers[&CHIP_SSS_CTRL], 0x4070);
        assert_eq!(state.registers[&CHIP_I2S_CTRL], 0x0130);
        assert_eq!(
            state.registers[&DAP_CONTROL],
            if mode == InputMix::Codec {
                0x0091
            } else {
                0x0081
            }
        );
        assert_eq!(state.writes[0], (DAP_CONTROL, 0x0081));
        if mode == InputMix::Codec {
            assert_eq!(state.registers[&DAP_MIX_CHAN], 0x8000);
        } else {
            assert!(!state.registers.contains_key(&DAP_MIX_CHAN));
        }
    }
}

#[test]
fn codec_configuration_stops_on_i2c_failure() {
    let state = Rc::new(RefCell::new(State {
        fail_on: Some(3),
        ..State::default()
    }));
    let mut codec = SGTL5000::new(MockI2c(Rc::clone(&state)));
    assert_eq!(
        run(configure_codec(&mut codec, InputMix::Codec)),
        Err(ErrorKind::Bus)
    );
    let state = state.borrow();
    assert_eq!(state.writes.len(), 1);
    assert_eq!(state.writes[0].0, DAP_CONTROL);
}

#[test]
fn software_mix_preserves_signed_samples_and_saturates() {
    assert_eq!(mix_sample(1200, -700), 500);
    assert_eq!(mix_sample(-2000, 0), -2000);
    assert_eq!(mix_sample(30_000, 10_000), i16::MAX);
    assert_eq!(mix_sample(-30_000, -10_000), i16::MIN);
}

#[test]
fn effects_input_downmixes_stereo_without_overflow() {
    assert_eq!(mono_input(1000, -500), 250);
    assert_eq!(mono_input(i16::MAX, i16::MAX), i16::MAX);
    assert_eq!(mono_input(i16::MIN, i16::MIN), i16::MIN);
    assert_eq!(mono_input(i16::MIN, i16::MAX), 0);
}

fn input_test_synth() -> Synth {
    let mut patch: Patch = serde_json::from_slice(include_bytes!(
        "../../../../little-weirdo/examples/soundbank/synth/patches/original/bass.json"
    ))
    .unwrap();
    for voice in &mut patch.voices {
        voice.soundbank_index = 0;
    }
    for lfo in &mut patch.lfos {
        lfo.soundbank_index = 0;
    }
    patch.routering_config.lfo_to_balance = -1;
    patch.filter_config.enabled = false;
    patch.bitcrunch_config.enabled = false;
    patch.flanger_config.enabled = false;
    patch.overdrive_config.enabled = true;
    patch.delay_config.enabled = true;
    patch.delay_config.delay_time = 1;
    patch.delay_config.mix_percentage = 100;
    patch.delay_config.feedback = false;
    patch.mixer_config.gain_main = 100;
    patch.digital_gain = 100;
    let mut patches = BoxedPatches::new();
    patches.add(BoxedPatch::new(patch));
    let mut waveforms = BoxedWaveforms::new();
    waveforms.add(BoxedWaveform::new(include_bytes!(
        "../../../../little-weirdo/examples/soundbank/synth/waveforms/src/000_sample.raw"
    )));
    Synth::new(44_100, 0, Arc::new(patches), Arc::new(waveforms))
}

#[test]
fn software_effects_routes_input_through_distortion_and_delay() {
    let mut dry = input_test_synth();
    let mut wet = input_test_synth();
    assert_eq!(
        render_sample(&mut dry, InputMix::SoftwareNoEffects, [10_000, 6_000], 0),
        [10_000, 6_000]
    );
    assert_eq!(
        render_sample(&mut wet, InputMix::SoftwareEffects, [10_000, 6_000], 0),
        [2_000, 2_000]
    );

    let mut heard_echo = false;
    for _ in 0..50 {
        assert_eq!(
            render_sample(&mut dry, InputMix::SoftwareNoEffects, [0, 0], 0),
            [0, 0]
        );
        heard_echo |= render_sample(&mut wet, InputMix::SoftwareEffects, [0, 0], 0) != [0, 0];
    }
    assert!(heard_echo);
}

#[test]
fn input_modes_apply_output_pan_only_to_effects_route() {
    let mut dry = input_test_synth();
    let mut wet = input_test_synth();
    assert_eq!(
        render_sample(&mut dry, InputMix::SoftwareNoEffects, [10_000, 6_000], 100),
        [10_000, 6_000]
    );
    assert_eq!(
        render_sample(&mut wet, InputMix::SoftwareEffects, [10_000, 6_000], 100),
        [0, 2_000]
    );
    for mode in [InputMix::Off, InputMix::Codec] {
        assert_eq!(
            render_sample(&mut input_test_synth(), mode, [10_000, 6_000], 0),
            [0, 0]
        );
    }
}

#[test]
fn zero_effects_input_preserves_synth_output() {
    let mut original = input_test_synth();
    let mut with_input = input_test_synth();
    original.note_on(60, 127);
    with_input.note_on(60, 127);
    for _ in 0..1000 {
        assert_eq!(
            original.clock_and_output(),
            with_input.clock_and_output_with_input(0)
        );
    }
}

#[test]
fn input_and_synth_gates_use_independent_signal_levels() {
    let mut synth = input_test_synth();
    let mut config = synth.control().noise_gate_settings();
    config.input_enabled = true;
    config.synth_enabled = true;
    config.threshold_db = 48;
    synth.control().set_noise_gate_settings(config);

    for _ in 0..20_000 {
        synth.gate_input([20, -10]);
        synth.clock_and_output();
    }
    assert_eq!(synth.gate_input([20, -10]), [0, 0]);
    let mut gated = [0, 0];
    for _ in 0..500 {
        gated = synth.gate_input([1000, -500]);
        synth.clock_and_output();
    }
    assert_eq!(gated, [1000, -500]);
    config.synth_enabled = false;
    synth.control().set_noise_gate_settings(config);
    assert_eq!(synth.gate_input([1000, -500]), [1000, -500]);
}

#[test]
fn synth_gate_does_not_gate_effects_input() {
    let mut original = input_test_synth();
    let mut gated = input_test_synth();
    let mut config = gated.control().noise_gate_settings();
    config.synth_enabled = true;
    gated.control().set_noise_gate_settings(config);
    for _ in 0..20_000 {
        original.clock_and_output();
        gated.clock_and_output();
    }
    for _ in 0..500 {
        assert_eq!(
            gated.clock_and_output_with_input(1000),
            original.clock_and_output_with_input(1000)
        );
    }
}

#[test]
fn synth_gate_at_full_scale_suppresses_quiet_voices() {
    let mut original = input_test_synth();
    let mut gated = input_test_synth();
    let mut config = gated.control().noise_gate_settings();
    config.synth_enabled = true;
    config.threshold_db = 0;
    gated.control().set_noise_gate_settings(config);
    for _ in 0..20_000 {
        gated.clock_and_output();
        original.clock_and_output();
    }
    gated.note_on(60, 127);
    original.note_on(60, 127);
    let mut original_peak = 0_i32;
    let mut gated_peak = 0_i32;
    for _ in 0..4_000 {
        original_peak = original_peak.max(i32::from(original.clock_and_output()[0]).abs());
        gated_peak = gated_peak.max(i32::from(gated.clock_and_output()[0]).abs());
    }
    assert!(original_peak > 0);
    assert_eq!(gated_peak, 0);
}

#[test]
fn gate_settings_survive_live_patch_save_and_reload() {
    let mut synth = input_test_synth();
    let mut config = synth.control().noise_gate_settings();
    config.input_enabled = true;
    config.synth_enabled = true;
    config.threshold_db = 60;
    synth.control().set_noise_gate_settings(config);
    let patch = synth.control().get_current_patch();
    let mut buffer = [0; 512];
    let encoded = postcard::to_slice(&patch, &mut buffer).unwrap();
    let restored = little_weirdo::synth::patch::Patch::from_postcard(encoded).unwrap();
    assert_eq!(restored.noise_gate, config);
    assert!(synth.control().replace_stored_patch(0, restored));
    synth.control().set_noise_gate_settings(Default::default());
    synth.load_patch(0).unwrap();
    assert_eq!(synth.control().noise_gate_settings(), config);
}

#[test]
fn input_settings_remember_source_gains_and_clamp_at_native_limits() {
    let mut settings = InputSettings::default();
    assert_eq!(settings.mode, InputMix::Off);
    assert_eq!(settings.source, InputSource::Microphone);
    assert_eq!(settings.gain_half_db(), 40);
    settings.step_gain(false);
    settings.step_gain(false);
    assert_eq!(settings.gain_half_db(), 0);
    settings.step_source();
    assert_eq!(settings.gain_half_db(), 30);
    for _ in 0..20 {
        settings.step_gain(true);
    }
    assert_eq!(settings.gain_half_db(), 45);
    settings.step_source();
    assert_eq!(settings.gain_half_db(), 0);
    for _ in 0..10 {
        settings.step_gain(true);
    }
    assert_eq!(settings.gain_half_db(), 80);
    settings.step_source();
    assert_eq!(settings.gain_half_db(), 45);
}

#[test]
fn changing_source_applies_each_sources_remembered_adc_gain() {
    let state = Rc::new(RefCell::new(State::default()));
    let mut codec = SGTL5000::new(MockI2c(Rc::clone(&state)));
    let mut settings = InputSettings::default();
    settings.step_source();
    settings.step_gain(true);
    run(configure_source(&mut codec, settings)).unwrap();
    assert_eq!(state.borrow().registers[&CHIP_ANA_ADC_CTRL] & 0xff, 0xbb);
    assert_ne!(state.borrow().registers[&CHIP_ANA_CTRL] & 4, 0);
    settings.step_source();
    settings.toggle_microphone_gain_stage();
    settings.step_gain(false);
    run(configure_source(&mut codec, settings)).unwrap();
    assert_eq!(state.borrow().registers[&CHIP_ANA_ADC_CTRL] & 0xff, 0x99);
    assert_eq!(state.borrow().registers[&CHIP_ANA_CTRL] & 4, 0);
}

#[test]
fn microphone_gain_stage_selects_independently_adjustable_preamp_and_adc() {
    let mut settings = InputSettings::default();
    settings.step_gain(true);
    assert_eq!(settings.gain_half_db(), 60);
    settings.toggle_microphone_gain_stage();
    assert_eq!(settings.gain_half_db(), 30);
    for _ in 0..20 {
        settings.step_gain(false);
    }
    assert_eq!(settings.gain_half_db(), 0);
    settings.step_gain(true);
    assert_eq!(settings.gain_half_db(), 3);
    for _ in 0..20 {
        settings.step_gain(true);
    }
    assert_eq!(settings.gain_half_db(), 45);
    settings.step_source();
    settings.toggle_microphone_gain_stage();
    assert_eq!(settings.gain_half_db(), 30);
    settings.step_source();
    assert_eq!(settings.microphone_gain_stage, MicrophoneGainStage::Adc);
    assert_eq!(settings.gain_half_db(), 45);
    settings.toggle_microphone_gain_stage();
    assert_eq!(settings.gain_half_db(), 60);
}

#[test]
fn microphone_bias_is_clamped_remembered_and_applied_only_when_adjusted_for_mic() {
    let state = Rc::new(RefCell::new(State::default()));
    state.borrow_mut().registers.insert(CHIP_MIC_CTRL, 0x8301);
    let mut codec = SGTL5000::new(MockI2c(Rc::clone(&state)));
    let mut settings = InputSettings::default();
    assert_eq!(settings.microphone_bias_mv(), 1750);
    for _ in 0..10 {
        settings.step_microphone_bias(false);
    }
    assert_eq!(settings.microphone_bias_mv(), 1250);
    for _ in 0..10 {
        settings.step_microphone_bias(true);
    }
    assert_eq!(settings.microphone_bias_mv(), 3000);
    settings.step_source();
    settings.step_microphone_bias(false);
    assert_eq!(settings.microphone_bias_mv(), 3000);
    settings.step_source();
    settings.step_microphone_bias(false);
    run(configure_source(&mut codec, settings)).unwrap();
    assert_eq!(settings.microphone_bias_mv(), 2750);
    assert_eq!(state.borrow().registers[&CHIP_MIC_CTRL], 0x8361);
}

#[test]
fn configuring_microphone_reports_bias_register_failures() {
    for fail_on in [3, 4] {
        let state = Rc::new(RefCell::new(State {
            fail_on: Some(fail_on),
            ..State::default()
        }));
        let mut codec = SGTL5000::new(MockI2c(state));
        assert!(matches!(
            run(configure_source(&mut codec, InputSettings::default())),
            Err(InputConfigError::I2c(ErrorKind::Bus))
        ));
    }
}

#[test]
fn every_mode_transition_disables_the_mixer_before_rerouting() {
    let modes = [
        InputMix::Off,
        InputMix::SoftwareNoEffects,
        InputMix::SoftwareEffects,
        InputMix::Codec,
    ];
    for from in modes {
        for to in modes {
            if from == to {
                continue;
            }
            let state = Rc::new(RefCell::new(State::default()));
            let mut codec = SGTL5000::new(MockI2c(Rc::clone(&state)));
            run(configure_codec(&mut codec, from)).unwrap();
            state.borrow_mut().writes.clear();
            run(configure_route(&mut codec, to)).unwrap();
            let state = state.borrow();
            assert_eq!(state.writes[0].0, DAP_CONTROL);
            assert_eq!(state.writes[0].1 & 0x10, 0);
            assert_eq!(state.registers[&CHIP_SSS_CTRL] & 0x03c3, 0x0040);
            assert_eq!(state.registers[&DAP_CONTROL] & 0x10 != 0, to == InputMix::Codec);
        }
    }
}

#[test]
fn mixer_can_be_disabled_after_each_partial_codec_route_failure() {
    let reference = Rc::new(RefCell::new(State::default()));
    let mut codec = SGTL5000::new(MockI2c(Rc::clone(&reference)));
    run(configure_route(&mut codec, InputMix::Codec)).unwrap();
    let transaction_count = reference.borrow().calls;

    for fail_on in 1..=transaction_count {
        let state = Rc::new(RefCell::new(State {
            fail_on: Some(fail_on),
            ..State::default()
        }));
        let mut codec = SGTL5000::new(MockI2c(Rc::clone(&state)));
        assert_eq!(
            run(configure_route(&mut codec, InputMix::Codec)),
            Err(ErrorKind::Bus),
            "transaction {fail_on}"
        );
        run(codec.set_dap_mixer_enabled(false)).unwrap();
        assert_eq!(state.borrow().registers[&DAP_CONTROL] & 0x10, 0);
    }
}

#[test]
fn mode_encoder_cycles_in_both_directions() {
    let mut settings = InputSettings::default();
    settings.step_mode(true);
    assert_eq!(settings.mode, InputMix::SoftwareNoEffects);
    settings.step_mode(true);
    assert_eq!(settings.mode, InputMix::SoftwareEffects);
    settings.step_mode(true);
    assert_eq!(settings.mode, InputMix::Codec);
    settings.step_mode(true);
    assert_eq!(settings.mode, InputMix::Off);
    settings.step_mode(false);
    assert_eq!(settings.mode, InputMix::Codec);
    settings.step_mode(false);
    assert_eq!(settings.mode, InputMix::SoftwareEffects);
    settings.step_mode(false);
    assert_eq!(settings.mode, InputMix::SoftwareNoEffects);
    settings.step_mode(false);
    assert_eq!(settings.mode, InputMix::Off);
}

#[test]
fn only_software_modes_enable_rx() {
    assert!(!InputMix::Off.uses_rx());
    assert!(InputMix::SoftwareNoEffects.uses_rx());
    assert!(InputMix::SoftwareEffects.uses_rx());
    assert!(!InputMix::Codec.uses_rx());
}

#[test]
fn stopped_rx_is_acknowledged_only_after_a_full_tx_ring_is_replaced() {
    let mut barrier = RxStopBarrier::new(42, 16);
    assert_eq!(barrier.advance(4), None);
    assert_eq!(barrier.advance(0), None);
    assert_eq!(barrier.advance(8), None);
    assert_eq!(barrier.advance(4), Some(42));
}
