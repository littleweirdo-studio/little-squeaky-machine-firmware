#!/bin/sh
set -eu
echo "Installing the new layout erases all optional app slots and replaces saved patches."
./build_and_upload_soundbank.sh
./build_and_upload_launcher_and_apps.sh
