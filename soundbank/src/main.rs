use std::{fs::File, io::Write};

use std::fs::{self, read_dir};

use little_weirdo_filesystem::memory_storage::MemoryStorage;
use little_weirdo_filesystem::{BLOCK_SIZE, WeirdoFileSystem};

mod patch;
mod wav_to_raw;

use serde::Deserialize;
use serde::Serialize;

const WAVEFORM_NAMES_KEY: u32 = 600;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct SoundBank {
    pub name: String,
    pub amount_of_patches: u16,
    pub amount_of_waveforms: u16,
    pub amount_of_samples: u16,
    pub amound_of_sampler_patches: u16,
}

fn main() {
    //generating optimized files for Little Weirdo
    println!("Generate optimized data for Little Weirdo using original sources.\n");
    validate_soundfont_sample_order();
    let waveform_names = wav_to_raw::generate_waveforms("data/waveforms/src", "data/waveforms");
    wav_to_raw::generate_waveforms("data/samples/src", "data/samples");
    patch::generate_patches();

    println!("\nCreate filesystem en store generated optimized data. \n");

    let storage = MemoryStorage::new(0x200000);
    let mut filesystem: WeirdoFileSystem<MemoryStorage> =
        WeirdoFileSystem::new(storage, 0, 0x200000);
    filesystem.format();

    println!(
        "total block ({}) = {} B",
        filesystem.total_blocks(),
        filesystem.total_blocks() * BLOCK_SIZE as u32
    );

    let patches_count = store_items(
        &mut filesystem,
        "data/patches".to_string(),
        "lwp".to_string(),
        100,
    );
    let waveforms_count = store_items(
        &mut filesystem,
        "data/waveforms".to_string(),
        "raw".to_string(),
        700,
    );
    let mut waveform_names_buffer = vec![0u8; 4096];
    let waveform_names_bytes = postcard::to_slice(&waveform_names, &mut waveform_names_buffer)
        .expect("Failed to serialize waveform names");
    filesystem
        .write_key_value(WAVEFORM_NAMES_KEY, waveform_names_bytes)
        .expect("Failed to store waveform names");
    let samples_count = store_items(
        &mut filesystem,
        "data/samples".to_string(),
        "raw".to_string(),
        900,
    );

    let soundbank = SoundBank {
        name: "LttL Weirdo Soundbank V0.1".to_string(),
        amount_of_patches: patches_count,
        amount_of_waveforms: waveforms_count,
        amount_of_samples: samples_count,
        amound_of_sampler_patches: 0,
    };

    let mut buf = [0u8; 512];
    let _serialized =
        postcard::to_slice(&soundbank, &mut buf).expect("Failed to serialize to postcard");

    let _ = filesystem.write_key_value(000, &buf);

    println!(
        ":: Image blocks free ({}) = {} B, used ({}) = {} B",
        filesystem.amount_of_free_blocks(),
        filesystem.amount_of_free_blocks() * BLOCK_SIZE as u32,
        filesystem.amount_of_used_blocks(),
        filesystem.amount_of_used_blocks() * BLOCK_SIZE as u32
    );

    let mut buf = [0u8; 256];

    let _ = filesystem.read_key_value(000, &mut buf);
    let patch: SoundBank = postcard::from_bytes(&buf).unwrap();

    println!("name = {}", patch.name);

    // export to disk
    let mut data = filesystem.storage;
    let mut file =
        File::create("little_squeaky_machine_data_image.bin").expect("Unable to create file");
    file.write_all(data.dump()).expect("Unable to write data");
}

fn validate_soundfont_sample_order() {
    let mut files: Vec<_> = read_dir("data/samples/src")
        .expect("Failed to read sample sources")
        .map(|entry| {
            entry
                .expect("Failed to read sample source entry")
                .file_name()
        })
        .collect();
    files.sort();
    for index in 16..37 {
        let expected = format!("96_sf_{index:03}.wav");
        assert_eq!(
            files.get(index).and_then(|name| name.to_str()),
            Some(expected.as_str()),
            "SoundFont sample {index} is missing or out of order"
        );
    }
}

fn store_items(
    filesystem: &mut WeirdoFileSystem<MemoryStorage>,
    path: String,
    extension: String,
    key: u16,
) -> u16 {
    // Read directory entries and collect them into a vector
    let mut paths: Vec<_> = read_dir(path).unwrap().filter_map(Result::ok).collect();

    // Sort directory entries by filename for consistent processing
    paths.sort_by_key(|dir| dir.file_name());

    let mut key: u16 = key;
    println!("");
    let mut amount_of_keys: u16 = 0;
    for entry in paths {
        let path = entry.path();
        if path.is_file() {
            // Check if the file has the desired extension
            if let Some(file_extension) = path.extension() {
                if file_extension.to_str().unwrap() == extension {
                    print!(
                        ":: File {:?} stored with key {:?}",
                        path.file_name().unwrap(),
                        key
                    );

                    let buffer = fs::read(&path).unwrap_or_else(|error| {
                        panic!("Failed to read {}: {error}", path.display())
                    });
                    println!(", file size = {:?}", buffer.len());
                    filesystem
                        .write_key_value(key as u32, &buffer)
                        .expect("Failed to store soundbank item");
                    key = key + 1;
                    amount_of_keys += 1;
                }
            }
        }
    }
    amount_of_keys
}

