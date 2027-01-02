#!/bin/bash
# The 3 s target's baseline (METHOD.md, TTI layer), against a serve.mjs
# already running on TTI_PORT (4180): homework and the graph document on a
# 4G phone, first and repeat visits, through each way a document is
# embedded. A round visits every page once, so that drift lands on all alike.
#   ROUNDS=5 browser/tti/target.sh OUTFILE
set -eu
cd "$(dirname "$0")/../.."
OUT=$1
for _ in $(seq "${ROUNDS:-5}"); do
    for page in embed cdn iframe; do
        PAGE=$page DOCS=homework,sample-triangle-medians NETS=phone \
            RUNS=1 VISITS=2 OUT=$OUT node browser/tti/tti.mjs
    done
done
python3 browser/tti/analyze.py "$OUT" --table
