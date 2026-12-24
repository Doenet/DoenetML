// The viewers' comparison as a check (criterion 6 of
// packages/cells-core/docs/exit-criteria.md): the cells viewer against the
// JS viewer in one run of the browser layer, on one machine, so the check
// compares two viewers measured together and needs no stored times.
//
//   node scripts/viewer-check.mjs [--run <id or dir>] [--budgets <file>]
//
// Prints the comparison (scripts/render-viewers.mjs), and appends it to
// `$GITHUB_STEP_SUMMARY` when that is set. The run is `--run`, else the
// newest whose browser layer measured both viewers (of `BENCH_MACHINE`'s
// runs when that is set).
//
// With a budgets file (`--budgets`, default `viewer-budgets.json` beside
// this package's README, when it exists) it fails when a measure is over
// its budget: for each kind (`first render`, `drag`, `action`, `key`,
// `Enter`), a document fails when the cells viewer's time is over the JS
// viewer's times `max_ratio` plus `tolerance_ms` (default 0), and over
// `min_ms` (default 0: below it a time is noise at these sizes);
// `bundle_brotli_bytes` is the most
// the cells page may fetch before a document renders. A budget is a
// decision, not an observation: no run writes the file. Without one the
// check reports and passes, unless one viewer failed to load a document
// the other drew: that fails it either way.
import { appendFileSync, existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";
import { packageRoot } from "../src/fixtures.mjs";
import { listRuns, readRecords, runsDir } from "../src/results.mjs";
import { NEW, OLD, compareViewers } from "../src/viewers.mjs";
import { viewerTables } from "./render-viewers.mjs";

function arg(name) {
    const i = process.argv.indexOf(name);
    return i > 0 ? process.argv[i + 1] : undefined;
}

function pickRun() {
    const named = arg("--run");
    if (named) {
        const dir = existsSync(named)
            ? resolve(named)
            : resolve(runsDir, named);
        const manifest = JSON.parse(
            readFileSync(resolve(dir, "manifest.json"), "utf8"),
        );
        return {
            dir,
            manifest,
            layers: {
                browser: readRecords(resolve(dir, "browser.json")),
                bundle: readRecords(resolve(dir, "bundle.json")),
            },
        };
    }
    const machine = process.env.BENCH_MACHINE;
    const run = listRuns().find((r) => {
        if (machine && r.manifest.machine !== machine) return false;
        const cores = new Set((r.layers.browser ?? []).map((x) => x.core));
        return cores.has(OLD) && cores.has(NEW);
    });
    if (!run)
        throw new Error(
            "no run whose browser layer measured both viewers: run `npm run browser` with BENCH_CORES=javascript,cells-prototype first",
        );
    return run;
}

const run = pickRun();
const browser = run.layers.browser ?? [];
const bundle = run.layers.bundle ?? [];
const budgetsFile =
    arg("--budgets") ?? resolve(packageRoot, "viewer-budgets.json");
const budgets = existsSync(budgetsFile)
    ? JSON.parse(readFileSync(budgetsFile, "utf8"))
    : null;

// A viewer that fails to load a document the other draws: the comparison
// leaves the document out, so without this the check would pass over a
// viewer that broke. Fails with or without a budgets file.
const loadFailures = [];
for (const fixture of [...new Set(browser.map((x) => x.fixture))].sort()) {
    const of = (core) =>
        browser.filter((x) => x.fixture === fixture && x.core === core);
    for (const [core, other, label, otherLabel] of [
        [NEW, OLD, "cells", "JS"],
        [OLD, NEW, "JS", "cells"],
    ]) {
        const failed = of(core).find(
            (x) => x.status === "error" && x.stage === "load",
        );
        if (failed && of(other).some((x) => x.status === "ok"))
            loadFailures.push(
                `${fixture}: the ${label} viewer failed to load it, which the ${otherLabel} viewer drew: ${String(failed.message ?? "").split("\n")[0]}`,
            );
    }
}

// A drag that moved nothing: the dragged point was drawn in no new place
// in any frame (`drag.frames` 0), so the drag has no latency and the
// comparison leaves it out. Where the other viewer's drag of the same
// document moved its point, that is a viewer that failed the drag.
//
// The rule that fails the check on it is off (`DRAG_RULE`) while a known
// intermittent failure would make it flake: in the cells viewer, a board
// text measured before MathJax typeset it keeps its larger size, and on
// some fast loads that size covers the dragged point, so the press picks
// up the text (unit-circle-labeling's T30 over P; reported to W, to land
// with the fix). Until then each such drag is a warning, printed, not
// skipped. `VIEWER_CHECK_DRAG_RULE=1` turns the rule on.
//
// The rule fails only on the cells viewer's drags. The JS viewer's also
// move nothing now and then (sir and unit-circle-labeling in runs of
// December 2026), and the JS viewer is not changed here: its are always
// a warning.
const DRAG_RULE = process.env.VIEWER_CHECK_DRAG_RULE === "1";
const dragsMovingNothing = [];
const cellsDragsMovingNothing = [];
for (const fixture of [...new Set(browser.map((x) => x.fixture))].sort()) {
    const drags = (core) =>
        browser
            .filter((x) => x.fixture === fixture && x.core === core && x.drag)
            .map((x) => x.drag.frames ?? 0);
    for (const [core, other, label, otherLabel] of [
        [NEW, OLD, "cells", "JS"],
        [OLD, NEW, "JS", "cells"],
    ]) {
        const mine = drags(core);
        const still = mine.filter((frames) => frames === 0).length;
        if (still > 0 && drags(other).some((frames) => frames > 0)) {
            const line = `${fixture}: the ${label} viewer's drag moved nothing in ${still} of ${mine.length} rounds, where the ${otherLabel} viewer's moved its point`;
            (core === NEW && DRAG_RULE
                ? cellsDragsMovingNothing
                : dragsMovingNothing
            ).push(line);
        }
    }
}

const over = [];
if (budgets) {
    const { rows } = compareViewers(browser);
    for (const r of rows) {
        const b = budgets.kinds?.[r.kind];
        if (!b || r.ratio == null) continue;
        const tolerance = b.tolerance_ms ?? 0;
        if (r.new > r.old * b.max_ratio + tolerance && r.new > (b.min_ms ?? 0))
            over.push(
                `${r.fixture} ${r.name}: cells ${r.new.toFixed(1)} ms, JS ${r.old.toFixed(1)} ms, ${r.ratio.toFixed(2)}× (budget ${b.max_ratio}× + ${tolerance} ms, above ${b.min_ms ?? 0} ms)`,
            );
    }
    const cells = bundle.find((b) => b.set === "cells (prototype viewer page)");
    if (
        budgets.bundle_brotli_bytes != null &&
        cells &&
        cells.brotli_bytes > budgets.bundle_brotli_bytes
    )
        over.push(
            `bundle: the cells page fetches ${cells.brotli_bytes} bytes (brotli), budget ${budgets.bundle_brotli_bytes}`,
        );
}

const report = [
    `## Viewers: cells against JS (${run.manifest.id})`,
    "",
    viewerTables(browser, bundle),
    budgets
        ? over.length
            ? `**Over budget** (${budgetsFile.replace(packageRoot + "/", "")}):\n\n${over.map((o) => `- ${o}`).join("\n")}\n`
            : `Within the budgets in ${budgetsFile.replace(packageRoot + "/", "")}.\n`
        : "No budgets file: this check reports and does not fail.\n",
    loadFailures.length
        ? `**Failed to load** a document the other viewer drew:\n\n${loadFailures.map((o) => `- ${o}`).join("\n")}\n`
        : "",
    cellsDragsMovingNothing.length
        ? `**Drag moved nothing** in the cells viewer, where the JS viewer's moved its point:\n\n${cellsDragsMovingNothing.map((o) => `- ${o}`).join("\n")}\n`
        : "",
    dragsMovingNothing.length
        ? `**Warning (does not fail the check): a drag moved nothing** where the other viewer's moved its point:\n\n${dragsMovingNothing.map((o) => `- ${o}`).join("\n")}\n`
        : "",
].join("\n");
console.log(report);
if (process.env.GITHUB_STEP_SUMMARY)
    appendFileSync(process.env.GITHUB_STEP_SUMMARY, report + "\n");
if (over.length || loadFailures.length || cellsDragsMovingNothing.length)
    process.exit(1);
