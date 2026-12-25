#!/usr/bin/env python3
"""Converts all 128 GM presets of a SoundFont 2 file into Little Weirdo patches.

Each preset becomes one patch using the sample nearest middle C (patches have no
key zones). Samples are resampled to 44.1 kHz as 16-bit mono WAV files; loop
points, root key and the volume envelope are carried over.

Run from any directory with `python3 soundbank/soundfont/sf2_to_patches.py`.
"""
import array
import json
import math
import struct
import sys
import wave
from pathlib import Path

HERE = Path(__file__).resolve().parent
SOUNDBANK = HERE.parent / "data" / "squeaky_weirdo"
TEMPLATE = SOUNDBANK / "patches" / "src" / "zz_sampler_piano.json"
SF2 = HERE / "TimGM6mb.sf2"
RATE = 44_100
MAX_ONE_SHOT_SECONDS = 2.0

PRESETS = [  # (GM program, patch name)
    (0, "sf_grand_piano"),
    (4, "sf_electric_piano"),
    (11, "sf_vibraphone"),
    (24, "sf_nylon_guitar"),
    (32, "sf_acoustic_bass"),
    (48, "sf_strings"),
    (56, "sf_trumpet"),
    (73, "sf_flute"),
    (12, "sf_marimba"),
    (19, "sf_church_organ"),
    (42, "sf_cello"),
    (65, "sf_alto_sax"),
    (89, "sf_warm_pad"),
    (104, "sf_sitar"),
    (105, "sf_banjo"),
    (106, "sf_shamisen"),
    (107, "sf_koto"),
    (108, "sf_kalimba"),
    (109, "sf_bagpipe"),
    (110, "sf_fiddle"),
    (111, "sf_shanai"),
]
LEGACY_PRESET_COUNT = len(PRESETS)

GM_PRESETS = [  # (GM program, patch name), in General MIDI program order
    (0, "sf_grand_piano"),
    (1, "sf_bright_acoustic_piano"),
    (2, "sf_electric_grand_piano"),
    (3, "sf_honky_tonk_piano"),
    (4, "sf_electric_piano"),
    (5, "sf_electric_piano_2"),
    (6, "sf_harpsichord"),
    (7, "sf_clavinet"),
    (8, "sf_celesta"),
    (9, "sf_glockenspiel"),
    (10, "sf_music_box"),
    (11, "sf_vibraphone"),
    (12, "sf_marimba"),
    (13, "sf_xylophone"),
    (14, "sf_tubular_bells"),
    (15, "sf_dulcimer"),
    (16, "sf_drawbar_organ"),
    (17, "sf_percussive_organ"),
    (18, "sf_rock_organ"),
    (19, "sf_church_organ"),
    (20, "sf_reed_organ"),
    (21, "sf_accordion"),
    (22, "sf_harmonica"),
    (23, "sf_tango_accordion"),
    (24, "sf_nylon_guitar"),
    (25, "sf_steel_guitar"),
    (26, "sf_jazz_guitar"),
    (27, "sf_clean_guitar"),
    (28, "sf_muted_guitar"),
    (29, "sf_overdriven_guitar"),
    (30, "sf_distortion_guitar"),
    (31, "sf_guitar_harmonics"),
    (32, "sf_acoustic_bass"),
    (33, "sf_fingered_bass"),
    (34, "sf_picked_bass"),
    (35, "sf_fretless_bass"),
    (36, "sf_slap_bass_1"),
    (37, "sf_slap_bass_2"),
    (38, "sf_synth_bass_1"),
    (39, "sf_synth_bass_2"),
    (40, "sf_violin"),
    (41, "sf_viola"),
    (42, "sf_cello"),
    (43, "sf_contrabass"),
    (44, "sf_tremolo_strings"),
    (45, "sf_pizzicato_strings"),
    (46, "sf_orchestral_harp"),
    (47, "sf_timpani"),
    (48, "sf_strings"),
    (49, "sf_slow_strings"),
    (50, "sf_synth_strings_1"),
    (51, "sf_synth_strings_2"),
    (52, "sf_choir_aahs"),
    (53, "sf_voice_oohs"),
    (54, "sf_synth_voice"),
    (55, "sf_orchestra_hit"),
    (56, "sf_trumpet"),
    (57, "sf_trombone"),
    (58, "sf_tuba"),
    (59, "sf_muted_trumpet"),
    (60, "sf_french_horn"),
    (61, "sf_brass_section"),
    (62, "sf_synth_brass_1"),
    (63, "sf_synth_brass_2"),
    (64, "sf_soprano_sax"),
    (65, "sf_alto_sax"),
    (66, "sf_tenor_sax"),
    (67, "sf_baritone_sax"),
    (68, "sf_oboe"),
    (69, "sf_english_horn"),
    (70, "sf_bassoon"),
    (71, "sf_clarinet"),
    (72, "sf_piccolo"),
    (73, "sf_flute"),
    (74, "sf_recorder"),
    (75, "sf_pan_flute"),
    (76, "sf_blown_bottle"),
    (77, "sf_shakuhachi"),
    (78, "sf_whistle"),
    (79, "sf_ocarina"),
    (80, "sf_square_lead"),
    (81, "sf_saw_lead"),
    (82, "sf_calliope_lead"),
    (83, "sf_chiff_lead"),
    (84, "sf_charang_lead"),
    (85, "sf_voice_lead"),
    (86, "sf_fifths_lead"),
    (87, "sf_bass_lead"),
    (88, "sf_new_age_pad"),
    (89, "sf_warm_pad"),
    (90, "sf_polysynth_pad"),
    (91, "sf_choir_pad"),
    (92, "sf_bowed_pad"),
    (93, "sf_metallic_pad"),
    (94, "sf_halo_pad"),
    (95, "sf_sweep_pad"),
    (96, "sf_rain"),
    (97, "sf_soundtrack"),
    (98, "sf_crystal"),
    (99, "sf_atmosphere"),
    (100, "sf_brightness"),
    (101, "sf_goblins"),
    (102, "sf_echoes"),
    (103, "sf_sci_fi"),
    (104, "sf_sitar"),
    (105, "sf_banjo"),
    (106, "sf_shamisen"),
    (107, "sf_koto"),
    (108, "sf_kalimba"),
    (109, "sf_bagpipe"),
    (110, "sf_fiddle"),
    (111, "sf_shanai"),
    (112, "sf_tinkle_bell"),
    (113, "sf_agogo"),
    (114, "sf_steel_drums"),
    (115, "sf_woodblock"),
    (116, "sf_taiko_drum"),
    (117, "sf_melodic_tom"),
    (118, "sf_synth_drum"),
    (119, "sf_reverse_cymbal"),
    (120, "sf_guitar_fret_noise"),
    (121, "sf_breath_noise"),
    (122, "sf_seashore"),
    (123, "sf_bird_tweet"),
    (124, "sf_telephone_ring"),
    (125, "sf_helicopter"),
    (126, "sf_applause"),
    (127, "sf_gunshot"),
]
existing_programs = {program for program, _ in PRESETS}
PRESETS.extend(preset for preset in GM_PRESETS if preset[0] not in existing_programs)

