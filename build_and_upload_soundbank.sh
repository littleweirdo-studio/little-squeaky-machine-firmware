#!/bin/sh
set -eu
echo "WARNING: uploading the soundbank overwrites device-saved patches."
if [ "$#" -gt 1 ]; then
    echo "Usage: $0 [soundbank-directory-name]" >&2
    exit 1
fi
bank=squeaky_weirdo
if [ "$#" -eq 1 ]; then
    case "$1" in
        ''|.|..|*/*|little_squeaky_machine_data_image)
            echo "Invalid soundbank directory name: $1" >&2
            exit 1
            ;;
    esac
    bank=$1
fi
if [ ! -d "soundbank/data/$bank" ] || [ -L "soundbank/data/$bank" ]; then
    echo "Soundbank directory does not exist or is a symbolic link: soundbank/data/$bank" >&2
    exit 1
fi
image="$bank.bin"
cd soundbank
cargo run
cd ..
espflash write-bin 0x006a0000 "soundbank/$image"
