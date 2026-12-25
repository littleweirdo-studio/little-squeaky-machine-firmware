#![no_std]
#![no_main]

#[path = "../../synth_app/src/app_image.rs"]
mod app_image;
#[path = "../../synth_app/src/boot_selection.rs"]
mod boot_selection;
#[path = "../../firmware_performance/src/encoder_navigation.rs"]
mod encoder_navigation;
mod launcher_menu;
mod launcher_splash;
#[path = "../../synth_app/src/welcome.rs"]
mod welcome;

use embassy_executor::Spawner;
use embassy_time::{Duration, Instant, Timer};
use embedded_graphics::{
    Drawable,
    mono_font::MonoTextStyle,
    pixelcolor::BinaryColor,
    prelude::{Point, Primitive, Size},
    primitives::{PrimitiveStyle, Rectangle},
    text::Text,
};
use embedded_graphics_unicodefonts::MONO_6X10;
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
    esp_println::logger::init_logger_from_env();
    esp_println::println!("⡇ ⡇⢹⠁⢹⠁⡇ ⣏⡉ ⢎⡑⡎⢱⡇⢸⣏⡉⣎⣱⣇⠜⢇⢸ ⡷⢾⣎⣱⡎⠑⣇⣸⡇⡷⣸⣏⡉");
    esp_println::println!("⠧⠤⠇⠸ ⠸ ⠧⠤⠧⠤ ⠢⠜⠣⠪⠣⠜⠧⠤⠇⠸⠇⠱ ⠇ ⠇⠸⠇⠸⠣⠔⠇⠸⠇⠇⠹⠧⠤");
    esp_println::println!("Launcher {}\n", env!("CARGO_PKG_VERSION"));

    let peripherals = esp_hal::init(esp_hal::Config::default());
    esp_alloc::heap_allocator!(size: 8192);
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

    let mut available = [false; launcher_menu::APP_COUNT];
    if let Err(error) = welcome::draw_welcome(&mut display, env!("CARGO_PKG_VERSION"), "launch")
        .and_then(|()| launcher_splash::draw_indicators(&mut display, &available))
    {
        esp_println::println!("launcher splash drawing failed: {error:?}");
    }
    if let Err(error) = display.flush().await {
        esp_println::println!("launcher display update failed: {error:?}");
    }
    let welcome_deadline = Instant::now() + Duration::from_secs(1);
    let mut welcome_visible = true;

    let mut flash = match Flash::new(peripherals.FLASH, FlashConfig::default()) {
        Ok(flash) => flash,
        Err(error) => {
            esp_println::println!("launcher flash initialization failed: {error:?}");
            display.clear_buffer();
            let style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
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
    let apps: [AppPartitionSubType; launcher_menu::APP_COUNT] = [
        AppPartitionSubType::Ota0,
        AppPartitionSubType::Ota1,
        AppPartitionSubType::Ota2,
        AppPartitionSubType::Ota3,
        AppPartitionSubType::Ota4,
        AppPartitionSubType::Ota5,
    ];
    let mut status = "";
    for (index, app) in apps.iter().enumerate() {
        match boot_selection::image_available(&mut flash, *app) {
            Ok(found) => {
                available[index] = found;
                if found {
                    esp_println::println!("found app image {}", index + 1);
                    if let Err(error) = launcher_splash::draw_indicators(&mut display, &available) {
                        esp_println::println!("launcher splash drawing failed: {error:?}");
                    }
                    if let Err(error) = display.flush().await {
                        esp_println::println!("launcher display update failed: {error:?}");
                    }
                }
            }
            Err(error) => {
                esp_println::println!("cannot inspect app {}: {error:?}", index + 1);
                status = "Flash read error";
            }
        }
    }
    let mut menu = launcher_menu::LauncherMenu::new(available);
    let style = MonoTextStyle::new(&MONO_6X10, BinaryColor::On);
    let mut pressed_samples = 0u8;
    let mut pressed = false;
    let mut redraw = true;
    loop {
        if welcome_visible && Instant::now() >= welcome_deadline {
            welcome_visible = false;
            redraw = true;
        }
        if redraw {
            display.clear_buffer();
            let result = if welcome_visible {
                welcome::draw_welcome(&mut display, env!("CARGO_PKG_VERSION"), "launch")
                    .and_then(|()| launcher_splash::draw_indicators(&mut display, &available))
            } else {
                menu.draw(&mut display).and_then(|()| {
                    if !status.is_empty() {
                        Rectangle::new(Point::new(4, 2), Size::new(120, 11))
                            .into_styled(PrimitiveStyle::with_fill(BinaryColor::Off))
                            .draw(&mut display)?;
                        Text::new(status, Point::new(5, 10), style).draw(&mut display)?;
                    }
                    Ok(())
                })
            };
            if let Err(error) = result {
                esp_println::println!("launcher display drawing failed: {error:?}");
                Timer::after(Duration::from_millis(100)).await;
                continue;
            }
            match display.flush().await {
                Ok(()) => redraw = false,
                Err(error) => {
                    esp_println::println!("launcher display update failed: {error:?}");
                    Timer::after(Duration::from_millis(100)).await;
                }
            }
        }

        if let Some(clockwise) = encoder.update(encoder_a.is_high(), encoder_b.is_high()) {
            if welcome_visible {
                welcome_visible = false;
            } else {
                menu.scroll(clockwise);
            }
            status = "";
            redraw = true;
        }
        if button.is_low() {
            pressed_samples = pressed_samples.saturating_add(1);
            if pressed_samples >= 5 && !pressed {
                pressed = true;
                let selected = menu.selected();
                if welcome_visible {
                    welcome_visible = false;
                } else if !available[selected] {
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
