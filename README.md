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

The internal and external filters can run together, each with its own on/off state and settings
saved in the patch. Filter encoder 4 selects which filter to edit; the OLED header shows both
states (`I` internal, `X` external). The routed filter LFO modulates both enabled filters.
Both filters support selectable 12 dB and 24 dB slopes.
Select Low shelf or High shelf with filter encoder 3; encoder 2 then sets shelf gain from
-12 dB to +12 dB in 1 dB steps. Shelf gain shares the patch's resonance value, so switching
filter kinds reinterprets that value. Both internal and SGTL5000 external filters support shelves.

## Tests

Firmware unit tests are organized by module in [`firmware/tests/unit/`](firmware/tests/unit/).
Run the host-compatible tests from the repository root:

```sh
cargo test --offline --manifest-path firmware/tests/firmware-host/Cargo.toml
```

The host harness imports only host-compatible firmware modules; tests for hardware-dependent
modules are not run by that command. The ESP target does not provide Rust's standard test harness.
Test modules remain private children of their corresponding implementation modules so they can
exercise private functions.

### ESP32-S3 synth performance

The separate [`firmware_performance/`](firmware_performance/) application benchmarks Little
Weirdo on the ESP32-S3, not in the host test suite. Install the ESP Rust toolchain and `espflash`,
connect the device, and make sure its flash already contains a compatible soundbank at
`0x00220000`. From the repository root, run:

```sh
cd firmware_performance
cargo run --release
```

Alternatively, run `./build_run_performance.sh` from the repository root.

This flashes the performance application and opens the serial monitor, replacing the normal
application. Reflash the normal firmware afterward. Keep a backup of the soundbank before flashing.
The OLED shows a progress bar counting completed synth and component workloads, then its headroom
summary. Turn encoder 1 to scroll through patch details, both synth measurements for every patch,
and all component measurements. `NZ` is the count of nonzero frames; on patch detail pages `F`
means the internal filter, `X` the external filter, and `D`, `F`, `O`, and `B` on the following
line indicate delay, flanger, overdrive, and bitcrunch. Long display lines end in `~`; the complete
report is printed over serial.

The benchmark loads all declared waveforms and soundbank patches (up to 256, the synth's index
limit). It reports each patch's configuration, patch reload time, and synth rendering with the
maximum supported held notes, both from note onset and after warmup. It also measures individual
oscillators, envelopes, noise, mixer, filters (including modulation with and without the
coefficient cache), shelf filters, and effects.

Each result uses 64 blocks of 1,100 frames at 44.1 kHz. The audio deadline is about 24,943.31 µs
per block; budget is the average processing time as a percentage of that deadline. Block min/max,
deadline misses and nonzero frames help identify timing spikes and silent workloads. Results
include an overall synth headroom score: the percentage of the block deadline remaining after the
slowest measured whole-synth block across all patches and both phases. A negative score means that
block exceeded the deadline. The report identifies the slowest patch and phase, totals deadline
misses, and counts completely silent phases. Individual component timings are excluded from the
overall score.

Results include measurement and loop overhead and interrupts. They measure standalone processing,
not I2S, DMA, codec, or other firmware tasks, so they are not end-to-end hardware audio latency or
a guarantee that the complete firmware meets its deadlines.

## Credits

- [Small Braille ASCII Font](https://patorjk.com/software/taag/#p=display&f=Small+Braille&t=LITTLE+WEIRDO&x=rainbow1&v=1&h=1&w=80&we=false)
- [Wavetable samples by Adventure Kid Waveforms ](https://github.com/KristofferKarlAxelEkstrand/AKWF-FREE)