GEN_ATTACK, GEN_HOLD, GEN_DECAY, GEN_SUSTAIN, GEN_RELEASE = 34, 35, 36, 37, 38
GEN_KEYRANGE, GEN_INSTRUMENT, GEN_SAMPLEID = 43, 41, 53
GEN_SAMPLEMODES, GEN_ROOTKEY = 54, 58


def chunks(data, offset, end):
    while offset + 8 <= end:
        tag, size = struct.unpack_from("<4sI", data, offset)
        yield tag, offset + 8, size
        offset += 8 + size + (size & 1)


def parse(path):
    data = path.read_bytes()
    lists = {}
    for tag, start, size in chunks(data, 12, len(data)):
        if tag == b"LIST":
            kind = data[start : start + 4]
            for sub, s, n in chunks(data, start + 4, start + size):
                lists[(kind, sub)] = data[s : s + n]
    return lists


def records(blob, fmt):
    step = struct.calcsize(fmt)
    return [struct.unpack_from(fmt, blob, i) for i in range(0, len(blob) - step + 1, step)]


def zones(bags, gens, first, last):
    result = []
    for bag in range(first, last):
        start, end = bags[bag][0], bags[bag + 1][0]
        result.append({g[0]: g[1] for g in gens[start:end]})
    return result


def key_range(zone):
    if GEN_KEYRANGE in zone:
        return zone[GEN_KEYRANGE] & 0xFF, zone[GEN_KEYRANGE] >> 8
    return 0, 127


def seconds(zone, gen, default):
    return 2 ** (zone.get(gen, default) / 1200)


