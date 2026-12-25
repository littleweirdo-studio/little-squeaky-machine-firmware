#!/bin/sh
set -eu

for image in little_squeaky_machine example_app launcher; do
  if [ ! -r "firmware/target/xtensa-esp32s3-none-elf/release/$image" ]; then
    echo "Missing release image: $image. Build with 'cd firmware && cargo build --release --bins'." >&2
    exit 1
  fi
done

echo "Flashing the example app overwrites the app2 slot."
espflash flash --after no-reset --chip esp32s3 --partition-table firmware/partitions.csv \
  --target-app-partition synth \
  firmware/target/xtensa-esp32s3-none-elf/release/little_squeaky_machine
espflash flash --before no-reset --after no-reset --chip esp32s3 --partition-table firmware/partitions.csv \
  --target-app-partition app2 \
  firmware/target/xtensa-esp32s3-none-elf/release/example_app
espflash flash --before no-reset --monitor --chip esp32s3 --partition-table firmware/partitions.csv \
  --target-app-partition launcher \
  firmware/target/xtensa-esp32s3-none-elf/release/launcher
