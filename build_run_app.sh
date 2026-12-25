#!/bin/sh
set -eu
(cd synth_app && cargo build --release --bins --message-format short)
(cd launcher_app && cargo build --release --message-format short)
(cd example_app && cargo build --release --message-format short)
(cd wifi_app && cargo build --release --message-format short)
echo "Flashing the example apps overwrites the app2 and app3 slots."
cd synth_app

probe-rs download \
  --chip esp32s3 \
  --binary-format idf \
  --idf-partition-table partitions.csv \
  --idf-target-app-partition synth \
  --restore-unwritten \
  target/xtensa-esp32s3-none-elf/release/synth_app

probe-rs download \
  --chip esp32s3 \
  --binary-format idf \
  --idf-partition-table partitions.csv \
  --idf-target-app-partition app2 \
  --restore-unwritten \
  ../example_app/target/xtensa-esp32s3-none-elf/release/lsm_app_example

probe-rs download \
  --chip esp32s3 \
  --binary-format idf \
  --idf-partition-table partitions.csv \
  --idf-target-app-partition app3 \
  --restore-unwritten \
  ../wifi_app/target/xtensa-esp32s3-none-elf/release/lsm_app_wifi

probe-rs download \
  --chip esp32s3 \
  --binary-format idf \
  --idf-partition-table partitions.csv \
  --idf-target-app-partition launcher \
  --restore-unwritten \
  --reset \
  ../launcher_app/target/xtensa-esp32s3-none-elf/release/little_squeaky_machine_launcher

espflash monitor --chip esp32s3 --before usb-reset --after no-reset
