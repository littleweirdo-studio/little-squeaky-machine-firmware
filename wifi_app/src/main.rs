#![no_std]
#![no_main]

extern crate alloc;

mod app_menu;
#[path = "../../synth_app/src/board.rs"]
mod board;
#[path = "../../example_app/src/boot_selection.rs"]
mod boot_selection;
mod credentials;
#[path = "../../firmware_performance/src/encoder_navigation.rs"]
mod encoder_navigation;
mod http;
mod image;
mod key_input;
mod patch_upload;
mod soundbank;
#[path = "../../soundbank/src/layout.rs"]
mod soundbank_layout;
mod upload;
#[path = "../../synth_app/src/welcome.rs"]
mod welcome;
mod wps;

use alloc::{format, string::String};
use core::sync::atomic::{AtomicU8, Ordering};
use embassy_executor::Spawner;
use embassy_futures::select::{Either, select};
use embassy_net::{Runner, Stack, StackResources, tcp::TcpSocket};
use embassy_sync::{
    blocking_mutex::raw::{CriticalSectionRawMutex, NoopRawMutex},
    mutex::Mutex,
    signal::Signal,
};
use embassy_time::{Duration, Instant, Timer};
use embedded_graphics::{
    Drawable,
    mono_font::{MonoTextStyle, ascii::FONT_6X10},
    pixelcolor::BinaryColor,
    prelude::{Point, Primitive, Size},
    primitives::{PrimitiveStyle, Rectangle},
    text::Text,
};
use esp_backtrace as _;
use esp_bootloader_esp_idf::partitions::FlashStorage;
use esp_hal::{
    clock::CpuClock,
    flash::{Config as FlashConfig, Flash},
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    peripherals::WIFI,
    rng::Rng,
    system::software_reset,
    timer::timg::TimerGroup,
};
use esp_radio::wifi::{
    AuthenticationMethodConfig, Config as WifiConfig, ControllerConfig, Interface, WifiController,
    WifiError,
    event::{EventInfo, MessageResult, WifiEvent, enable_wifi_events},
    sta::StationConfig,
};
use esp_wifi_sys_esp32s3::include::{
    wifi_auth_mode_t_WIFI_AUTH_WPA_WPA2_PSK as WIFI_AUTH_WPA_WPA2_PSK,
    wifi_auth_mode_t_WIFI_AUTH_WPA2_PSK as WIFI_AUTH_WPA2_PSK,
    wifi_auth_mode_t_WIFI_AUTH_WPA2_WPA3_PSK as WIFI_AUTH_WPA2_WPA3_PSK,
};
use ssd1306::{
    I2CDisplayInterface, Ssd1306Async, prelude::DisplayRotation, size::DisplaySize128x64,
};
use static_cell::StaticCell;

type SharedFlash = Mutex<NoopRawMutex, FlashStorage<'static>>;

static FLASH: StaticCell<SharedFlash> = StaticCell::new();
static NETWORK: StaticCell<StackResources<3>> = StaticCell::new();
static PAIR: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static WIFI_STATUS: AtomicU8 = AtomicU8::new(WAITING);
const WAITING: u8 = 0;
const CONNECTING: u8 = 1;
const PAIRING: u8 = 2;
const PAIR_FAILED: u8 = 3;
const STORAGE_FAILED: u8 = 4;
const CONNECTED: u8 = 5;
const PAGE: &str = include_str!("index.html");
const LOGO: &str = include_str!("../../../little-weirdo-gui/examples/logo.svg");

esp_bootloader_esp_idf::esp_app_desc!();

