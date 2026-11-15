# MIDI Implementation

```
 ⡇ ⡇⢹⠁⢹⠁⡇ ⣏⡉ ⡇⢸⣏⡉⡇⣏⡱⡏⢱⡎⢱
 ⠧⠤⠇⠸ ⠸ ⠧⠤⠧⠤ ⠟⠻⠧⠤⠇⠇⠱⠧⠜⠣⠜
```

MIDI implementation of Little Weirdo on the LttL Squeaky Machine!

## Notes

MIDI channel voice messages are handled on channels 1 and 2.

Note On and Note Off messages trigger and stop notes. The documented playable
range is C1 (`24`) through B7 (`107`).

## Program change

The program number is passed directly to the patch loader, so program 0 selects
patch index 0, program 1 selects patch index 1, and so on.

| Program number | Action |
| --- | --- |
| 0–127 | Load the patch with the same zero-based index |

## Control change

CC values are in the MIDI range 0–127. For the directional controls below, a
value of 0 steps down/backward and any nonzero value steps up/forward. Toggle
and status-request controls ignore the CC value.

### Numeric CC mappings

These are the numbered `CC { control, value }` mappings handled by the synth.

| CC (decimal) | CC (hex) | Function | Behavior |
| ---: | ---: | --- | --- |
| 85 | `0x55` | Bitcrunch quantize step | Step among 8, 16, 32, 64, 128, 256, 512, and 1024 |
| 86 | `0x56` | Bitcrunch sample-hold interval | Step among 1–10 |
| 90 | `0x5A` | Flanger enable | Toggle flanger |
| 91 | `0x5B` | Flanger base delay | Step down/up |
| 92 | `0x5C` | Flanger depth | Step down/up |
| 93 | `0x5D` | Flanger rate | Step down/up |
| 94 | `0x5E` | Flanger mix | Step down/up |
| 95 | `0x5F` | Flanger status | Request all flanger settings for the display |
| 96 | `0x60` | Bitcrunch enable | Toggle bitcrunch |
| 97 | `0x61` | Bitcrunch status | Request bitcrunch state for the display |
| 98 | `0x62` | Patch-save index high bit | Store `value & 1` for the next patch-save request |
| 99 | `0x63` | Save current patch | Save to index `((CC 98 & 1) << 7) | (value & 0x7F)` |
| 100 | `0x64` | Main mix gain | Step by 1; clamp to 0–100 |
| 101 | `0x65` | Main mix pan | Step by 1; clamp to -100–100 |
| 102 | `0x66` | Mix status | Request mix settings for the display |
| 103 | `0x67` | Filter status | Request all filter settings for the display |
| 104 | `0x68` | Voice waveform | Select next/previous waveform; wraps over available waveforms |
| 105 | `0x69` | Voice glide | Step glide time by 1; 0 disables glide, range 0–127 |
| 106 | `0x6A` | Voice noise | Cycle through None, White, Pink, and Brown noise |
| 107 | `0x6B` | Voice gain | Step by 1; clamp to 0–100 |
| 108 | `0x6C` | Voice status | Request voice settings for the display |
| 109 | `0x6D` | Filter enable | Toggle filter |
| 110 | `0x6E` | Overdrive enable | Toggle overdrive |
| 111 | `0x6F` | Overdrive kind | Cycle down/up |
| 112 | `0x70` | Overdrive threshold | Step down/up |
| 113 | `0x71` | Overdrive status | Request all overdrive settings for the display |
| 114 | `0x72` | Delay enable | Toggle delay |
| 115 | `0x73` | Delay time | Step down/up |
| 116 | `0x74` | Delay mix | Step down/up |
| 117 | `0x75` | Delay feedback | Step down/up |
| 118 | `0x76` | Delay status | Request all delay settings for the display |
| 119 | `0x77` | FM modulator waveform | Select down/up |
| 120 | `0x78` | FM ratio | Step down/up |
| 121 | `0x79` | FM depth | Step down/up |
| 122 | `0x7A` | FM status | Request all FM settings for the display |
| 123 | `0x7B` | FM carrier waveform | Select down/up |
| 124 | `0x7C` | Filter cutoff | Step down/up |
| 125 | `0x7D` | Filter resonance | Step down/up |
| 126 | `0x7E` | Filter kind | Cycle down/up |
| 127 | `0x7F` | Filter slope | Cycle slope |

### Typed CC handlers in the synth

The synth also has handlers for these typed MIDI CC variants:

| CC (decimal) | CC (hex) | Variant | Function |
| ---: | ---: | --- | --- |
| 7 | `0x07` | Volume | Pass `volume as u8` to the main-volume setter |
| 70 | `0x46` | Sound Control 1 | Set filter cutoff from the CC value |
| 71 | `0x47` | Sound Control 2 | Set waveform for all voices |
| 72 | `0x48` | Sound Control 3 | Set sustain (limited to 100) |
| 72 | `0x48` | Release Time | Set release time using the synth's MIDI-to-time table |
| 73 | `0x49` | Attack Time | Set attack time using the synth's MIDI-to-time table |
| 75 | `0x4B` | Decay Time | Set decay time using the synth's MIDI-to-time table |

**Parser note:** UART and USB currently use `ReceiverContext::new()`, which
parses incoming CCs as numeric `CC { control, value }` messages. Consequently,
the typed handlers above are present in `synth.rs` but are not reached by those
input paths as currently configured. The numbered CC mappings above are handled
as numeric CCs. Also, CC 72 has both Sound Control 3 and Release Time arms;
the MIDI parser's complex-CC representation uses Sound Control 3 for CC 72.