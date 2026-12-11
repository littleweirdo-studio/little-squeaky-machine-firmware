# TimGM6mb SoundFont instruments

The twenty-one `sf_` patches use samples converted from `TimGM6mb.sf2`.
TimGM6mb is copyright 2004 Tim Brechbill and 2010 David Bolton, and is
licensed under GNU GPL version 2; see [COPYING](COPYING). The SoundFont and
its derived WAV and raw samples are not covered by the repository's MIT license.
See the [Debian copyright notice](https://metadata.ftp-master.debian.org/changelogs/main/t/timgm6mb-soundfont/timgm6mb-soundfont_1.3-5_copyright).

The included SoundFont is the source for the derived samples. The converter is
adapted from Little Weirdo's Little Commando tool. To regenerate the twenty-one WAV
and JSON sources, run `python3 soundbank/soundfont/sf2_to_patches.py` from the
repository root, then rebuild the soundbank. This overwrites the twenty-one `96_sf_`
WAV files and `zz_sf_` JSON patches.

The converter uses one sample per instrument: the zone covering middle C.
Velocity layers, other key zones, stereo, filters, fine tuning and modulators
are not preserved. Samples are resampled to 44.1 kHz mono; root keys, loops and
volume envelopes are retained. The sorted WAV sources must place these samples
at indices 16 through 36; the soundbank build checks this. Later batches of
patch filenames sort after earlier SoundFont patches to preserve program numbers.