#[embassy_executor::task]
async fn wifi_connection(
    mut controller: WifiController<'static>,
    flash: &'static SharedFlash,
    mut saved: Option<credentials::Credentials>,
) {
    loop {
        let pair_requested = if let Some(credentials) = &saved {
            let configured = match station_config(credentials).and_then(|config| {
                controller
                    .set_config(&config)
                    .map_err(|_| "Wi-Fi configuration failed")
            }) {
                Ok(()) => true,
                Err(error) => {
                    esp_println::println!("{error}");
                    WIFI_STATUS.store(PAIR_FAILED, Ordering::Relaxed);
                    false
                }
            };
            if !configured {
                PAIR.wait().await;
                true
            } else {
                WIFI_STATUS.store(CONNECTING, Ordering::Relaxed);
                match select(PAIR.wait(), controller.connect_async()).await {
                    Either::First(()) => true,
                    Either::Second(Ok(_)) => {
                        WIFI_STATUS.store(CONNECTED, Ordering::Relaxed);
                        match select(PAIR.wait(), controller.wait_for_disconnect_async()).await {
                            Either::First(()) => true,
                            Either::Second(result) => {
                                if let Err(error) = result {
                                    esp_println::println!(
                                        "Wi-Fi disconnect wait failed: {error:?}"
                                    );
                                }
                                false
                            }
                        }
                    }
                    Either::Second(Err(error)) => {
                        esp_println::println!("Wi-Fi connection failed: {error:?}");
                        false
                    }
                }
            }
        } else {
            WIFI_STATUS.store(WAITING, Ordering::Relaxed);
            PAIR.wait().await;
            true
        };
        if pair_requested {
            WIFI_STATUS.store(PAIRING, Ordering::Relaxed);
            match pair(&mut controller).await {
                Ok(credentials) => {
                    let result = {
                        let mut guard = flash.lock().await;
                        credentials::save(&mut guard, &credentials)
                    };
                    saved = Some(credentials);
                    if let Err(error) = result {
                        esp_println::println!("{error}");
                        WIFI_STATUS.store(STORAGE_FAILED, Ordering::Relaxed);
                        Timer::after(Duration::from_secs(5)).await;
                    }
                }
                Err(error) => {
                    esp_println::println!("WPS pairing failed: {error}");
                    WIFI_STATUS.store(PAIR_FAILED, Ordering::Relaxed);
                    Timer::after(Duration::from_secs(5)).await;
                }
            }
        } else {
            match select(PAIR.wait(), Timer::after(Duration::from_secs(5))).await {
                Either::First(()) => PAIR.signal(()),
                Either::Second(()) => {}
            }
        }
    }
}

fn station_config(credentials: &credentials::Credentials) -> Result<WifiConfig, &'static str> {
    let ssid = credentials
        .ssid()
        .try_into()
        .map_err(|_| "invalid saved SSID")?;
    let password = credentials
        .password()
        .try_into()
        .map_err(|_| "invalid saved password")?;
    Ok(WifiConfig::Station(
        StationConfig::default()
            .with_ssid(ssid)
            .with_authentication(AuthenticationMethodConfig::Wpa2Personal(password)),
    ))
}

