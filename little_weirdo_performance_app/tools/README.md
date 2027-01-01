# Performance Tools

This folder contains tools for running and visualizing the Little Squeaky Machine synth benchmarks.

## Hardware requirements

- ESP32-S3 board
- Probe that probe-rs can detect
- Compatible soundbank in flash at `0x006a0000`
- USB data cable

Before installing firmware or running a test, load the soundbank from the repository root:

```sh
./build_and_upload_soundbank.sh
```

## Standalone performance application

The standalone performance application tests the synth without I2S, DMA, codec, or normal firmware tasks.

Install all applications and the launcher from the repository root:

```sh
./build_and_upload_launcher_and_apps.sh
```

After the board resets, use encoder 4 and `M` in the launcher to select **Performance**
in app slot 4. The performance application starts automatically and shows
benchmark progress and patch/component results. Encoder 1 scrolls through the
results. Hold `M` to return to the launcher.

To build only the application:

```sh
cd little_weirdo_performance_app
cargo build --release --offline
```

## Hardware-in-the-loop synth test

The HIL test measures every soundbank patch at note onset and after warmup, then runs the component and synth-filter workloads.

From `little_weirdo_app/`, run:

```sh
cargo test-synth-perf
```

This is the release build and uses the probe-rs runner configured in `little_weirdo_app/.cargo/config.toml`. The test flashes a temporary test application and streams results through semihosting.

You can also invoke the test directly with the probe-rs runner override:

```sh
cargo test --release --test synth_perf_hil --config "target.xtensa-esp32s3-none-elf.runner = 'probe-rs run --chip esp32s3 --binary-format idf --idf-partition-table ../launcher_app/partitions.csv --idf-target-app-partition app1 --restore-unwritten'"
```

The test uses `--restore-unwritten`, so it does not erase or overwrite the flash regions containing the soundbank. Restore the normal firmware with
`./build_and_upload_launcher_and_apps.sh` if needed.

### Deadline rules

The benchmark uses a 44.1 kHz sample rate, 1100 frames per block, and 64 measured blocks per phase.

- Deadline: approximately 24,943 microseconds per block
- Whole-synth test: fails if any measured block misses the deadline
- Component test: reports costs and misses without failing for component-only misses
- Silent phases: report workload output with no nonzero frames, but are not themselves a deadline failure

For a patch, both note-onset and warmed measurements must meet the whole-synth deadline. The reported worst block includes the benchmark's measurement loop overhead.

## Visualize test output

Capture the HIL test output:

```sh
cd little_weirdo_app
cargo test-synth-perf 2>&1 | tee perf.txt
```

Then open `little_weirdo_performance_app/tools/index.html` in a browser and load
`little_weirdo_app/perf.txt`, or paste the output into the text box.

The page is self-contained and requires no network access. It shows:

- Overall pass/fail and deadline misses
- Worst patch and block headroom
- Per-patch average and maximum block cost
- Component workload costs, including linear and logarithmic envelope attacks
- Oscillator costs split into waveform and wavetable/SoundFont variants
- Internal/external synth filter costs

The standalone application and HIL test exclude I2S, DMA, codec, and normal firmware tasks. They are useful for isolated synth performance analysis, not a guarantee that the complete firmware meets audio deadlines.
