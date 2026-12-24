extern crate alloc;

use core::sync::atomic::Ordering;
use driver_sgtl5000::{FilterError, FilterType, LowPassSlope, MicrophoneGain, SGTL5000, SurroundMode};
use embassy_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
use embassy_futures::select::{Either, select};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use embassy_time::{Duration, Timer, with_timeout};
use esp_alloc as _;
use esp_println::println;

use little_weirdo_gui::{Event, NAVIGATION_SIGNAL};

use crate::audio_input::{InputMix, InputSettings, InputSource, MicrophoneGainStage};
use crate::mapping::{
    INPUT_MIX_BIAS_EVENT_ID, INPUT_MIX_CHANGED_EVENT_IDENTIFIER, INPUT_MIX_GAIN_EVENT_ID,
    INPUT_MIX_GAIN_STAGE_EVENT_ID, INPUT_MIX_MODE_EVENT_ID, INPUT_MIX_SOURCE_EVENT_ID,
    INPUT_MIX_STATUS_EVENT_ID,
};
use crate::{I2c1Bus, audio_input, dac_volume::INITIAL_DAC_VOLUME};
pub use crate::codec_filter_updates::{
    CODEC_FILTER_SIGNAL, CodecFilterConfiguration, CodecFilterSlope, CodecFilterType,
};

#[derive(Clone, Debug, PartialEq)]
pub enum CodecEvent {
    ChangeVolume(u8),
    ChangeDacVolume(u8),
    ConfigureFilter(CodecFilterConfiguration),
    SetSurroundEnabled(bool),
    SetSurroundDepth(u8),
    StepInputMode(bool),
    StepInputSource(bool),
    StepInputGain(bool),
    StepMicrophoneBias(bool),
    ToggleMicrophoneGainStage,
    RefreshInput,
}

pub static CODEC_SIGNAL: Channel<CriticalSectionRawMutex, CodecEvent, 50> = Channel::new();

const FILTER_RAMP_STEPS: u16 = 1;

fn interpolate_filter_control(start: u16, target: u16, step: u16) -> u16 {
    let delta = u32::from(start.abs_diff(target)) * u32::from(step) / u32::from(FILTER_RAMP_STEPS);
    let delta = u16::try_from(delta).expect("filter ramp delta fits in u16");
    if target >= start {
        start.saturating_add(delta)
    } else {
        start.saturating_sub(delta)
    }
}

async fn request_rx(mode: InputMix, sequence: &mut u32) -> bool {
    *sequence = sequence.wrapping_add(1);
    let id = *sequence;
    let enabled = mode.uses_rx();
    audio_input::RX_DESIRED.store(enabled, Ordering::Release);
    audio_input::RX_REQUEST.signal(audio_input::RxRequest { id, mode });
    match with_timeout(Duration::from_secs(5), async {
        loop {
            let response = audio_input::RX_RESPONSE.wait().await;
            if response.id == id {
                break response.success;
            }
        }
    })
    .await
    {
        Ok(success) => success,
        Err(_) => {
            println!("timed out waiting for I2S RX state change");
            false
        }
    }
}

async fn notify_input(settings: InputSettings, error: bool, unknown_mode: bool) {
    crate::encoder_highlights::update_input_microphone(settings.source == InputSource::Microphone);
    let mode = if unknown_mode {
        u16::MAX
    } else {
        match settings.mode {
            InputMix::Off => 0,
            InputMix::SoftwareNoEffects => 1,
            InputMix::Codec => 2,
            InputMix::SoftwareEffects => 3,
        }
    };
    let source = if error {
        u16::MAX
    } else {
        match settings.source {
            InputSource::Microphone => 0,
            InputSource::LineIn => 1,
        }
    };
    for (id, value) in [
        (INPUT_MIX_MODE_EVENT_ID, mode),
        (INPUT_MIX_SOURCE_EVENT_ID, source),
        (
            INPUT_MIX_GAIN_EVENT_ID,
            if error { u16::MAX } else { settings.gain_half_db() },
        ),
        (
            INPUT_MIX_GAIN_STAGE_EVENT_ID,
            match settings.microphone_gain_stage {
                MicrophoneGainStage::Preamp => 0,
                MicrophoneGainStage::Adc => 1,
            },
        ),
        (
            INPUT_MIX_BIAS_EVENT_ID,
            if error { u16::MAX } else { settings.microphone_bias_mv() },
        ),
        (INPUT_MIX_STATUS_EVENT_ID, u16::from(error)),
    ] {
        NAVIGATION_SIGNAL
            .send(Event {
                event_identifier: INPUT_MIX_CHANGED_EVENT_IDENTIFIER,
                id,
                value,
            })
            .await;
    }
}

