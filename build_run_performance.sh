#!/bin/sh
set -eu
if [ "${1:-}" != "--standalone" ]; then
  echo "This standalone test replaces the launcher. Pass --standalone to proceed; restore with ./build_run_app.sh." >&2
  exit 1
fi
cd firmware_performance
cargo build --release --offline
cd ..
espflash erase-region 0x0000f000 0x00002000
espflash flash --monitor --chip esp32s3 --partition-table synth_app/partitions.csv \
  --target-app-partition launcher \
  ./firmware_performance/target/xtensa-esp32s3-none-elf/release/little_squeaky_machine_performance
