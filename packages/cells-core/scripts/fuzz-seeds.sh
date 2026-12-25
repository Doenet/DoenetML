#!/usr/bin/env bash
# Write the fuzz targets' seed corpus (fuzz/seeds/<target>/): every golden
# document, sir.doenet, a small document of each cells-docgen shape and those
# of fuzz/shapes/ (shapes a panic was found in by hand), as
# DAST JSON, as the binary format, and with a student's acts appended; and
# math text from fuzz/seeds/math_text/, which is written by hand. Needs the
# parser built (`npm run build -w @doenet/parser`). Run it after a change to
# the golden set or the generator; the seeds are committed.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build -q -p cells-docgen
DOCGEN=target/debug/cells-docgen
out=fuzz/seeds
rm -rf "$out/load_json" "$out/load_binary" "$out/load_and_tick"
mkdir -p "$out/load_json" "$out/load_binary" "$out/load_and_tick"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
for f in crates/cells-bench/golden/*.doenet fixtures/sir.doenet fuzz/shapes/*.doenet; do
  cp "$f" "$tmp/$(basename "$f")"
done
for shape in $($DOCGEN --sweep | sed 's/-[0-9x]*$//' | sort -u); do
  case $shape in
    grid) spec=grid-4x2 ;;
    adventure) spec=adventure-1 ;;
    *) spec=$shape-4 ;;
  esac
  # adventure-1's branches are 2000 points: one chapter is enough.
  [ "$shape" = adventure ] && continue
  $DOCGEN "$spec" > "$tmp/gen-$shape.doenet"
done
# A student's acts (`testing::fuzz::acts`): requests of 0, 1 and NaN on
# the first interactive cells, a submit and a press of every one of the
# first components, and a save restored.
acts='\x00\x00\x00\x08\x01\x00\x30\x02\x00\x05\x00\x00\x05\x01\x00\x06\x02\x00\x06\x03\x00\x07\x00\x00\x10\x00\x00'
for f in "$tmp"/*.doenet; do
  name=$(basename "$f" .doenet)
  node scripts/parse-dast.mjs -i "$f" > "$out/load_json/$name.json"
  node scripts/parse-dast.mjs --binary -i "$f" > "$out/load_binary/$name.cdast"
  bin="$out/load_binary/$name.cdast"
  { python3 -c 'import struct,sys; sys.stdout.buffer.write(struct.pack("<I", int(sys.argv[1])))' "$(stat -c %s "$bin")"
    cat "$bin"
    printf "$acts"; } > "$out/load_and_tick/$name.bin"
done
ls "$out"/* | wc -l
