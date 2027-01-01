#!/bin/sh
# Converts the release ELF files to .bin images for upload through the Wi-Fi app.
# The launcher is left out: the uploader can only write app1 through app6.
set -eu
cd "$(dirname "$0")"

output_dir=wifi_images
apps="little_weirdo_app:app1
example_app:app2
wifi_app:app3
little_weirdo_performance_app:app4"

elf_path() {
  echo "$1/target/xtensa-esp32s3-none-elf/release/$1"
}

# Check every input first, so a missing build does not leave a partial set.
for entry in $apps; do
  elf=$(elf_path "${entry%:*}")
  if [ ! -r "$elf" ]; then
    echo "Missing release image: $elf. Build the applications in release mode." >&2
    exit 1
  fi
done

mkdir -p "$output_dir"

for entry in $apps; do
  app=${entry%:*}
  slot=${entry#*:}
  echo "Converting $app (size checked against $slot)"
  espflash save-image --chip esp32s3 --flash-size 16mb \
    --partition-table launcher_app/partitions.csv \
    --target-app-partition "$slot" \
    "$(elf_path "$app")" "$output_dir/$app.bin"
done

echo "Images written to $output_dir/"
