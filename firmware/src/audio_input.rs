use driver_sgtl5000::{
    AdcInputSources, DacInput, DapInput, I2sOutput, InputGainError, MicrophoneGain, SGTL5000,
};
use embedded_hal_async::i2c::I2c;
use core::sync::atomic::AtomicBool;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};

#[derive(Clone, Copy)]
pub(crate) struct RxRequest {
    pub id: u32,
    pub enabled: bool,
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
    Software,
    Codec,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InputSource {
    Microphone,
    LineIn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct InputSettings {
    pub mode: InputMix,
    pub source: InputSource,
    microphone_gain: MicrophoneGain,
    line_gain: u8,
}

impl Default for InputSettings {
    fn default() -> Self {
        Self {
            mode: InputMix::Off,
            source: InputSource::Microphone,
            microphone_gain: MicrophoneGain::Db20,
            line_gain: 10,
        }
    }
}

impl InputSettings {
    pub fn step_mode(&mut self, clockwise: bool) {
        self.mode = match (self.mode, clockwise) {
            (InputMix::Off, true) | (InputMix::Codec, false) => InputMix::Software,
            (InputMix::Software, true) | (InputMix::Off, false) => InputMix::Codec,
            (InputMix::Codec, true) | (InputMix::Software, false) => InputMix::Off,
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
            InputSource::Microphone => {
                self.microphone_gain = match (self.microphone_gain, clockwise) {
                    (MicrophoneGain::Db0, true) | (MicrophoneGain::Db30, false) => MicrophoneGain::Db20,
                    (MicrophoneGain::Db20, true) | (MicrophoneGain::Db40, false) => MicrophoneGain::Db30,
                    (MicrophoneGain::Db30 | MicrophoneGain::Db40, true) => MicrophoneGain::Db40,
                    (MicrophoneGain::Db0 | MicrophoneGain::Db20, false) => MicrophoneGain::Db0,
                };
            }
            InputSource::LineIn => {
                self.line_gain = if clockwise {
                    self.line_gain.saturating_add(1).min(15)
                } else {
                    self.line_gain.saturating_sub(1)
                };
            }
        }
    }

    pub fn gain_half_db(self) -> u16 {
        match self.source {
            InputSource::Microphone => match self.microphone_gain {
                MicrophoneGain::Db0 => 0,
                MicrophoneGain::Db20 => 40,
                MicrophoneGain::Db30 => 60,
                MicrophoneGain::Db40 => 80,
            },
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
        .set_adc_gain(match settings.source {
            InputSource::Microphone => 10,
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

#[cfg(test)]
#[path = "../tests/unit/audio_input_tests.rs"]
mod tests;
