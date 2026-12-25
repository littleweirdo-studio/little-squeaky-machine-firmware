#![no_std]
#![no_main]

extern crate alloc;

#[path = "../../example_app/src/boot_selection.rs"]
mod boot_selection;
mod http;
mod image;
mod upload;

use alloc::{format, string::String};
use embassy_executor::Spawner;
use embassy_net::{Runner, Stack, StackResources, tcp::TcpSocket};
use embassy_sync::{blocking_mutex::raw::NoopRawMutex, mutex::Mutex};
use embassy_time::{Duration, Timer};
use embedded_graphics::{
    Drawable,
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::BinaryColor,
    prelude::Point,
    text::Text,
};
use esp_backtrace as _;
use esp_bootloader_esp_idf::partitions::FlashStorage;
use esp_hal::{
    clock::CpuClock,
    flash::{Config as FlashConfig, Flash},
    gpio::{Input, InputConfig, Pull},
    peripherals::WIFI,
    rng::Rng,
    system::software_reset,
    timer::timg::TimerGroup,
};
use esp_radio::wifi::{
    AuthenticationMethodConfig, Config as WifiConfig, ControllerConfig, Interface, WifiController,
    sta::StationConfig,
};
use ssd1306::{
    I2CDisplayInterface, Ssd1306Async, prelude::DisplayRotation, size::DisplaySize128x64,
};
use static_cell::StaticCell;

type SharedFlash = Mutex<NoopRawMutex, FlashStorage<'static>>;

static FLASH: StaticCell<SharedFlash> = StaticCell::new();
static NETWORK: StaticCell<StackResources<3>> = StaticCell::new();
const PAGE: &str = include_str!("index.html");

esp_bootloader_esp_idf::esp_app_desc!();

#[embassy_executor::task]
async fn wifi_connection(mut controller: WifiController<'static>) {
    loop {
        match controller.connect_async().await {
            Ok(_) => {
                esp_println::println!("Wi-Fi connected");
                if let Err(error) = controller.wait_for_disconnect_async().await {
                    esp_println::println!("Wi-Fi disconnect wait failed: {error:?}");
                }
                esp_println::println!("Wi-Fi disconnected");
            }
            Err(error) => esp_println::println!("Wi-Fi connection failed: {error:?}"),
        }
        Timer::after(Duration::from_secs(5)).await;
    }
}

#[embassy_executor::task]
async fn network_runner(mut runner: Runner<'static, Interface>) {
    runner.run().await;
}

fn start_wifi(wifi: WIFI<'static>, spawner: Spawner) -> Result<Stack<'static>, &'static str> {
    let ssid = option_env!("LSM_WIFI_SSID")
        .filter(|s| !s.is_empty())
        .ok_or("Set Wi-Fi build vars")?;
    let password = option_env!("LSM_WIFI_PASSWORD").ok_or("Set Wi-Fi build vars")?;
    let ssid = ssid.try_into().map_err(|_| "Wi-Fi SSID too long")?;
    let authentication = if password.is_empty() {
        AuthenticationMethodConfig::Open
    } else {
        AuthenticationMethodConfig::Wpa2Personal(
            password.try_into().map_err(|_| "Wi-Fi password too long")?,
        )
    };
    let config = WifiConfig::Station(
        StationConfig::default()
            .with_ssid(ssid)
            .with_authentication(authentication),
    );
    let controller = WifiController::new(
        wifi,
        ControllerConfig::default().with_initial_config(config),
    )
    .map_err(|_| "Wi-Fi init failed")?;
    let rng = Rng::new();
    let seed = (u64::from(rng.random()) << 32) | u64::from(rng.random());
    let (stack, runner) = embassy_net::new(
        Interface::station(),
        embassy_net::Config::dhcpv4(Default::default()),
        NETWORK.init(StackResources::new()),
        seed,
    );
    let connection = wifi_connection(controller).map_err(|_| "Wi-Fi task failed")?;
    let network = network_runner(runner).map_err(|_| "Network task failed")?;
    spawner.spawn(connection);
    spawner.spawn(network);
    Ok(stack)
}

async fn write_all(socket: &mut TcpSocket<'_>, mut bytes: &[u8]) -> Result<(), ()> {
    while !bytes.is_empty() {
        let count = socket.write(bytes).await.map_err(|_| ())?;
        if count == 0 {
            return Err(());
        }
        bytes = &bytes[count..];
    }
    Ok(())
}

async fn respond(
    socket: &mut TcpSocket<'_>,
    status: &str,
    content_type: &str,
    body: &str,
) -> Result<(), ()> {
    let headers = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n",
        body.len()
    );
    write_all(socket, headers.as_bytes()).await?;
    write_all(socket, body.as_bytes()).await?;
    socket.flush().await.map_err(|_| ())
}

