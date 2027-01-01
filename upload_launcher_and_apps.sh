#!/bin/sh
set -eu

for image in \
  little_weirdo_app/target/xtensa-esp32s3-none-elf/release/little_weirdo_app \
  example_app/target/xtensa-esp32s3-none-elf/release/example_app \
  wifi_app/target/xtensa-esp32s3-none-elf/release/wifi_app \
  little_weirdo_performance_app/target/xtensa-esp32s3-none-elf/release/little_weirdo_performance_app \
  launcher_app/target/xtensa-esp32s3-none-elf/release/launcher_app; do
  if [ ! -r "$image" ]; then
    echo "Missing release image: $image. Build all five applications in release mode." >&2
    exit 1
  fi
done

echo "Flashing overwrites the app1 through app4 slots."
cd launcher_app

echo "Flash LittleWeirdo App @ app1"
probe-rs download \
  --chip esp32s3 \
  --binary-format idf \
  --idf-partition-table partitions.csv \
  --idf-target-app-partition app1 \
  --restore-unwritten \
  ../little_weirdo_app/target/xtensa-esp32s3-none-elf/release/little_weirdo_app

echo "Flash Example App @ app2"
probe-rs download \
  --chip esp32s3 \
  --binary-format idf \
  --idf-partition-table partitions.csv \
  --idf-target-app-partition app2 \
  --restore-unwritten \
  ../example_app/target/xtensa-esp32s3-none-elf/release/example_app

echo "Flash WIFI (OTA updater) App @ app3"
probe-rs download \
  --chip esp32s3 \
  --binary-format idf \
  --idf-partition-table partitions.csv \
  --idf-target-app-partition app3 \
  --restore-unwritten \
  ../wifi_app/target/xtensa-esp32s3-none-elf/release/wifi_app

echo "Flash Performance App @ app4"
probe-rs download \
  --chip esp32s3 \
  --binary-format idf \
  --idf-partition-table partitions.csv \
  --idf-target-app-partition app4 \
  --restore-unwritten \
  ../little_weirdo_performance_app/target/xtensa-esp32s3-none-elf/release/little_weirdo_performance_app

echo "Flash Launcher App @ launcher"
probe-rs download \
  --chip esp32s3 \
  --binary-format idf \
  --idf-partition-table partitions.csv \
  --idf-target-app-partition launcher \
  --restore-unwritten \
  --reset \
  target/xtensa-esp32s3-none-elf/release/launcher_app

espflash monitor --chip esp32s3 --before usb-reset --after no-reset
