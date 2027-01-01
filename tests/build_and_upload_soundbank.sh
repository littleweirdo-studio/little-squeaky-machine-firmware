#!/bin/sh
set -eu

script="$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)/build_and_upload_soundbank.sh"
test_dir=$(mktemp -d "${TMPDIR:-/tmp}/soundbank-script-test.XXXXXXXX")
case "$test_dir" in
    "${TMPDIR:-/tmp}"/soundbank-script-test.*) ;;
    *) echo "Unexpected test directory: $test_dir" >&2; exit 1 ;;
esac
trap 'rm -rf "$test_dir"' EXIT HUP INT TERM
mkdir -p "$test_dir/bin" "$test_dir/little_weirdo_soundbank/data/first" \
    "$test_dir/little_weirdo_soundbank/data/second bank" \
    "$test_dir/little_weirdo_soundbank/data/new"
ln -s first "$test_dir/little_weirdo_soundbank/data/link"
touch "$test_dir/little_weirdo_soundbank/first.bin" \
    "$test_dir/little_weirdo_soundbank/second bank.bin"

cat > "$test_dir/bin/cargo" <<'EOF'
#!/bin/sh
printf 'cargo:%s:%s:%s\n' "$1" "$2" "$3" >> "$MOCK_LOG"
if [ "${MOCK_CARGO_FAIL:-0}" = 1 ]; then
    exit 1
fi
touch "$3.bin"
EOF
cat > "$test_dir/bin/espflash" <<'EOF'
#!/bin/sh
printf 'espflash:%s:%s:%s\n' "$1" "$2" "$3" >> "$MOCK_LOG"
EOF
chmod +x "$test_dir/bin/cargo" "$test_dir/bin/espflash"
export PATH="$test_dir/bin:$PATH"
export MOCK_LOG="$test_dir/commands"
cd "$test_dir"

printf 'bad\n3\ns\n' | "$script" > output 2>&1
grep -q 'Invalid selection: bad' output
grep -q '3) second bank' output
if grep -q ') link' output || grep -q '^cargo:' "$MOCK_LOG"; then
    echo "Unexpected symbolic link or rebuild" >&2
    exit 1
fi
grep -q '^espflash:write-bin:0x006a0000:little_weirdo_soundbank/second bank.bin$' "$MOCK_LOG"

: > "$MOCK_LOG"
"$script" --rebuild first > output 2>&1
grep -q '^cargo:run:--:first$' "$MOCK_LOG"
grep -q '^espflash:write-bin:0x006a0000:little_weirdo_soundbank/first.bin$' "$MOCK_LOG"

: > "$MOCK_LOG"
printf 'invalid\nr\n' | "$script" first > output 2>&1
grep -q 'Enter r to rebuild or s to skip' output
grep -q '^cargo:run:--:first$' "$MOCK_LOG"
grep -q '^espflash:write-bin:0x006a0000:little_weirdo_soundbank/first.bin$' "$MOCK_LOG"

: > "$MOCK_LOG"
"$script" first --skip-build > output 2>&1
if grep -q '^cargo:' "$MOCK_LOG"; then
    echo "Skip build ran cargo" >&2
    exit 1
fi
grep -q '^espflash:write-bin:0x006a0000:little_weirdo_soundbank/first.bin$' "$MOCK_LOG"

: > "$MOCK_LOG"
"$script" new > output 2>&1
grep -q '^cargo:run:--:new$' "$MOCK_LOG"
grep -q '^espflash:write-bin:0x006a0000:little_weirdo_soundbank/new.bin$' "$MOCK_LOG"

rm little_weirdo_soundbank/new.bin
: > "$MOCK_LOG"
if "$script" --skip-build new > output 2>&1; then
    echo "Missing image should not be uploaded" >&2
    exit 1
fi
grep -q 'Cannot skip build' output
test ! -s "$MOCK_LOG"

: > "$MOCK_LOG"
if MOCK_CARGO_FAIL=1 "$script" --rebuild first > output 2>&1; then
    echo "Failed build should not be uploaded" >&2
    exit 1
fi
if grep -q '^espflash:' "$MOCK_LOG"; then
    echo "Upload ran after failed build" >&2
    exit 1
fi

: > "$MOCK_LOG"
if "$script" first < /dev/null > output 2>&1; then
    echo "Missing build choice should fail" >&2
    exit 1
fi
grep -q 'No build option selected' output
test ! -s "$MOCK_LOG"

if "$script" --skip-build link > output 2>&1; then
    echo "Symbolic link should not be accepted" >&2
    exit 1
fi
if "$script" < /dev/null > output 2>&1; then
    echo "Missing selection should fail" >&2
    exit 1
fi
grep -q 'No soundbank selected' output
echo "Soundbank upload script tests passed."
