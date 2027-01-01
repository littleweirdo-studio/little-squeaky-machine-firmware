use std::{
    fs::File,
    io::Write,
    path::{Path, PathBuf},
};

use std::fs::{self, read_dir};

use little_weirdo_filesystem::memory_storage::MemoryStorage;
use little_weirdo_filesystem::{BLOCK_SIZE, WeirdoFileSystem};

mod patch;
mod wav_to_raw;

use soundbank::layout::{
    SAMPLE_BANKS, SOUNDBANK_FORMAT_VERSION, SOUNDBANK_SETTINGS_KEY, SOUNDBANK_SIZE, SoundBank,
    WAVEFORM_BANKS, WAVEFORM_NAMES_KEY, sample_key, waveform_key,
};

fn main() {
    let data = Path::new("data");
    let mut args = std::env::args_os().skip(1);
    let selected = args.next();
    if args.next().is_some() {
        eprintln!("Usage: soundbank [soundbank-directory-name]");
        std::process::exit(2);
    }
    let directories = match selected_soundbanks(data, selected.as_deref()) {
        Ok(directories) => directories,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    for directory in directories {
        let name = directory
            .file_name()
            .and_then(|name| name.to_str())
            .expect("Soundbank directory name must be valid UTF-8");
        assert_ne!(
            name, "little_squeaky_machine_data_image",
            "Soundbank name conflicts with the existing image"
        );
        if name == "squeaky_weirdo" {
            validate_soundfont_sample_order(&directory.join("samples/src/bank0"));
        }
        let output = PathBuf::from(format!("{name}.bin"));
        generate_soundbank(&directory, name, &output);
        if name == "squeaky_weirdo" {
            fs::copy(&output, "little_squeaky_machine_data_image.bin")
                .expect("Failed to write legacy soundbank image");
        }
    }
}

fn selected_soundbanks(
    data: &Path,
    name: Option<&std::ffi::OsStr>,
) -> Result<Vec<PathBuf>, String> {
    let directories = soundbank_directories(data);
    match name {
        None => Ok(directories),
        Some(name) => {
            let directory = directories
                .into_iter()
                .find(|path| path.file_name() == Some(name))
                .ok_or_else(|| {
                    format!("Soundbank directory not found: {}", name.to_string_lossy())
                })?;
            Ok(vec![directory])
        }
    }
}

fn soundbank_directories(data: &Path) -> Vec<PathBuf> {
    let mut directories = Vec::new();
    for entry in
        read_dir(data).unwrap_or_else(|error| panic!("Failed to read {}: {error}", data.display()))
    {
        let entry = entry.expect("Failed to read data directory entry");
        if entry
            .file_type()
            .expect("Failed to read data entry type")
            .is_dir()
        {
            directories.push(entry.path());
        }
    }
    directories.sort();
    directories
}

fn generate_soundbank(root: &Path, name: &str, output: &Path) {
    println!("Generate soundbank {name} from {}.", root.display());
    for required in ["patches/src", "waveforms/src", "samples/src"] {
        assert!(
            root.join(required).is_dir(),
            "Missing required directory {}",
            root.join(required).display()
        );
    }
    let mut waveform_counts = [0; WAVEFORM_BANKS as usize];
    let mut sample_counts = [0; SAMPLE_BANKS as usize];
    let mut waveform_names = vec![String::new(); WAVEFORM_BANKS as usize * 100];
    for bank in 0..WAVEFORM_BANKS {
        let source = root.join(format!("waveforms/src/bank{bank}"));
        let destination = bank_directory(&root.join("waveforms"), bank);
        fs::create_dir_all(&destination).expect("Failed to create waveform output directory");
        let names = if source
            .try_exists()
            .expect("Failed to inspect waveform source")
        {
            wav_to_raw::generate_waveforms(&source, &destination)
        } else {
            Vec::new()
        };
        waveform_counts[bank as usize] = names.len() as u8;
        for (slot, name) in names.into_iter().enumerate() {
            waveform_names[bank as usize * 100 + slot] = name;
        }
    }
    for bank in 0..SAMPLE_BANKS {
        let source = root.join(format!("samples/src/bank{bank}"));
        let destination = bank_directory(&root.join("samples"), bank);
        fs::create_dir_all(&destination).expect("Failed to create sample output directory");
        if source
            .try_exists()
            .expect("Failed to inspect sample source")
        {
            sample_counts[bank as usize] =
                wav_to_raw::generate_waveforms(&source, &destination).len() as u8;
        }
    }
    patch::generate_patches(root, &waveform_counts, &sample_counts);

    println!("\nCreate filesystem en store generated optimized data. \n");

    let storage = MemoryStorage::new(SOUNDBANK_SIZE as usize);
    let mut filesystem = WeirdoFileSystem::new(storage, 0, SOUNDBANK_SIZE)
        .expect("SOUNDBANK_SIZE must be a valid filesystem size");
    filesystem.format().expect("Failed to format filesystem");

    println!(
        "total block ({}) = {} B",
        filesystem.total_blocks(),
        filesystem.total_blocks() * BLOCK_SIZE as u32
    );

    let patches_count = store_items(&mut filesystem, &root.join("patches/bank0"), "lwp", 0);
    assert!(patches_count <= 200, "More than 200 patches");
    for (bank, count) in waveform_counts.iter().copied().enumerate() {
        store_generated_bank(
            &mut filesystem,
            &bank_directory(&root.join("waveforms"), bank as u8),
            count,
            |slot| waveform_key(bank as u8, slot).expect("valid waveform bank and slot"),
        );
    }
    let mut waveform_names_buffer = vec![
        0u8;
        10 + waveform_names
            .iter()
            .map(|name| name.len() + 5)
            .sum::<usize>()
    ];
    let waveform_names_bytes = postcard::to_slice(&waveform_names, &mut waveform_names_buffer)
        .expect("Failed to serialize waveform names");
    store_value(&mut filesystem, WAVEFORM_NAMES_KEY, waveform_names_bytes);
    for (bank, count) in sample_counts.iter().copied().enumerate() {
        store_generated_bank(
            &mut filesystem,
            &bank_directory(&root.join("samples"), bank as u8),
            count,
            |slot| sample_key(bank as u8, slot).expect("valid sample bank and slot"),
        );
    }

    let soundbank = SoundBank {
        version: SOUNDBANK_FORMAT_VERSION,
        name: name.to_string(),
        amount_of_patches: patches_count,
        amount_of_waveforms: waveform_counts.iter().map(|&count| u16::from(count)).sum(),
        amount_of_samples: sample_counts.iter().map(|&count| u16::from(count)).sum(),
        amound_of_sampler_patches: 0,
        waveform_counts,
        sample_counts,
    };

    let mut buf = [0u8; 256];
    let serialized =
        postcard::to_slice(&soundbank, &mut buf).expect("Failed to serialize to postcard");
    store_value(&mut filesystem, SOUNDBANK_SETTINGS_KEY, serialized);

    println!(
        ":: Image blocks free ({}) = {} B, used ({}) = {} B",
        filesystem.amount_of_free_blocks(),
        filesystem.amount_of_free_blocks() * BLOCK_SIZE as u32,
        filesystem.amount_of_used_blocks(),
        filesystem.amount_of_used_blocks() * BLOCK_SIZE as u32
    );

    let mut buf = [0u8; 256];

    let len = filesystem
        .read_key_value(SOUNDBANK_SETTINGS_KEY, &mut buf)
        .expect("Failed to read soundbank metadata");
    let patch: SoundBank =
        postcard::from_bytes(&buf[..len as usize]).expect("Invalid soundbank metadata");

    println!("name = {}", patch.name);

    // export to disk
    let data = filesystem.storage;
    let mut file = File::create(output)
        .unwrap_or_else(|error| panic!("Unable to create {}: {error}", output.display()));
    file.write_all(data.dump()).expect("Unable to write data");
    println!("Wrote {}", output.display());
}

fn validate_soundfont_sample_order(source: &Path) {
    let mut files: Vec<_> = read_dir(source)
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

fn bank_directory(root: &Path, bank: u8) -> PathBuf {
    root.join(format!("bank{bank}"))
}

fn store_value(filesystem: &mut WeirdoFileSystem<MemoryStorage>, key: u32, data: &[u8]) {
    assert!(!data.is_empty(), "Cannot store empty value at key {key}");
    assert_eq!(
        filesystem.size_of_key_value(key).expect("Invalid key"),
        0,
        "Duplicate key {key}"
    );
    filesystem
        .write_key_value(key, data)
        .expect("Failed to store soundbank item");
}

fn store_generated_bank(
    filesystem: &mut WeirdoFileSystem<MemoryStorage>,
    directory: &Path,
    count: u8,
    key_for_slot: impl Fn(u8) -> u32,
) {
    for slot in 0..count {
        let path = directory.join(format!("{slot:03}_sample.raw"));
        let data = fs::read(&path)
            .unwrap_or_else(|error| panic!("Failed to read {}: {error}", path.display()));
        store_value(filesystem, key_for_slot(slot), &data);
    }
}

fn store_items(
    filesystem: &mut WeirdoFileSystem<MemoryStorage>,
    path: &Path,
    extension: &str,
    key: u16,
) -> u16 {
    // Read directory entries and collect them into a vector
    let mut paths: Vec<_> = read_dir(&path)
        .expect("Failed to read soundbank directory")
        .map(|entry| entry.expect("Failed to read soundbank entry"))
        .filter(|entry| {
            let file = entry.path();
            if file.extension().is_none_or(|ext| ext != extension) {
                return false;
            }
            extension != "lwp"
                || path
                    .parent()
                    .expect("Patch bank directory must have a parent")
                    .join("src")
                    .join(file.file_stem().expect("patch file stem"))
                    .with_extension("json")
                    .is_file()
        })
        .collect();

    // Sort directory entries by filename for consistent processing
    paths.sort_by_key(|dir| dir.file_name());
    let item_count = paths.len();
    if extension == "lwp" {
        assert!(
            usize::from(key) + item_count <= 200,
            "More than 200 patch slots"
        );
    }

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
                    store_value(filesystem, key as u32, &buffer);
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
    fn named_soundbanks_produce_independent_images() {
        struct Fixture(PathBuf);
        impl Drop for Fixture {
            fn drop(&mut self) {
                fs::remove_dir_all(&self.0).expect("Failed to remove soundbank test fixture");
            }
        }

        let fixture = Fixture(std::env::temp_dir().join(format!(
            "soundbank-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        )));
        let data = fixture.0.join("data");
        for (name, value) in [("soundbank_x", 123i16), ("soundbank_y", 456i16)] {
            let root = data.join(name);
            for directory in [
                "patches/src",
                "waveforms/src/bank0",
                "waveforms/src/bank1",
                "samples/src/bank0",
                "samples/src/bank1",
            ] {
                fs::create_dir_all(root.join(directory)).unwrap();
            }
            fs::copy(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("data/squeaky_weirdo/patches/src/basic_test.json"),
                root.join("patches/src/basic_test.json"),
            )
            .unwrap();
            fs::create_dir_all(root.join("patches/bank0")).unwrap();
            fs::write(root.join("patches/bank0/stale.lwp"), b"stale").unwrap();
            fs::write(root.join("patches/legacy.lwp"), b"legacy").unwrap();
            for (kind, bank, sample) in [
                ("waveforms", 0, value),
                ("waveforms", 1, value + 1),
                ("samples", 0, value),
                ("samples", 1, value + 1),
            ] {
                let mut writer = hound::WavWriter::create(
                    root.join(format!("{kind}/src/bank{bank}/{name}.wav")),
                    hound::WavSpec {
                        channels: 1,
                        sample_rate: 44_100,
                        bits_per_sample: 16,
                        sample_format: hound::SampleFormat::Int,
                    },
                )
                .unwrap();
                for _ in 0..600 {
                    writer.write_sample(sample).unwrap();
                }
                writer.finalize().unwrap();
            }
        }

        let directories = soundbank_directories(&data);
        assert_eq!(
            directories,
            vec![data.join("soundbank_x"), data.join("soundbank_y")]
        );
        assert_eq!(
            selected_soundbanks(&data, Some(std::ffi::OsStr::new("soundbank_y"))).unwrap(),
            vec![data.join("soundbank_y")]
        );
        assert!(selected_soundbanks(&data, Some(std::ffi::OsStr::new("../soundbank_x"))).is_err());
        assert!(selected_soundbanks(&data, Some(std::ffi::OsStr::new("missing"))).is_err());
        for (directory, value) in directories.iter().zip([123i16, 456i16]) {
            let name = directory.file_name().unwrap().to_str().unwrap();
            let output = fixture.0.join(format!("{name}.bin"));
            generate_soundbank(directory, name, &output);

            assert!(directory.join("patches/bank0/basic_test.lwp").is_file());
            assert!(directory.join("waveforms/bank0/000_sample.raw").is_file());
            assert!(directory.join("samples/bank0/000_sample.raw").is_file());
            assert!(directory.join("waveforms/bank1/000_sample.raw").is_file());
            assert!(directory.join("samples/bank1/000_sample.raw").is_file());
            assert!(!directory.join("patches/basic_test.lwp").exists());
            assert!(!directory.join("waveforms/000_sample.raw").exists());
            assert!(!directory.join("samples/000_sample.raw").exists());

            let image = fs::read(output).unwrap();
            assert_eq!(image.len(), SOUNDBANK_SIZE as usize);
            let mut storage = MemoryStorage::new(image.len());
            storage.load(&image).unwrap();
            let mut filesystem = WeirdoFileSystem::new(storage, 0, SOUNDBANK_SIZE).unwrap();
            let mut buffer = [0; 1200];
            let len = filesystem
                .read_key_value(SOUNDBANK_SETTINGS_KEY, &mut buffer)
                .unwrap();
            let metadata: SoundBank = postcard::from_bytes(&buffer[..len as usize]).unwrap();
            assert_eq!(metadata.name, name);
            assert_eq!(
                (
                    metadata.amount_of_patches,
                    metadata.amount_of_waveforms,
                    metadata.amount_of_samples
                ),
                (1, 2, 2)
            );
            for key in [waveform_key(0, 0).unwrap(), sample_key(0, 0).unwrap()] {
                assert_eq!(filesystem.read_key_value(key, &mut buffer).unwrap(), 1200);
                assert_eq!(&buffer[..2], &value.to_le_bytes());
            }
            for key in [waveform_key(1, 0).unwrap(), sample_key(1, 0).unwrap()] {
                assert_eq!(filesystem.read_key_value(key, &mut buffer).unwrap(), 1200);
                assert_eq!(&buffer[..2], &(value + 1).to_le_bytes());
            }
            let len = filesystem.read_key_value(0, &mut buffer).unwrap();
            let patch = Patch::from_postcard(&buffer[..len as usize]).unwrap();
            let source: Patch = serde_json::from_slice(
                &fs::read(directory.join("patches/src/basic_test.json")).unwrap(),
            )
            .unwrap();
            let mut expected = [0; 512];
            assert_eq!(
                &buffer[..len as usize],
                postcard::to_slice(&source, &mut expected).unwrap()
            );
            assert_eq!(patch.name, source.name);
            let len = filesystem
                .read_key_value(WAVEFORM_NAMES_KEY, &mut buffer)
                .unwrap();
            let names: Vec<String> = postcard::from_bytes(&buffer[..len as usize]).unwrap();
            assert_eq!(names[0], name);
        }
    }

    #[test]
    fn full_waveform_range_and_long_names_round_trip_in_image() {
        let mut filesystem = WeirdoFileSystem::new(
            MemoryStorage::new(SOUNDBANK_SIZE as usize),
            0,
            SOUNDBANK_SIZE,
        )
        .unwrap();
        filesystem.format().unwrap();
        let mut expected = [0u8; 1200];
        for bank in 0..5 {
            for slot in 0..100 {
                expected[0] = bank;
                expected[1] = slot;
                store_value(
                    &mut filesystem,
                    waveform_key(bank, slot).unwrap(),
                    &expected,
                );
            }
        }
        store_value(&mut filesystem, sample_key(1, 99).unwrap(), &[1, 2]);
        let names = vec!["long waveform name".to_string(); 500];
        let mut buffer = vec![0; 20_000];
        let encoded = postcard::to_slice(&names, &mut buffer).unwrap();
        assert!(encoded.len() > 4096);
        store_value(&mut filesystem, WAVEFORM_NAMES_KEY, encoded);
        for (bank, slot) in [(0, 99), (1, 0), (4, 99)] {
            let mut waveform = [0; 1200];
            assert_eq!(
                filesystem
                    .read_key_value(waveform_key(bank, slot).unwrap(), &mut waveform)
                    .unwrap(),
                1200
            );
            assert_eq!(&waveform[..2], &[bank, slot]);
        }
        let mut readback = vec![0; encoded.len()];
        let len = filesystem
            .read_key_value(WAVEFORM_NAMES_KEY, &mut readback)
            .unwrap() as usize;
        assert_eq!(
            postcard::from_bytes::<Vec<String>>(&readback[..len]).unwrap(),
            names
        );
    }

    #[test]
    fn patch_bank_preserves_existing_programs_and_includes_sample_patches() {
        let mut filesystem = WeirdoFileSystem::new(
            MemoryStorage::new(SOUNDBANK_SIZE as usize),
            0,
            SOUNDBANK_SIZE,
        )
        .unwrap();
        filesystem.format().unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/squeaky_weirdo/patches");
        let path = root.join("bank0");
        let count = store_items(&mut filesystem, &path, "lwp", 0);
        assert_eq!(count, 145);
        let mut files: Vec<_> = read_dir(&path)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "lwp"))
            .collect();
        files.sort();
        for index in 0..count {
            let mut buffer = [0; 512];
            let len = filesystem
                .read_key_value(u32::from(index), &mut buffer)
                .unwrap();
            let patch = Patch::from_postcard(&buffer[..len as usize]).unwrap();
            let source = fs::read(
                root.join("src")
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
            if (17..38).contains(&index) {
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
            if (30..38).contains(&index) {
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
            if index >= 38 {
                assert!(patch.name.starts_with("sf_"));
                match patch.source {
                    SoundSource::Samples(config) => {
                        assert_eq!(config.sample_id, u8::try_from(index - 1).unwrap());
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
        let mut filesystem = WeirdoFileSystem::new(
            MemoryStorage::new(SOUNDBANK_SIZE as usize),
            0,
            SOUNDBANK_SIZE,
        )
        .unwrap();
        filesystem.format().unwrap();
        let root = env!("CARGO_MANIFEST_DIR");
        store_items(
            &mut filesystem,
            &PathBuf::from(format!("{root}/data/squeaky_weirdo/patches/bank0")),
            "lwp",
            0,
        );
        store_items(
            &mut filesystem,
            &PathBuf::from(format!("{root}/data/squeaky_weirdo/waveforms/bank0")),
            "raw",
            200,
        );
        assert_eq!(
            store_items(
                &mut filesystem,
                &PathBuf::from(format!("{root}/data/squeaky_weirdo/samples/bank0")),
                "raw",
                700
            ),
            100
        );
        assert_eq!(
            store_items(
                &mut filesystem,
                &PathBuf::from(format!("{root}/data/squeaky_weirdo/samples/bank1")),
                "raw",
                800
            ),
            44
        );
        assert!(filesystem.amount_of_used_blocks() * u32::from(BLOCK_SIZE) > 0x0040_0000);
        assert!(filesystem.amount_of_free_blocks() > 0);
        let mut filesystem =
            WeirdoFileSystem::new(filesystem.storage, 0, SOUNDBANK_SIZE).unwrap();
        for index in 16..100 {
            let expected = fs::read(format!(
                "{root}/data/squeaky_weirdo/samples/bank0/{index:03}_sample.raw"
            ))
            .unwrap();
            let mut actual = vec![0; expected.len()];
            let len = filesystem.read_key_value(700 + index, &mut actual).unwrap();
            assert_eq!(len as usize, expected.len());
            assert_eq!(actual, expected, "sample {index}");
        }
        for slot in 0..44 {
            let expected = fs::read(format!(
                "{root}/data/squeaky_weirdo/samples/bank1/{slot:03}_sample.raw"
            ))
            .unwrap();
            let mut actual = vec![0; expected.len()];
            let len = filesystem.read_key_value(800 + slot, &mut actual).unwrap();
            assert_eq!(len as usize, expected.len());
            assert_eq!(actual, expected, "bank 1 sample {slot}");
        }
    }
}