#[cfg(test)]
mod tests {
    use super::*;
    use little_weirdo::synth::patch::{Patch, SoundSource};

    #[test]
    fn patch_bank_preserves_existing_programs_and_includes_sample_patches() {
        let mut filesystem = WeirdoFileSystem::new(MemoryStorage::new(0x20_0000), 0, 0x20_0000);
        filesystem.format();
        let path = format!("{}/data/patches", env!("CARGO_MANIFEST_DIR"));
        let count = store_items(&mut filesystem, path.clone(), "lwp".to_string(), 100);
        assert_eq!(count, 38);
        let mut files: Vec<_> = read_dir(&path)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "lwp"))
            .collect();
        files.sort();
        for index in 0..count {
            let mut buffer = [0; 512];
            let len = filesystem
                .read_key_value(100 + u32::from(index), &mut buffer)
                .unwrap();
            let patch = Patch::from_postcard(&buffer[..len as usize]).unwrap();
            let source = fs::read(
                std::path::Path::new(&path)
                    .join("src")
                    .join(files[usize::from(index)].file_stem().unwrap())
                    .with_extension("json"),
            )
            .unwrap();
            let original: Patch = serde_json::from_slice(&source).unwrap();
            let mut expected = [0; 512];
            assert_eq!(
                &buffer[..len as usize],
                postcard::to_slice(&original, &mut expected).unwrap()
            );
            if index == 8 {
                assert_eq!(patch.name, "thunder");
            }
            if index == 16 {
                assert_eq!(patch.name, "sampler_piano_c4");
            }
            if index >= 17 {
                let expected_names = [
                    "sf_acoustic_bass",
                    "sf_electric_piano",
                    "sf_flute",
                    "sf_grand_piano",
                    "sf_nylon_guitar",
                    "sf_strings",
                    "sf_trumpet",
                    "sf_vibraphone",
                    "sf_alto_sax",
                    "sf_cello",
                    "sf_church_organ",
                    "sf_marimba",
                    "sf_warm_pad",
                    "sf_bagpipe",
                    "sf_banjo",
                    "sf_fiddle",
                    "sf_kalimba",
                    "sf_koto",
                    "sf_shamisen",
                    "sf_shanai",
                    "sf_sitar",
                ];
                assert_eq!(patch.name, expected_names[usize::from(index - 17)]);
            }
            if index >= 30 {
                let expected_sample_ids = [34, 30, 35, 33, 32, 31, 36, 29];
                match patch.source {
                    SoundSource::Samples(config) => {
                        assert_eq!(
                            config.sample_id,
                            expected_sample_ids[usize::from(index - 30)]
                        );
                    }
                    _ => panic!("{} is not a sample patch", patch.name),
                }
            }
            if index >= 9 {
                assert!(matches!(patch.source, SoundSource::Samples(_)));
            } else {
                assert!(matches!(patch.source, SoundSource::Oscillators));
            }
        }
    }

    #[test]
    fn soundfont_samples_remain_readable_in_full_soundbank() {
        let mut filesystem = WeirdoFileSystem::new(MemoryStorage::new(0x20_0000), 0, 0x20_0000);
        filesystem.format();
        let root = env!("CARGO_MANIFEST_DIR");
        store_items(
            &mut filesystem,
            format!("{root}/data/patches"),
            "lwp".into(),
            100,
        );
        store_items(
            &mut filesystem,
            format!("{root}/data/waveforms"),
            "raw".into(),
            700,
        );
        assert_eq!(
            store_items(
                &mut filesystem,
                format!("{root}/data/samples"),
                "raw".into(),
                900
            ),
            37
        );
        assert!(filesystem.amount_of_used_blocks() > 0x10_0000 / u32::from(BLOCK_SIZE));
        assert!(filesystem.amount_of_free_blocks() > 0);
        let mut filesystem = WeirdoFileSystem::new(filesystem.storage, 0, 0x20_0000);
        for index in 16..37 {
            let expected = fs::read(format!("{root}/data/samples/{index:03}_sample.raw")).unwrap();
            let mut actual = vec![0; expected.len()];
            let len = filesystem.read_key_value(900 + index, &mut actual).unwrap();
            assert_eq!(len as usize, expected.len());
            assert_eq!(actual, expected, "sample {index}");
        }
    }
}
