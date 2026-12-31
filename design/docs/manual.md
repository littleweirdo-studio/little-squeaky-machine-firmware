# User manual

Have fun! Squeakiness comes in waves — do not forget: §QυεΛΛΛΛκκ Cαη ħαρρεη α⊥ αηψ тıмε!

## Application launcher

The launcher lists **LITTLE WEIRDO**, EXAMPLE, WIFI, and three more app slots.
All LEDs light in rainbow colors. Turn encoder 4 or press `M` to dismiss the
splash screen. Turn encoder 4 to choose an app, then press `M` to start it.
Slots marked `N/A` cannot be started. The selected app starts again after a
reset or power cycle.

```ruby
               │ X               │ X                     │ X               │ SCROLL APPS
               │                 │     ╭────────────╮    │                 │
│              │                 │     │  LAUNCHER  │    │                 │        ↓     │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮     ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│     │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯     ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮      │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │      │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯      │
               │ X               │ X                     │ X               │ X
```

## Wi-Fi app

Select WIFI in the launcher. Turn encoder 4 to browse the menu and press `M` to
select an item.

```ruby
               │ X               │ X                     │ X               │ SCROLL MENU
               │                 │     ╭────────────╮    │                 │
│              │                 │     │    WIFI    │    │                 │        ↓     │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮     ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│     │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯     ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮      │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │      │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯      │
               │ WPS             │ X                     │ X               │ X
```

To connect, press keypad 1 or select **WPS**, then press the router's WPS
button. Select **STATUS** to see the connection and IP address; press `M` to
return to the menu. The app saves the network and reconnects after restart.
Select **APP LAUNCHER** to return to the launcher.

Open the displayed IP address in a browser to upload apps or back up and restore
soundbanks and patches. Use only a trusted network because the page has no
authentication and uses unencrypted HTTP.

Back up the soundbank before writing to it. Restoring a soundbank replaces
saved patches. Interrupted writes or restores can damage the soundbank or make
it unusable.

See the installation and operation guide linked from the repository README for
upload instructions.

## Little Weirdo

Select LITTLE WEIRDO in the launcher to start the synth. Press `M` to open the
menu, turn encoder 4 to browse, and press `M` again to select an item. Select
**APP LAUNCHER** to return to the launcher; unsaved synth changes are lost.

With the main menu open:

- Encoder 1 adjusts headphone volume.
- Encoder 2 adjusts filter cutoff.
- Encoder 3 adjusts filter resonance or shelf gain.
- Encoder 4 scrolls through menu items.

```ruby
               │ HEADPHONES      │ FILTER CUTOFF         │ RES. / GAIN     │ SCROLL ITEMS
               │                 │     ╭────────────╮    │                 │
│              │                 │     │ MENU       │    │                 │        ↓     │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮     ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│     │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯     ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮      │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │      │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯      │
               │ X               │ X                     │ - 1 OCTAVE      │ + 1 OCTAVE
```

### Controls and display

When you select a menu item, the display shows its adjustable parameters and the encoders assigned to them.

The drawings show the controls used on each screen. An X means that the control is unused.

Keypad 3 and keypad 4 shift the keyboard from two octaves below to three octaves above its starting position.

Note keys glow dimly in the selected color when idle and brighten when played. Their idle brightness is set to 10% of the selected LED brightness.

The assigned encoder LEDs use the selected LED color. Unused encoders are dim red. LED brightness and on/off settings apply to all encoder LEDs.

Keypads 1 and 2 light in the selected color when their menu actions are available. The screen text confirms whether an on/off control is enabled or disabled. A green light is enabled and a red light is disabled. Do not rely on color alone.

Keypads 3 and 4 use a contrasting color other than red or green. Their shades become darker for lower octaves and brighter for higher octaves.

For example, the Delay effect screen works like this:

