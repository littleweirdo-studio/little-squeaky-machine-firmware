#![no_std]
#![no_main]

mod led;
mod note_leds;
use core::ptr::addr_of_mut;

use crate::led::led_task;

mod about_display;
mod app_image;
mod boot_selection;
mod codec;
mod audio_input;
mod codec_filter_updates;
mod dac_volume;
mod display_diff;
mod encoder_highlights;
use crate::codec::codec_task;

mod filter_control;
mod synth;
use synth::synth_loop;

mod notifications;
mod synth_update_queue;
mod progress_bar;

mod midi_uart;
use midi_uart::midi_uart_task;

mod midi_usb;
use midi_usb::midi_usb_task;

mod midi_input;
mod midi_output;
mod mix_control;
mod noise_gate_control;
mod routing_control;
mod voice_selection;

mod oled;
mod welcome;
use crate::oled::oled_task;

mod encoder;
use crate::encoder::encoder_task;

mod keyboard_input;
mod sensor_control;
mod sensor_display;
mod shared_flash;
#[path = "../../soundbank/src/layout.rs"]
mod soundbank_layout;
mod patch_load;
mod touch_matrix;
use crate::keyboard_input::keyboard_input_task;

mod mapping;
use crate::mapping::mapping_task;

mod touch_input;
use crate::touch_input::touch_input_task;

mod tilt;
use crate::tilt::tilt_task;

//
use core::sync::atomic::{AtomicBool, AtomicU32};
use embassy_executor::Spawner;
use embassy_sync::{
    blocking_mutex::raw::{CriticalSectionRawMutex, NoopRawMutex},
    channel::Channel,
    mutex::Mutex,
    pubsub::{PubSubChannel, Publisher},
};
use embassy_time::{Duration, Timer};
use esp_alloc::heap_allocator;
use esp_backtrace as _;
use esp_hal::{
    Async,
    clock::CpuClock,
    interrupt::Priority,
    ram,
    system::{Cpu, CpuControl, Stack},
};
use static_cell::StaticCell;
//

extern crate alloc;

//
use esp_hal::timer::timg::TimerGroup;
use shared_flash::{FlashBus, SharedFlash};
//

// channel for sharing midi message between tasks and processes running on different cores.
#[derive(Clone)]
struct MidiEvent {
    message: midi_msg::MidiMsg,
    local: bool,
}

static MIDI_MESSAGE_CHANNEL: PubSubChannel<CriticalSectionRawMutex, MidiEvent, 50, 5, 5> =
    PubSubChannel::new();

