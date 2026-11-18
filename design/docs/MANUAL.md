# User manual

If you want to know all the details of the machine and how to control it, this manual will explain all the menu items and parameters you can tweak!

Have fun! Squeakiness comes in waves—and don’t forget: §QυεΛΛΛΛκκ Cαη ħαρρεη α⊥ αηψ тıмε!

The drawings below illustrate the controls used in each configuration. An X indicates that a control is unused in that configuration. To navigate the menu items, press the main menu (`M`), select the desired item, and press the (`M`) key again to activate it. Encoder 4 is used to scroll through all items, which are explained in this manual. Keypad key 3 and keypad key 4 are used to shift the octave of the keyboard. 

```ruby
               │ X               │ X                     │ X               │ SCROLL ITEMS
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

## Voice parameters


### Voice 1..8

Select **VOICES 1..8** in the main menu (`M`) to display the oscillator parameters. Encoders 1 through 4 adjust waveform, glide time (Off means glide is disabled), noise (Off, White, Pink, or Brown), and gain (0 to 100%), respectively. The selected waveform is displayed on the screen. When a noise generator is selected, waveform and glide have no effect on the resulting sound.

In **QuadPoly** with FM disabled, each note uses two oscillators. Press keypad key 1 (the FM key) on the Voices screen to switch between **Voice 1** and **Voice 2**. The screen shows the selected voice and `FM:2` or `FM:1` as a reminder of which voice the key selects next:

- **Voice 1** controls oscillators 1, 3, 5, and 7.
- **Voice 2** controls oscillators 2, 4, 6, and 8.

The four encoders edit only the selected voice group. The oscillator settings are saved with the patch; loading a patch or changing machine mode resets the selection to Voice 1. In other modes or when FM is enabled, the existing shared voice controls remain in use and the selector is unavailable.


```ruby
               │ WAVEFORM        │ GLIDE-TIME            │ NOISE           │ GAIN
               │                 │     ╭────────────╮    │                 │
│              │                 │     │ VOICE 1..8 │    │                 │           ↓     │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ SELECT VOICE*   │ X                     │ X               │ X
```
*Keypad 1 switches voices only in QuadPoly with FM disabled.

## Sound shaping

### Envelope 1..8 

Select **ENVELOPE** in the main menu (M). With encoder 1, you can adjust the attack of the voices' envelope. Encoder 2 controls the decay, encoder 3 controls the sustain, and encoder 4 controls the release. Each parameter corresponds to a specific stage of the envelope shaping.

In **QuadPoly** with FM disabled, press keypad key 1 (the FM key) on the
Envelope screen to switch between **Envelope 1** and **Envelope 2**. The
display shows the selected envelope and which one the FM key selects next.
Envelope 1 controls oscillators 1, 3, 5, and 7; Envelope 2 controls oscillators
2, 4, 6, and 8. The four encoders edit only the selected group. Its selection is
independent of the Voice screen's selection.

Both groups' settings are saved with the patch. Loading a patch or changing
machine mode resets the selection to Envelope 1. In other modes or when FM is
enabled, the shared envelope controls remain in use. Incoming MIDI envelope
controls continue to affect all envelopes.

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

Select **MACHINE MODE** in the main menu (`M`). Turn encoder 1 to select Mono, BiPoly, QuadPoly, or OctoPoly; encoders 2–4 are unused. These modes allow one, two, four, or eight simultaneous notes respectively but using eight, four, two and one oscillator per note. In FM mode, the maximum is four simultaneous notes (because we need two oscillators for the carrier and modulation source). Changing the mode stops any held notes. The selected mode is saved with the patch. 

In QuadPoly with FM disabled, use the Voices screen to edit the two oscillator groups independently, as described in [Voice parameters](#voice-parameters). Other modes and FM patches use the existing shared voice controls.

```ruby
               │ MODE.           │ X                       │ X               │ X
               │                 │     ╭────────────╮      │                 │
│              │                 │     │  MACHINE   │      │                 │               │
│             ╭┻╮               ╭┻╮    │  MODE      │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
```

## Mixing sounds

### Mix

On the **SOUND MIX** screen, encoder 1 adjusts headphone volume, encoder 2 adjusts main gain, and encoder 4 adjusts panning. 

```ruby
               │ HEADPHONE       │ MAIN GAIN             │ X               │ PANNING
               │                 │     ╭────────────╮    │                 │
│              │                 │     │    MIX     │    │                 │                 │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ X               │ X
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

Select **FILTER** in the main menu (`M`). Encoders 1, 2, and 3 adjust cutoff, resonance, and filter kind. Key 1 toggles the filter on/off; key 2 switches the slope between 12 and 24 dB/octave.

```ruby
               │ CUT-OFF         │ RESONANCE             │ FILTER KIND     │ X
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


## System controls

### MIDI

Select **MIDI** in the main menu. Press keypad key 1 to toggle MIDI over USB, or keypad key 2 to toggle MIDI via the UART (connect devices to the TRS-A in/out MIDI connectors). The screen shows the current state of each connection. 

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

```text
               │ BRIGHTNESS      │ COLOR SCHEME          │ X               │ X
               │                 │     ╭────────────╮    │                 │
│              │                 │     │    LED     │    │                 │                 │
│             ╭┻╮               ╭┻╮    │            │   ╭┻╮               ╭┻╮        ╭═M═╮   │
│             │◉│               │◉│    │            │   │◉│               │◉│        │░░░│   │
│             ╰─╯               ╰─╯    ╰────────────╯   ╰─╯               ╰─╯        ╰▀▀▀╯   │
│            ╭─1─╮ ╭───╮ ╭───╮ ╭─2─╮ ╭───╮ ╭───╮ ╭───╮ ╭─3─╮ ╭───╮ ╭───╮ ╭─4─╮ ╭───╮ ╭───╮   │
│            │░░░│ │   │ │   │ │░░░│ │   │ │   │ │   │ │░░░│ │   │ │   │ │░░░│ │   │ │   │   │
│            ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯ ╰─┳─╯ ╰▀▀▀╯ ╰▀▀▀╯   │
               │ ON/OFF
```

### Patch

Select **PATCHES** from the main menu. The main menu stays visible while encoder 1 scrolls through patches; a brief overlay shows the selected patch name. Press keypad key 1 to load the selected patch or key 2 to save the current synth settings to that patch slot in flash. A brief overlay confirms the result, then you can continue navigating the main menu. The slot keeps its existing name. At the moment we have 99 slots available. 

TODO: When you hit save, a sysex message is also send over MIDI with the latest patch data. 

```ruby
               │ SCROLL PATCHES  │ X                     │ X               │ X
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