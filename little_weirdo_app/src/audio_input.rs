use core::sync::atomic::AtomicBool;
use driver_sgtl5000::{
    AdcInputSources, DacInput, DapInput, I2sOutput, InputGainError, MicrophoneBiasVoltage,
    MicrophoneGain, SGTL5000,
};
use embedded_hal_async::i2c::I2c;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use little_weirdo::{math, synth::Synth};

#[derive(Clone, Copy)]
pub(crate) struct RxRequest {
    pub id: u32,
    pub mode: InputMix,
}

#[derive(Clone, Copy)]
pub(crate) struct RxResponse {
    pub id: u32,
    pub success: bool,
}

pub(crate) static RX_DESIRED: AtomicBool = AtomicBool::new(false);
pub(crate) static RX_REQUEST: Signal<CriticalSectionRawMutex, RxRequest> = Signal::new();
pub(crate) static RX_RESPONSE: Signal<CriticalSectionRawMutex, RxResponse> = Signal::new();
pub(crate) static RX_FAULT: Signal<CriticalSectionRawMutex, ()> = Signal::new();

pub(crate) struct RxStopBarrier {
    id: u32,
    remaining: usize,
}

impl RxStopBarrier {
    pub fn new(id: u32, tx_buffer_size: usize) -> Self {
        Self {
            id,
            remaining: tx_buffer_size,
        }
    }

