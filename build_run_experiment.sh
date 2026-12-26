#!/bin/sh
set -eu
if [ "${1:-}" != "--standalone" ]; then
  echo "The experiment replaces the launcher and partition table. Pass --standalone to proceed; reinstall afterward." >&2
  exit 1
fi
cd experiment_app
cargo build --release --offline
cd ..
espflash flash --monitor  ./experiment_app/target/xtensa-esp32s3-none-elf/release/experiment
