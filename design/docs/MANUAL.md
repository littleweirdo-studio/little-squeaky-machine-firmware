# User manual

If you want to know all the details of the machine and how to control it, this manual will explain all the menu items and parameters you can tweak!

Have fun! Squeakiness comes in waves—and don’t forget: §QυεΛΛΛΛκκ Cαη ħαρρεη α⊥ αηψ тıмε!

The drawings below illustrate the controls used in each configuration. An X indicates that a control is unused in that configuration. To navigate the menu items, press the main menu (`M`), select the desired item, and press the (`M`) key again to activate it. While browsing the main menu, encoders 1, 2, and 3 adjust headphone volume, filter cutoff, and filter resonance; encoder 4 scrolls through the items. Keypad key 3 and keypad key 4 are used to shift the octave of the keyboard.

The LEDs under the assigned encoders use the selected LED color; unused encoders are dim red.  LED brightness and on/off settings of the LEDs apply to them too.

Keypad keys 1 and 2 light in the selected color when their menu actions are available. On/off controls using the keys instead show green when enabled and red when disabled. Keypad keys 3 and 4 use a contrasting color other than red or green, with darker shades for lower octaves and brighter shades for higher octaves. 


```ruby
               │ HEADPHONES      │ FILTER CUTOFF         │ RESONANCE       │ SCROLL ITEMS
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

When a menu item is selected, the display shows all the parameters you can tweak. Each encoder (when in use) is assigned to a parameter and is shown in the display. Below you find an explanation of the user interface, for example the Delay effect:

```text
╭────────────────────╮ 
│ ■ DELAY ■●■        │ = ■●■ means enabled, ■○■ means disabled (use keypad 1 to enable or disable)
│ ⠁⇒ ■50 ms╸         │ = encoder 1 = delay time
│ ⠃⇒ ■⣿⣿⣿⣿⣿╸        │ = encoder 2 = mix between current and delayed signal (⣿⣿⣿⣿⣿ = 100%)
│ ⠇⇒ ■     ╸         │ = encoder 3 = feedback of the delay signal into current signal (0%)
│ ⡇⇒ ■x■             │ = encoder 4 (■x■ means not in use)   
╰────────────────────╯ 
```


## Patch

Select **PATCHES** from the main menu. The main menu stays visible while encoder 4 scrolls through patches; a brief overlay shows the selected patch name. Press keypad key 1 to load the selected patch or key 2 to save the current synth settings to that patch slot in flash. A brief overlay confirms the result, then you can continue navigating the main menu. The slot keeps its existing name. At the moment we have 99 slots available.

Loading a patch stops any held notes.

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

§QυεΛΛΛΛκκ Cαη ħαρρεη α⊥ αηψ тıмε!

## Voice parameters

### Voices

Select **VOICES** in the main menu (`M`) to display the oscillator parameters. Encoders 1 through 4 adjust waveform, glide time (Off means glide is disabled), noise (Off, White, Pink, or Brown), and gain (0 to 100%), respectively. The selected waveform is displayed on the screen. When a noise generator is selected, waveform and glide have no effect on the resulting sound. All the voice are mixed using the gain settings. It's possible to change the gain of the different voice groups. 

In **QuadPoly** each note uses two oscillators. Press keypad key 1 on the Voices screen to switch between **Voice 1** and **Voice 2**:

- **Voice 1** group controls oscillators 1, 3, 5, and 7.
- **Voice 2** group controls oscillators 2, 4, 6, and 8.

In **BiPoly**, each note uses four oscillators. Keypad key 1 cycles through Voice 1 to Voice 4, controlling oscillators 1 and 5, 2 and 6, 3 and 7, or 4 and 8 respectively.

In **Mono**, each note uses all eight oscillators. Keypad key 1 cycles through Voice 1 to Voice 8, editing each oscillator separately.

The four encoders edit only the selected voice group. The oscillator settings are saved with the patch; loading a patch or changing machine mode resets the selection to Voice 1. In OctoPoly, the shared voice controls remain in use and the voice-group selector is unavailable.

In FM mode, keypad 1 selects the carrier or modulator waveform. Encoder 1 changes the selected waveform, and the OLED shows which is selected. The other main-page controls still adjust the shared carrier settings. Loading a patch or changing machine mode resets the waveform selection to the carrier.

Press keypad key 2 to toggle between the main Voices page and the tuning page. The main page is shown when entering Voices. On the tuning page, encoder 1 adjusts detune in semitones and encoder 2 adjusts frequency detune in Hz; both range from -128 to 127 in steps of one. When FM is enabled, these tune the carriers regardless of waveform selection, and encoders 3 and 4 adjust the modulator frequency ratio and modulation depth in Hz; otherwise encoders 3 and 4 are unused. Keypad 1 continues to select the voice group or FM waveform where available, and tuning changes affect held notes immediately and are saved with the patch. If a resulting pitch is outside the supported frequency range, the affected oscillator is silent until its pitch becomes supported again.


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
               │ SELECT VOICE*   │ TOGGLE VOICE PAGE     │ X               │ X
```
*Keypad 1 switches voices in Mono, BiPoly and QuadPoly when FM is disabled, or selects the carrier/modulator waveform when FM is enabled.

