```
 ⡇ ⡇⢹⠁⢹⠁⡇ ⣏⡉ ⢎⡑⡎⢱⡇⢸⣏⡉⣎⣱⣇⠜⢇⢸ ⡷⢾⣎⣱⡎⠑⣇⣸⡇⡷⣸⣏⡉
 ⠧⠤⠇⠸ ⠸ ⠧⠤⠧⠤ ⠢⠜⠣⠪⠣⠜⠧⠤⠇⠸⠇⠱ ⠇ ⠇⠸⠇⠸⠣⠔⠇⠸⠇⠇⠹⠧⠤
 synth_app
```
> [!CAUTION]
> This project is actively being developed with frequent breaking changes. Wires may shift, features are incomplete, and stability is not guaranteed. Use at your own risk and expect regular updates that might require SW/HW adjustments. Have fun!

> [!IMPORTANT]
> **Hi Squeaky Things** can happen at any time. _Little Squeaky Machine_ is ready to squeak, squuuueak, squeeeeeaak, squeaaaaaaaaak and drop some deep body shaking basses!

## Little Squeaky Machine Firmware

For first installation or when switching from the previous three-slot layout,
run `./build_install_machine.sh`. This installs the launcher, synth, and example
apps, initializes all six app slots, resets boot selection, and uploads the
soundbank. **Installation discards saved patches and all optional apps.** The
soundbank stays at `0x006a0000` from the previous three-slot layout; older
layouts used a different address. See the [flash layout](design/docs/flashlayout.md).
For subsequent firmware updates, run `./build_run_app.sh`, or build the four
packages and run `./flash_app.sh` from the repository root:

```sh
(cd synth_app && cargo build --release)
(cd launcher_app && cargo build --release)
(cd example_app && cargo build --release)
(cd wifi_app && cargo build --release)
./flash_app.sh
```

Both update scripts overwrite `app2` and `app3` with the example apps, but do not
re-upload the soundbank or erase `app4` through `app6`. Do not use them to
switch from the previous layout: the changed slot count requires a fresh
installation and boot-selection reset.

The standalone Cargo project for the factory launcher is [`launcher_app/`](launcher_app/).
It continues to use the shared firmware boot-selection code and partition table.

The launcher shows the synth's splash screen before its scrolling menu. Turn
encoder 4 or press `M` to dismiss the splash early, then use encoder 4 and `M`
to select an app. Unavailable apps are marked `N/A`. The selected app remains
the startup app across resets. In the synth, select **APP LAUNCHER** to return;
unsaved changes are lost on restart. Select **SAMPLER** (slot `app2`) for the
example app; press `M` there to return to the launcher. Select **WIFI** (slot
`app3`) for the Wi-Fi uploader. Use encoder 4 and `M` to select **APP LAUNCHER**
and return. Slots `app4` through
`app6` are initially unavailable.

### Wi-Fi app uploader

The separately buildable [`wifi_app/`](wifi_app/) joins a 2.4 GHz,
WPA2-compatible network using push-button WPS. Start **WIFI**, press keypad key
`1` then press the router's WPS button, or use encoder 4 and `M` to select
**WPS** in the app menu. Select **STATUS** to see the connection state and IP
address. Press `M` on the status screen to return to the menu; select
**APP LAUNCHER** to return to the launcher. The app saves credentials and
reconnects automatically after restart; repeat pairing to change networks. The
router must provide a single network credential. Open networks and WPA-only
networks are not supported. Keyboard wiring follows the synth's board revision
setting in
[`synth_app/src/board.rs`](synth_app/src/board.rs).

The update scripts install the new partition table without intentionally erasing
the Wi-Fi configuration partition. Credentials are stored in flash, including
the previous saved network when pairing again; they are plaintext unless flash
encryption is enabled. Anyone with physical flash access can otherwise recover
them. Erasing `0x12000`–`0x13fff` removes both saved records.

