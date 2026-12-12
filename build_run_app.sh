cd firmware
cargo build --release --message-format short

probe-rs download \
  --chip esp32s3 \
  --binary-format idf \
  --idf-partition-table partitions.csv \
  --restore-unwritten \
  --reset \
  target/xtensa-esp32s3-none-elf/release/little_squeaky_machine

espflash monitor --chip esp32s3 --before usb-reset --after no-reset
