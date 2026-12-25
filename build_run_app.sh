#!/bin/sh
set -eu
cd firmware
cargo build --release --bins --message-format short
echo "Flashing the example app overwrites the app2 slot."

probe-rs download \
  --chip esp32s3 \
  --binary-format idf \
  --idf-partition-table partitions.csv \
  --idf-target-app-partition synth \
  --restore-unwritten \
  target/xtensa-esp32s3-none-elf/release/little_squeaky_machine

probe-rs download \
  --chip esp32s3 \
  --binary-format idf \
  --idf-partition-table partitions.csv \
  --idf-target-app-partition app2 \
  --restore-unwritten \
  target/xtensa-esp32s3-none-elf/release/example_app

probe-rs download \
  --chip esp32s3 \
  --binary-format idf \
  --idf-partition-table partitions.csv \
  --idf-target-app-partition launcher \
  --restore-unwritten \
  --reset \
  target/xtensa-esp32s3-none-elf/release/launcher

espflash monitor --chip esp32s3 --before usb-reset --after no-reset
