#!/bin/bash
# The TTI gate matrix, against a serve.mjs already running on TTI_PORT
# (4180): every document unthrottled and on Fast 4G (3 runs, cold then
# warm), homework and headed-text on Slow 4G (2 runs, cold). PAGE as
# tti.mjs (default embed). Compare two outputs with cmp.py.
#   browser/tti/gate.sh OUTFILE
set -eu
cd "$(dirname "$0")/../.."
export PAGE=${PAGE:-embed}
until curl -s -o /dev/null "localhost:${TTI_PORT:-4180}/doc/homework.doenet"; do sleep 5; done
OUT=$1
NETS=none,fast4g RUNS=3 VISITS=2 OUT=$OUT node browser/tti/tti.mjs
DOCS=homework,sample-headed-text NETS=slow4g RUNS=2 VISITS=1 OUT=$OUT node browser/tti/tti.mjs
echo GATE DONE