**Use only on a trusted network.** The upload page uses unencrypted HTTP and
has no authentication: anyone with network access can replace installed apps
and download or replace the soundbank and saved patches.
Do not expose it to the internet or an untrusted network. While **WIFI** is
running, open `http://<device-address>/` on a device on the same network,
choose an app slot and upload a compatible ESP32-S3 `.bin` image. The selected
slot is overwritten; the running Wi-Fi slot cannot be overwritten. Uploads
do not change the selected startup app. Select **APP LAUNCHER** in the Wi-Fi
menu, then choose the installed app in the launcher. If `M` is pressed during
an upload, return waits for the upload to finish or fail.

Generate a slot-specific `.bin` from a compatible ELF before uploading:

```sh
espflash save-image --chip esp32s3 --flash-size 16mb \
  --partition-table synth_app/partitions.csv --target-app-partition app4 \
  path/to/application.elf application.bin
```

Select the same target slot in the web page. The uploader checks image size,
ESP32-S3 header, launcher marker for slots 2–6, segment lengths, checksum and appended hash,
but cannot guarantee that an app works or can return to the launcher. An
interrupted upload may leave the destination unavailable; upload it again.

The same page can download the complete 8 MiB soundbank, including saved
patches, as `soundbank.bin`. It can also upload a previously downloaded image or
the image generated by `soundbank/` (`squeaky_weirdo.bin`).
The soundbank contents section shows its name, counts, patch and waveform
names, and sample bank/slot IDs. Use Refresh after changes; sample names are
not stored in the soundbank. Select a patch to download its current settings
as JSON. Waveform thumbnails load as you scroll, and the audio data is read on
demand.
The page can also upload a patch JSON to the next empty patch slot (up to 200
slots). It checks the patch against the soundbank before writing; restart the
synth to use it. Back up the soundbank first: an interrupted flash write can
damage the soundbank and its saved patches.
Uploading **replaces all saved patches**. Back up first: an interrupted upload
can leave the soundbank unusable until it is restored. The uploader checks the
image size and verifies flash writes, but does not validate soundbank contents
or compatibility. Returning to the launcher waits for a transfer to finish or
fail.

### Installing another application

Use [`example_app/`](example_app/) as a minimal, separately buildable Cargo
package. Its package name, `lsm_app_example`, supplies the required descriptor
project name. To make another app, use the example as a starting point, keep an
`lsm_app_` project name in its descriptor, and build it with
`cargo build --release` from its package directory. Adapt the example's launcher
return action to stop any other tasks, DMA, or core before writing flash.
Flash the resulting ELF to `app2` through `app6` as shown below.

Other ESP32-S3 applications must fit in a 1 MiB slot, use a hashed ESP-IDF
image, set the ESP app descriptor project name to start with `lsm_app_`, and
implement an in-app return action. With Rust's `esp_app_desc!()` default,
the Cargo package name supplies this marker. The marker declares compatibility;
it cannot prove that the return action works. To return to the launcher,
select the factory partition using the `esp-bootloader-esp-idf` OTA API's
`reset_data()` and restart only after the M/GPIO0 button is released. An app
must coordinate flash access with its own tasks, other core, and DMA. Image
validation cannot verify that an app implements this contract. For example,
to install a compatible ELF into slot 2:

```sh
espflash flash --chip esp32s3 --partition-table synth_app/partitions.csv \
  --target-app-partition app2 path/to/application.elf
```

Return to the launcher to select it. Slots 3 through 6 use labels `app3` through
`app6`. Flashing an app does not itself change the selected boot target. The
update scripts replace anything installed in `app2` and `app3`; use `app4` through `app6`
for apps that should survive normal updates. An incompatible or broken app may
be unable to return to the launcher.

### Recovery

