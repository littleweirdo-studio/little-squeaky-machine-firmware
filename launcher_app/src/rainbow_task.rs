use embassy_time::Duration;
use esp_hal::{
    rmt::{Rmt, TxConfig},
    time::Rate,
};
use esp_hal_smartled::{RmtSmartLeds, Timing, buffer_size, color_order::Grb};
use smart_leds::{RGB8, SmartLedsWrite};

const LED_COUNT: usize = 33;
pub(super) const FRAME_INTERVAL: Duration = Duration::from_millis(35);
const MIN_BRIGHTNESS: u8 = 12;
const MAX_BRIGHTNESS: u8 = 96;
const DIM_BRIGHTNESS: u8 = 6;
const BRIGHTNESS_STEP: u8 = 2;
const HUE_STEP: u8 = 8;

#[derive(Debug)]
pub(super) enum InitializationError {
    Channel,
    Output,
}

pub(super) fn initialize<'a, 'd>(
    rmt: &'a Rmt<'d>,
    channels: (
        esp_hal::peripherals::RMT_CH0<'a>,
        esp_hal::peripherals::RMT_CH1<'a>,
        esp_hal::peripherals::RMT_CH2<'a>,
        esp_hal::peripherals::RMT_CH3<'a>,
        esp_hal::peripherals::RMT_CH4<'a>,
        esp_hal::peripherals::RMT_CH5<'a>,
        esp_hal::peripherals::RMT_CH6<'a>,
        esp_hal::peripherals::RMT_CH7<'a>,
    ),
    led_pin: esp_hal::peripherals::GPIO21<'a>,
) -> Result<
    impl SmartLedsWrite<Color = RGB8, Error = esp_hal_smartled::AdapterError> + 'a,
    InitializationError,
> {
    let channel = rmt
        .tx_channel(
            channels,
            TxConfig::default().with_tick_rate(Rate::from_mhz(80)),
        )
        .map_err(|_| InitializationError::Channel)?;

    let mut leds = RmtSmartLeds::<{ buffer_size::<RGB8>(LED_COUNT) }, _, RGB8, Grb>::new(
        Timing {
            time_0_high: 400,
            time_0_low: 850,
            time_1_high: 850,
            time_1_low: 400,
            reset_us: 300,
        },
        channel,
        led_pin,
    )
    .map_err(|_| InitializationError::Output)?;
    let black = [RGB8::new(0, 0, 0); LED_COUNT];
    leds.write(black.iter().copied())
        .map_err(|_| InitializationError::Output)?;
    Ok(leds)
}

pub(super) struct RainbowAnimation {
    hue: u8,
    brightness: u8,
    brightening: bool,
}

impl RainbowAnimation {
    pub(super) const fn new() -> Self {
        Self {
            hue: 0,
            brightness: MIN_BRIGHTNESS,
            brightening: true,
        }
    }

    pub(super) fn advance<L>(&mut self, leds: &mut L) -> Result<(), L::Error>
    where
        L: SmartLedsWrite<Color = RGB8>,
    {
        write_frame(leds, self.hue, self.brightness)?;
        self.hue = self.hue.wrapping_add(1);
        if self.brightening {
            self.brightness = self.brightness.saturating_add(BRIGHTNESS_STEP);
            if self.brightness >= MAX_BRIGHTNESS {
                self.brightness = MAX_BRIGHTNESS;
                self.brightening = false;
            }
        } else {
            self.brightness = self.brightness.saturating_sub(BRIGHTNESS_STEP);
            if self.brightness <= MIN_BRIGHTNESS {
                self.brightness = MIN_BRIGHTNESS;
                self.brightening = true;
            }
        }
        Ok(())
    }

    pub(super) fn dim<L>(&self, leds: &mut L) -> Result<(), L::Error>
    where
        L: SmartLedsWrite<Color = RGB8>,
    {
        write_frame(leds, self.hue, DIM_BRIGHTNESS)
    }
}

fn write_frame<L>(leds: &mut L, hue: u8, brightness: u8) -> Result<(), L::Error>
where
    L: SmartLedsWrite<Color = RGB8>,
{
    let mut frame = [RGB8::new(0, 0, 0); LED_COUNT];
    for (index, pixel) in frame.iter_mut().enumerate() {
        let hue_offset = (index as u8).wrapping_mul(HUE_STEP);
        *pixel = scale_color(rainbow(hue.wrapping_add(hue_offset)), brightness);
    }
    leds.write(frame.iter().copied())
}

fn rainbow(hue: u8) -> RGB8 {
    match hue / 85 {
        0 => RGB8::new(255 - hue * 3, hue * 3, 0),
        1 => {
            let hue = hue - 85;
            RGB8::new(0, 255 - hue * 3, hue * 3)
        }
        _ => {
            let hue = hue - 170;
            RGB8::new(hue * 3, 0, 255 - hue * 3)
        }
    }
}

fn scale_color(color: RGB8, brightness: u8) -> RGB8 {
    let scale = |channel: u8| (u16::from(channel) * u16::from(brightness) / 255) as u8;
    RGB8::new(scale(color.r), scale(color.g), scale(color.b))
}