async fn handle_connection(socket: &mut TcpSocket<'_>, stack: Stack<'_>, flash: &SharedFlash) {
    let Some(config) = stack.config_v4() else {
        return;
    };
    let expected_host = format!("{}:80", config.address.address());
    let mut buffer = [0u8; 2048];
    let mut received = 0;
    let header_end = loop {
        if received == buffer.len() {
            if respond(
                socket,
                "431 Request Header Fields Too Large",
                "text/plain",
                "Headers too large",
            )
            .await
            .is_err()
            {
                esp_println::println!("HTTP error response failed");
            }
            return;
        }
        match socket.read(&mut buffer[received..]).await {
            Ok(0) => return,
            Ok(count) => received += count,
            Err(error) => {
                esp_println::println!("HTTP read failed: {error:?}");
                return;
            }
        }
        if let Some(position) = buffer[..received].windows(4).position(|w| w == b"\r\n\r\n") {
            break position + 4;
        }
    };
    let request = match http::parse(&buffer[..header_end], &expected_host) {
        Ok(request) => request,
        Err(error) => {
            if respond(socket, "400 Bad Request", "text/plain", error)
                .await
                .is_err()
            {
                esp_println::println!("HTTP error response failed");
            }
            return;
        }
    };
    let result = match request {
        http::Request::Index => respond(socket, "200 OK", "text/html; charset=utf-8", PAGE).await,
        http::Request::Upload { slot, length } => {
            esp_println::println!("uploading {length} bytes to slot {slot}");
            let outcome = {
                let mut guard = flash.lock().await;
                upload::receive(
                    socket,
                    &mut guard,
                    slot,
                    length,
                    &buffer[header_end..received],
                )
                .await
            };
            match outcome {
                Ok(()) => {
                    respond(
                        socket,
                        "200 OK",
                        "text/plain",
                        "Upload complete. Return to the launcher to start the app.",
                    )
                    .await
                }
                Err(error) => {
                    esp_println::println!("upload failed: {error}");
                    respond(socket, "400 Bad Request", "text/plain", error).await
                }
            }
        }
    };
    if result.is_err() {
        esp_println::println!("HTTP response failed");
    }
}

#[embassy_executor::task]
async fn web_server(stack: Stack<'static>, flash: &'static SharedFlash) {
    let mut rx = [0u8; 4096];
    let mut tx = [0u8; 2048];
    loop {
        stack.wait_config_up().await;
        let mut socket = TcpSocket::new(stack, &mut rx, &mut tx);
        socket.set_timeout(Some(Duration::from_secs(15)));
        match socket.accept(80).await {
            Ok(()) => {
                handle_connection(&mut socket, stack, flash).await;
                socket.close();
            }
            Err(error) => {
                esp_println::println!("HTTP accept failed: {error:?}");
                Timer::after(Duration::from_secs(1)).await;
            }
        }
    }
}

#[esp_rtos::main]
async fn main(spawner: Spawner) {
    esp_println::logger::init_logger_from_env();
    let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    esp_alloc::heap_allocator!(size: 72 * 1024);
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
            esp_println::println!("Wi-Fi app I2C init failed: {error:?}");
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
        esp_println::println!("Wi-Fi app display init failed: {error:?}");
        return;
    }
    let flash = match Flash::new(peripherals.FLASH, FlashConfig::default()) {
        Ok(flash) => FLASH.init(Mutex::new(flash)),
        Err(error) => {
            esp_println::println!("Wi-Fi app flash init failed: {error:?}");
            return;
        }
    };
    let button = Input::new(
        peripherals.GPIO0,
        InputConfig::default().with_pull(Pull::Up),
    );
    let mut status = "Connecting...";
    let stack = match start_wifi(peripherals.WIFI, spawner) {
        Ok(stack) => match web_server(stack, flash) {
            Ok(task) => {
                spawner.spawn(task);
                Some(stack)
            }
            Err(error) => {
                esp_println::println!("HTTP task failed: {error:?}");
                status = "HTTP task failed";
                None
            }
        },
        Err(error) => {
            esp_println::println!("{error}");
            status = error;
            None
        }
    };
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    let mut last_address = String::new();
    let mut pressed_samples = 0u8;
    let mut pressed = false;
    let mut ticks = 0u8;
    loop {
        if ticks == 0 {
            let address = stack
                .and_then(|s| s.config_v4())
                .map(|c| format!("{}", c.address.address()));
            let text = address.as_deref().unwrap_or(status);
            if text != last_address {
                esp_println::println!("Wi-Fi app: {text}");
                last_address = text.into();
            }
            display.clear_buffer();
            let _ = Text::new("WIFI UPLOADER", Point::new(1, 12), style).draw(&mut display);
            let _ = Text::new(text, Point::new(1, 30), style).draw(&mut display);
            let _ = Text::new("M: launcher", Point::new(1, 50), style).draw(&mut display);
            if let Err(error) = display.flush().await {
                esp_println::println!("Wi-Fi app display update failed: {error:?}");
            }
        }
        if button.is_low() {
            pressed_samples = pressed_samples.saturating_add(1);
            if pressed_samples >= 5 && !pressed {
                pressed = true;
                let result = {
                    let mut guard = flash.lock().await;
                    boot_selection::select_launcher(&mut guard)
                };
                match result {
                    Ok(()) => {
                        while button.is_low() {
                            Timer::after(Duration::from_millis(10)).await;
                        }
                        Timer::after(Duration::from_millis(30)).await;
                        software_reset();
                    }
                    Err(error) => {
                        esp_println::println!("return to launcher failed: {error:?}");
                        status = "Return failed";
                    }
                }
            }
        } else {
            pressed_samples = 0;
            pressed = false;
        }
        ticks = (ticks + 1) % 100;
        Timer::after(Duration::from_millis(10)).await;
    }
}