```text
╭────────────────────╮
│ ■ DELAY ■●■        │ = ■●■ means enabled, ■○■ means disabled (use keypad 1 to enable or disable)
│ ⠁⇒ ■50 ms╸         │ = encoder 1 = delay time
│ ⠃⇒ ■⣿⣿⣿⣿⣿╸        │ = encoder 2 = mix between current and delayed signal (⣿⣿⣿⣿⣿ = 100%)
│ ⠇⇒ ■     ╸         │ = encoder 3 = feedback of the delay signal into current signal (0%)
│ ⡇⇒ ■x■             │ = encoder 4 (■x■ means not in use)
╰────────────────────╯
```

Adjust the controls, play a note, and listen for the change.

## Patch

Select **PATCHES** from the main menu. Turn encoder 4 to choose a patch, press keypad 1 to load it, or keypad 2 to save the current synth settings.

```ruby
               │ X               │ X                     │ X               │ SCROLL PATCHES
               │                 │     ╭────────────╮    │                 │
│              │                 │     │   PATCH    │    │                 │           │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ LOAD            │ SAVE
```

The main menu remains visible while patches are selected. The number of available slots depends on the loaded soundbank. Press `M` to leave the patch browser without loading or saving.

Saving overwrites the selected slot but keeps its existing name. An overlay shows the patch name and the result; **FAILED** means the save did not succeed. Loading a patch stops held notes.

## Voice parameters

### Voices

Select **VOICES** in the main menu. Encoders 1–4 adjust waveform, glide, noise, and gain.

```ruby
               │ WAVEFORM        │ GLIDE-TIME            │ NOISE           │ GAIN
               │                 │     ╭────────────╮    │                 │
│              │                 │     │ VOICES     │    │                 │           ↓     │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ SELECT VOICE*   │ TOGGLE VOICE PAGE     │ - 1 OCTAVE      │ + 1 OCTAVE
```

The display identifies the selected waveform by bank and slot. Turning the
waveform encoder moves through populated slots in all five banks. It skips empty
slots and wraps at either end. FM and LFO waveform controls work the same way.

Glide Off disables glide. Noise can be Off, White, Pink, or Brown. Selecting
noise makes the waveform and glide controls inactive. Gain ranges from 0 to
100%. The gain settings determine how much each oscillator group contributes to
the mixed sound.

The Voices pages are unavailable for sample patches; the display shows a message instead.

In Mono, BiPoly, and QuadPoly, keypad 1 switches voice groups when FM is off.
In FM mode, keypad 1 selects the carrier or modulator waveform.

When FM is disabled, voice selection depends on the machine mode:

| Mode | Keypad 1 and voice groups |
| --- | --- |
| **OctoPoly** | Shared voice controls; voice-group selection is unavailable. |
| **QuadPoly** | Switches between Voice 1 (oscillators 1, 3, 5, 7) and Voice 2 (oscillators 2, 4, 6, 8). |
| **BiPoly** | Cycles through Voices 1–4, controlling oscillator pairs 1 and 5, 2 and 6, 3 and 7, and 4 and 8, respectively. |
| **Mono** | Cycles through Voices 1–8, one for each oscillator. |

The encoders edit only the selected voice group. Settings are saved with the patch. Loading a patch or changing machine mode resets the selection to Voice 1.

In FM mode, keypad 1 selects the carrier or modulator waveform. Encoder 1 changes the selected waveform, and the OLED shows the selection. Other controls remain shared. Loading a patch or changing machine mode resets the waveform selection to the carrier.

Press keypad 2 to switch between the main Voices page and the tuning page. The main page is shown when entering Voices.

On the tuning page, encoder 1 adjusts semitone detune. Encoder 2 adjusts
frequency detune in Hz. Both controls range from -128 to 127 in steps of 1. In
FM mode, they tune the carriers regardless of the selected waveform.

Encoder 3 adjusts the modulator frequency ratio. This is a multiplier of the
carrier frequency. Encoder 4 adjusts modulation depth in Hz. Outside FM mode,
encoders 3 and 4 are unused.

Keypad 1 continues to select the voice group or FM waveform where available. Tuning changes affect held notes immediately and are saved with the patch. An oscillator is silent if its resulting pitch is outside the supported frequency range until the pitch becomes supported again.

