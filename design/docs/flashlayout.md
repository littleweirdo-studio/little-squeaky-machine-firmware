# Flash layout

The 16 MiB ESP32-S3 flash uses this partition layout:

| Partition | Offset | Size | Purpose |
| --- | --- | --- | --- |
| nvs | `0x00009000` | 24 KiB | NVS |
| otadata | `0x0000f000` | 8 KiB | Boot selection |
| phy_init | `0x00011000` | 4 KiB | PHY data |
| wifi_config | `0x00012000` | 8 KiB | Alternating Wi-Fi credential records |
| launcher | `0x00020000` | 512 KiB | Factory application |
| synth | `0x000a0000` | 1 MiB | OTA slot 0 |
| app2 | `0x001a0000` | 1 MiB | OTA slot 1 (example app) |
| app3 | `0x002a0000` | 1 MiB | OTA slot 2 (Wi-Fi uploader) |
| app4 | `0x003a0000` | 1 MiB | OTA slot 3 |
| app5 | `0x004a0000` | 1 MiB | OTA slot 4 |
| app6 | `0x005a0000` | 1 MiB | OTA slot 5 |
| soundbank | `0x006a0000` | 8 MiB | Soundbank and patches |

The remainder is unallocated. App partitions are aligned to 64 KiB.
The six-slot layout retains the previous three-slot layout's soundbank address
but changes app boundaries and the OTA slot count. Use
`./build_install_machine.sh` for a fresh installation; it resets boot selection
and overwrites saved patches and optional apps. Older layouts used soundbank
address `0x00220000`; do not use that upload address.

The Wi-Fi configuration partition is marked encrypted for devices with flash
encryption enabled. Otherwise its credentials are plaintext. Its two sectors
may contain both the current and previous network credentials.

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

Put WAV sources in `soundbank/data/<soundbank-name>/waveforms/src/bank0` through
`bank4`, or `soundbank/data/<soundbank-name>/samples/src/bank0` and `bank1`.
Within each bank, filenames are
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
