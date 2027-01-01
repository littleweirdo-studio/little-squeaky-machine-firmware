#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{delay::Delay, system::reset_reason};

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal::main]
fn main() -> ! {
    esp_println::println!("boot diagnostic: entered main; initializing HAL");
    let _peripherals = esp_hal::init(esp_hal::Config::default());
    esp_println::println!("boot diagnostic: HAL initialized");
    let delay = Delay::new();
    loop {
        esp_println::println!("boot diagnostic: running; reset reason: {:?}", reset_reason());
        delay.delay_millis(1000);
    }
}