## Sound shaping

### Envelope 1–8

Select **ENVELOPES** in the main menu. Encoders 1–4 adjust attack, decay, sustain, and release.

```ruby
               │ ATTACK          │ DECAY                 │ SUSTAIN         │ RELEASE
               │                 │     ╭────────────╮    │                 │
│              │                 │     │ ENVELOPE   │    │                 │              │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮     ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│     │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯     ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮      │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │      │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯      │
               │ SELECT ENVELOPE │ ENVELOPE TYPE         │ - 1 OCTAVE      │ + 1 OCTAVE
```

Attack, decay, and release range from 5 ms to 45 seconds in non-linear steps. Sustain ranges from 0 to 100%.

Press keypad 2 to cycle through **NORM LIN**, **NORM LOG**, **REV LIN**, and **REV LOG**. Linear phases change at a constant rate. Logarithmic phases change quickly at first and slow toward their target.

Reverse inverts the active ADSR shape: attack falls from full level, decay rises to the inverted sustain level, and release rises before the voice becomes silent. A 5 ms ramp smooths reverse-envelope transitions and reduces clicks. The display shows the mode and shape.

The mode is saved with the patch. Older patches default to linear, with their saved normal or reverse setting.

When FM is disabled, envelope selection depends on the machine mode:

| Mode | Keypad 1 and envelopes |
| --- | --- |
| **OctoPoly** | One shared envelope controls all eight voices. |
| **QuadPoly** | Switches between Envelope 1 (oscillators 1, 3, 5, 7) and Envelope 2 (oscillators 2, 4, 6, 8). |
| **BiPoly** | Cycles through Envelopes 1–4, controlling oscillator pairs 1 and 5, 2 and 6, 3 and 7, and 4 and 8, respectively. |
| **Mono** | Cycles through Envelopes 1–8, one for each oscillator. |

The encoders edit only the selected envelope. Envelope selection is independent of Voice selection. All settings are saved with the patch. Loading a patch or changing machine mode resets the selection to Envelope 1. In OctoPoly or FM mode, shared envelope controls remain in use.

Incoming MIDI envelope controls continue to affect all envelopes. Notes use independent envelope gates. Older patches with shared envelope routes expand to per-oscillator routes with the same settings when loaded.

### LFO Routing

Select **LFO ROUTING** in the main menu. Encoders 1 and 2 select Off or LFO 1–4 for filter and frequency. Encoders 3 and 4 adjust the frequency and filter modulation amounts.

```ruby
               │ LFO→FILTER      │ LFO→FREQ              │ FREQ AMOUNT     │ FILTER AMOUNT
               │                 │     ╭────────────╮    │                 │
│              │                 │     │  ROUTING   │    │                 │              │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮     ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│     │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯     ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮      │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │      │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯      │
```

Frequency depth ranges from 0 to 300 Hz in 3 Hz steps. Its display bar shows an approximate percentage of that range, with 300 Hz as the maximum. Filter depth ranges from 0 to 100% of the full sweep.

Currently, frequency routing affects only oscillator 1 and does not affect sample patches. Filter routing can still be used with sample patches.

### Touch & Tilt

Select **TOUCH & TILT** in the main menu. Encoder 1 selects the chord mode, and keypad 1 toggles Touch.

```ruby
               │ CHORD MODE      │ TILT ASSIGNMENT       │ X               │ X
               │                 │     ╭────────────╮    │                 │
│              │                 │     │  TOUCH &   │    │                 │              │
│             ╭┻╮               ╭┻╮    │  TILT      │   ╭┻╮               ╭┻╮     ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│     │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯     ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮      │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │      │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯      │
               │ TOUCH ON/OFF    │ TILT ON/OFF           │ - 1 OCTAVE      │ + 1 OCTAVE
```

Encoder 1 cycles through Single Note, Major, Minor, Diminished, Augmented, Sus 2, Sus 4, Maj 7, and Min 7. While Touch is enabled, the touch pads select their corresponding chord. Press the selected pad again to return to single notes. Turning Touch off also returns to single notes.