## Sound shaping

### Envelope 1..8 

Select **ENVELOPE** in the main menu (M). With encoder 1, you can adjust the attack of the voices' envelope. Encoder 2 controls the decay, encoder 3 controls the sustain, and encoder 4 controls the release. Each parameter corresponds to a specific stage of the envelope shaping.

Press keypad key 2 to cycle the selected envelope through **NORM LIN**,
**NORM LOG**, **REV LIN**, and **REV LOG**. Linear phases change at a constant
rate; logarithmic phases change quickly at first and slow toward their target.
Reverse inverts the active ADSR shape: attack falls from full level, decay rises
to the inverted sustain level, and release rises before the voice becomes
silent. A short 5 ms ramp smooths reverse-envelope transitions to reduce clicks.
The display shows the mode and its shape. The mode is saved with the patch;
older patches default to linear, with their saved normal or reverse setting.

**Synthmode Octopoly**

In the Synth mode Octopoly, the envelope corresponds to all the voices being played (8-voice polyphonic).

**Synthmode QuadPoly**

Press keypad key 1 and the
Envelope screen to switch between **Envelope 1** and **Envelope 2**. The
display shows the selected envelope. Envelope 1 controls oscillators 1, 3, 5, and 7; Envelope 2 controls oscillators
2, 4, 6, and 8. 

**Synthmode BiPoly**

Keypad key 1 cycles through Envelopes 1 to 4, corresponding to oscillator pairs 1 and 5, 2 and 6, 3 and 7, or 4 and 8. Each note uses one oscillator from each pair.

**Synthmode Mono**

Keypad key 1 cycles through Envelopes 1 to 8, one for each oscillator in the note.

The four encoders edit only the selected group. Its selection is
independent of the Voice screen's selection. All groups' settings are saved with the patch. Loading a patch or changing
machine mode resets the selection to Envelope 1. In OctoPoly or when FM is
enabled, the shared envelope controls remain in use. Incoming MIDI envelope
controls continue to affect all envelopes.

Notes use independent envelope gates. Older patches with shared envelope routes
are expanded to per-oscillator routes with the same settings when loaded.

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
```

### LFO Routing

Select **LFO ROUTING** in the main menu. Encoders 1, 2, and 4 select Off or LFO 1–4
for filter, frequency, and balance. Encoder 3 adjusts the frequency modulation
amount. When an LFO is routed to balance, it controls panning instead of the manual mix
balance; selecting Off restores the manual balance. 

```ruby
               │ LFO→FILTER      │ LFO→FREQ              │ FREQ AMOUNT     │ LFO→BALANCE
               │                 │     ╭────────────╮    │                 │
│              │                 │     │  ROUTING   │    │                 │              │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮     ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│     │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯     ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮      │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │      │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯      │
```

### Touch & Tilt

Select **TOUCH & TILT** in the main menu. Encoder 1 cycles the chord mode from
Single Note through Major, Minor, Diminished, Augmented, Sus 2, Sus 4, Maj 7,
and Min 7. The touch pads continue to select their corresponding chord while
Touch is enabled. Keypad key 1 toggles the touch sensor input on or off.

Encoder 2 selects Off, X or Y to Filter, or X or Y to Pitch. The filter route
maps the selected tilt axis to the filter cutoff. The pitch route transposes
oscillators by up to 12 semitones in either direction. 

```ruby
               │ CHORD MODE      │ TILT ASSIGNMENT       │  X              │ X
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

If an LFO is routed to the filter, it takes precedence over the tilt-controlled cutoff.

### LFO 1&2 config

Select **LFO 1&2** in the main menu. Encoders 1 and 3 select the waveform for
LFO 1 and LFO 2; encoders 2 and 4 adjust their cycle times in 0.01-second steps.
The range is 0.01–655.35 seconds; zero stops the LFO and is displayed as Off.
The display shows both waveforms and their cycle times.

```text
               │ LFO 1 WAVE      │ LFO 1 CYCLE TIME     │ LFO 2 WAVE      │ LFO 2 CYCLE
               │                 │     ╭────────────╮      │                 │
│              │                 │     │  LFO 1&2   │      │                 │           │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
```

### LFO 3&4 config

Select **LFO 3&4** in the main menu. Encoders 1 and 3 select the waveform for
LFO 3 and LFO 4; encoders 2 and 4 adjust their cycle times in 0.01-second steps.
The range is 0.01–655.35 seconds; zero stops the LFO and is displayed as Off.
The display shows both waveforms and their cycle times.

