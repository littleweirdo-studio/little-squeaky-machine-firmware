#!/bin/sh
set -eu
echo "Installing the new layout erases both optional app slots and replaces saved patches."
./build_and_upload_soundbank.sh
espflash erase-region 0x002a0000 0x00400000
espflash erase-region 0x0000f000 0x00002000
./build_run_app.sh