Press keypad 2 to turn Tilt on or off. Encoder 2 selects Off, X to Filter, Y to Filter, X to Pitch, or Y to Pitch; select a route and enable Tilt to use it. Filter routing maps tilt on the selected axis to filter cutoff. Pitch routing transposes oscillators by up to 12 semitones in either direction.

An LFO routed to the filter takes precedence over tilt-controlled cutoff.

### ~ LFO 1&2 config

Select **LFO 1&2** in the main menu. Encoders 1 and 3 select the waveforms for LFO 1 and LFO 2; encoders 2 and 4 adjust their cycle times.

```ruby
               │ LFO 1 WAVE      │ LFO 1 CYCLE TIME      │ LFO 2 WAVE      │ LFO 2 CYCLE
               │                 │     ╭────────────╮    │                 │
│              │                 │     │  LFO 1&2   │    │                 │           │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
```

Cycle time changes in 0.01-second steps from 0.01 to 655.35 seconds. Zero stops the LFO and is shown as Off. The display shows both waveforms and cycle times.

### ~ LFO 3&4 config

Select **LFO 3&4** in the main menu. Encoders 1 and 3 select the waveforms for LFO 3 and LFO 4; encoders 2 and 4 adjust their cycle times.

```ruby
               │ LFO 3 WAVE      │ LFO 3 CYCLE TIME      │ LFO 4 WAVE      │ LFO 4 CYCLE
               │                 │     ╭────────────╮    │                 │
│              │                 │     │  LFO 3&4   │    │                 │           │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
```

Cycle time changes in 0.01-second steps from 0.01 to 655.35 seconds. Zero stops the LFO and is shown as Off. The display shows both waveforms and cycle times.

## Synth mode

Select **SYNTH MODE** in the main menu. Turn encoder 1 to select Mono, BiPoly, QuadPoly, or OctoPoly. Keypad 1 toggles surround processing, and encoder 2 adjusts surround depth.

```ruby
               │ MODE            │ SURROUND DEPTH        │ X               │ X
               │                 │     ╭────────────╮    │                 │
│              │                 │     │  SYNTH     │    │                 │                 │
│             ╭┻╮               ╭┻╮    │  MODE      │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ SURROUND ON/OFF │ FM ON/OFF             │ - 1 OCTAVE      │ + 1 OCTAVE
```

Surround depth ranges from 1 to 7. Encoders 3 and 4 are unused.

| Mode | Simultaneous notes | Oscillators per note |
| --- | --- | --- |
| **OctoPoly** | 8 | 1 |
| **QuadPoly** | 4 | 2 |
| **BiPoly** | 2 | 4 |
| **Mono** | 1 | 8 |

Keypad 2 toggles FM. Enabling FM stops held notes and selects QuadPoly: four simultaneous notes with one carrier and one modulator each. All carriers use Voice 1's gain, and encoder 1 is locked while FM is enabled. Disabling FM stops held notes and leaves the machine in QuadPoly. Its previous non-FM oscillator waveforms are restored.

FM cannot be enabled while a sample patch is active.

Changing mode stops held notes. FM settings and the selected mode are saved with the patch.

## Mixing sounds

### Sound Mix

Select **SOUND MIX** in the main menu. Encoders 1–4 adjust headphone volume, digital gain, DAC volume, and panning.

```ruby
               │ HEADPHONE       │ GAIN                  │ VOLUME          │ PANNING
               │                 │     ╭────────────╮    │                 │
│              │                 │     │    MIX     │    │                 │                 │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ X               │ X                     │ - 1 OCTAVE      │ + 1 OCTAVE
```

Digital gain ranges from 0% to 300% in 1% steps. 100% is unity; gains above 100% can clip the signal. Digital gain is saved with the patch. DAC volume ranges from 0 dB to mute and starts at 0 dB. It is not saved with patches.

Panning ranges from left to right with a center position. Currently, changes made to panning are not saved with the patch; loading a patch restores its stored balance.

### Input Mix