async fn pair(
    controller: &mut WifiController<'_>,
) -> Result<credentials::Credentials, &'static str> {
    match controller.disconnect_async().await {
        Ok(_) | Err(WifiError::NotConnected) => {}
        Err(_) => return Err("Wi-Fi disconnect failed"),
    }
    controller
        .set_config(&WifiConfig::Station(
            StationConfig::default().with_authentication(AuthenticationMethodConfig::Open),
        ))
        .map_err(|_| "Wi-Fi station setup failed")?;
    enable_wifi_events(
        WifiEvent::StationWifiProtectedStatusEnrolleeFailed
            | WifiEvent::StationWifiProtectedStatusEnrolleeTimeout
            | WifiEvent::StationWifiProtectedStatusEnrolleePushButtonConfigurationOverlap,
    );
    let mut events = controller
        .subscribe()
        .map_err(|_| "Wi-Fi event subscription failed")?;
    wps::enable().map_err(|error| {
        esp_println::println!("WPS enable error: {error}");
        "WPS enable failed"
    })?;
    let result = match wps::start() {
        Ok(()) => {
            let wait = async {
                let mut connection = credentials::WpsConnection::default();
                let mut completed = false;
                loop {
                    if let Some(compatible) = connection.security(controller.is_connected()) {
                        if !compatible {
                            break Err("WPS requires WPA2-compatible security");
                        }
                        let (ssid, password) = wps::station_credentials().map_err(|error| {
                            esp_println::println!("WPS credentials read error: {error}");
                            "cannot read WPS credentials"
                        })?;
                        let ssid_end = ssid.iter().position(|b| *b == 0).unwrap_or(ssid.len());
                        let password_end = password
                            .iter()
                            .position(|b| *b == 0)
                            .unwrap_or(password.len());
                        break credentials::Credentials::new(
                            &ssid[..ssid_end],
                            &password[..password_end],
                        );
                    }
                    let event = if completed {
                        events.next_event().await
                    } else {
                        match select(events.next_event(), wps::wait_for_success()).await {
                            Either::First(event) => event,
                            Either::Second(Ok(())) => {
                                completed = true;
                                connection.completed();
                                continue;
                            }
                            Either::Second(Err(error)) => break Err(error),
                        }
                    };
                    match event {
                        MessageResult::Message(EventInfo::StationConnected { authmode, .. }) => {
                            connection.connected(matches!(
                                authmode,
                                WIFI_AUTH_WPA2_PSK | WIFI_AUTH_WPA_WPA2_PSK | WIFI_AUTH_WPA2_WPA3_PSK
                            ));
                            if !completed {
                                esp_println::println!("WPS association established; waiting for provisioning");
                            }
                        }
                        MessageResult::Message(EventInfo::StationDisconnected { reason, .. }) => {
                            connection.disconnected();
                            esp_println::println!("WPS station disconnected (reason: {reason})");
                        }
                        MessageResult::Message(EventInfo::StationWifiProtectedStatusEnrolleeFailed) =>
                            break Err("WPS enrolment failed"),
                        MessageResult::Message(EventInfo::StationWifiProtectedStatusEnrolleeTimeout) =>
                            break Err("WPS driver timed out"),
                        MessageResult::Message(EventInfo::StationWifiProtectedStatusEnrolleePushButtonConfigurationOverlap) =>
                            break Err("WPS push-button overlap"),
                        MessageResult::Lagged(_) => break Err("missed Wi-Fi events"),
                        _ => {}
                    }
                }
            };
            match select(wait, Timer::after(Duration::from_secs(130))).await {
                Either::First(result) => result,
                Either::Second(()) => Err("WPS timed out"),
            }
        }
        Err(error) => {
            esp_println::println!("WPS start error: {error}");
            Err("WPS start failed")
        }
    };
    drop(events);
    if let Err(error) = wps::disable() {
        esp_println::println!("WPS disable failed: {error}");
        return Err("WPS cleanup failed");
    }
    if result.is_ok() {
        match select(
            controller.disconnect_async(),
            Timer::after(Duration::from_secs(5)),
        )
        .await
        {
            Either::First(Ok(_)) | Either::First(Err(WifiError::NotConnected)) => {}
            Either::First(Err(_)) => return Err("WPS disconnect failed"),
            Either::Second(()) => return Err("WPS disconnect timed out"),
        }
    }
    result
}

#[embassy_executor::task]
async fn network_runner(mut runner: Runner<'static, Interface>) {
    runner.run().await;
}

