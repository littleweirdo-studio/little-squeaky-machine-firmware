# Flash layout

The 16 MiB ESP32-S3 flash uses this partition layout:

| Partition | Offset | Size | Purpose |
| --- | --- | --- | --- |
| nvs | `0x00009000` | 24 KiB | NVS |
| otadata | `0x0000f000` | 8 KiB | Boot selection |
| phy_init | `0x00011000` | 4 KiB | PHY data |
| launcher | `0x00020000` | 512 KiB | Factory application |
| synth | `0x000a0000` | 2 MiB | OTA slot 0 |
| app2 | `0x002a0000` | 2 MiB | OTA slot 1 (example app) |
| app3 | `0x004a0000` | 2 MiB | OTA slot 2 |
| soundbank | `0x006a0000` | 8 MiB | Soundbank and patches |

The remainder is unallocated. App partitions are aligned to 64 KiB.
The soundbank moved from `0x00220000`; install a new image and expect all
device-saved patches to be lost. Do not use the old upload address.

The soundbank uses 2048-byte
filesystem blocks; larger values span multiple blocks. Waveforms contain 600
16-bit samples. Samples are stored as 16-bit audio.

| Keys | Contents |
| --- | --- |
| `000`–`099` | Patch bank 0 |
| `100`–`199` | Patch bank 1 |
| `200`–`699` | Waveform banks 0–4, 100 slots per bank |
| `700`–`899` | Sampler banks 0–1, 100 slots per bank |
| `900`–`997` | Reserved for future recordings |
| `998` | Soundbank format version and counts |
| `999` | Waveform names |

Put WAV sources in `soundbank/data/waveforms/src/bank0` through `bank4`, or
`soundbank/data/samples/src/bank0` and `bank1`. Within each bank, filenames are
sorted and assigned slots starting at zero. Adding, removing, or renaming a file
can change later slot numbers, so update any affected patch references.
Sample IDs are `bank * 100 + slot`. Patch waveform references store a separate
bank and slot. The 8 MiB partition is shared: it cannot necessarily fit 200
arbitrarily long samples as well as every waveform. The generator rejects
images that exceed available filesystem blocks.

The firmware loads samples on demand. At boot only the first patch's sample is
read, and each patch change replaces the resident sample set with the one the new
patch needs (drum patches load the first 16 slots of their bank).

**Rebuild and reflash the soundbank when updating to this layout. Flashing
overwrites device-saved patches.** Old soundbank images use conflicting keys
and cannot be used with this firmware.