Select **INPUT MIX** separately from **SOUND MIX**.

The mixing mode determines where the external input enters the signal path:

- **Off** disables external input.
- **SoftwareNoEffects** (`SW No FX`) mixes the stereo input after the synth effects.
- **SoftwareEffects** (`SW Effects`) averages the input channels to mono, then
  mixes them before the synth effects, gain, and pan.
- **Codec** mixes the input in the codec.

Encoder 1 selects the mixing mode. Encoder 2 selects Mic or Line. Encoder 3
adjusts the displayed gain.

With Mic selected, keypad 1 switches encoder 3 between microphone preamp gain
and ADC gain. Encoder 4 adjusts the microphone bias voltage. With Line selected,
encoder 3 adjusts the line ADC gain. Keypad 1 and encoder 4 have no effect.



```ruby
               │ MIXING MODE     │ INPUT SELECT          │ GAIN            │ MIC BIAS
               │                 │     ╭────────────╮    │                 │
│              │                 │     │    MIX     │    │                 │                 │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ GAIN MODES      │ X                     │ - 1 OCTAVE      │ + 1 OCTAVE
```

Microphone preamp gain can be 0, 20, 30, or 40 dB. Both microphone and line ADC gains range from 0 to 22.5 dB in 1.5 dB steps and are remembered separately. Microphone bias is nominally 1.25 to 3.00 V in 0.25 V steps, subject to the supply voltage. The defaults are Off, Mic, 20 dB microphone preamp, 15 dB ADC gains, and 1.75 V microphone bias. These settings are not saved with patches or across restarts.

The microphone preamp and ADC gains both contribute to the signal; neither 0 dB setting is a mute. Use a bias voltage suitable for the microphone and start at low output volume. Loud input and synth signals may clip when mixed, and codec effects can sound different between software and codec modes.

The display shows the applied settings, not pending changes. **ERROR** indicates an input routing or DMA failure; the firmware attempts to disable mixing and clears the indicator on a successful update. If safe shutdown cannot be confirmed, it attempts to mute outputs and a restart is required. **WAIT** means no status has been received yet.

### Noise Gate

Select **NOISE GATE** from the main menu. Keypad 1 toggles the
input gate. Keypad 2 toggles the independent synth gate. Encoder 1 adjusts
their shared opening threshold from 0 to -90 dBFS in 3 dB steps.
Turning clockwise raises the threshold.

The keypad lights show green when a gate is on and red when it is off. The
screen text also confirms the gate state. Both gates start off in older patches;
their settings are saved with the current patch. The input gate works only in the two
software input modes, before mixing and effects; Codec input bypasses it. The
synth gate acts on the voices before the shared effects, leaving effect tails
and input independent. Gates quiet low-level passages but do not remove noise
while open. Adjust the threshold for the source to avoid cutting quiet notes.

## Effects

### Effect distortion

Select **FX DISTORTION** in the main menu. Encoder 1 selects the distortion kind, encoder 2 adjusts threshold, and keypad 1 toggles the effect.

```text
               │ KIND            │ THRESHOLD             │ X               │ X
               │                 │     ╭────────────╮    │                 │
│              │                 │     │ DISTORTION │    │                 │                 │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ ON/OFF
```

The distortion kinds are Hard, Soft, and Softer. Threshold ranges from 0 to 32767 and changes in steps of 250.

### Effect delay

Select **FX DELAY** in the main menu. Encoders 1–3 adjust time, mix, and feedback; keypad 1 toggles the effect.

```ruby
               │ DELAY TIME      │ MIX                   │ FEEDBACK        │ X
               │                 │     ╭────────────╮    │                 │
│              │                 │     │ DELAY      │    │                 │                 │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ DELAY ON/OFF    │ X                     │ X               │ X
```

Delay time ranges from 10 to 5000 ms in 10 ms steps. Mix and feedback range from 0 to 100%; setting feedback to 0 turns feedback off.

### Effect flanger

Select **FX FLANGER** in the main menu. Encoders 1–4 adjust base delay, depth, rate, and mix; keypad 1 toggles the flanger.

