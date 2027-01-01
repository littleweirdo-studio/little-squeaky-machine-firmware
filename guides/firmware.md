# Installation and operation

Run commands from the repository root unless stated otherwise.

For first installation or when switching from the previous three-slot layout,
run `./build_install_machine.sh`. This installs the launcher, synth, example,
Wi-Fi, and performance apps, initializes all six app slots, resets boot selection, and uploads the
soundbank. **Installation discards saved patches and all optional apps.** The
installer prompts you to select the soundbank and whether to rebuild an existing image. The
soundbank stays at `0x006a0000` from the previous three-slot layout; older
layouts used a different address. See the [flash layout](../design/docs/flashlayout.md).
For subsequent firmware updates, run `./build_run_app.sh`, or build the five
packages and run `./flash_app.sh` from the repository root:

```sh
(cd little_weirdo_app && cargo build --release --bins)
(cd launcher_app && cargo build --release)
(cd example_app && cargo build --release)
(cd wifi_app && cargo build --release)
(cd little_weirdo_performance_app && cargo build --release)
./flash_app.sh
```

Both update scripts overwrite `app1` through `app4`, but do not
re-upload the soundbank or erase `app5` and `app6`. Do not use them to
switch from the previous layout: the changed slot count requires a fresh
installation and boot-selection reset.

The standalone Cargo project for the factory launcher is [`launcher_app/`](../launcher_app/).
It continues to use the shared firmware boot-selection code and partition table.

The launcher shows the synth's splash screen before its scrolling menu. Turn
encoder 4 or press `M` to dismiss the splash early, then use encoder 4 and `M`
to select an app. Unavailable apps are marked `N/A` and skipped while scrolling.
If no apps are available, selecting a slot displays `App unavailable`. The selected app remains
the startup app across resets. In the synth, select **APP LAUNCHER** to return;
unsaved changes are lost on restart. Select **EXAMPLE** (slot `app2`) for the
example app; press `M` there to return to the launcher. Select **WIFI** (slot
`app3`) for the Wi-Fi uploader. Use encoder 4 and `M` to select **APP LAUNCHER**
and return. The performance app is installed in `app4`, labelled **CAT**.
Hold `M` during the performance test or on its results screen to return to the
launcher; this stops the test. The app checks the button between measurement
blocks, so keep it pressed until **Release M** appears, then release it to restart.
Slots `app5` and `app6` are initially unavailable and appear as **APP 5 (N/A)**
and **APP 6 (N/A)**. Names and icons come from each app, regardless of its slot.
Older apps without metadata remain launchable and use a generic slot label and icon.

### Wi-Fi app uploader

The separately buildable [`wifi_app/`](../wifi_app/) joins a 2.4 GHz,
WPA2-compatible network using push-button WPS. Start **WIFI**, press keypad key
`1` then press the router's WPS button, or use encoder 4 and `M` to select
**WPS** in the app menu. Select **STATUS** to see the connection state and IP
address. Press `M` on the status screen to return to the menu; select
**APP LAUNCHER** to return to the launcher. The app saves credentials and
reconnects automatically after restart; repeat pairing to change networks. The
router must provide a single network credential. Open networks and WPA-only
networks are not supported. Keyboard wiring follows the synth's board revision
setting in
[`lsm_app_common/src/board.rs`](../lsm_app_common/src/board.rs).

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

After building the applications in release mode, run
`./convert_apps_for_wifi.sh` to write a `.bin` for every optional app to
`wifi_images/`. To convert a single ELF, generate a slot-specific `.bin`:

```sh
espflash save-image --chip esp32s3 --flash-size 16mb \
  --partition-table launcher_app/partitions.csv --target-app-partition app4 \
  path/to/application.elf application.bin
```

Select the same target slot in the web page. The uploader checks image size,
ESP32-S3 header, segment lengths, checksum and appended hash,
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

Use [`example_app/`](../example_app/) as a minimal, separately buildable Cargo
package. To make another app, use the example as a starting point and build it with
`cargo build --release` from its package directory. Adapt the example's launcher
return action to stop any other tasks, DMA, or core before writing flash.
Flash the resulting ELF to `app2` through `app6` as shown below.

To give an app a launcher name and icon, add this alongside
`esp_bootloader_esp_idf::esp_app_desc!()`:

```rust
app_common::app_metadata!("MY APP", app_common::app_metadata::icon::CAT);
```

