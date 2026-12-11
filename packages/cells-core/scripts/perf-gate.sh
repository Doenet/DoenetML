#!/usr/bin/env bash
# The cells core's performance gate (Doenet/DoenetML#3020), as CI runs it
# (.github/workflows/cells-core.yml) and as anyone can locally:
#
#   scripts/perf-gate.sh <merge-base>
#
# 1. The exact counts of the working tree against
#    crates/cells-bench/perf-gate-counts.json: any difference fails.
# 2. The working tree and <merge-base>, each built with this tree's
#    harness (crates/cells-bench), timed alternately PERF_GATE_ROUNDS times
#    (default 5) on this machine, and compared; with the fixed budgets of
#    crates/cells-bench/perf-budgets.json and the 10k-to-40k scaling.
#
# Both builds are release builds with thin link-time optimization: the
# release profile's single-unit pass triples the build for a few percent
# that both sides lack alike. The results land in $PERF_GATE_OUT (default
# target/perf-gate-run). Exits non-zero if either part fails.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
base=${1:?usage: scripts/perf-gate.sh <merge-base>}
rounds=${PERF_GATE_ROUNDS:-5}
out=${PERF_GATE_OUT:-$here/target/perf-gate-run}
rm -rf "$out" && mkdir -p "$out"
# Both sides with this tree's toolchain (rust-toolchain.toml), the merge
# base included, which may predate the pin or name another.
RUSTUP_TOOLCHAIN=$(cd "$root" && rustup show active-toolchain | cut -d' ' -f1)
export RUSTUP_TOOLCHAIN
export CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_DEBUG=0

# The merge base, with this tree's harness in place of its own, so the two
# sides differ only in the core.
wt=$root/../.perf-gate-base
git -C "$root" worktree remove --force "$wt" 2>/dev/null || true
git -C "$root" worktree add --detach --quiet "$wt" "$base"
trap 'git -C "$root" worktree remove --force "$wt"' EXIT
rm -rf "$wt/packages/cells-core/crates/cells-bench"
cp -r "$here/crates/cells-bench" "$wt/packages/cells-core/crates/cells-bench"

gate() { (cd "$1/packages/cells-core" && CARGO_TARGET_DIR="$here/target/$2" cargo build -q --release -p cells-bench --example perf_gate); }
echo "building the change"; gate "$root" gate-change
change=$here/target/gate-change/release/examples/perf_gate
base_bin=$here/target/gate-base/release/examples/perf_gate
echo "building the merge base ($base)"
if ! gate "$wt" gate-base; then
  echo "::warning::the merge base does not build with this harness; the time comparison is skipped (budgets and scaling still checked)"
  base_bin=$change
fi

status=0
(cd "$here" && "$change" --check-counts=crates/cells-bench/perf-gate-counts.json --counts="$out/counts.json") || status=1
b=() c=()
for r in $(seq 1 "$rounds"); do
  echo "timing round $r of $rounds"
  "$base_bin" --time="$out/base-$r.json"; b+=("$out/base-$r.json")
  "$change" --time="$out/change-$r.json"; c+=("$out/change-$r.json")
done
(IFS=,; "$change" --compare --base="${b[*]}" --change="${c[*]}" \
  --budgets="$here/crates/cells-bench/perf-budgets.json" --counts-of="$out/counts.json") || status=1
exit $status
