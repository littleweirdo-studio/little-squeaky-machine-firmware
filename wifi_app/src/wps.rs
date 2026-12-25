use core::mem::MaybeUninit;

use esp_wifi_sys_esp32s3::include::{
    esp_wifi_connect_internal, esp_wifi_disconnect_internal, esp_wifi_get_config, wifi_config_t,
    wifi_interface_t_WIFI_IF_STA,
};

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
