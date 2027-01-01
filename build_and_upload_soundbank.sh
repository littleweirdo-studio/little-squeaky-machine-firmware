#!/bin/sh
set -eu
echo "WARNING: uploading the soundbank overwrites device-saved patches."
bank=
build_choice=
for arg in "$@"; do
    case "$arg" in
        '')
            echo "Invalid soundbank directory name: empty name" >&2
            exit 1
            ;;
        --rebuild|--skip-build)
            if [ -n "$build_choice" ]; then
                echo "Choose only one of --rebuild and --skip-build." >&2
                exit 1
            fi
            build_choice=$arg
            ;;
        -*)
            echo "Unknown option: $arg" >&2
            exit 1
            ;;
        *)
            if [ -n "$bank" ]; then
                echo "Usage: $0 [--rebuild|--skip-build] [soundbank-directory-name]" >&2
                exit 1
            fi
            bank=$arg
            ;;
    esac
done

if [ -z "$bank" ]; then
    count=0
    echo "Available soundbanks:"
    for directory in little_weirdo_soundbank/data/*; do
        if [ ! -d "$directory" ] || [ -L "$directory" ]; then
            continue
        fi
        name=${directory##*/}
        if [ "$name" = "little_squeaky_machine_data_image" ]; then
            continue
        fi
        count=$((count + 1))
        printf '  %s) %s\n' "$count" "$name"
    done
    if [ "$count" -eq 0 ]; then
        echo "No soundbank directories found in little_weirdo_soundbank/data." >&2
        exit 1
    fi
    while [ -z "$bank" ]; do
        printf 'Select a soundbank [1-%s]: ' "$count"
        if ! IFS= read -r selection; then
            echo "No soundbank selected." >&2
            exit 1
        fi
        index=0
        for directory in little_weirdo_soundbank/data/*; do
            if [ ! -d "$directory" ] || [ -L "$directory" ]; then
                continue
            fi
            name=${directory##*/}
            if [ "$name" = "little_squeaky_machine_data_image" ]; then
                continue
            fi
            index=$((index + 1))
            if [ "$selection" = "$index" ]; then
                bank=$name
                break
            fi
        done
        if [ -z "$bank" ]; then
            echo "Invalid selection: $selection" >&2
        fi
    done
fi

case "$bank" in
    ''|.|..|*/*|little_squeaky_machine_data_image)
        echo "Invalid soundbank directory name: $bank" >&2
        exit 1
        ;;
esac
if [ ! -d "little_weirdo_soundbank/data/$bank" ] || [ -L "little_weirdo_soundbank/data/$bank" ]; then
    echo "Soundbank directory does not exist or is a symbolic link: little_weirdo_soundbank/data/$bank" >&2
    exit 1
fi
image="little_weirdo_soundbank/$bank.bin"
if [ -z "$build_choice" ]; then
    if [ -f "$image" ]; then
        while :; do
            printf 'Image %s exists. Rebuild or skip build? [r/s]: ' "$image"
            if ! IFS= read -r answer; then
                echo "No build option selected." >&2
                exit 1
            fi
            case "$answer" in
                r|R|rebuild|Rebuild) build_choice=--rebuild; break ;;
                s|S|skip|Skip) build_choice=--skip-build; break ;;
                *) echo "Enter r to rebuild or s to skip the build." >&2 ;;
            esac
        done
    else
        build_choice=--rebuild
    fi
fi

if [ "$build_choice" = "--rebuild" ]; then
    (cd little_weirdo_soundbank && cargo run -- "$bank")
elif [ ! -f "$image" ]; then
    echo "Cannot skip build: image does not exist: $image" >&2
    exit 1
fi
if [ ! -f "$image" ] || [ ! -r "$image" ]; then
    echo "Soundbank image is missing or unreadable: $image" >&2
    exit 1
fi
espflash write-bin 0x006a0000 "$image"