If a selected app cannot return, connect the device in serial download mode and
run `espflash erase-region 0x0000f000 0x00002000` to clear boot selection.
This selects the factory launcher on the next boot. If the launcher or partition
table was replaced, run `./build_run_app.sh` to restore them; rebuild/upload the
soundbank if the previous workflow overwrote it. The stock bootloader is not
assumed to recover automatically from a valid but malfunctioning app.

### Device verification

After installation, verify on the device:

1. The launcher shows SYNTH, SAMPLER, WIFI, and APP 4 through APP 6.
   The last three are unavailable after installation; selecting one does not
   reboot. Start SYNTH and check audio and controls.
2. Reset and power-cycle: Synth starts again. Select **APP LAUNCHER** to return,
   including after saving a patch and while audio is playing.
3. Start SAMPLER, reset and power-cycle to check persistence, then press `M`
   to return. If compatible apps are available, install them in `app4` through
   `app6` and verify each slot's selection, persistence, and return action.
4. Pair WIFI with the router's WPS button; power-cycle to check reconnection.
   Check DHCP, display, upload to an unused slot,
   rejection of its running slot and malformed images, and return to launcher.
   Check the recovery procedure above and reload the synth afterward.

Rebuild and upload the soundbank after updating Little Weirdo or its patches. Sample-based
instruments are available in the patch selector; their oscillator voice-parameter menu is disabled.
The twenty-one `sf_` instruments use GPL-2.0 SoundFont samples; see
[`soundbank/soundfont/README.md`](soundbank/soundfont/README.md) for source and licensing.

To build additional soundbanks, create directories such as `soundbank/data/soundbank_x`
and `soundbank/data/soundbank_y`. Each directory needs `patches/src` (JSON patches),
`waveforms/src` and `samples/src`; place mono, 16-bit, 44.1 kHz WAV files in
`waveforms/src/bank0` through `bank4` and `samples/src/bank0` through `bank1`;
waveforms must each contain exactly 600 samples.
Unused bank directories may be omitted. Files are sorted by name within each bank,
and patch references are validated against that soundbank's contents.
Generated patches are written to `patches/bank0`, and generated audio to
`waveforms/bank0` through `bank4` and `samples/bank0` through `bank1`.
Existing generated files in the old parent directories are not used or removed.

The existing bank is in `soundbank/data/squeaky_weirdo`. Run
`cd soundbank && cargo run` to build every bank. Each directory produces
`<directory-name>.bin` in `soundbank/`, with the directory name stored as its
soundbank name. The existing bank also produces the compatibility copy
`little_squeaky_machine_data_image.bin`. To upload one, run
`./build_and_upload_soundbank.sh soundbank_x` from the repository root; omit
the name to upload the existing bank. Uploading replaces the device's current
soundbank and saved patches, so back them up first.

USB MIDI uses the ESP32-S3's native USB connection, so the USB serial monitor
may disconnect when MIDI starts; this does not by itself indicate a crash.

All the (design) documentation (mkdocs) can be found in [`design/`](design/) and publish on readthedocs.

### Development container

Open the repository root in VS Code and choose **Dev Containers: Reopen in Container**. The image installs the latest ESP32-S3 Xtensa toolchain using `espup`, plus `espflash`. Rebuild the container to pick up newer toolchain releases.

The firmware uses `xtensa-lx-rt` 0.24 through ESP HAL 1.3. The LED driver is
pinned to an upstream revision until a HAL 1.3-compatible release is published.

The six path dependencies in `synth_app/Cargo.toml` must exist as sibling directories of this repository on the host; the container mounts them alongside it. In a container terminal, build with:

