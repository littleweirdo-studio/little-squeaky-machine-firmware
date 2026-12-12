#![no_std]
#![no_main]

esp_bootloader_esp_idf::esp_app_desc!();

#[cfg(test)]
#[embedded_test::tests]
mod tests {
    use esp_hal::{
        delay::Delay,
        rmt::{Rmt, RmtConfig, TxConfig},
        time::Rate,
    };
    use esp_hal_smartled::{RmtSmartLeds, Timing, buffer_size, color_order::Grb};
    use smart_leds::{RGB8, SmartLedsWrite, colors};

    const LED_COUNT: usize = 33;
    const LEVEL: u8 = 32;

    #[test]
    #[timeout(120)]
    fn all_leds_cycle_colors_and_white_brightness_together() {
        let peripherals = esp_hal::init(esp_hal::Config::default());
        let rmt = Rmt::new(peripherals.RMT, RmtConfig::default()).expect("failed to initialize RMT");
        let channel = rmt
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
            .expect("failed to configure RMT channel");
        let mut leds = RmtSmartLeds::<{ buffer_size::<RGB8>(LED_COUNT) }, _, RGB8, Grb>::new(
            Timing {
                time_0_high: 400,
                time_0_low: 850,
                time_1_high: 850,
                time_1_low: 400,
                reset_us: 300,
            },
            channel,
            peripherals.GPIO21,
        )
        .expect("failed to configure LED output");
        let delay = Delay::new();
        let mut data = [colors::BLACK; LED_COUNT];
        leds.write(data.iter().copied())
            .expect("failed to clear LED chain");

        for color in [
            RGB8::new(LEVEL, 0, 0),
            RGB8::new(0, LEVEL, 0),
            RGB8::new(0, 0, LEVEL),
            RGB8::new(LEVEL, LEVEL, LEVEL),
        ] {
            data.fill(color);
            leds.write(data.iter().copied())
                .expect("failed to write LED color");
            delay.delay_millis(4_000);
        }

        for step in 1u16..=10 {
            let level =
                u8::try_from((step * 255 + 5) / 10).expect("brightness level must fit in a byte");
            data.fill(RGB8::new(level, level, level));
            leds.write(data.iter().copied())
                .expect("failed to write LED brightness");
            delay.delay_millis(4_000);
        }

        data.fill(colors::BLACK);
        leds.write(data.iter().copied())
            .expect("failed to clear LED chain");
    }
}
