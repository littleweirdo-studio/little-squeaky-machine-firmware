#!/bin/sh
set -eu

for image in \
  synth_app/target/xtensa-esp32s3-none-elf/release/synth_app \
  example_app/target/xtensa-esp32s3-none-elf/release/lsm_app_example \
  wifi_app/target/xtensa-esp32s3-none-elf/release/lsm_app_wifi \
  launcher_app/target/xtensa-esp32s3-none-elf/release/little_squeaky_machine_launcher; do
  if [ ! -r "$image" ]; then
    echo "Missing release image: $image. Build synth_app, launcher_app, example_app, and wifi_app in release mode." >&2
    exit 1
  fi
done

echo "Flashing the example apps overwrites the app2 and app3 slots."
echo "Pair the Wi-Fi app with WPS after flashing."
espflash flash --after no-reset --chip esp32s3 --partition-table synth_app/partitions.csv \
  --target-app-partition synth \
  synth_app/target/xtensa-esp32s3-none-elf/release/synth_app
espflash flash --before no-reset --after no-reset --chip esp32s3 --partition-table synth_app/partitions.csv \
  --target-app-partition app2 \
  example_app/target/xtensa-esp32s3-none-elf/release/lsm_app_example
espflash flash --before no-reset --after no-reset --chip esp32s3 --partition-table synth_app/partitions.csv \
  --target-app-partition app3 \
  wifi_app/target/xtensa-esp32s3-none-elf/release/lsm_app_wifi
espflash flash --before no-reset --monitor --chip esp32s3 --partition-table synth_app/partitions.csv \
  --target-app-partition launcher \
  launcher_app/target/xtensa-esp32s3-none-elf/release/little_squeaky_machine_launcher
