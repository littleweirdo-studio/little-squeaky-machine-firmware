use little_weirdo::synth::data::waveforms::{BoxedWaveform, BoxedWaveforms};
use little_weirdo::synth::patch::Patch;
use little_weirdo::synth::sample_voice::{BoxedSample, BoxedSamples};
use std::fs::{self, File, read_dir};
use std::io::Write;
use std::path::Path;

fn load_waveforms(directory: &Path) -> BoxedWaveforms {
    let mut paths: Vec<_> = read_dir(directory)
        .unwrap_or_else(|error| panic!("Failed to read {}: {error}", directory.display()))
        .map(|entry| {
            entry
                .expect("Failed to read waveform directory entry")
                .path()
        })
        .filter(|path| path.extension().is_some_and(|ext| ext == "raw"))
        .collect();
    paths.sort();
    let mut waveforms = BoxedWaveforms::new();
    for path in paths {
        let data = fs::read(&path)
            .unwrap_or_else(|error| panic!("Failed to read {}: {error}", path.display()));
        waveforms.add(BoxedWaveform::new(&data));
    }
    waveforms
}

pub fn generate_patches(root: &Path, waveform_counts: &[u8; 5], sample_counts: &[u8; 2]) {
    println!(":: Generate patches.");

    // Load a synth patch from a JSON file
    let patch_dir = root.join("patches/src");
    let patch_dir_dst = root.join("patches/bank0");
    fs::create_dir_all(&patch_dir_dst).expect("Failed to create patch output directory");
    let mut samples = BoxedSamples::new();
    for (bank, count) in sample_counts.iter().copied().enumerate() {
        let directory = super::bank_directory(&root.join("samples"), bank as u8);
        for slot in 0..count {
            let path = Path::new(&directory).join(format!("{slot:03}_sample.raw"));
            let sample = BoxedSample::new(
                fs::read(&path)
                    .unwrap_or_else(|error| panic!("Failed to read {}: {error}", path.display())),
            );
            assert!(samples.insert(bank as u8 * 100 + slot, sample));
        }
    }
    let mut waveforms = BoxedWaveforms::new();
    for (bank, count) in waveform_counts.iter().copied().enumerate() {
        let directory = super::bank_directory(&root.join("waveforms"), bank as u8);
        for slot in 0..count {
            let path = Path::new(&directory).join(format!("{slot:03}_sample.raw"));
            let data = fs::read(&path)
                .unwrap_or_else(|error| panic!("Failed to read {}: {error}", path.display()));
            assert_eq!(
                data.len(),
                1200,
                "Waveform {} must have exactly 600 samples",
                path.display()
            );
            assert!(waveforms.insert(
                bank as u16 * 100 + u16::from(slot),
                BoxedWaveform::new(&data)
            ));
        }
    }

    // Read all files from the patches directory
    let mut paths: Vec<_> = read_dir(&patch_dir)
        .unwrap_or_else(|error| panic!("Failed to read {}: {error}", patch_dir.display()))
        .map(|entry| entry.expect("Failed to read patch source entry"))
        .collect();

    // Sort directory entries by filename for consistent processing
    paths.sort_by_key(|dir| dir.file_name());

    for entry in paths {
        let path = entry.path();

        // Only process JSON files
        if let Some(extension) = path.extension() {
            if extension == "json" {
                // Read the JSON file
                let json_content = fs::read_to_string(&path).expect("Failed to read JSON file");

                // Parse JSON
                let patch: Patch = serde_json::from_str(&json_content)
                    .unwrap_or_else(|error| panic!("Invalid patch {}: {error}", path.display()));
                patch
                    .validate(&samples, &waveforms)
                    .unwrap_or_else(|error| panic!("Invalid patch {}: {error:?}", path.display()));
                // Serialize to postcard format
                let mut buf = [0u8; 512];
                let serialized =
                    postcard::to_slice(&patch, &mut buf).expect("Failed to serialize to postcard");

                // Create output filename (same name, .lwp extension, in bank0)
                let output_path = patch_dir_dst
                    .join(path.file_stem().unwrap()) // Get filename without extension
                    .with_extension("lwp"); // Add .lwp extension

                // Write to file
                let mut postcard_patch_file =
                    File::create(&output_path).expect("Failed to create output file");
                postcard_patch_file
                    .write_all(&serialized)
                    .expect("Failed to write to file");

                //println!("Converted {} to {}", path.display(), output_path.display());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use little_weirdo::synth::{
        Synth,
        data::patches::{BoxedPatch, BoxedPatches},
        patch::{PatchError, SoundSource},
    };
    use std::sync::Arc;

    #[test]
    fn bundled_sample_patches_match_postcard_and_play() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/squeaky_weirdo");
        let mut samples = BoxedSamples::new();
        for slot in 0..100u8 {
            let path = root.join(format!("samples/bank0/{slot:03}_sample.raw"));
            assert!(samples.insert(slot, BoxedSample::new(fs::read(path).unwrap())));
        }
        for slot in 0..44u8 {
            let path = root.join(format!("samples/bank1/{slot:03}_sample.raw"));
            assert!(samples.insert(100 + slot, BoxedSample::new(fs::read(path).unwrap())));
        }
        let samples = Arc::new(samples);
        let waveforms = Arc::new(load_waveforms(&root.join("waveforms/bank0")));
        let oscillator: Patch =
            serde_json::from_slice(&fs::read(root.join("patches/src/basic_test3.json")).unwrap())
                .unwrap();
        let mut tested = 0;
        for entry in read_dir(root.join("patches/src")).unwrap() {
            let path = entry.unwrap().path();
            if !path
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("zz_")
                || path.extension().is_none_or(|ext| ext != "json")
            {
                continue;
            }
            let patch: Patch = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            patch.validate(&samples, &waveforms).unwrap();
            let mut buffer = [0; 512];
            let expected = postcard::to_slice(&patch, &mut buffer).unwrap();
            let encoded = fs::read(
                root.join("patches/bank0")
                    .join(path.file_stem().unwrap())
                    .with_extension("lwp"),
            )
            .unwrap();
            assert_eq!(encoded, expected, "{}", path.display());
            let note = match patch.source {
                SoundSource::Samples(config) if config.is_drums => 36,
                SoundSource::Samples(_) => 60,
                SoundSource::Oscillators => panic!("{} is not a sample patch", path.display()),
            };
            let mut patches = BoxedPatches::new();
            patches.add(BoxedPatch::new(oscillator.clone()));
            patches.add(BoxedPatch::new(Patch::from_postcard(&encoded).unwrap()));
            let mut synth = Synth::with_samples(
                44_100,
                0,
                Arc::new(patches),
                Arc::clone(&waveforms),
                Arc::clone(&samples),
            )
            .unwrap();
            synth.load_patch(1).unwrap();
            assert!(matches!(
                synth.control().get_current_patch().source,
                SoundSource::Samples(_)
            ));
            synth.note_on(note, 127);
            assert!(
                (0..44_100).any(|_| synth.clock_and_output() != [0, 0]),
                "{} is silent",
                path.display()
            );
            synth.load_patch(0).unwrap();
            assert!(matches!(
                synth.control().get_current_patch().source,
                SoundSource::Oscillators
            ));
            tested += 1;
        }
        assert_eq!(tested, 136);
    }

    #[test]
    fn oscillator_validation_uses_generated_waveform_bank() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/squeaky_weirdo");
        let waveforms = load_waveforms(&root.join("waveforms/bank0"));
        let samples = BoxedSamples::new();
        let mut patch: Patch =
            serde_json::from_slice(&fs::read(root.join("patches/src/basic_test3.json")).unwrap())
                .unwrap();
        patch.validate(&samples, &waveforms).unwrap();

        let missing_index = u8::try_from(waveforms.len()).unwrap();
        patch.lfos[0].soundbank_index = missing_index;
        assert_eq!(
            patch.validate(&samples, &waveforms),
            Err(PatchError::UnknownWaveform(missing_index))
        );
    }
}