```sh
cd synth_app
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

The separate [`synth_performance_app/`](synth_performance_app/) application benchmarks Little
Weirdo on the ESP32-S3.

Install the ESP Rust toolchain and `espflash`,
connect the device, and make sure its flash already contains a compatible soundbank at
`0x006a0000`.

From the repository root, run `./build_and_upload_soundbank.sh` first and then
`./build_run_performance.sh --standalone`.

This explicitly replaces the launcher, clears boot selection, and opens the
serial monitor. Restore the launcher with `./build_run_app.sh` afterward.
The display shows a progress bar counting completed synth and component workloads, then its headroom
summary. Turn encoder 1 to scroll through patch details, both synth measurements for every patch,
and all component measurements. 

Results include measurement and loop overhead and interrupts. They measure standalone processing,
not I2S, DMA, codec, or other firmware tasks, so they are not end-to-end hardware audio latency or
a guarantee that the complete firmware meets its deadlines.

The on-

## Tests

Firmware unit tests are organized by their owning packages. Run the host-compatible
tests from the repository root:

```sh
cargo test --manifest-path lsm_app_common/Cargo.toml --features boot,soundbank
cargo test --manifest-path synth_app/Cargo.toml --lib
cargo test --manifest-path launcher_app/Cargo.toml --lib
cargo test --manifest-path wifi_app/Cargo.toml --lib
cargo test --manifest-path synth_performance_app/Cargo.toml --lib
```

The `lsm_app_common` crate holds code shared by the applications, including
boot selection, encoder navigation, display helpers, and the soundbank layout.
Enable `boot` for partition selection, `soundbank` for the shared serialized
layout, and `welcome` for the welcome display; the remaining modules need no
features. The soundbank generator and applications share its layout types and
key functions.

For an HTML report of the synth package's host-test coverage, install
`cargo-llvm-cov` and the LLVM tools for the stable toolchain, then run:

```sh
cargo +stable install cargo-llvm-cov
rustup component add llvm-tools-preview --toolchain stable
cargo +stable llvm-cov --manifest-path synth_app/Cargo.toml --lib --html --open
```

The report covers the synth modules included in its library tests, not the
entire synth application or its hardware-specific behavior.

### LED hardware test from a macOS dev container

The `led_hil` test targets revision 4 (33 LEDs). It lights all LEDs together
in red, green, blue, and white at reduced brightness, then ramps white from 10%
to 100% in 10% steps. Each step lasts two seconds before the chain switches off.
Full white can draw substantial current: ensure the board and power supply are
rated for all LEDs at full brightness before running. Watch the board: a passing
result means the driver writes succeeded, not that the LEDs actually lit or
displayed the correct colors and brightness.

The same probe-rs setup also runs the Little Weirdo hardware performance test.
The board needs a compatible soundbank already loaded at `0x006a0000`; see the
[performance application instructions](#hardware-in-the-loop-esp32-s3-synth-performance-tests).
From `synth_app/`, run:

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

The test flashes a test application, replacing the synth slot. Select Synth
before running it. The runner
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
   cd synth_app
   cargo test-led
   ```

   The alias uses the probe-rs runner and targets the synth slot. Select Synth
   in the launcher before running the test.

   This flashes a test application, replacing the firmware, and the ESP-IDF
   image loader may also write the bootloader and partition table. Back up
   important flash data first. The command uses this project's partition table
   and does not request a chip erase; verify the layout on your board before
   running it. Restore the firmware afterward with `./build_run_app.sh`
   and reload the soundbank if needed.

Stop the SSH tunnel and server when finished, and run `unset
PROBE_RS_REMOTE_TOKEN PROBE_RS_REMOTE_HOST` in the test terminal. If the Mac
cannot see the probe, check the cable and USB/JTAG connection first. USB/IP is
an alternative but requires a compatible macOS USB/IP server and typically a
privileged helper; it has not been validated for this device.

## Credits

- [Small Braille ASCII Font](https://patorjk.com/software/taag/#p=display&f=Small+Braille&t=LITTLE+WEIRDO&x=rainbow1&v=1&h=1&w=80&we=false)
- [Wavetable samples by Adventure Kid Waveforms ](https://github.com/KristofferKarlAxelEkstrand/AKWF-FREE)