async fn safe_input_off<I2C: embedded_hal_async::i2c::I2c>(
    codec: &mut SGTL5000<I2C>,
    sequence: &mut u32,
) -> bool
where
    I2C::Error: core::fmt::Debug,
{
    let rx_stopped = request_rx(InputMix::Off, sequence).await;
    let mixer_disabled = match codec.set_dap_mixer_enabled(false).await {
        Ok(()) => true,
        Err(error) => {
            println!("failed to disable codec input mixer: {:?}", error);
            false
        }
    };
    if !rx_stopped || !mixer_disabled {
        println!("input safe-off could not be confirmed; muting codec outputs");
        if let Err(error) = codec.mute_headphone().await {
            println!("failed to mute headphone output: {:?}", error);
        }
        if let Err(error) = codec.mute_lineout().await {
            println!("failed to mute line output: {:?}", error);
        }
        false
    } else {
        true
    }
}

async fn apply_input<I2C: embedded_hal_async::i2c::I2c>(
    codec: &mut SGTL5000<I2C>,
    settings: InputSettings,
    sequence: &mut u32,
) -> bool
where
    I2C::Error: core::fmt::Debug,
{
    if !request_rx(InputMix::Off, sequence).await {
        println!("failed to stop I2S RX before input transition");
        return false;
    }
    if let Err(error) = codec.set_dap_mixer_enabled(false).await {
        println!(
            "failed to disable codec mixer before input transition: {:?}",
            error
        );
        return false;
    }
    if let Err(error) = audio_input::configure_source(codec, settings).await {
        println!(
            "failed to configure codec input source or gain: {:?}",
            error
        );
        return false;
    }
    if let Err(error) = audio_input::configure_route(codec, settings.mode).await {
        println!("failed to configure codec input route: {:?}", error);
        return false;
    }
    if settings.mode.uses_rx() && !request_rx(settings.mode, sequence).await {
        println!("failed to start I2S RX for software input mixing");
        return false;
    }
    true
}