Names contain 1 to 40 printable ASCII characters. The launcher shows at most
15 characters; the full name remains in the image. Available icon references
are `MUSIC_BOX`, `MICROPHONE`, `WIFI`, `CAT`, `DOG`, and `PENGUIN` in
`app_common::app_metadata::icon`. New icon references require an updated
launcher; an unknown reference uses a generic icon without hiding the app.
Missing, invalid, or unsupported metadata uses a generic slot name and icon.

The macro places versioned metadata immediately after the ESP application
descriptor inside the image. It is included when building the normal ELF and
when generating a slot-specific image for the Wi-Fi uploader. The example app
shows how to include `app_common`.

Other ESP32-S3 applications must fit in a 1 MiB slot and use a hashed ESP-IDF
image. The project name does not affect availability. Implement an in-app return
action to avoid needing the recovery procedure. To return to the launcher,
select the factory partition using the `esp-bootloader-esp-idf` OTA API's
`reset_data()` and restart only after the M/GPIO0 button is released. An app
must coordinate flash access with its own tasks, other core, and DMA. Image
validation cannot verify that an app implements this contract. For example,
to install a compatible ELF into slot 2:

```sh
espflash flash --chip esp32s3 --partition-table launcher_app/partitions.csv \
  --target-app-partition app2 path/to/application.elf
```

Return to the launcher to select it. Slots 3 through 6 use labels `app3` through
`app6`. Flashing an app does not itself change the selected boot target. The
update scripts replace anything installed in `app1` through `app4`; use `app5` or `app6`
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

1. The launcher shows LITTLE WEIRDO, EXAMPLE, WIFI, CAT, APP 5 (N/A), and APP 6 (N/A).
   Unavailable slots are skipped while scrolling. Start LITTLE WEIRDO and check
   audio and controls.
2. Reset and power-cycle: Little Weirdo starts again. Select **APP LAUNCHER** to return,
   including after saving a patch and while audio is playing.
3. Start EXAMPLE, reset and power-cycle to check persistence, then press `M`
   to return. If compatible apps are available, install them in `app5` or
   `app6` and verify each slot's selection, persistence, and return action.
4. Pair WIFI with the router's WPS button; power-cycle to check reconnection.
   Check DHCP, display, upload to an unused slot,
   rejection of its running slot and malformed images, and return to launcher.
   Check the recovery procedure above and reload the synth afterward.

Rebuild and upload the soundbank after updating Little Weirdo or its patches. Sample-based
instruments are available in the patch selector; their oscillator voice-parameter menu is disabled.
The twenty-one `sf_` instruments use GPL-2.0 SoundFont samples; the source is
in [`soundbank/soundfont/`](../soundbank/soundfont/).

To build additional soundbanks, create directories such as
`little_weirdo_soundbank/data/soundbank_x` and `little_weirdo_soundbank/data/soundbank_y`.
Each directory needs `patches/src` (JSON patches),
`waveforms/src` and `samples/src`; place mono, 16-bit, 44.1 kHz WAV files in
`waveforms/src/bank0` through `bank4` and `samples/src/bank0` through `bank1`;
waveforms must each contain exactly 600 samples.
Unused bank directories may be omitted. Files are sorted by name within each bank,
and patch references are validated against that soundbank's contents.
Generated patches are written to `patches/bank0`, and generated audio to
`waveforms/bank0` through `bank4` and `samples/bank0` through `bank1`.
Existing generated files in the old parent directories are not used or removed.

The existing bank is in `little_weirdo_soundbank/data/squeaky_weirdo`. Run
`cd little_weirdo_soundbank && cargo run` to build every bank, or
`cargo run -- soundbank_x` to build one. Each directory produces
`<directory-name>.bin` in `little_weirdo_soundbank/`, with the directory name stored as its
soundbank name. The existing bank also produces the compatibility copy
`little_squeaky_machine_data_image.bin`. To select and upload a bank, run
`./build_and_upload_soundbank.sh` from the repository root. If its image exists,
choose whether to rebuild it or skip the build and upload the existing image.
You can also provide the bank and choice directly:

```sh
./build_and_upload_soundbank.sh --rebuild soundbank_x
./build_and_upload_soundbank.sh --skip-build soundbank_x
```

`--skip-build` requires an existing image. Without either option, a missing
image is built automatically. Uploading replaces the device's current soundbank
and saved patches, so back them up first.

USB MIDI uses the ESP32-S3's native USB connection, so the USB serial monitor
may disconnect when MIDI starts; this does not by itself indicate a crash.