struct LocalMidiPublisher(Publisher<'static, CriticalSectionRawMutex, MidiEvent, 50, 5, 5>);

impl LocalMidiPublisher {
    async fn publish(&self, message: midi_msg::MidiMsg) {
        self.0
            .publish(MidiEvent {
                message,
                local: true,
            })
            .await;
    }
}

static PATCH_SAVE_REQUEST_CHANNEL: Channel<CriticalSectionRawMutex, synth::PatchSaveRequest, 1> =
    Channel::new();
static PATCH_SAVE_RESULT_CHANNEL: Channel<CriticalSectionRawMutex, synth::PatchSaveResult, 1> =
    Channel::new();
static PATCH_SAVE_DMA_PAUSE_CHANNEL: Channel<CriticalSectionRawMutex, (), 1> = Channel::new();
static PATCH_SAVE_DMA_PAUSED_CHANNEL: Channel<CriticalSectionRawMutex, (), 1> = Channel::new();
static PATCH_SAVE_DMA_RESUMED_CHANNEL: Channel<CriticalSectionRawMutex, bool, 1> = Channel::new();
static PATCH_SAVE_PARK_READY: AtomicBool = AtomicBool::new(false);
static PATCH_SAVE_RESUME: AtomicBool = AtomicBool::new(false);
pub(crate) static SOUNDBANK_READY: AtomicBool = AtomicBool::new(false);
pub(crate) static SOUNDBANK_SAMPLE_COUNT: AtomicU32 = AtomicU32::new(0);
pub(crate) static SOUNDBANK_SAMPLES_LOADED: AtomicU32 = AtomicU32::new(0);
static FLASH_READY: Channel<CriticalSectionRawMutex, Option<SharedFlash>, 1> = Channel::new();

// Leave space for core 0's flash read-modify-write stack buffers.
static mut APP_CORE_STACK: Stack<200_000> = Stack::new();

pub static USB_MIDI_ENABLED: AtomicBool = AtomicBool::new(true);
pub static UART_MIDI_ENABLED: AtomicBool = AtomicBool::new(true);
static GROUP_ENVELOPE_ENABLED: AtomicBool = AtomicBool::new(false);

// Board revision switch: false = revision 3, true = revision 4 (keyboard matrix and leds).
pub const REVISION_4: bool = true;
const TOUCH_ENABLED: bool = true;
const USB_MIDI_HW_ENABLED: bool = false;

type I2c1Bus = Mutex<NoopRawMutex, esp_hal::i2c::master::I2c<'static, Async>>;

esp_bootloader_esp_idf::esp_app_desc!();

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[esp_rtos::main]
async fn main(spawner: Spawner) {
    esp_println::logger::init_logger_from_env();
    esp_println::println!("⡇ ⡇⢹⠁⢹⠁⡇ ⣏⡉ ⢎⡑⡎⢱⡇⢸⣏⡉⣎⣱⣇⠜⢇⢸ ⡷⢾⣎⣱⡎⠑⣇⣸⡇⡷⣸⣏⡉");
    esp_println::println!("⠧⠤⠇⠸ ⠸ ⠧⠤⠧⠤ ⠢⠜⠣⠪⠣⠜⠧⠤⠇⠸⠇⠱ ⠇ ⠇⠸⠇⠸⠣⠔⠇⠸⠇⠇⠹⠧⠤");
    esp_println::println!("Firmware {}\n", VERSION);
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    esp_println::println!("-:= > Set CPU Speed to {:?}", config.clock_config());
    esp_println::println!(
        "-:= > Starting Little Squeaky Machine on core {}",
        Cpu::current() as usize
    );
    let peripherals = esp_hal::init(config);

    let config =
        esp_hal::i2c::master::Config::default().with_frequency(esp_hal::time::Rate::from_khz(400));
    let i2c = esp_hal::i2c::master::I2c::new(peripherals.I2C0, config)
        .unwrap()
        .with_sda(peripherals.GPIO47)
        .with_scl(peripherals.GPIO48)
        .into_async();

    static I2C_BUS: StaticCell<I2c1Bus> = StaticCell::new();
    let i2c_bus = I2C_BUS.init(Mutex::new(i2c));

    // Use 64kB in dram2_seg for the heap, which is otherwise unused.
    heap_allocator!(#[ram(reclaimed)] size: 64000);

    // Initialize PSRAM and add it as a heap memory region
    esp_alloc::psram_allocator!(peripherals.PSRAM, esp_hal::psram);

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    // spawn the tasks
    spawner.spawn(notifications::synth_notification_task().unwrap());
    spawner.spawn(led_task().unwrap());
    Timer::after(Duration::from_millis(10)).await;

    let mut cpu_control = CpuControl::new(peripherals.CPU_CTRL);
    let _guard = cpu_control
        .start_app_core(unsafe { &mut *addr_of_mut!(APP_CORE_STACK) }, move || {
            // SAFETY: the only flash writes park this core before accessing flash.
            let storage = unsafe { esp_storage::FlashStorage::new(peripherals.FLASH).multicore_ignore() };
            let required_flash_capacity = crate::soundbank_layout::SOUNDBANK_OFFSET as usize
                + crate::soundbank_layout::SOUNDBANK_SIZE as usize;
            if storage.capacity() < required_flash_capacity {
                esp_println::println!("flash capacity too small: {} bytes", storage.capacity());
                assert!(FLASH_READY.try_send(None).is_ok(), "flash status channel full");
                return;
            }
            static FLASH_BUS: StaticCell<FlashBus> = StaticCell::new();
            let flash = SharedFlash(FLASH_BUS.init(FlashBus::new(storage)));
            assert!(FLASH_READY.try_send(Some(flash)).is_ok(), "flash status channel full");
            static EXECUTOR: StaticCell<esp_rtos::embassy::InterruptExecutor<2>> = StaticCell::new();
            let executor = EXECUTOR.init(esp_rtos::embassy::InterruptExecutor::new(
                peripherals.FROM_CPU_INTR2,
            ));
            // Match DMA interrupt priority so flash-pause code cannot be interrupted while parked.
            executor.start(Priority::max()).spawn(synth_loop(flash).unwrap());
            loop {
                esp_hal::interrupt::wait_for_interrupt();
            }
        })
        .unwrap();

    let Some(flash) = FLASH_READY.receive().await else {
        return;
    };
    Timer::after(Duration::from_millis(10)).await;
    if USB_MIDI_HW_ENABLED {
     spawner.spawn(midi_usb_task(peripherals.USB_FS, peripherals.GPIO20, peripherals.GPIO19).unwrap());
    }
    Timer::after(Duration::from_millis(10)).await;
    spawner.spawn(midi_uart_task().unwrap());

    Timer::after(Duration::from_millis(10)).await;
    spawner.spawn(oled_task(i2c_bus, flash).unwrap());

    while !SOUNDBANK_READY.load(core::sync::atomic::Ordering::Acquire) {
        Timer::after(Duration::from_millis(100)).await;
    }
    spawner.spawn(codec_task(i2c_bus).unwrap());

    Timer::after(Duration::from_millis(10)).await;
    spawner.spawn(keyboard_input_task().unwrap());
    spawner.spawn(encoder_task().unwrap());
    spawner.spawn(mapping_task(flash).unwrap());

    if TOUCH_ENABLED {
        spawner.spawn(touch_input_task(i2c_bus).unwrap());
    }


    spawner.spawn(tilt_task(i2c_bus).unwrap());

    loop {
        Timer::after(Duration::from_millis(10)).await;
    }
}
