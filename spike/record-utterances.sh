#!/usr/bin/env bash
# Records one wav + reference .txt per line of prompts.txt into the given directory.
set -euo pipefail
here=$(dirname "$0")
out=${1:?usage: record-utterances.sh <out_dir>}
mkdir -p "$out"
n=0
while IFS= read -r line <&3; do
  n=$((n + 1)); id=$(printf '%02d' $n)
  [[ -f "$out/$id.wav" ]] && continue
  echo; echo "[$id] Say naturally (paraphrase is fine, then fix $out/$id.txt):"; echo "    $line"
  read -rp "Enter to start..." _
  "$here/target/release/spike" record "$out/$id.wav"
  printf '%s\n' "$line" > "$out/$id.txt"
done 3< "$here/prompts.txt"
