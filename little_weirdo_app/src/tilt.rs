use driver_stk8321::STK8321;
use embassy_embedded_hal::shared_bus::asynch::i2c::I2cDevice;
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_println::println;

use crate::{I2c1Bus, mapping::TILT_SENSOR_EVENT_IDENTIFIER};
use little_weirdo_gui::{Event, MAPPING_SIGNAL};

fn send_tilt_event(id: u8, value: u16) {
    if MAPPING_SIGNAL
        .try_send(Event {
            event_identifier: TILT_SENSOR_EVENT_IDENTIFIER,
            id,
            value,
        })
        .is_err()
    {
        println!("tilt sensor event dropped: mapping queue full");
    }
}

#[embassy_executor::task]
pub async fn tilt_task(i2c_bus: &'static I2c1Bus) {
    let i2c_dev = I2cDevice::new(i2c_bus);
    let mut stk8321 = STK8321::new(i2c_dev);
    loop {
        match stk8321.is_ready().await {
            Ok(true) => {}
            Ok(false) => {
                println!("STK8321 is not ready");
                send_tilt_event(2, 0);
                Timer::after(Duration::from_secs(5)).await;
                continue;
            }
            Err(error) => {
                println!("STK8321 readiness check failed: {:?}", error);
                send_tilt_event(2, 0);
                Timer::after(Duration::from_secs(5)).await;
                continue;
            }
        }
        if let Err(error) = stk8321.init().await {
            println!("STK8321 initialization failed: {:?}", error);
            send_tilt_event(2, 0);
            Timer::after(Duration::from_secs(5)).await;
            continue;
        }
        println!("STK8321 is ready");
        loop {
            let x = match stk8321.read_x().await {
                Ok(value) => value,
                Err(error) => {
                    println!("STK8321 X read failed: {:?}", error);
                    break;
                }
            };
            let y = match stk8321.read_y().await {
                Ok(value) => value,
                Err(error) => {
                    println!("STK8321 Y read failed: {:?}", error);
                    break;
                }
            };
            for (id, value) in [(0, x), (1, y)] {
                send_tilt_event(id, value as u16);
            }
            Timer::after(Duration::from_millis(100)).await;
        }
        send_tilt_event(2, 0);
        Timer::after(Duration::from_secs(5)).await;
    }
}
