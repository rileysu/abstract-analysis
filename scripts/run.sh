#!/usr/bin/env bash
# Fetches the samples into a new temporary directory, runs every variant and writes results/.
# results/labels.json is written by hand and stays as it is.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
samples="$(mktemp -d)"
python3 -I "$root/scripts/fetch.py" "$samples" >"$root/results/fetch.log"
cargo build --release -q --manifest-path "$root/probe/Cargo.toml"
probe="$root/probe/target/release/probe"
"$probe" pairs "$root/pairs/pairs.txt" >"$root/results/pairs.json"
"$probe" corpus "$samples" "$samples/groups.json" >"$root/results/corpus.json"
python3 -I "$root/scripts/sample.py" "$samples" "$root/results"
python3 -I "$root/scripts/report.py" "$root/results"
echo "samples left in $samples"