```text
               │ LFO 3 WAVE      │ LFO 3 CYCLE TIME     │ LFO 4 WAVE      │ LFO 4 CYCLE
               │                 │     ╭────────────╮      │                 │
│              │                 │     │  LFO 3&4   │      │                 │           │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
```


## Machine mode

Select **MACHINE** MODE in the main menu (M). Turn encoder 1 to select Mono, BiPoly, QuadPoly, or OctoPoly. Keypad 1 toggles SGTL5000 surround processing, and encoder 2 adjusts surround depth from 1 to 7. Encoders 3–4 are unused. These modes allow one, two, four, or eight simultaneous notes, respectively, using eight, four, two, and one oscillator per note.

Keypad 2 toggles FM. Enabling FM stops held notes and selects QuadPoly, providing four simultaneous notes with one carrier and one modulator each. All FM carriers use Voice 1's gain. Encoder 1 is locked while FM is enabled. Disabling FM stops held notes and leaves the machine in QuadPoly; the previous non-FM oscillator waveforms are restored. FM settings are saved with the patch.

Changing the mode stops any held notes. The selected mode is saved with the patch.

```ruby
               │ MODE            │ SURROUND DEPTH        │ X               │ X
               │                 │     ╭────────────╮    │                 │
│              │                 │     │  MACHINE   │    │                 │                 │
│             ╭┻╮               ╭┻╮    │  MODE      │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ SURROUND ON/OFF │ FM ON/OFF             │ - 1 OCTAVE      │ + 1 OCTAVE
```

## Mixing sounds

### Sound Mix

On the **SOUND MIX** screen, encoder 1 adjusts headphone volume, encoder 2 adjusts digital gain from 0% to 300% in 1% steps, encoder 3 adjusts the codec's DAC volume from 0 dB to mute, and encoder 4 adjusts panning. Digital gain is saved with the patch; 100% is unity, and boosting above 100% can clip the signal. DAC volume starts at 0 dB and is not saved with patches.

```ruby
               │ HEADPHONE       │  GAIN                 │ VOLUME          │ PANNING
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



## Effects

### Effect distortion

Select **FX DISTORTION** in the main menu (`M`) to display these values. Encoder 0 adjusts the distortion kind, encoder 1 adjusts the threshold, and keypad key 1 toggles the effect on or off.

```text
               │ KIND            │ THRESHOLD             │  X              │ X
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

### Effect delay

Select **FX DELAY** in the main menu (`M`) to display these values on the screen. Encoders 1, 2, and 3 adjust time, mix, and feedback; encoder 4 is unused. Press keypad key 1 to toggle the effect on or off.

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

### Effect flanger

Select **FX FLANGER** in the main menu (`M`). Encoders 1 through 4 adjust base delay, depth, rate, and mix, respectively. Press keypad key 1 to toggle the flanger on or off.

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

### Effect bitcrunch

Select **FX BITCRUNCH** in the main menu (M). Press keypad key 1 to toggle Bitcrunch on or off. With encoder 1, you can control the quantization of the Bitcrunch (256 = 8-bit / chiptune style), and with encoder 2, you can increase or decrease the sample rate (not the actual sample rate of the audio codec, but the sample rate of the voices).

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

### Filter

Select **FILTER** in the main menu (`M`). Encoders 1, 2, and 3 adjust cutoff, resonance, and filter kind; encoder 4 selects the internal Little Weirdo filter or the codec external filter. Key 1 toggles the selected filter on/off. Key 2 selects 12 or 24 dB/octave. The filter supports the selected low-pass, high-pass, band-pass, low-shelf, high-shelf or notch mode, with the same cutoff and resonance controls. The filter source and its on/off state are saved with the patch. Older patches default to the internal filter.

```ruby
               │ CUT-OFF         │ RESONANCE             │ FILTER KIND     │ SOURCE
               │                 │     ╭────────────╮    │                 │
│              │                 │     │   FILTER   │    │                 │                 │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ ON/OFF          │ SLOPE (EXTERNAL: 12/24DB)
```


## System controls

### MIDI

Select **MIDI** in the main menu. Press keypad key 1 to toggle MIDI over USB, or keypad key 2 to toggle MIDI via the UART (connect devices to the TRS-A in/out MIDI connectors). The screen shows the current state of each connection. The encoders are unused on this screen.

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
               │ USB ON/OFF      │  UART ON/OFF
```

### LED

Select **LED** from the main menu. You can select with encoder 2 the different color schemes and adjust the brightness with encoder 1. If you don't want any visual effects because you are not in a party mood, press the keypad 1 key (ON/OFF).

```ruby
               │ BRIGHTNESS      │ COLOR SCHEME          │ X               │ X
               │                 │     ╭────────────╮    │                 │
│              │                 │     │    LED     │    │                 │                 │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ ON/OFF          │ X                     │ - 1 OCTAVE      │ + 1 OCTAVE
```

### About

The **ABOUT** screen shows the firmware version and the `ID` which is the serial number of the Little Squeaky Machine.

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
