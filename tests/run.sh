#!/usr/bin/env bash
# Runs every offline example and compares its output against tests/expected/.
# Usage: bash tests/run.sh   (set KORONU_BIN to skip the build)
set -uo pipefail
cd "$(dirname "$0")/.."

BIN="${KORONU_BIN:-./target/release/koronu}"
if [ ! -x "$BIN" ]; then
    echo "koronu binary not found at $BIN - building first..."
    cargo build --release || exit 1
fi

pass=0
fail=0

run_case() {
    local name="$1" stdin="${2:-}"
    local expected="tests/expected/$name.txt"
    local out rc
    if [ -n "$stdin" ]; then
        out=$(printf '%b' "$stdin" | "$BIN" run "examples/$name.kst" 2>&1)
        rc=$?
    else
        out=$("$BIN" run "examples/$name.kst" 2>&1)
        rc=$?
    fi
    if [ "$rc" -eq 0 ] && [ "$out" == "$(cat "$expected")" ]; then
        echo "PASS  $name"
        pass=$((pass + 1))
    else
        echo "FAIL  $name (exit $rc)"
        diff <(printf '%s\n' "$out") "$expected" | head -10
        fail=$((fail + 1))
    fi
}

run_case hello
run_case variables
run_case control_flow
run_case functions
run_case arrays
run_case dictionaries
run_case strings
run_case math_module
run_case fizzbuzz
# input_greeting reads two lines from stdin (name, then age):
run_case input_greeting 'Koronu\n30\n'

echo "----"
echo "$pass passed, $fail failed"
[ "$fail" -eq 0 ]
