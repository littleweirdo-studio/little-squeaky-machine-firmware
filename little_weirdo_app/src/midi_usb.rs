// Import required crates and modules
use embassy_futures::{
    join::join,
    select::{Either, select},
};
use embassy_time::{Duration, Timer};

// USB and MIDI related imports
use embassy_usb::class::midi::device::{MidiClass, MidiClassConfig, Receiver, Sender};
use embassy_usb::driver::EndpointError;

// External crates
extern crate alloc;
use embassy_usb::Builder;
use esp_alloc as _;
use esp_backtrace as _;

// ESP-HAL specific imports
use core::sync::atomic::Ordering;
use esp_hal::peripherals::{GPIO19, GPIO20, USB_FS};
use esp_hal::usb::otg::{Usb, embassy_usb_device::Driver};
use esp_println::println;
use midi_msg::ReceiverContext;

// Custom module imports
use crate::{
    MIDI_MESSAGE_CHANNEL, USB_MIDI_ENABLED,
    midi_output::{USB_CONNECTED, USB_DROPPED, USB_OUT, usb_packet},
};
use usbd_midi::packet::reader::UsbMidiPacketReader;

/// Main task for handling MIDI communication over USB
///
/// This task initializes and manages USB MIDI class communication:
/// - Sets up USB peripheral with proper configuration
/// - Creates MIDI class for USB communication
/// - Handles USB connection and MIDI packet reading
/// - Parses incoming MIDI messages and forwards them to the main channel
#[embassy_executor::task]
pub async fn midi_usb_task(usb0: USB_FS<'static>, dp: GPIO20<'static>, dm: GPIO19<'static>) {
    let usb = Usb::new_fs(usb0, dp, dm);

    // Buffer for USB OUT endpoint
    let mut ep_out_buffer = [0u8; 1024];

    // Configure USB driver
    let config = esp_hal::usb::otg::embassy_usb_device::Config::default();
    let driver = Driver::new(usb, &mut ep_out_buffer, config);

    // Setup USB device configuration
    let mut config = embassy_usb::Config::new(0x303A, 0x3001); // Vendor ID and Product ID
    config.manufacturer = Some("Hi Squeaky Things"); // Device manufacturer
    config.product = Some("Little Squeaky Machine"); // Device product name
    config.serial_number = Some("LSM0000001"); // Device serial number
    config.device_class = 0x00; // USB device class
    config.device_sub_class = 0x00; // USB device sub-class
    config.device_protocol = 0x00; // USB device protocol
    config.composite_with_iads = false; // Not using IADs

    // Buffers for USB descriptors and control
    let mut config_descriptor = [0; 256];
    let mut bos_descriptor = [0; 256];
    let mut control_buf = [0; 64];

    // Create USB device builder
    let mut builder = Builder::new(
        driver,
        config,
        &mut config_descriptor,
        &mut bos_descriptor,
        &mut [],
        &mut control_buf,
    );

    // Initialize the actual MIDI class with 1 IN and 1 OUT endpoint, 64-byte packet size
    let midi_class = MidiClass::new(&mut builder, MidiClassConfig::default());
    let (midi_sender, midi_receiver) = midi_class.split();
    let mut midi_sender = midi_sender.expect("USB MIDI requires an IN endpoint");
    let mut midi_receiver = midi_receiver.expect("USB MIDI requires an OUT endpoint");

    // Build the USB device
    let mut usb_device = builder.build();

    // Run the USB device in background
    let usb_future = usb_device.run();

    // Wait a short time for USB to initialize
    Timer::after(Duration::from_millis(100)).await;

    // Process MIDI packets in background
    let process_midi = async {
        loop {
            // Wait for USB connection
            midi_receiver.wait_connection().await;
            midi_sender.wait_connection().await;
            USB_OUT.clear();
            USB_CONNECTED.store(true, Ordering::Release);
            let result = select(midi_read(&mut midi_receiver), midi_write(&mut midi_sender)).await;
            USB_CONNECTED.store(false, Ordering::Release);
            let (Either::First(error) | Either::Second(error)) = result;
            println!("USB MIDI endpoint error: {:?}", error);
            Timer::after(Duration::from_millis(100)).await;
        }
    };

    // Run both USB processing and MIDI reading concurrently
    join(usb_future, process_midi).await;
}

/// Read and process MIDI packets from USB
///
/// This function continuously reads MIDI packets from the USB MIDI class,
/// parses them using the midi_msg library, and sends valid messages to the
/// main MIDI message channel.
///
async fn midi_read<'d>(receiver: &mut Receiver<'d, Driver<'d>>) -> EndpointError {
    // Buffer for reading MIDI packets
    let mut buf = [0; 64];

    // Context for MIDI message parsing
    let mut context = ReceiverContext::new();
    let sender = MIDI_MESSAGE_CHANNEL
        .publisher()
        .expect("USB MIDI requires an available MIDI publisher");

    loop {
        match receiver.read_packet(&mut buf).await {
            Ok(len) => {
                if len % 4 != 0 {
                    println!("USB MIDI: invalid packet length {}", len);
                    continue;
                }
                // Create a reader for USB MIDI packets
                let buffer_reader = UsbMidiPacketReader::new(&buf, len);

                // Process each MIDI packet in the buffer
                for packet in buffer_reader {
                    let packet = match packet {
                        Ok(packet) => packet,
                        Err(error) => {
                            println!("USB MIDI packet error: {:?}", error);
                            continue;
                        }
                    };
                    // Parse the MIDI message with context
                    let parsed_message = midi_msg::MidiMsg::from_midi_with_context_no_extensions(
                        packet.payload_bytes(), // Get payload bytes from packet
                        &mut context,           // Use the context for parsing
                    );

                    // Handle parsed message or error
                    match parsed_message {
                        Ok((message, _size_of_processed_bytes)) =>
                        // Send valid MIDI message to main channel
                        {
                            if USB_MIDI_ENABLED.load(Ordering::Acquire) {
                                sender
                                    .publish(crate::MidiEvent {
                                        message,
                                        local: false,
                                    })
                                    .await;
                            }
                        }
                        Err(e) => println!("Error = {:?}", e),
                    }
                }
            }
            Err(error) => return error,
        }
    }
}
async fn midi_write<'d>(sender: &mut Sender<'d, Driver<'d>>) -> EndpointError {
    loop {
        let message = USB_OUT.receive().await;
        let dropped = USB_DROPPED.swap(0, Ordering::Relaxed);
        if dropped != 0 {
            println!("USB MIDI output queue full: dropped {} messages", dropped);
        }
        if !USB_MIDI_ENABLED.load(Ordering::Acquire) {
            continue;
        }
        let packet = match usb_packet(&message.to_midi()) {
            Ok(packet) => packet,
            Err(error) => {
                println!("USB MIDI encoding error: {:?}", error);
                continue;
            }
        };
        if let Err(error) = sender.write_packet(&packet).await {
            return error;
        }
    }
}
