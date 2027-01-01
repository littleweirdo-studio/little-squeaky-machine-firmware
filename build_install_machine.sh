#!/bin/sh
set -eu
echo "Installing the new layout erases all optional app slots and replaces saved patches."
./build_and_upload_soundbank.sh
espflash erase-region 0x001a0000 0x00500000
espflash erase-region 0x0000f000 0x00002000
./build_and_upload_launcher_and_apps.sh