#[embassy_executor::task]
pub async fn codec_task(i2c_bus: &'static I2c1Bus) {
    let i2c_dev = I2cDevice::new(i2c_bus);
    let volume = 50;
    let mut sgtl500 = SGTL5000::new(i2c_dev);
    let mut initialized = false;
    for i in 0..10 {
        println!("Starting -:= > SGTL5000  ... {}x try ", i);
        let ready = sgtl500.ready().await;
        match ready {
            Ok(true) => {
                let _revision = sgtl500.get_chip_revision().await;
                println!(
                    "-:= > SGTL5000 :: Chip Revision {:?}",
                    _revision
                );
                let setup: Result<
                    (),
                    embassy_embedded_hal::shared_bus::I2cDeviceError<esp_hal::i2c::master::Error>,
                > = async {
                    sgtl500.init().await?;
                    sgtl500.power_up().await?;
                    sgtl500.headphone_volume(volume).await?;
                    if let Err(error) = sgtl500.dac_volume(INITIAL_DAC_VOLUME).await {
                        println!("failed to set initial DAC volume: {:?}", error);
                    }
                    sgtl500
                        .select_adc_input(driver_sgtl5000::AdcInputSources::Microphone)
                        .await?;
                    sgtl500.configure_microphone(MicrophoneGain::Db20).await?;
                    sgtl500.lineout_level(20).await?;
                    sgtl500.linein_level(10).await?;
                    audio_input::configure_codec(&mut sgtl500, InputMix::Off).await?;
                    Ok(())
                }
                .await;
                if let Err(error) = setup {
                    println!("failed to initialize codec audio routing: {:?}", error);
                    if let Err(error) = sgtl500.mute_headphone().await {
                        println!("failed to mute headphones after codec error: {:?}", error);
                    }
                    if let Err(error) = sgtl500.mute_lineout().await {
                        println!("failed to mute line out after codec error: {:?}", error);
                    }
                    return;
                }
                if let Err(error) = sgtl500.set_parametric_eq_enabled(false).await {
                    println!(
                        "failed to bypass the external filter during startup: {:?}",
                        error
                    );
                }
                if let Err(error) = sgtl500.set_surround_depth(3).await {
                    println!("failed to set surround depth: {:?}", error);
                }
                if let Err(error) = sgtl500.set_surround_enabled(true).await {
                    println!("failed to enable surround: {:?}", error);
                }

                 if let Err(error) = sgtl500.set_surround_mode(SurroundMode::Stereo).await {
                    println!("failed to enable surround mode: {:?}", error);
                }

                // sgtl500.enable_bass_enhance().await;
                let _revision = sgtl500.get_chip_revision().await;
                println!(
                    "-:= > SGTL5000 ::Setup Complete {:?}",
                    _revision
                );
                initialized = true;
                break;
            }
            Ok(false) | Err(_) => {
                Timer::after(Duration::from_millis(1000)).await;
            }
        }
    }
    if !initialized {
        println!("failed to detect SGTL5000 codec after 10 attempts");
        return;
    }

    let mut external_filter_enabled = false;
    let mut current_filter_configuration = None;
    let mut input_settings = InputSettings::default();
    let mut input_sequence = 0;
    let mut input_error = false;
    let mut input_fatal = false;
    loop {
        let event = match select(
            audio_input::RX_FAULT.wait(),
            select(CODEC_FILTER_SIGNAL.wait(), CODEC_SIGNAL.receive()),
        )
        .await
        {
            Either::First(()) => {
                println!("I2S RX failed; disabling input mixing");
                input_settings.mode = InputMix::Off;
                input_fatal |= !safe_input_off(&mut sgtl500, &mut input_sequence).await;
                input_error = true;
                notify_input(input_settings, true, input_fatal).await;
                continue;
            }
            Either::Second(Either::First(configuration)) => CodecEvent::ConfigureFilter(configuration),
            Either::Second(Either::Second(event)) => event,
        };
        match event {
            CodecEvent::ChangeVolume(value) => {
                if input_fatal {
                    println!("headphone output remains muted after input routing failure");
                    continue;
                }
                let _ = sgtl500.mute_headphone().await;
                if let Err(error) = sgtl500.headphone_volume(value).await {
                    println!("failed to change headphone volume: {:?}", error);
                }
                  let _ = sgtl500.unmute_headphone().await;
            }
            CodecEvent::ChangeDacVolume(value) => {
                if let Err(error) = sgtl500.dac_volume(value).await {
                    println!("failed to change DAC volume: {:?}", error);
                }
            }
            CodecEvent::SetSurroundEnabled(enabled) => {
                if let Err(error) = sgtl500.set_surround_enabled(enabled).await {
                    println!("failed to change surround state: {:?}", error);
                }
            }
            CodecEvent::SetSurroundDepth(depth) => {
                let depth = depth.clamp(1, 7);
                if let Err(error) = sgtl500.set_surround_depth(depth).await {
                    println!("failed to change surround depth: {:?}", error);
                }
            }
            CodecEvent::StepInputMode(clockwise)
            | CodecEvent::StepInputSource(clockwise)
            | CodecEvent::StepInputGain(clockwise)
            | CodecEvent::StepMicrophoneBias(clockwise) => {
                let mut requested = input_settings;
                match event {
                    CodecEvent::StepInputMode(_) => requested.step_mode(clockwise),
                    CodecEvent::StepInputSource(_) => requested.step_source(),
                    CodecEvent::StepInputGain(_) => requested.step_gain(clockwise),
                    CodecEvent::StepMicrophoneBias(_) => requested.step_microphone_bias(clockwise),
                    _ => unreachable!("matched an input control event"),
                }
                if input_fatal {
                    println!("input routing requires a restart after a safe-off failure");
                } else if requested != input_settings {
                    if apply_input(&mut sgtl500, requested, &mut input_sequence).await {
                        input_settings = requested;
                        input_error = false;
                    } else {
                        input_settings.mode = InputMix::Off;
                        input_fatal = !safe_input_off(&mut sgtl500, &mut input_sequence).await;
                        input_error = true;
                    }
                }
                notify_input(input_settings, input_error, input_fatal).await;
            }
            CodecEvent::ToggleMicrophoneGainStage => {
                if !input_fatal {
                    input_settings.toggle_microphone_gain_stage();
                }
                notify_input(input_settings, input_error, input_fatal).await;
            }
            CodecEvent::RefreshInput => notify_input(input_settings, input_error, input_fatal).await,
            CodecEvent::ConfigureFilter(configuration) => {
                if !configuration.enabled {
                    if external_filter_enabled {
                        if let Err(error) = sgtl500.set_parametric_eq_enabled(false).await {
                            println!("failed to bypass the external filter: {:?}", error);
                            continue;
                        }
                        external_filter_enabled = false;
                    }
                    current_filter_configuration = Some(configuration);
                    continue;
                }

                if external_filter_enabled && current_filter_configuration == Some(configuration) {
                    continue;
                }
                let ramp_from = current_filter_configuration.unwrap_or(configuration);
                let ramp_steps = if external_filter_enabled
                    && ramp_from.slope == configuration.slope
                    && ramp_from.filter_type == configuration.filter_type
                {
                    FILTER_RAMP_STEPS
                } else {
                    1
                };
                let mut configuration_succeeded = true;
                for step in 1..=ramp_steps {
                    let step_configuration = if ramp_steps > 1 {
                        CodecFilterConfiguration {
                            enabled: true,
                            cutoff: interpolate_filter_control(
                                ramp_from.cutoff,
                                configuration.cutoff,
                                step,
                            ),
                            resonance: interpolate_filter_control(
                                ramp_from.resonance,
                                configuration.resonance,
                                step,
                            ),
                            filter_type: configuration.filter_type,
                            slope: configuration.slope,
                        }
                    } else {
                        configuration
                    };
                    let slope = match step_configuration.slope {
                        CodecFilterSlope::Db12 => LowPassSlope::Db12,
                        CodecFilterSlope::Db24 => LowPassSlope::Db24,
                    };
                    let filter_type = match step_configuration.filter_type {
                        CodecFilterType::LowPass => FilterType::LowPass,
                        CodecFilterType::HighPass => FilterType::HighPass,
                        CodecFilterType::BandPass => FilterType::BandPass,
                        CodecFilterType::Notch => FilterType::Notch,
                        CodecFilterType::LowShelf => FilterType::LowShelf,
                        CodecFilterType::HighShelf => FilterType::HighShelf,
                    };
                    match sgtl500
                        .configure_filter_with_slope(
                            step_configuration.cutoff,
                            step_configuration.resonance,
                            filter_type,
                            slope,
                        )
                        .await
                    {
                        Ok(()) => {
                            current_filter_configuration = Some(step_configuration);
                            if external_filter_enabled && step < ramp_steps {
                                Timer::after(Duration::from_millis(2)).await;
                            }
                        }
                        Err(FilterError::Parameters(error)) if external_filter_enabled => {
                            println!(
                                "skipping an unsupported external filter ramp step: {:?}",
                                error
                            );
                        }
                        Err(error) => {
                            println!("failed to configure the external filter: {:?}", error);
                            configuration_succeeded = false;
                            if external_filter_enabled {
                                if let Err(bypass_error) =
                                    sgtl500.set_parametric_eq_enabled(false).await
                                {
                                    println!(
                                        "failed to bypass the external filter after a configuration error: {:?}",
                                        bypass_error
                                    );
                                } else {
                                    external_filter_enabled = false;
                                }
                            }
                            break;
                        }
                    }
                }

                if configuration_succeeded && !external_filter_enabled {
                    if let Err(error) = sgtl500.set_parametric_eq_enabled(true).await {
                        println!("failed to enable the external filter: {:?}", error);
                    } else {
                        external_filter_enabled = true;
                    }
                }
            }
        }
    }
}
