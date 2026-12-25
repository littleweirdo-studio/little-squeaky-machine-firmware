use super::*;

#[test]
fn sample_voice_menu_disables_controls_and_restores_oscillator_controls() {
    for tuning in [false, true] {
        let mode = EncoderMode::for_voice(tuning, false, true);
        assert_eq!(active_encoders(mode), [false; 4]);
        assert_eq!(action_keys_active(mode, true), [false; 2]);
    }
    let mode = EncoderMode::for_voice(false, false, false);
    assert_eq!(active_encoders(mode), [true; 4]);
    assert_eq!(action_keys_active(mode, true), [true; 2]);
    let mode = EncoderMode::for_voice(true, false, false);
    assert_eq!(active_encoders(mode), [true, true, false, false]);
    let mode = EncoderMode::for_voice(true, true, false);
    assert_eq!(active_encoders(mode), [true; 4]);
}

#[test]
fn delayed_patch_switches_do_not_overwrite_newer_updates() {
    let mut patch: Patch = serde_json::from_slice(include_bytes!(
        "../../../../little-weirdo/examples/soundbank/synth/patches/original/bass.json"
    ))
    .unwrap();
    patch.external_filter = false;
    patch.filter_config.enabled = true;
    patch.delay_config.enabled = true;
    patch.fm_config.enabled = true;

    let revision = reserve_patch_switch_revisions();
    update_effect_switch(EffectSwitch::Delay, false);
    update_fm_enabled(false);
    apply_patch_switches(&patch, revision);
    assert_eq!(EFFECT_SWITCH_STATES.get(EffectSwitch::Filter), Some(true));
    assert_eq!(EFFECT_SWITCH_STATES.get(EffectSwitch::Delay), Some(false));
    assert!(!FM_ENABLED.load(Ordering::Acquire));

    let older = reserve_patch_switch_revisions();
    let newer = reserve_patch_switch_revisions();
    patch.filter_config.enabled = false;
    apply_patch_switches(&patch, newer);
    patch.filter_config.enabled = true;
    apply_patch_switches(&patch, older);
    assert_eq!(EFFECT_SWITCH_STATES.get(EffectSwitch::Filter), Some(false));
}

#[test]
fn selected_menus_highlight_their_assigned_encoders() {
    use GuiMenuOption::*;
    for (option, expected) in [
        (Voices, [true, true, true, true]),
        (Filter, [true, true, true, true]),
        (Envelope, [true, true, true, true]),
        (Mix, [true, true, true, true]),
        (InputMix, [true, true, true, true]),
        (NoiseGate, [true, false, false, false]),
        (Distortion, [true, true, false, false]),
        (Delay, [true, true, true, false]),
        (Flanger, [true, true, true, true]),
        (Bitcrunch, [true, true, false, false]),
        (Routing, [true, true, true, true]),
        (Lfo1, [true, true, true, true]),
        (Lfo2, [true, true, true, true]),
        (LedShow, [true, true, false, false]),
        (About, [false, false, false, false]),
        (MachineMode, [true, true, false, false]),
        (Midi, [false, false, false, false]),
        (Patches, [false, false, false, false]),
    ] {
        let mode = EncoderMode::Menu {
            option,
            tuning: false,
        };
        assert_eq!(active_encoders(mode), expected);
        let actual_colors = encoder_colors(17, mode);
        for encoder in 0..4 {
            assert_eq!(mode.is_active(encoder), expected[usize::from(encoder)]);
            assert_eq!(
                actual_colors[usize::from(encoder)],
                if expected[usize::from(encoder)] {
                    led_color(17)
                } else {
                    RGB8::new(160, 0, 0)
                }
            );
        }
    }
    assert_eq!(
        active_encoders(EncoderMode::Menu {
            option: Voices,
            tuning: true
        }),
        [true, true, false, false]
    );
    assert_eq!(active_encoders(EncoderMode::MainMenu), [true; 4]);
    assert_eq!(
        active_encoders(EncoderMode::PatchBrowser),
        [false, false, false, true]
    );
}

#[test]
fn encoder_colors_track_menu_and_selected_palette_color() {
    for index in 0..LED_COLORS.len() {
        let active = led_color(index as u8);
        let colors = encoder_colors(index as u8, EncoderMode::PatchBrowser);
        assert_eq!(
            colors,
            [
                RGB8::new(160, 0, 0),
                RGB8::new(160, 0, 0),
                RGB8::new(160, 0, 0),
                active
            ]
        );
        assert_eq!(
            encoder_colors(index as u8, EncoderMode::MainMenu),
            [active; 4]
        );
    }
}

