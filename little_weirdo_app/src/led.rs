use crate::{
    REVISION_4,
    encoder_highlights::{ENCODER_LED_IDS, led_color},
    mapping::INITIAL_LED_COLOR_INDEX,
    note_leds::render_leds,
};
use embassy_futures::select::{Either, select};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use embassy_sync::signal::Signal;

use esp_backtrace as _;
use esp_hal::peripherals::Peripherals;
use esp_hal::{
    rmt::{Rmt, RmtConfig, TxConfig},
    time::Rate,
};
use esp_hal_smartled::{RmtSmartLeds, Timing, buffer_size, color_order::Grb};
use smart_leds::{RGB8, SmartLedsWrite, colors};

// channel for sharing led update message between tasks and processes running on different cores.
#[derive(Debug)]
pub struct LedMessage {
    pub color: RGB8,
    pub id: u8,
}

pub static LED_MESSAGE_CHANNEL: Channel<CriticalSectionRawMutex, LedMessage, 10> = Channel::new();
pub static LED_BRIGHTNESS_CHANNEL: Channel<CriticalSectionRawMutex, u8, 1> = Channel::new();
pub static LED_POWER_CHANNEL: Channel<CriticalSectionRawMutex, bool, 1> = Channel::new();
pub static LED_NOTE_COLOR_CHANNEL: Signal<CriticalSectionRawMutex, RGB8> = Signal::new();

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
#[embassy_executor::task]
pub async fn led_task() {
    /*
    | Pin | 21 | RMT | 💡 Led controller |
     */
    let rmt;
    let channel;
    let led_pin;
    unsafe {
        let peripherals: Peripherals = Peripherals::steal();
        rmt = Rmt::new(peripherals.RMT, RmtConfig::default()).unwrap();
        channel = rmt
            .tx_channel(
                (
                    peripherals.RMT_CH0,
                    peripherals.RMT_CH1,
                    peripherals.RMT_CH2,
                    peripherals.RMT_CH3,
                    peripherals.RMT_CH4,
                    peripherals.RMT_CH5,
                    peripherals.RMT_CH6,
                    peripherals.RMT_CH7,
                ),
                TxConfig::default().with_tick_rate(Rate::from_mhz(80)),
            )
            .unwrap();
        led_pin = peripherals.GPIO21;
    }

    let mut led = RmtSmartLeds::<{ buffer_size::<RGB8>(AMOUNT_OF_LEDS) }, _, RGB8, Grb>::new(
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
    .expect("failed to configure LED output");
    let mut data: [RGB8; AMOUNT_OF_LEDS] = [colors::BLACK; AMOUNT_OF_LEDS];
    set_led(&mut data, LED_ID_GENERAL_0, colors::GREEN);
    set_led(&mut data, LED_ID_GENERAL_1, colors::YELLOW);

    for id in ENCODER_LED_IDS {
        set_led(&mut data, usize::from(id), colors::PINK);
    }

    let mut brightness_level = INITIAL_BRIGHTNESS;
    let mut leds_enabled = true;
    let mut idle_note_color = led_color(INITIAL_LED_COLOR_INDEX);
    if let Err(error) = led.write(render_leds(
        &data,
        LED_ID_OFFSET,
        idle_note_color,
        brightness_level,
        leds_enabled,
    )) {
        esp_println::println!("LED transmission failed: {:?}", error);
    }

    loop {
        match select(
            LED_MESSAGE_CHANNEL.receive(),
            select(
                LED_BRIGHTNESS_CHANNEL.receive(),
                select(LED_POWER_CHANNEL.receive(), LED_NOTE_COLOR_CHANNEL.wait()),
            ),
        )
        .await
        {
            Either::First(message) => set_led(&mut data, message.id as usize, message.color),
            Either::Second(Either::First(new_brightness)) => brightness_level = new_brightness,
            Either::Second(Either::Second(Either::First(enabled))) => leds_enabled = enabled,
            Either::Second(Either::Second(Either::Second(color))) => idle_note_color = color,
        }

        if let Err(error) = led.write(render_leds(
            &data,
            LED_ID_OFFSET,
            idle_note_color,
            brightness_level,
            leds_enabled,
        )) {
            esp_println::println!("LED transmission failed: {:?}", error);
        }
    }
}
