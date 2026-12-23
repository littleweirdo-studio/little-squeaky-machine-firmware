extern crate alloc;

use driver_sgtl5000::{DacInput, DapInput, FilterError, FilterType, LowPassSlope, SGTL5000, SurroundMode};
use embassy_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
use embassy_futures::select::{Either, select};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, channel::Channel};
use embassy_time::{Duration, Timer};
use esp_alloc as _;
use esp_println::println;

use crate::{I2c1Bus, dac_volume::INITIAL_DAC_VOLUME};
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

#[embassy_executor::task]
pub async fn codec_task(i2c_bus: &'static I2c1Bus) {
    let i2c_dev = I2cDevice::new(i2c_bus);
    let volume = 50;
    let mut sgtl500 = SGTL5000::new(i2c_dev);
    for i in 0..10 {
        println!("Starting -:= > SGTL5000  ... {}x try ", i);
        let ready = sgtl500.ready().await;
        match ready {
            Ok(_) => {
                let _revision = sgtl500.get_chip_revision().await;
                println!(
                    "-:= > SGTL5000 :: Chip Revision {:?}",
                    _revision
                );
                let _init_result = sgtl500.init().await;
                println!("-:= > SGTL5000 :: Codec init {:?}", _init_result);
                let _power_up_result = sgtl500.power_up().await;
                println!(
                    "-:= > SGTL5000 :: Codec power_up {:?}",
                    _power_up_result
                );
                let _ = sgtl500.headphone_volume(volume).await;
                if let Err(error) = sgtl500.dac_volume(INITIAL_DAC_VOLUME).await {
                    println!("failed to set initial DAC volume: {:?}", error);
                }
                let _ = sgtl500
                    .select_adc_input(driver_sgtl5000::AdcInputSources::Microphone)
                    .await;
                let _ = sgtl500.set_microphone_gain(20).await;
                let _ = sgtl500.lineout_level(20).await;
                let _ = sgtl500.linein_level(10).await;
                let _ = sgtl500.enable_audio_processing().await;

                let _ = sgtl500.set_dap_powered(true).await;
                if let Err(error) = sgtl500.set_parametric_eq_enabled(false).await {
                    println!(
                        "failed to bypass the external filter during startup: {:?}",
                        error
                    );
                }
                let _ = sgtl500
                    .set_dap_input(DapInput::I2s)
                    .await
                    .map_err(FilterError::I2c);
                let _ = sgtl500
                    .set_dap_enabled(true)
                    .await
                    .map_err(FilterError::I2c);
                let _ = sgtl500
                    .set_dac_input(DacInput::Dap)
                    .await
                    .map_err(FilterError::I2c);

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
                break;
            }
            Err(_) => {
                Timer::after(Duration::from_millis(1000)).await;
            }
        }
    }

    let mut external_filter_enabled = false;
    let mut current_filter_configuration = None;
    loop {
        let event = match select(CODEC_FILTER_SIGNAL.wait(), CODEC_SIGNAL.receive()).await {
            Either::First(configuration) => CodecEvent::ConfigureFilter(configuration),
            Either::Second(event) => event,
        };
        match event {
            CodecEvent::ChangeVolume(value) => {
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
