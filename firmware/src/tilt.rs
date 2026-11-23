use driver_stk8321::STK8321;
use embassy_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_println::println;

use crate::{I2c1Bus, mapping::TILT_SENSOR_EVENT_IDENTIFIER};
use little_weirdo_gui::{Event, MAPPING_SIGNAL};

#[embassy_executor::task]
pub async fn tilt_task(i2c_bus: &'static I2c1Bus) {
    let i2c_dev = I2cDevice::new(i2c_bus);
    let mut stk8321 = STK8321::new(i2c_dev);
    let ready = stk8321.ready().await;
    let _ = stk8321.init().await;
    match ready {
        Ok(true) => println!("STK8321 is ready!"),
        Ok(false) => println!("STK8321 is not ready!"),
        Err(e) => println!("Error checking if STK8321 is ready: {:?}", e),
    }
    loop {
        let x = stk8321.read_x().await.unwrap();
        let y = stk8321.read_y().await.unwrap();
        for (id, value) in [(0, x), (1, y)] {
            if MAPPING_SIGNAL
                .try_send(Event {
                    event_identifier: TILT_SENSOR_EVENT_IDENTIFIER,
                    id,
                    value: value as u16,
                })
                .is_err()
            {
                println!("tilt sensor event dropped: mapping queue full");
            }
        }

        Timer::after(Duration::from_millis(100)).await;
    }
}