fn start_wifi(
    wifi: WIFI<'static>,
    spawner: Spawner,
    flash: &'static SharedFlash,
    saved: Option<credentials::Credentials>,
) -> Result<Stack<'static>, &'static str> {
    let config = WifiConfig::Station(
        StationConfig::default().with_authentication(AuthenticationMethodConfig::Open),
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
    let connection = wifi_connection(controller, flash, saved).map_err(|_| "Wi-Fi task failed")?;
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
    respond_bytes(socket, status, content_type, body.as_bytes()).await
}

async fn respond_bytes(
    socket: &mut TcpSocket<'_>,
    status: &str,
    content_type: &str,
    body: &[u8],
) -> Result<(), ()> {
    let headers = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n",
        body.len()
    );
    write_all(socket, headers.as_bytes()).await?;
    write_all(socket, body).await?;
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
        http::Request::Logo => respond(socket, "200 OK", "image/svg+xml", LOGO).await,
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
        http::Request::UploadSoundbank => {
            esp_println::println!("uploading soundbank");
            let outcome = {
                let mut guard = flash.lock().await;
                soundbank::receive(socket, &mut guard, &buffer[header_end..received]).await
            };
            match outcome {
                Ok(()) => {
                    respond(socket, "200 OK", "text/plain", "Soundbank upload complete.").await
                }
                Err(error) => {
                    esp_println::println!("soundbank upload failed: {error}");
                    respond(socket, "400 Bad Request", "text/plain", error).await
                }
            }
        }
        http::Request::UploadPatch { slot, length } => {
            let mut json = alloc::vec![0u8; length];
            let buffered = &buffer[header_end..received];
            let outcome = if buffered.len() > length {
                Err("unexpected upload data")
            } else {
                let mut position = 0;
                match upload::read_body(socket, buffered, &mut position, &mut json).await {
                    Ok(()) => {
                        let mut guard = flash.lock().await;
                        match soundbank::target(&mut guard, true) {
                            Ok(partition) => {
                                patch_upload::insert(&mut guard, partition, slot, &json).await
                            }
                            Err(error) => Err(error),
                        }
                    }
                    Err(error) => Err(error),
                }
            };
            match outcome {
                Ok(()) => {
                    respond(
                        socket,
                        "200 OK",
                        "text/plain",
                        "Patch uploaded. Restart the synth to use it.",
                    )
                    .await
                }
                Err(error) => {
                    esp_println::println!("patch upload failed: {error}");
                    respond(socket, "400 Bad Request", "text/plain", error).await
                }
            }
        }
        http::Request::DownloadSoundbank => {
            let mut guard = flash.lock().await;
            match soundbank::target(&mut guard, false) {
                Ok(partition) => {
                    let headers = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {}\r\nContent-Disposition: attachment; filename=\"soundbank.bin\"\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n",
                        soundbank::SIZE
                    );
                    match write_all(socket, headers.as_bytes()).await {
                        Ok(()) => soundbank::send(socket, &mut guard, partition)
                            .await
                            .map_err(|error| {
                                esp_println::println!("soundbank download failed: {error}");
                            }),
                        Err(()) => Err(()),
                    }
                }
                Err(error) => {
                    esp_println::println!("soundbank download failed: {error}");
                    respond(socket, "500 Internal Server Error", "text/plain", error).await
                }
            }
        }
        http::Request::SoundbankContents => {
            let mut guard = flash.lock().await;
            match soundbank::target(&mut guard, false) {
                Ok(partition) => {
                    let headers = b"HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nTransfer-Encoding: chunked\r\nCache-Control: no-store\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\n\r\n";
                    match write_all(socket, headers).await {
                        Ok(()) => soundbank::send_contents(socket, &mut guard, partition)
                            .await
                            .map_err(|error| {
                                esp_println::println!("soundbank contents failed: {error}");
                            }),
                        Err(()) => Err(()),
                    }
                }
                Err(error) => {
                    esp_println::println!("soundbank contents failed: {error}");
                    respond(socket, "500 Internal Server Error", "text/plain", error).await
                }
            }
        }
        request @ (http::Request::Patch { .. } | http::Request::Waveform { .. }) => {
            let (key, is_patch) = match request {
                http::Request::Patch { slot } => (u32::from(slot), true),
                http::Request::Waveform { index } => (200 + u32::from(index), false),
                _ => unreachable!(),
            };
            let mut value = [0u8; soundbank::WAVEFORM_BYTES];
            let result = {
                let mut guard = flash.lock().await;
                match soundbank::target(&mut guard, false) {
                    Ok(partition) => {
                        let output = if is_patch {
                            &mut value[..512]
                        } else {
                            &mut value[..]
                        };
                        soundbank::read_value(&mut guard, partition, key, output).await
                    }
                    Err(error) => Err(error),
                }
            };
            match result {
                Ok(length) if is_patch => match soundbank::patch_json(&value[..length]) {
                    Ok(json) => respond(socket, "200 OK", "application/json", &json).await,
                    Err(error) => {
                        respond(socket, "500 Internal Server Error", "text/plain", error).await
                    }
                },
                Ok(soundbank::WAVEFORM_BYTES) => {
                    respond_bytes(socket, "200 OK", "application/octet-stream", &value).await
                }
                Ok(_) => {
                    respond(
                        socket,
                        "500 Internal Server Error",
                        "text/plain",
                        "invalid waveform length",
                    )
                    .await
                }
                Err(error) => {
                    respond(socket, "500 Internal Server Error", "text/plain", error).await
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

fn draw_status<D>(display: &mut D, status: &str, ip_address: &str) -> Result<(), D::Error>
where
    D: embedded_graphics::prelude::DrawTarget<Color = BinaryColor>,
{
    welcome::draw_screen_border(display)?;
    let style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);
    Text::new("WIFI STATUS", Point::new(5, 12), style).draw(display)?;
    Text::new(status, Point::new(5, 30), style).draw(display)?;
    Text::new(ip_address, Point::new(5, 46), style).draw(display)?;
    Text::new("M: menu", Point::new(5, 60), style).draw(display)?;
    Ok(())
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
    if let Err(error) = welcome::draw_welcome(&mut display, env!("CARGO_PKG_VERSION"), "wifi") {
        esp_println::println!("Wi-Fi app splash drawing failed: {error:?}");
    }
    if let Err(error) = display.flush().await {
        esp_println::println!("Wi-Fi app display update failed: {error:?}");
    }
    let welcome_deadline = Instant::now() + Duration::from_secs(welcome::WELCOME_SCREEN_SECONDS);
    let mut welcome_visible = true;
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
    let encoder_a = Input::new(
        peripherals.GPIO43,
        InputConfig::default().with_pull(Pull::Up),
    );
    let encoder_b = Input::new(
        peripherals.GPIO44,
        InputConfig::default().with_pull(Pull::Up),
    );
    let mut encoder =
        encoder_navigation::EncoderNavigation::new(encoder_a.is_high(), encoder_b.is_high());
    let input_config = InputConfig::default().with_pull(Pull::Down);
    let output_config = OutputConfig::default();
    let (mut columns, rows) = if board::REVISION_4 {
        (
            [
                Output::new(peripherals.GPIO4, Level::Low, output_config),
                Output::new(peripherals.GPIO5, Level::Low, output_config),
                Output::new(peripherals.GPIO6, Level::Low, output_config),
                Output::new(peripherals.GPIO7, Level::Low, output_config),
                Output::new(peripherals.GPIO15, Level::Low, output_config),
            ],
            [
                Input::new(peripherals.GPIO14, input_config),
                Input::new(peripherals.GPIO13, input_config),
                Input::new(peripherals.GPIO12, input_config),
                Input::new(peripherals.GPIO11, input_config),
                Input::new(peripherals.GPIO10, input_config),
            ],
        )
    } else {
        (
            [
                Output::new(peripherals.GPIO14, Level::Low, output_config),
                Output::new(peripherals.GPIO13, Level::Low, output_config),
                Output::new(peripherals.GPIO12, Level::Low, output_config),
                Output::new(peripherals.GPIO11, Level::Low, output_config),
                Output::new(peripherals.GPIO10, Level::Low, output_config),
            ],
            [
                Input::new(peripherals.GPIO4, input_config),
                Input::new(peripherals.GPIO5, input_config),
                Input::new(peripherals.GPIO6, input_config),
                Input::new(peripherals.GPIO7, input_config),
                Input::new(peripherals.GPIO15, input_config),
            ],
        )
    };
    let mut status = "";
    let saved = {
        let mut guard = flash.lock().await;
        match credentials::load(&mut guard) {
            Ok((saved, corrupt)) => {
                if corrupt {
                    esp_println::println!("Wi-Fi credential record is invalid or erased");
                }
                saved
            }
            Err(error) => {
                esp_println::println!("{error}");
                status = "Storage error";
                None
            }
        }
    };
    let stack = match start_wifi(peripherals.WIFI, spawner, flash, saved) {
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
    let mut last_status = String::new();
    let mut pressed_samples = 0u8;
    let mut pressed = false;
    let mut wps_key = key_input::DebouncedKey::default();
    let mut menu = app_menu::WifiMenu::new();
    let mut status_screen = false;
    let mut redraw = true;
    let mut ticks = 0u8;
    loop {
        if welcome_visible && Instant::now() >= welcome_deadline {
            welcome_visible = false;
            redraw = true;
        }
        if ticks == 0 {
            let address = stack
                .and_then(|s| s.config_v4())
                .map(|c| format!("{}", c.address.address()));
            let wifi_status = WIFI_STATUS.load(Ordering::Relaxed);
            let state =
                if !status.is_empty() && (status != "Storage error" || wifi_status == WAITING) {
                    status
                } else {
                    match wifi_status {
                        PAIRING => "WPS: press router",
                        PAIR_FAILED => "WPS failed",
                        STORAGE_FAILED => "Save failed",
                        CONNECTED => "Connected",
                        CONNECTING => "Connecting...",
                        _ => "Not connected",
                    }
                };
            let ip_address = address.as_deref().unwrap_or(if wifi_status == CONNECTED {
                "Getting IP..."
            } else {
                "IP: unavailable"
            });
            let log_status = format!("{state}; IP: {ip_address}");
            if log_status != last_status {
                esp_println::println!("Wi-Fi app: {log_status}");
                last_status = log_status;
                if status_screen {
                    redraw = true;
                }
            }
        }
        if redraw {
            display.clear_buffer();
            let result = if welcome_visible {
                welcome::draw_welcome(&mut display, env!("CARGO_PKG_VERSION"), "wifi")
            } else if status_screen {
                let address = stack
                    .and_then(|s| s.config_v4())
                    .map(|c| format!("{}", c.address.address()));
                let wifi_status = WIFI_STATUS.load(Ordering::Relaxed);
                let state = if !status.is_empty()
                    && (status != "Storage error" || wifi_status == WAITING)
                {
                    status
                } else {
                    match wifi_status {
                        PAIRING => "WPS: press router",
                        PAIR_FAILED => "WPS failed",
                        STORAGE_FAILED => "Save failed",
                        CONNECTED => "Connected",
                        CONNECTING => "Connecting...",
                        _ => "Not connected",
                    }
                };
                let ip_address = address.as_deref().unwrap_or(if wifi_status == CONNECTED {
                    "IP: getting address..."
                } else {
                    "IP: unavailable"
                });
                draw_status(&mut display, state, ip_address)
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
                esp_println::println!("Wi-Fi app display drawing failed: {error:?}");
            } else if let Err(error) = display.flush().await {
                esp_println::println!("Wi-Fi app display update failed: {error:?}");
            } else {
                redraw = false;
            }
        }
        columns[0].set_high();
        let wps_pressed = rows[0].is_high();
        columns[0].set_low();
        if wps_key.update(wps_pressed) {
            PAIR.signal(());
            status_screen = true;
            redraw = true;
        }
        if let Some(clockwise) = encoder.update(encoder_a.is_high(), encoder_b.is_high()) {
            if welcome_visible {
                welcome_visible = false;
            } else if !status_screen {
                menu.scroll(clockwise);
            }
            redraw = true;
        }
        if button.is_low() {
            pressed_samples = pressed_samples.saturating_add(1);
            if pressed_samples >= 5 && !pressed {
                pressed = true;
                if welcome_visible {
                    welcome_visible = false;
                } else if status_screen {
                    status_screen = false;
                } else {
                    match menu.selected() {
                        app_menu::WPS => {
                            PAIR.signal(());
                            status_screen = true;
                        }
                        app_menu::STATUS => status_screen = true,
                        app_menu::APP_LAUNCHER => {
                            let result = {
                                let mut guard = flash.lock().await;
                                boot_selection::select_launcher(&mut guard)
                            };
                            match result {
                                Ok(()) => {
                                    // GPIO0 is a boot strap pin; wait until M is released before reset.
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
                        _ => unreachable!("Wi-Fi menu selection is always a valid item"),
                    }
                }
                redraw = true;
            }
        } else {
            pressed_samples = 0;
            pressed = false;
        }
        ticks = (ticks + 1) % 100;
        Timer::after(Duration::from_millis(10)).await;
    }
}
