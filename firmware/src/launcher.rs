#![no_std]
#![no_main]

mod app_image;
mod boot_selection;
#[path = "../../firmware_performance/src/encoder_navigation.rs"]
mod encoder_navigation;

use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use embedded_graphics::{
    Drawable,
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::BinaryColor,
    prelude::Point,
    text::Text,
};
use esp_backtrace as _;
use esp_bootloader_idf::partitions::AppPartitionSubType;
use esp_hal::{
    flash::{Config as FlashConfig, Flash},
    gpio::{Input, InputConfig, Pull},
    system::software_reset,
    timer::timg::TimerGroup,
};
use ssd1306::{
    I2CDisplayInterface, Ssd1306Async, prelude::DisplayRotation, size::DisplaySize128x64,
};

use esp_bootloader_esp_idf as esp_bootloader_idf;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(_spawner: Spawner) {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let timg = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg.timer0);

    let i2c_config =
        esp_hal::i2c::master::Config::default().with_frequency(esp_hal::time::Rate::from_khz(400));
    let i2c = match esp_hal::i2c::master::I2c::new(peripherals.I2C0, i2c_config) {
        Ok(i2c) => i2c
            .with_sda(peripherals.GPIO47)
            .with_scl(peripherals.GPIO48)
            .into_async(),
        Err(error) => {
            esp_println::println!("launcher I2C initialization failed: {error:?}");
            return;
        }
    };
    let mut display = Ssd1306Async::new(
        I2CDisplayInterface::new(i2c),
        DisplaySize128x64,
        DisplayRotation::Rotate180,
    )
    .into_buffered_graphics_mode();
    if let Err(error) = display
        .init_with_addr_mode(ssd1306::command::AddrMode::Horizontal)
        .await
    {
        esp_println::println!("launcher display initialization failed: {error:?}");
        return;
    }

    let mut flash = match Flash::new(peripherals.FLASH, FlashConfig::default()) {
        Ok(flash) => flash,
        Err(error) => {
            esp_println::println!("launcher flash initialization failed: {error:?}");
            let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
            let _ = Text::new("FLASH INIT FAILED", Point::new(1, 16), style).draw(&mut display);
            if let Err(display_error) = display.flush().await {
                esp_println::println!("launcher display update failed: {display_error:?}");
            }
            return;
        }
    };
    let input_config = InputConfig::default().with_pull(Pull::Up);
    let encoder_a = Input::new(peripherals.GPIO43, input_config);
    let encoder_b = Input::new(peripherals.GPIO44, input_config);
    let button = Input::new(peripherals.GPIO0, input_config);
    let mut encoder =
        encoder_navigation::EncoderNavigation::new(encoder_a.is_high(), encoder_b.is_high());
    let apps = [
        AppPartitionSubType::Ota0,
        AppPartitionSubType::Ota1,
        AppPartitionSubType::Ota2,
    ];
    let mut available = [false; 3];
    let mut status = "";
    for (index, app) in apps.iter().enumerate() {
        match boot_selection::image_available(&mut flash, *app) {
            Ok(found) => available[index] = found,
            Err(error) => {
                esp_println::println!("cannot inspect app {}: {error:?}", index + 1);
                status = "Flash read error";
            }
        }
    }
    let names = ["Synth", "App 2", "App 3"];
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let mut selected = 0;
    let mut pressed_samples = 0u8;
    let mut pressed = false;
    let mut redraw = true;
    loop {
        if redraw {
            display.clear_buffer();
            let _ = Text::new("SELECT APPLICATION", Point::new(1, 9), style).draw(&mut display);
            for index in 0..apps.len() {
                let y = 22 + index as i32 * 11;
                let _ = Text::new(
                    if selected == index { ">" } else { " " },
                    Point::new(1, y),
                    style,
                )
                .draw(&mut display);
                let _ = Text::new(names[index], Point::new(13, y), style).draw(&mut display);
                if !available[index] {
                    let _ = Text::new("(unavail)", Point::new(62, y), style).draw(&mut display);
                }
            }
            let _ = Text::new(status, Point::new(1, 62), style).draw(&mut display);
            match display.flush().await {
                Ok(()) => redraw = false,
                Err(error) => {
                    esp_println::println!("launcher display update failed: {error:?}");
                    Timer::after(Duration::from_millis(100)).await;
                }
            }
        }

        if let Some(clockwise) = encoder.update(encoder_a.is_high(), encoder_b.is_high()) {
            selected = encoder_navigation::scroll(selected, apps.len(), clockwise);
            status = "";
            redraw = true;
        }
        if button.is_low() {
            pressed_samples = pressed_samples.saturating_add(1);
            if pressed_samples >= 5 && !pressed {
                pressed = true;
                if !available[selected] {
                    status = "App unavailable";
                } else {
                    match boot_selection::select_app(&mut flash, apps[selected]) {
                        Ok(()) => {
                            // GPIO0 is a boot strap pin; wait until M is released before reset.
                            while button.is_low() {
                                Timer::after(Duration::from_millis(10)).await;
                            }
                            Timer::after(Duration::from_millis(30)).await;
                            software_reset();
                        }
                        Err(error) => {
                            esp_println::println!("app selection failed: {error:?}");
                            status = "Selection failed";
                        }
                    }
                }
                redraw = true;
            }
        } else {
            pressed_samples = 0;
            pressed = false;
        }
        Timer::after(Duration::from_millis(1)).await;
    }
}