```ruby
               │ DELAY           │ DEPTH                 │ RATE            │ MIX
               │                 │     ╭────────────╮    │                 │
│              │                 │     │  FLANGER   │    │                 │                 │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ ON/OFF
```

Base delay and depth range from 0 to 2000 ms, rate from 0 to 100 Hz, and mix from 0 to 100%. Each changes in steps of 1.

### Effect bitcrunch

Select **FX BITCRUNCH** in the main menu. Encoder 1 adjusts quantization and encoder 2 adjusts sample hold; keypad 1 toggles the effect.

```ruby
               │ QUANTIZE        │ SAMPLE_HOLD           │ X               │ X
               │                 │     ╭────────────╮    │                 │
│              │                 │     │  BITCRUNCH │    │                 │                 │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ ON/OFF
```

Quantization steps are 8, 16, 32, 64, 128, 256, 512, and 1024; a value of 256 produces 8-bit/chiptune-style audio. The sample hold interval ranges from 1 to 10. It changes the voice sample rate, not the audio codec's sample rate.

### Filter

Select **FILTER** in the main menu. Encoders 1–3 adjust cutoff, resonance or shelf gain, and filter kind; encoder 4 selects the internal or codec external filter.

```ruby
               │ CUT-OFF         │ RESONANCE / GAIN      │ FILTER KIND     │ SOURCE
               │                 │     ╭────────────╮    │                 │
│              │                 │     │   FILTER   │    │                 │                 │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ ON/OFF          │ SLOPE (12/24DB)
```

Keypad 1 toggles the selected filter on or off. Keypad 2 selects 12 or 24 dB/octave for the selected filter. Available modes include low-pass, high-pass, band-pass, low-shelf, high-shelf, and notch. For low-shelf and high-shelf modes, encoder 2 adjusts gain in dB instead of resonance.

The internal Little Weirdo filter and external codec filter have independent settings and on/off states. Selecting a source chooses which filter the controls edit; it does not switch either filter on or off. Both filter settings and the selected source are saved with the patch. Older patches default to the internal filter.

## System controls

### MIDI

Select **MIDI** in the main menu. Keypad 1 toggles MIDI over USB; keypad 2 toggles MIDI over UART.

```ruby
               │ X               │ X                     │ X               │ X
               │                 │     ╭────────────╮    │                 │
│              │                 │     │    MIDI    │    │                 │                 │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ USB ON/OFF      │ UART ON/OFF
```

For UART MIDI, connect devices to the TRS-A in/out MIDI connectors. The screen shows the current state of each connection. The encoders are unused.

Both ports are enabled at startup. Local notes and filter-cutoff changes are sent over enabled MIDI outputs; other control changes are not all transmitted. See the [MIDI reference](midimap.md) for incoming messages and control mappings.

### LED show

Select **LED SHOW** from the main menu. Encoder 1 adjusts brightness and encoder 2 selects a color scheme; keypad 1 toggles the LEDs.

```ruby
               │ BRIGHTNESS      │ COLOR SCHEME          │ X               │ X
               │                 │     ╭────────────╮    │                 │
│              │                 │     │ LED SHOW   │    │                 │                 │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ ON/OFF          │ X                     │ - 1 OCTAVE      │ + 1 OCTAVE
```

### About

Select **ABOUT** in the main menu to show the firmware version and the machine's serial number.

```ruby
               │ X               │ X                     │ X               │ X
               │                 │     ╭────────────╮    │                 │
│              │                 │     │   ABOUT    │    │                 │           │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ X               │ X                     │ - 1 OCTAVE      │ + 1 OCTAVE
```

### App launcher

Unsaved synth changes are lost.

Select **APP LAUNCHER** in the main menu to open the application launcher.

```ruby
               │ X               │ X                     │ X               │ X
               │                 │     ╭────────────╮    │                 │
│              │                 │     │APP LAUNCHER│    │                 │           │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ X               │ X                     │ - 1 OCTAVE      │ + 1 OCTAVE
```