    pub fn advance(&mut self, bytes_pushed: usize) -> Option<u32> {
        self.remaining = self.remaining.saturating_sub(bytes_pushed);
        (self.remaining == 0).then_some(self.id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InputMix {
    Off,
    SoftwareNoEffects,
    SoftwareEffects,
    Codec,
}

impl InputMix {
    pub fn uses_rx(self) -> bool {
        matches!(self, Self::SoftwareNoEffects | Self::SoftwareEffects)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InputSource {
    Microphone,
    LineIn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MicrophoneGainStage {
    Preamp,
    Adc,
}

const MICROPHONE_BIAS_VOLTAGES: [MicrophoneBiasVoltage; 8] = [
    MicrophoneBiasVoltage::V1_25,
    MicrophoneBiasVoltage::V1_50,
    MicrophoneBiasVoltage::V1_75,
    MicrophoneBiasVoltage::V2_00,
    MicrophoneBiasVoltage::V2_25,
    MicrophoneBiasVoltage::V2_50,
    MicrophoneBiasVoltage::V2_75,
    MicrophoneBiasVoltage::V3_00,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct InputSettings {
    pub mode: InputMix,
    pub source: InputSource,
    microphone_gain: MicrophoneGain,
    microphone_adc_gain: u8,
    pub microphone_gain_stage: MicrophoneGainStage,
    microphone_bias: MicrophoneBiasVoltage,
    line_gain: u8,
}

impl Default for InputSettings {
    fn default() -> Self {
        Self {
            mode: InputMix::Off,
            source: InputSource::Microphone,
            microphone_gain: MicrophoneGain::Db20,
            microphone_adc_gain: 10,
            microphone_gain_stage: MicrophoneGainStage::Preamp,
            microphone_bias: MicrophoneBiasVoltage::V1_75,
            line_gain: 10,
        }
    }
}

impl InputSettings {
    pub fn step_mode(&mut self, clockwise: bool) {
        self.mode = match (self.mode, clockwise) {
            (InputMix::Off, true) | (InputMix::SoftwareEffects, false) => {
                InputMix::SoftwareNoEffects
            }
            (InputMix::SoftwareNoEffects, true) | (InputMix::Codec, false) => {
                InputMix::SoftwareEffects
            }
            (InputMix::SoftwareEffects, true) | (InputMix::Off, false) => InputMix::Codec,
            (InputMix::Codec, true) | (InputMix::SoftwareNoEffects, false) => InputMix::Off,
        };
    }

    pub fn step_source(&mut self) {
        self.source = match self.source {
            InputSource::Microphone => InputSource::LineIn,
            InputSource::LineIn => InputSource::Microphone,
        };
    }

    pub fn step_gain(&mut self, clockwise: bool) {
        match self.source {
            InputSource::Microphone
                if self.microphone_gain_stage == MicrophoneGainStage::Preamp =>
            {
                self.microphone_gain = match (self.microphone_gain, clockwise) {
                    (MicrophoneGain::Db0, true) | (MicrophoneGain::Db30, false) => MicrophoneGain::Db20,
                    (MicrophoneGain::Db20, true) | (MicrophoneGain::Db40, false) => MicrophoneGain::Db30,
                    (MicrophoneGain::Db30 | MicrophoneGain::Db40, true) => MicrophoneGain::Db40,
                    (MicrophoneGain::Db0 | MicrophoneGain::Db20, false) => MicrophoneGain::Db0,
                };
            }
            InputSource::Microphone | InputSource::LineIn => {
                let gain = match self.source {
                    InputSource::Microphone => &mut self.microphone_adc_gain,
                    InputSource::LineIn => &mut self.line_gain,
                };
                *gain = if clockwise {
                    gain.saturating_add(1).min(15)
                } else {
                    gain.saturating_sub(1)
                };
            }
        }
    }

    pub fn toggle_microphone_gain_stage(&mut self) {
        if self.source == InputSource::Microphone {
            self.microphone_gain_stage = match self.microphone_gain_stage {
                MicrophoneGainStage::Preamp => MicrophoneGainStage::Adc,
                MicrophoneGainStage::Adc => MicrophoneGainStage::Preamp,
            };
        }
    }

    pub fn step_microphone_bias(&mut self, clockwise: bool) {
        if self.source == InputSource::Microphone {
            let index = self.microphone_bias as usize;
            let next = if clockwise {
                index.saturating_add(1).min(MICROPHONE_BIAS_VOLTAGES.len() - 1)
            } else {
                index.saturating_sub(1)
            };
            self.microphone_bias = MICROPHONE_BIAS_VOLTAGES[next];
        }
    }

    pub fn microphone_bias_mv(self) -> u16 {
        1250 + u16::from(self.microphone_bias as u8) * 250
    }

    pub fn gain_half_db(self) -> u16 {
        match self.source {
            InputSource::Microphone
                if self.microphone_gain_stage == MicrophoneGainStage::Preamp =>
            {
                match self.microphone_gain {
                    MicrophoneGain::Db0 => 0,
                    MicrophoneGain::Db20 => 40,
                    MicrophoneGain::Db30 => 60,
                    MicrophoneGain::Db40 => 80,
                }
            }
            InputSource::Microphone => u16::from(self.microphone_adc_gain) * 3,
            InputSource::LineIn => u16::from(self.line_gain) * 3,
        }
    }
}

#[derive(Debug)]
pub(crate) enum InputConfigError<E> {
    I2c(E),
    Gain(InputGainError<E>),
}

pub(crate) async fn configure_source<I2C: I2c>(
    codec: &mut SGTL5000<I2C>,
    settings: InputSettings,
) -> Result<(), InputConfigError<I2C::Error>> {
    codec
        .set_microphone_preamp_gain(settings.microphone_gain)
        .await
        .map_err(InputConfigError::I2c)?;
    codec
        .set_microphone_bias_voltage(settings.microphone_bias)
        .await
        .map_err(InputConfigError::I2c)?;
    codec
        .set_adc_gain(match settings.source {
            InputSource::Microphone => settings.microphone_adc_gain,
            InputSource::LineIn => settings.line_gain,
        })
        .await
        .map_err(InputConfigError::Gain)?;
    codec
        .select_adc_input(match settings.source {
            InputSource::Microphone => AdcInputSources::Microphone,
            InputSource::LineIn => AdcInputSources::LineIn,
        })
        .await
        .map_err(InputConfigError::I2c)?;
    Ok(())
}

pub(crate) async fn configure_codec<I2C: I2c>(
    codec: &mut SGTL5000<I2C>,
    mode: InputMix,
) -> Result<(), I2C::Error> {
    codec.set_dap_mixer_enabled(false).await?;
    codec.set_i2s_sclk_32fs(true).await?;
    codec.set_dap_powered(true).await?;
    configure_route(codec, mode).await
}

pub(crate) async fn configure_route<I2C: I2c>(
    codec: &mut SGTL5000<I2C>,
    mode: InputMix,
) -> Result<(), I2C::Error> {
    codec.set_dap_mixer_enabled(false).await?;
    codec.set_i2s_output(I2sOutput::Adc).await?;
    codec.set_dap_input(DapInput::I2s).await?;
    codec.set_dap_mixer_input(DapInput::Adc).await?;
    if mode == InputMix::Codec {
        codec.set_mix_channel_volume_level().await?;
        codec.set_dap_mixer_enabled(true).await?;
    }
    codec.set_dap_enabled(true).await?;
    codec.set_dac_input(DacInput::Dap).await?;
    Ok(())
}

pub(crate) fn mix_sample(synth: i16, input: i16) -> i16 {
    synth.saturating_add(input)
}

pub(crate) fn mono_input(left: i16, right: i16) -> i16 {
    ((i32::from(left) + i32::from(right)) / 2) as i16
}

pub(crate) fn render_sample(
    synth: &mut Synth,
    mode: InputMix,
    input: [i16; 2],
    pan: i8,
) -> [i16; 2] {
    let [left, right] = match mode {
        InputMix::SoftwareEffects => {
            synth.clock_and_output_with_input(mono_input(input[0], input[1]))
        }
        InputMix::Off | InputMix::SoftwareNoEffects | InputMix::Codec => synth.clock_and_output(),
    };
    // Replace the synth's balance stage using its full-level output channel.
    let mono = if (left as i32).abs() >= (right as i32).abs() {
        left
    } else {
        right
    };
    let output = [
        math::percentage(mono, (100 - pan.max(0)) as i16),
        math::percentage(mono, (100 + pan.min(0)) as i16),
    ];
    match mode {
        InputMix::SoftwareNoEffects => [
            mix_sample(output[0], input[0]),
            mix_sample(output[1], input[1]),
        ],
        InputMix::Off | InputMix::SoftwareEffects | InputMix::Codec => output,
    }
}

#[cfg(test)]
#[path = "../tests/unit/audio_input_tests.rs"]
mod tests;