#[test]
fn midi_and_about_have_no_active_encoders() {
    for option in [GuiMenuOption::Midi, GuiMenuOption::About] {
        let mode = EncoderMode::Menu {
            option,
            tuning: false,
        };
        for encoder in 0..4 {
            assert!(!mode.is_active(encoder));
        }
    }
    let mode = EncoderMode::Menu {
        option: GuiMenuOption::MachineMode,
        tuning: false,
    };
    assert!(mode.is_active(0));
    assert!(mode.is_active(1));
    assert!(!mode.is_active(2));
    assert!(!mode.is_active(3));
    assert!(!mode.is_active(4));
}

#[test]
fn inactive_red_is_visible_at_the_default_brightness() {
    let color = encoder_colors(0, EncoderMode::PatchBrowser)[0];
    let output = smart_leds::brightness(smart_leds::gamma(core::iter::once(color)), 10)
        .next()
        .unwrap();
    assert!(output.r > 0);
    assert_eq!((output.g, output.b), (0, 0));
}

#[test]
fn encoder_led_updates_follow_the_reversed_physical_chain() {
    let active = led_color(17);
    let inactive = RGB8::new(160, 0, 0);
    let bitcrunch = EncoderMode::Menu {
        option: GuiMenuOption::Bitcrunch,
        tuning: false,
    };
    assert_eq!(
        encoder_led_updates(17, bitcrunch),
        [(30, active), (29, active), (28, inactive), (27, inactive)]
    );
    assert_eq!(
        encoder_led_updates(17, EncoderMode::PatchBrowser),
        [(30, inactive), (29, inactive), (28, inactive), (27, active)]
    );
}

#[test]
fn action_keys_follow_menu_and_group_availability() {
    let menu = |option| EncoderMode::Menu {
        option,
        tuning: false,
    };
    assert_eq!(
        action_keys_active(EncoderMode::MainMenu, true),
        [false, false]
    );
    assert_eq!(
        action_keys_active(EncoderMode::PatchBrowser, false),
        [true, true]
    );
    assert_eq!(
        action_keys_active(menu(GuiMenuOption::Voices), false),
        [false, true]
    );
    assert_eq!(
        action_keys_active(menu(GuiMenuOption::Voices), true),
        [true, true]
    );
    assert_eq!(
        action_keys_active(menu(GuiMenuOption::Envelope), false),
        [false, true]
    );
    assert_eq!(
        action_keys_active(menu(GuiMenuOption::Envelope), true),
        [true, true]
    );
    for option in [
        GuiMenuOption::Filter,
        GuiMenuOption::Midi,
        GuiMenuOption::NoiseGate,
    ] {
        assert_eq!(action_keys_active(menu(option), false), [true, true]);
    }
    for option in [
        GuiMenuOption::Distortion,
        GuiMenuOption::Delay,
        GuiMenuOption::Flanger,
        GuiMenuOption::Bitcrunch,
        GuiMenuOption::LedShow,
    ] {
        assert_eq!(action_keys_active(menu(option), false), [true, false]);
    }
    for option in [
        GuiMenuOption::Mix,
        GuiMenuOption::Routing,
        GuiMenuOption::Lfo1,
        GuiMenuOption::Lfo2,
        GuiMenuOption::About,
        GuiMenuOption::Patches,
    ] {
        assert_eq!(action_keys_active(menu(option), true), [false, false]);
    }
    assert_eq!(
        action_keys_active(menu(GuiMenuOption::InputMix), false),
        [true, false]
    );
    assert_eq!(
        action_keys_active(menu(GuiMenuOption::Sensors), true),
        [true, true]
    );
    assert_eq!(
        action_keys_active(menu(GuiMenuOption::MachineMode), false),
        [true, true]
    );
}

