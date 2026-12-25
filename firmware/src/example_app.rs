#![no_std]
#![no_main]

mod app_image;
mod boot_selection;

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
use esp_hal::{
    flash::{Config as FlashConfig, Flash},
    gpio::{Input, InputConfig, Pull},
    system::software_reset,
    timer::timg::TimerGroup,
};
use ssd1306::{
    I2CDisplayInterface, Ssd1306Async, prelude::DisplayRotation, size::DisplaySize128x64,
};

esp_bootloader_esp_idf::esp_app_desc!(
    env!("CARGO_PKG_VERSION"),
    "lsm_app_example",
    esp_bootloader_esp_idf::BUILD_TIME,
    esp_bootloader_esp_idf::BUILD_DATE,
    esp_bootloader_esp_idf::ESP_IDF_COMPATIBLE_VERSION,
    esp_bootloader_esp_idf::MMU_PAGE_SIZE,
    0,
    u16::MAX,
    esp_bootloader_esp_idf::SECURE_VERSION
);

#[esp_rtos::main]
async fn main(_spawner: Spawner) {
    esp_println::logger::init_logger_from_env();
    esp_println::println!("⡇ ⡇⢹⠁⢹⠁⡇ ⣏⡉ ⢎⡑⡎⢱⡇⢸⣏⡉⣎⣱⣇⠜⢇⢸ ⡷⢾⣎⣱⡎⠑⣇⣸⡇⡷⣸⣏⡉");
    esp_println::println!("⠧⠤⠇⠸ ⠸ ⠧⠤⠧⠤ ⠢⠜⠣⠪⠣⠜⠧⠤⠇⠸⠇⠱ ⠇ ⠇⠸⠇⠸⠣⠔⠇⠸⠇⠇⠹⠧⠤");
    esp_println::println!("App Example {}\n", env!("CARGO_PKG_VERSION"));

    let peripherals = esp_hal::init(esp_hal::Config::default());
    let timer = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timer.timer0);

    let i2c_config =
        esp_hal::i2c::master::Config::default().with_frequency(esp_hal::time::Rate::from_khz(400));
    let i2c = match esp_hal::i2c::master::I2c::new(peripherals.I2C0, i2c_config) {
        Ok(i2c) => i2c
            .with_sda(peripherals.GPIO47)
            .with_scl(peripherals.GPIO48)
            .into_async(),
        Err(error) => {
            esp_println::println!("example app I2C initialization failed: {error:?}");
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
        esp_println::println!("example app display initialization failed: {error:?}");
        return;
    }

    let mut flash = match Flash::new(peripherals.FLASH, FlashConfig::default()) {
        Ok(flash) => flash,
        Err(error) => {
            esp_println::println!("example app flash initialization failed: {error:?}");
            let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
            let _ = Text::new("FLASH INIT FAILED", Point::new(1, 16), style).draw(&mut display);
            if let Err(display_error) = display.flush().await {
                esp_println::println!("example app display update failed: {display_error:?}");
            }
            return;
        }
    };
    let button = Input::new(
        peripherals.GPIO0,
        InputConfig::default().with_pull(Pull::Up),
    );
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let mut pressed_samples = 0u8;
    let mut pressed = false;
    let mut status = "";
    let mut redraw = true;

    loop {
        if redraw {
            display.clear_buffer();
            let _ = Text::new("EXAMPLE APP", Point::new(1, 14), style).draw(&mut display);
            let _ = Text::new("Press M for launcher", Point::new(1, 32), style).draw(&mut display);
            let _ = Text::new(status, Point::new(1, 50), style).draw(&mut display);
            match display.flush().await {
                Ok(()) => redraw = false,
                Err(error) => {
                    esp_println::println!("example app display update failed: {error:?}");
                    Timer::after(Duration::from_millis(100)).await;
                }
            }
        }

        if button.is_low() {
            pressed_samples = pressed_samples.saturating_add(1);
            if pressed_samples >= 5 && !pressed {
                pressed = true;
                match boot_selection::select_launcher(&mut flash) {
                    Ok(()) => {
                        // GPIO0 is a boot strap pin; release M before restarting.
                        while button.is_low() {
                            Timer::after(Duration::from_millis(10)).await;
                        }
                        Timer::after(Duration::from_millis(30)).await;
                        software_reset();
                    }
                    Err(error) => {
                        esp_println::println!("example app could not select launcher: {error:?}");
                        status = "Return failed";
                        redraw = true;
                    }
                }
            }
        } else {
            pressed_samples = 0;
            pressed = false;
        }
        Timer::after(Duration::from_millis(1)).await;
    }
}