def main():
    if len(sys.argv) != 1:
        raise SystemExit("usage: sf2_to_patches.py")
    first_id = 16
    lists = parse(SF2)
    smpl = array.array("h")
    smpl.frombytes(lists[(b"sdta", b"smpl")])
    phdr = records(lists[(b"pdta", b"phdr")], "<20sHHHIII")
    pbag = records(lists[(b"pdta", b"pbag")], "<HH")
    pgen = records(lists[(b"pdta", b"pgen")], "<Hh")
    inst = records(lists[(b"pdta", b"inst")], "<20sH")
    ibag = records(lists[(b"pdta", b"ibag")], "<HH")
    igen = records(lists[(b"pdta", b"igen")], "<Hh")
    shdr = records(lists[(b"pdta", b"shdr")], "<20sIIIIIBbHH")

    template = json.loads(TEMPLATE.read_text())
    patches_dir = SOUNDBANK / "patches" / "src"
    next_id = first_id

    for preset_index, (program, name) in enumerate(PRESETS):
        index = next(
            i for i, p in enumerate(phdr[:-1]) if p[1] == program and p[2] == 0
        )
        pzones = zones(pbag, pgen, phdr[index][3], phdr[index + 1][3])
        instrument = next(z[GEN_INSTRUMENT] for z in pzones if GEN_INSTRUMENT in z)
        izones = zones(ibag, igen, inst[instrument][1], inst[instrument + 1][1])
        candidates = [
            z for z in izones if GEN_SAMPLEID in z and key_range(z)[0] <= 60 <= key_range(z)[1]
        ] or [z for z in izones if GEN_SAMPLEID in z]
        zone = candidates[0]
        global_zone = izones[0] if GEN_SAMPLEID not in izones[0] else {}
        merged = {**global_zone, **zone}

        (_, start, end, loop_start, loop_end, rate, pitch, _, _, kind) = shdr[
            merged[GEN_SAMPLEID]
        ]
        if kind != 1:
            print(f"{name}: stereo/linked sample, using its mono data")
        looping = merged.get(GEN_SAMPLEMODES, 0) & 1 == 1 and loop_end > loop_start
        root = merged.get(GEN_ROOTKEY, -1)
        root = pitch if root < 0 else root

        ratio = RATE / rate
        source = smpl[start:end]
        if looping:
            length = int((end - start) * ratio)
        else:
            length = min(int((end - start) * ratio), int(MAX_ONE_SHOT_SECONDS * RATE))
        out = array.array("h")
        for i in range(length):
            position = i / ratio
            base = int(position)
            frac = position - base
            a = source[min(base, len(source) - 1)]
            b = source[min(base + 1, len(source) - 1)]
            out.append(int(a + (b - a) * frac))
        if not looping:
            fade = min(len(out), 512)
            for i in range(fade):
                out[len(out) - 1 - i] = out[len(out) - 1 - i] * i // fade
        if sys.byteorder == "big":
            out.byteswap()
        sample_bank = next_id // 100
        samples_dir = SOUNDBANK / "samples" / "src" / f"bank{sample_bank}"
        samples_dir.mkdir(parents=True, exist_ok=True)
        with wave.open(str(samples_dir / f"96_sf_{next_id:03}.wav"), "wb") as wav:
            wav.setnchannels(1)
            wav.setsampwidth(2)
            wav.setframerate(RATE)
            wav.writeframes(out.tobytes())

        if looping:
            ls = int((loop_start - start) * ratio)
            le = min(int((loop_end - start) * ratio), length)
        else:
            ls = le = 0

        sustain_cb = max(0, merged.get(GEN_SUSTAIN, 0))
        envelope = {
            "attack_time": min(int(seconds(merged, GEN_ATTACK, -12000) * 1000), 5000),
            "decay_time": min(int(seconds(merged, GEN_DECAY, -12000) * 1000), 5000),
            "release_time": min(max(int(seconds(merged, GEN_RELEASE, -12000) * 1000), 50), 3000),
            "sustain_level": max(1, min(100, round(100 * 10 ** (-sustain_cb / 200)))),
        }
        if not looping:
            envelope["sustain_level"] = max(envelope["sustain_level"], 80)

        patch = json.loads(json.dumps(template))
        patch["$schema"] = "schema/patch_schema.json"
        patch["name"] = name
        patch["envelops"] = [dict(envelope) for _ in patch["envelops"]]
        patch["source"] = {
            "Samples": {
                "sample_id": next_id,
                "is_drums": False,
                "loop_start": ls,
                "loop_end": le,
                "one_shot": not looping,
                "base_key": root,
            }
        }
        # Keep each batch after the existing SoundFont patches.
        if preset_index < 8:
            filename = f"zz_{name}"
        elif preset_index < 13:
            filename = f"zz_sf_z_{name.removeprefix('sf_')}"
        elif preset_index < LEGACY_PRESET_COUNT:
            filename = f"zz_sf_zz_{name.removeprefix('sf_')}"
        else:
            filename = f"zz_sf_zz_z{program:03}_{name.removeprefix('sf_')}"
        (patches_dir / f"{filename}.json").write_text(json.dumps(patch, indent=2) + "\n")
        print(f"{name}: sample {next_id} root {root} frames {len(out)} loop {ls}..{le} env {envelope}")
        next_id += 1


if __name__ == "__main__":
    main()
