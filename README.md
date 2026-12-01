```
 ⡇ ⡇⢹⠁⢹⠁⡇ ⣏⡉ ⢎⡑⡎⢱⡇⢸⣏⡉⣎⣱⣇⠜⢇⢸ ⡷⢾⣎⣱⡎⠑⣇⣸⡇⡷⣸⣏⡉
 ⠧⠤⠇⠸ ⠸ ⠧⠤⠧⠤ ⠢⠜⠣⠪⠣⠜⠧⠤⠇⠸⠇⠱ ⠇ ⠇⠸⠇⠸⠣⠔⠇⠸⠇⠇⠹⠧⠤
 firmware
```
> [!CAUTION]
> This project is actively being developed with frequent breaking changes. Wires may shift, features are incomplete, and stability is not guaranteed. Use at your own risk and expect regular updates that might require SW/HW adjustments. Have fun!

> [!IMPORTANT]
> **Hi Squeaky Things** can happen at any time. _Little Squeaky Machine_ is ready to squeak, squuuueak, squeeeeeaak, squeaaaaaaaaak and drop some deep body shaking basses!

## Little Squeaky Machine Firmware

To build the firmware, just run `./build_run_app.sh`. Make sure you load the [`soundbank/`](soundbank/)  first: `.\build_and_upload_soundbank.sh`

The firmware temporarily uses a local `esp-println` 0.17.0 patch containing the
[upstream ESP32-S3 USB register fix](https://github.com/esp-rs/esp-hal/pull/6273).
USB MIDI uses the ESP32-S3's native USB connection, so the USB serial monitor
may disconnect when MIDI starts; this does not by itself indicate a crash.

All the (design) documentation (mkdocs) can be found in [`design/`](design/) and publish on readthedocs.

### Development container

Open the repository root in VS Code and choose **Dev Containers: Reopen in Container**. The image installs the latest ESP32-S3 Xtensa toolchain using `espup`, plus `espflash`. Rebuild the container to pick up newer toolchain releases.

The six path dependencies in `firmware/Cargo.toml` must exist as sibling directories of this repository on the host; the container mounts them alongside it. In a container terminal, build with:

```sh
cd firmware
cargo build --release --locked
```

Flashing from the container also requires access to the board's serial device. USB passthrough depends on the Docker host and is not configured by default; on macOS, flash from the host if the device is unavailable in the container.

The synth uses asynchronous I2S DMA streams on the second core. After changing the
audio loop or ESP dependencies, test sustained playback, MIDI responsiveness, and
patch save/resume on the device; host tests do not exercise DMA or flash parking.
Also check patch reload and rapid encoder movement. The main-core stack minimum is
enforced at link time, but both cores' stack headroom still needs hardware validation.

### Hardware-in-the-loop (ESP32-S3) synth performance tests

The separate [`firmware_performance/`](firmware_performance/) application benchmarks Little
Weirdo on the ESP32-S3.

Install the ESP Rust toolchain and `espflash`,
connect the device, and make sure its flash already contains a compatible soundbank at
`0x00220000`. 

From the repository root, run the `.\build_and_upload_soundbank.sh` first and then `./build_run_performance.sh` from the repository root.

This flashes the performance application and opens the serial monitor, replacing the normal
application. The display shows a progress bar counting completed synth and component workloads, then its headroom
summary. Turn encoder 1 to scroll through patch details, both synth measurements for every patch,
and all component measurements. 

Results include measurement and loop overhead and interrupts. They measure standalone processing,
not I2S, DMA, codec, or other firmware tasks, so they are not end-to-end hardware audio latency or
a guarantee that the complete firmware meets its deadlines.

The on-

## Tests

Firmware unit tests are organized by module in [`firmware/tests/unit/`](firmware/tests/unit/). Run the host-compatible tests from the repository root:

```sh
cargo test --offline --manifest-path firmware/tests/firmware-host/Cargo.toml
```

For an HTML coverage report, install `cargo-llvm-cov` and the LLVM tools for the
stable toolchain, then run:

```sh
cargo +stable install cargo-llvm-cov
rustup component add llvm-tools-preview --toolchain stable
cargo +stable llvm-cov --offline --manifest-path firmware/tests/firmware-host/Cargo.toml --html --open
```

The report covers the modules included in the host test crate, not the entire
firmware or its hardware-specific behavior. Other test files in `firmware/tests/unit/`
are not currently included in this host crate.

## Credits

- [Small Braille ASCII Font](https://patorjk.com/software/taag/#p=display&f=Small+Braille&t=LITTLE+WEIRDO&x=rainbow1&v=1&h=1&w=80&we=false)
- [Wavetable samples by Adventure Kid Waveforms ](https://github.com/KristofferKarlAxelEkstrand/AKWF-FREE)