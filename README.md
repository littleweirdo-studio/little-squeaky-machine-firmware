# Little Squeaky Machine firmware

The Little Squeaky Machine is an ESP32-S3 synthesizer. This repository contains
its firmware, soundbank tools, and an application launcher. The synth supports
patches, effects, audio input, and USB MIDI.

The launcher starts the synth and other installed apps. The Wi-Fi app can upload
apps and back up or restore soundbanks and patches.

> [!CAUTION]
> The firmware and hardware are under active development. Updates may require
> software or wiring changes. Features may be incomplete.

## Installation

For a first installation or migration from the three-slot layout, run
`./build_install_machine.sh` from the repository root. **This erases saved
patches and optional apps.** For later updates, use `./build_run_app.sh`, which
overwrites app2 and app3.

The Wi-Fi upload page has no authentication and uses unencrypted HTTP. Use it
only on a trusted network.

## Documentation

- [Installation, launcher, Wi-Fi, and soundbanks](guides/firmware.md)
- [Development and testing](guides/development.md)
- [User manual](manuals/docs/manual.md), [Wi-Fi browser](manuals/docs/wifi.md), and [MIDI mapping](manuals/docs/midimap.md)
- [Flash layout](manuals/docs/flashlayout.md) and [hardware](manuals/docs/hardware.md)
- [Performance tools](little_weirdo_performance_app/tools/README.md)

## Credits

- [Small Braille ASCII Font](https://patorjk.com/software/taag/#p=display&f=Small+Braille&t=LITTLE+WEIRDO&x=rainbow1&v=1&h=1&w=80&we=false)
- [Adventure Kid Waveforms](https://github.com/KristofferKarlAxelEkstrand/AKWF-FREE)
