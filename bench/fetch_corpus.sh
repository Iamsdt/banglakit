#!/usr/bin/env bash
# Fetch Bengali CC-100 text and cut prefixes at a line boundary.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p data
URL="https://data.statmt.org/cc-100/bn.txt.xz"
UA="curl-corpus-fetch/1.0"

cut_file() { # name bytes
  local out="data/$1" n="$2"
  if [ -s "$out" ]; then echo "skip $out (exists)"; return; fi
  # head -c may cut mid-line: drop the last (possibly partial) line.
  # curl gets SIGPIPE/err 23 once head exits; ignore it.
  { curl -sS -L -A "$UA" "$URL" | xz -dc | head -c "$n" | sed '$d' > "$out.tmp"; } || true
  mv "$out.tmp" "$out"
}

cut_file bn-100mb.txt 104857600
cut_file bn-1gb.txt 1073741824
for f in data/bn-100mb.txt data/bn-1gb.txt; do
  printf '%s bytes=%s lines=%s\n' "$f" "$(stat -c %s "$f")" "$(wc -l < "$f")"
done
