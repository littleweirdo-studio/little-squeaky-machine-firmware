#!/bin/sh
set -eu
echo "WARNING: uploading the soundbank overwrites device-saved patches."
cd soundbank
cargo run
cd ..
espflash write-bin 0x006a0000 soundbank/little_squeaky_machine_data_image.bin
