#!/bin/sh
set -eu

for image in \
  firmware/target/xtensa-esp32s3-none-elf/release/little_squeaky_machine \
  example_app/target/xtensa-esp32s3-none-elf/release/lsm_app_example \
  firmware/target/xtensa-esp32s3-none-elf/release/launcher; do
  if [ ! -r "$image" ]; then
    echo "Missing release image: $image. Build both firmware and example_app in release mode." >&2
    exit 1
  fi
done

echo "Flashing the example app overwrites the app2 slot."
espflash flash --after no-reset --chip esp32s3 --partition-table firmware/partitions.csv \
  --target-app-partition synth \
  firmware/target/xtensa-esp32s3-none-elf/release/little_squeaky_machine
espflash flash --before no-reset --after no-reset --chip esp32s3 --partition-table firmware/partitions.csv \
  --target-app-partition app2 \
  example_app/target/xtensa-esp32s3-none-elf/release/lsm_app_example
espflash flash --before no-reset --monitor --chip esp32s3 --partition-table firmware/partitions.csv \
  --target-app-partition launcher \
  firmware/target/xtensa-esp32s3-none-elf/release/launcher
