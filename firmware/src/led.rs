use crate::REVISION_4;
use embassy_futures::select::{Either, select};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;

use esp_backtrace as _;
use esp_hal::peripherals::Peripherals;
use esp_hal::{rmt::Rmt, time::Rate};
use esp_hal_smartled::{SmartLedsAdapter, smart_led_buffer};
use smart_leds::{RGB8, SmartLedsWrite, brightness, colors, gamma};

// channel for sharing led update message between tasks and processes running on different cores.
#[derive(Debug)]
pub struct LedMessage {
    pub color: RGB8,
    pub id: u8,
}

pub static LED_MESSAGE_CHANNEL: Channel<CriticalSectionRawMutex, LedMessage, 10> = Channel::new();
pub static LED_BRIGHTNESS_CHANNEL: Channel<CriticalSectionRawMutex, u8, 1> = Channel::new();
pub static LED_POWER_CHANNEL: Channel<CriticalSectionRawMutex, bool, 1> = Channel::new();

// Revision 4 boards lack the first two leds (LED_ID_GENERAL_0/1); logical ids stay
// the same and are shifted down by this amount when addressing the chain.
const LED_ID_OFFSET: usize = if REVISION_4 { 2 } else { 0 };
// total leds in the led chains
pub const AMOUNT_OF_LEDS: usize = 35 - LED_ID_OFFSET;

fn set_led(data: &mut [RGB8; AMOUNT_OF_LEDS], logical_id: usize, color: RGB8) {
    if let Some(slot) = logical_id
        .checked_sub(LED_ID_OFFSET)
        .and_then(|index| data.get_mut(index))
    {
        *slot = color;
    }
}
// initial brightness of the leds
pub const INITIAL_BRIGHTNESS: u8 = 10;
// the two leds left of encoders
pub const LED_ID_GENERAL_0: usize = 0;
pub const LED_ID_GENERAL_1: usize = 1;
// the leds below the four encoders
pub const LED_ID_ENCODER_0: usize = 27;
pub const LED_ID_ENCODER_1: usize = 28;
pub const LED_ID_ENCODER_2: usize = 29;
pub const LED_ID_ENCODER_3: usize = 30;

#[embassy_executor::task]
pub async fn led_task() {
    /*
    | Pin | 21 | RMT | 💡 Led controller |
     */
    let rmt;
    let led_pin;
    unsafe {
        let peripherals: Peripherals = Peripherals::steal();
        let freq = Rate::from_mhz(80);
        rmt = Rmt::new(peripherals.RMT, freq).unwrap();
        led_pin = peripherals.GPIO21;
    }

    let mut rmt_buffer = smart_led_buffer!(AMOUNT_OF_LEDS);
    let mut led = SmartLedsAdapter::new(rmt.channel0, led_pin, &mut rmt_buffer);
    let mut data: [RGB8; AMOUNT_OF_LEDS] = [colors::BLACK; AMOUNT_OF_LEDS];
    set_led(&mut data, LED_ID_GENERAL_0, colors::GREEN);
    set_led(&mut data, LED_ID_GENERAL_1, colors::YELLOW);

    set_led(&mut data, LED_ID_ENCODER_0, colors::PINK);
    set_led(&mut data, LED_ID_ENCODER_1, colors::PINK);
    set_led(&mut data, LED_ID_ENCODER_2, colors::PINK);
    set_led(&mut data, LED_ID_ENCODER_3, colors::PINK);

    let mut brightness_level = INITIAL_BRIGHTNESS;
    let mut leds_enabled = true;
    led.write(brightness(
        gamma(
            data.iter()
                .cloned()
                .map(|color| if leds_enabled { color } else { colors::BLACK }),
        ),
        brightness_level,
    ))
    .unwrap();

    loop {
        match select(
            LED_MESSAGE_CHANNEL.receive(),
            select(
                LED_BRIGHTNESS_CHANNEL.receive(),
                LED_POWER_CHANNEL.receive(),
            ),
        )
        .await
        {
            Either::First(message) => set_led(&mut data, message.id as usize, message.color),
            Either::Second(Either::First(new_brightness)) => brightness_level = new_brightness,
            Either::Second(Either::Second(enabled)) => leds_enabled = enabled,
        }

        led.write(brightness(
            gamma(data.iter().cloned().map(
                |color| {
                    if leds_enabled { color } else { colors::BLACK }
                },
            )),
            brightness_level,
        ))
        .unwrap();
    }
}
