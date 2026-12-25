use core::{
    ffi::{c_char, c_void},
    mem::MaybeUninit,
};

use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use esp_wifi_sys_esp32s3::include::{
    WIFI_EVENT, esp_wifi_connect_internal, esp_wifi_disconnect_internal, esp_wifi_get_config,
    wifi_config_t, wifi_event_t_WIFI_EVENT_STA_WPS_ER_SUCCESS, wifi_interface_t_WIFI_IF_STA,
};

static WPS_SUCCESS: Signal<CriticalSectionRawMutex, bool> = Signal::new();

unsafe extern "C" {
    fn __esp_radio_esp_event_post(
        event_base: *const c_char,
        event_id: i32,
        event_data: *mut c_void,
        event_data_size: usize,
        ticks_to_wait: u32,
    ) -> i32;
}

/// # Safety
/// The caller must uphold the ESP-IDF event-posting contract for all arguments.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn esp_event_post(
    event_base: *const c_char,
    event_id: i32,
    event_data: *mut c_void,
    event_data_size: usize,
    ticks_to_wait: u32,
) -> i32 {
    // SAFETY: WIFI_EVENT is initialized by the linked Wi-Fi driver.
    if event_base == unsafe { WIFI_EVENT }
        && event_id == wifi_event_t_WIFI_EVENT_STA_WPS_ER_SUCCESS as i32
    {
        // esp-radio 1.0.0-rc.0 dereferences the null single-credential payload.
        WPS_SUCCESS.signal(event_data.is_null() && event_data_size == 0);
        return 0;
    }

    // SAFETY: All other events are forwarded unchanged under the caller's contract.
    unsafe {
        __esp_radio_esp_event_post(
            event_base,
            event_id,
            event_data,
            event_data_size,
            ticks_to_wait,
        )
    }
}

// The supplicant expects these ESP-IDF entry points, while esp-radio uses the
// corresponding driver entry points directly. Station events update its state.
/// # Safety
/// The Wi-Fi driver must be initialized and operating in station mode.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn esp_wifi_connect() -> i32 {
    // SAFETY: Called by the initialized WPS supplicant in station mode.
    unsafe { esp_wifi_connect_internal() }
}

/// # Safety
/// The Wi-Fi driver must be initialized and operating in station mode.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn esp_wifi_disconnect() -> i32 {
    // SAFETY: Called by the initialized WPS supplicant in station mode.
    unsafe { esp_wifi_disconnect_internal() }
}

#[repr(C)]
struct FactoryInfo {
    manufacturer: [u8; 65],
    model_number: [u8; 33],
    model_name: [u8; 33],
    device_name: [u8; 33],
}

#[repr(C)]
struct WpsConfig {
    wps_type: i32,
    factory_info: FactoryInfo,
    pin: [u8; 9],
}

unsafe extern "C" {
    fn esp_wifi_wps_enable(config: *const WpsConfig) -> i32;
    fn esp_wifi_wps_start(timeout_ms: i32) -> i32;
    fn esp_wifi_wps_disable() -> i32;
}

static WPS_CONFIG: WpsConfig = WpsConfig {
    wps_type: 1,
    factory_info: FactoryInfo {
        manufacturer: [0; 65],
        model_number: [0; 33],
        model_name: [0; 33],
        device_name: [0; 33],
    },
    pin: [0; 9],
};

pub fn enable() -> Result<(), i32> {
    WPS_SUCCESS.reset();
    // SAFETY: WPS_CONFIG has the ESP-IDF C layout and remains valid for the driver's lifetime.
    let result = unsafe { esp_wifi_wps_enable(&WPS_CONFIG) };
    if result == 0 { Ok(()) } else { Err(result) }
}

pub fn start() -> Result<(), i32> {
    // SAFETY: The caller enables WPS before starting it on the initialized station.
    let result = unsafe { esp_wifi_wps_start(0) };
    if result == 0 { Ok(()) } else { Err(result) }
}

pub fn disable() -> Result<(), i32> {
    // SAFETY: The caller only disables an enabled WPS session.
    let result = unsafe { esp_wifi_wps_disable() };
    if result == 0 { Ok(()) } else { Err(result) }
}

pub async fn wait_for_success() -> Result<(), &'static str> {
    if WPS_SUCCESS.wait().await {
        Ok(())
    } else {
        Err("WPS returned multiple or invalid credentials")
    }
}

pub fn station_credentials() -> Result<([u8; 32], [u8; 64]), i32> {
    let mut config = MaybeUninit::<wifi_config_t>::uninit();
    // SAFETY: config is writable and the driver initializes its station member on success.
    let result = unsafe { esp_wifi_get_config(wifi_interface_t_WIFI_IF_STA, config.as_mut_ptr()) };
    if result != 0 {
        return Err(result);
    }
    // SAFETY: A successful station query initialized this union member.
    let station = unsafe { config.assume_init().sta };
    Ok((station.ssid, station.password))
}
