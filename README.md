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

**The banked layout requires rebuilding and reflashing the soundbank; this overwrites
device-saved patches.** See the [flash layout](design/docs/flashlayout.md).

Rebuild and upload the soundbank after updating Little Weirdo or its patches. Sample-based
instruments are available in the patch selector; their oscillator voice-parameter menu is disabled.
The twenty-one `sf_` instruments use GPL-2.0 SoundFont samples; see
[`soundbank/soundfont/README.md`](soundbank/soundfont/README.md) for source and licensing.

USB MIDI uses the ESP32-S3's native USB connection, so the USB serial monitor
may disconnect when MIDI starts; this does not by itself indicate a crash.

All the (design) documentation (mkdocs) can be found in [`design/`](design/) and publish on readthedocs.

### Development container

Open the repository root in VS Code and choose **Dev Containers: Reopen in Container**. The image installs the latest ESP32-S3 Xtensa toolchain using `espup`, plus `espflash`. Rebuild the container to pick up newer toolchain releases.

The firmware uses `xtensa-lx-rt` 0.24 through ESP HAL 1.3. The LED driver is
pinned to an upstream revision until a HAL 1.3-compatible release is published.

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

### Input mixing

The **INPUT MIX** menu selects Off (the startup default), SoftwareNoEffects
(`SW No FX`), SoftwareEffects (`SW Effects`), or Codec mixing, the microphone or
LINE-IN source, and its codec gain. SoftwareNoEffects mixes stereo input after the
synth effects; SoftwareEffects averages the input channels to mono and mixes them
before the synth effects, gain, and pan. RX DMA runs in both software modes.
Microphone preamp gain starts at 20 dB; microphone and LINE-IN ADC gains
start at 15 dB. Key 1 selects the microphone gain stage, and encoder 4 adjusts
its bias voltage. Settings are retained for the session, not saved.
Select **NOISE GATE** from the main menu. Keys 1 and 2 toggle the
independent input and synth gates; encoder 1 adjusts their shared threshold.
Gate settings are saved with patches. The input gate works in the software
input modes, not Codec mode. The synth gate acts before the shared effects.
Loud signals can clip when combined, and codec effects may affect the input differently
between modes. See the [manual](design/docs/manual.md) for gain ranges and controls.

After flashing manually, start at low output volume and compare all four modes and
both sources with the input alone, synth alone, and both together. Check gain steps,
both output channels, rapid transitions, codec filter and surround, and serial errors.
Also check sustained playback, MIDI responsiveness, and patch save/resume.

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

### LED hardware test from a macOS dev container

The `led_hil` test targets revision 4 (33 LEDs). It lights all LEDs together
in red, green, blue, and white at reduced brightness, then ramps white from 10%
to 100% in 10% steps. Each step lasts two seconds before the chain switches off.
Full white can draw substantial current: ensure the board and power supply are
rated for all LEDs at full brightness before running. Watch the board: a passing
result means the driver writes succeeded, not that the LEDs actually lit or
displayed the correct colors and brightness.

The same probe-rs setup also runs the Little Weirdo hardware performance test.
The board needs a compatible soundbank already loaded at `0x00220000`; see the
[performance application instructions](#hardware-in-the-loop-esp32-s3-synth-performance-tests).
From `firmware/`, run:

```sh
cargo test-synth-perf
```

This uses a release build and streams results as each patch phase and component
finishes. It benchmarks every synth patch at note onset and after warmup, plus
the component workloads used by the performance application plus linear/logarithmic envelope and SoundFont-style sample oscillator workloads, and runs the whole synth with the internal and external filter on and off. Results show
per-frame time, block time range, average audio budget, deadline misses and
nonzero frames. The test fails if any whole-synth block exceeds the 44.1 kHz
deadline; component deadline misses are reported only. Measurements include
loop overhead and interrupts, and exclude I2S, DMA, codec and other firmware
tasks: they do not prove that the complete firmware meets its audio deadlines.

To visualize a run, save the output with `cargo test-synth-perf 2>&1 | tee perf.txt`
and open [tools/performance.html](tools/performance.html) in a browser. Load
`perf.txt` or paste it into the page. It is self-contained (no network needed)
and charts per-patch budget use, slowest block against the deadline, and
component cost.

The test flashes a test application, replacing the normal firmware. The runner
uses `--restore-unwritten` and does not erase or upload the soundbank; restore
the normal firmware afterward. Hardware access and live output require the
probe-rs connection described below.

Rebuild the dev container to install probe-rs 0.32.0 with remote support. On
macOS, the built-in USB
Serial/JTAG interface is not automatically exposed to the Linux container.
The following remote-probe setup does not require a privileged container, but
has not yet been verified with this board. It requires macOS Remote Login (SSH),
an SSH client in the container, and a USB data cable connected to the
ESP32-S3's USB Serial/JTAG interface. Close other programs using the probe.

1. Install the same probe-rs version on the Mac and confirm it detects the board:

   ```sh
   cargo install --locked --version 0.32.0 --features remote probe-rs-tools
   probe-rs list
   ```

2. On the Mac, create `~/.probe-rs.toml` with restrictive permissions (`chmod
   600 ~/.probe-rs.toml`). If that file already exists, merge the settings
   instead of overwriting it. Replace the placeholder with a random secret
   generated locally, for example with `openssl rand -hex 32`:

   ```toml
   [server]
   address = "127.0.0.1"
   port = 3000

   [[server.users]]
   name = "dev-container"
   token = "REPLACE_WITH_RANDOM_SECRET"
   access = "all"
   ```

   Keep the token private and never commit this file. Start `probe-rs serve`
   on the Mac and leave it running only while testing.

3. In a container terminal, connect an SSH tunnel to your Mac, replacing
   `MAC_USER` with your macOS login. Verify the SSH host key as usual:

   ```sh
   ssh -N -L 127.0.0.1:3000:127.0.0.1:3000 MAC_USER@host.docker.internal
   ```

   Leave this terminal open. In a second container terminal, enter the same
   token without putting it in shell history, and verify remote discovery:

   ```bash
   read -rs -p "probe-rs token: " PROBE_RS_REMOTE_TOKEN; echo
   export PROBE_RS_REMOTE_TOKEN
   export PROBE_RS_REMOTE_HOST=ws://127.0.0.1:3000
   probe-rs list
   ```

4. From that second terminal, run:

   ```sh
   cd firmware
   cargo test-led
   ```

   The alias selects probe-rs for this test only. Do not run
   `cargo test --test led_hil` without a probe-rs runner override: the normal
   firmware runner is espflash and cannot execute embedded-test.

   This flashes a test application, replacing the firmware, and the ESP-IDF
   image loader may also write the bootloader and partition table. Back up
   important flash data first. The command uses this project's partition table
   and does not request a chip erase; verify the layout on your board before
   running it. Restore the firmware afterward with the usual `espflash` workflow
   and reload the soundbank if needed.

Stop the SSH tunnel and server when finished, and run `unset
PROBE_RS_REMOTE_TOKEN PROBE_RS_REMOTE_HOST` in the test terminal. If the Mac
cannot see the probe, check the cable and USB/JTAG connection first. USB/IP is
an alternative but requires a compatible macOS USB/IP server and typically a
privileged helper; it has not been validated for this device.

## Credits

- [Small Braille ASCII Font](https://patorjk.com/software/taag/#p=display&f=Small+Braille&t=LITTLE+WEIRDO&x=rainbow1&v=1&h=1&w=80&we=false)
- [Wavetable samples by Adventure Kid Waveforms ](https://github.com/KristofferKarlAxelEkstrand/AKWF-FREE)