#[test]
fn toggle_keys_show_their_actual_states() {
    let menu = |option| EncoderMode::Menu {
        option,
        tuning: false,
    };
    let states = EffectSwitchStates::new();
    let mut switches = ActionSwitchStates {
        effect: None,
        usb: true,
        uart: false,
        leds: false,
        surround: true,
        fm: false,
        touch_enabled: true,
        tilt_enabled: false,
        noise_gate: [None, None],
    };
    let red = RGB8::new(255, 0, 0);
    let green = RGB8::new(0, 255, 0);
    let black = RGB8::new(0, 0, 0);
    assert_eq!(
        action_key_colors(17, menu(GuiMenuOption::NoiseGate), false, &switches),
        [black, black]
    );
    switches.noise_gate = [Some(true), Some(false)];
    assert_eq!(
        action_key_colors(17, menu(GuiMenuOption::NoiseGate), false, &switches),
        [green, red]
    );
    switches.noise_gate = [Some(false), Some(true)];
    assert_eq!(
        action_key_colors(17, menu(GuiMenuOption::NoiseGate), false, &switches),
        [red, green]
    );
    assert_eq!(
        action_key_colors(17, menu(GuiMenuOption::Sensors), false, &switches),
        [green, red]
    );
    switches.touch_enabled = false;
    switches.tilt_enabled = true;
    assert_eq!(
        action_key_colors(17, menu(GuiMenuOption::Sensors), false, &switches),
        [red, green]
    );
    for (option, effect) in [
        (GuiMenuOption::Filter, EffectSwitch::Filter),
        (GuiMenuOption::Distortion, EffectSwitch::Distortion),
        (GuiMenuOption::Delay, EffectSwitch::Delay),
        (GuiMenuOption::Flanger, EffectSwitch::Flanger),
        (GuiMenuOption::Bitcrunch, EffectSwitch::Bitcrunch),
    ] {
        assert_eq!(
            effect_for_mode(menu(option)).map(|value| value as u8),
            Some(effect as u8)
        );
        assert_eq!(states.get(effect), None);
        assert_eq!(
            action_key_colors(17, menu(option), false, &switches)[0],
            black
        );
        for enabled in [false, true, false] {
            states.set(effect, enabled);
            switches.effect = states.get(effect);
            assert_eq!(
                action_key_colors(17, menu(option), false, &switches)[0],
                if enabled { green } else { red }
            );
        }
        switches.effect = None;
    }
    assert_eq!(
        action_key_colors(17, menu(GuiMenuOption::Midi), false, &switches),
        [green, red]
    );
    assert_eq!(
        action_key_colors(17, menu(GuiMenuOption::LedShow), false, &switches),
        [red, black]
    );
    assert_eq!(
        action_key_colors(17, menu(GuiMenuOption::MachineMode), false, &switches),
        [green, red]
    );
    switches.fm = true;
    assert_eq!(
        action_key_colors(17, EncoderMode::FmMachineMode, false, &switches),
        [green, green]
    );
    assert_eq!(
        action_key_colors(17, menu(GuiMenuOption::Filter), false, &switches)[1],
        led_color(17)
    );
    assert_eq!(
        action_key_colors(17, EncoderMode::PatchBrowser, false, &switches),
        [led_color(17); 2]
    );
}

#[test]
fn fm_enables_tuning_controls_and_locks_machine_mode() {
    let machine = EncoderMode::Menu {
        option: GuiMenuOption::MachineMode,
        tuning: false,
    };
    let tuning = EncoderMode::Menu {
        option: GuiMenuOption::Voices,
        tuning: true,
    };
    let voices = EncoderMode::Menu {
        option: GuiMenuOption::Voices,
        tuning: false,
    };
    assert_eq!(
        action_keys_active(voices.with_fm(true), false),
        [true, true]
    );
    assert_eq!(
        action_keys_active(tuning.with_fm(true), false),
        [true, true]
    );
    assert_eq!(
        action_keys_active(voices.with_fm(true).with_fm(false), false),
        [false, true]
    );
    assert_eq!(
        active_encoders(machine.with_fm(true)),
        [false, true, false, false]
    );
    assert_eq!(active_encoders(tuning.with_fm(true)), [true; 4]);
    assert_eq!(
        active_encoders(machine.with_fm(true).with_fm(false)),
        [true, true, false, false]
    );
    assert_eq!(
        active_encoders(tuning.with_fm(true).with_fm(false)),
        [true, true, false, false]
    );
}

#[test]
fn octave_shades_are_visible_and_distinct_at_default_brightness() {
    for index in 0..LED_COLORS.len() {
        let mut previous = None;
        for octave in -2..=3 {
            let shade = octave_color(index as u8, octave);
            let selected = led_color(index as u8);
            let distance = |a: u8, b: u8| i32::from(a).abs_diff(i32::from(b)).pow(2);
            assert!(
                distance(shade.r, selected.r)
                    + distance(shade.g, selected.g)
                    + distance(shade.b, selected.b)
                    >= 20_000,
                "insufficient contrast for color {index}, octave {octave}"
            );
            let output = smart_leds::brightness(smart_leds::gamma(core::iter::once(shade)), 10)
                .next()
                .unwrap();
            assert!(
                !(output.r > 0 && output.g == 0 && output.b == 0
                    || output.g > 0 && output.r == 0 && output.b == 0),
                "red or green octave LED for color {index}, octave {octave}"
            );
            let selected_output =
                smart_leds::brightness(smart_leds::gamma(core::iter::once(selected)), 10)
                    .next()
                    .unwrap();
            assert_ne!(output, RGB8::new(0, 0, 0), "color {index}, octave {octave}");
            assert_ne!(output, selected_output, "color {index}, octave {octave}");
            assert_ne!(Some(output), previous, "color {index}, octave {octave}");
            previous = Some(output);
        }
    }
}
