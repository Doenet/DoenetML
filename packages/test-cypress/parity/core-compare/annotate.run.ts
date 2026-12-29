/**
 * Adds to each raw line of a run (`out/raw-*.jsonl`, written by
 * `load.run.ts`) what `run.mjs` classifies by, written to
 * `out/annotated.jsonl`:
 *
 * - `same`: per point (the load, then each step), whether the two cores
 *   show the same as `canonicalShows` compares (whitespace aside);
 * - for a spec case, `spec`: per point, per core, whether what it shows is
 *   what the case expects there (`showsMatch`), or null where the case
 *   states nothing (or its `«name»`s can't be bound here); and `markers`:
 *   the cores the case marks as failing (`expectedFailures`).
 *
 * Run by `run.mjs`, as a vitest file: the case runner's modules need
 * vitest's environment.
 */
import fs from "node:fs";
import { it } from "vitest";
import path from "node:path";
import {
    canonicalShows,
    showsMatch,
} from "../../../doenetml-worker-javascript/src/test/principles/shows";
import { readCaseFiles } from "../../../doenetml-worker-javascript/src/test/principles/specCases";

const outDir = path.join(import.meta.dirname, "out");

it("annotates the raw output of the last run", () => {
    const cases = new Map<
        string,
        ReturnType<typeof readCaseFiles>[number]["cases"][number]
    >();
    for (const { file, cases: cs } of readCaseFiles()) {
        for (const c of cs) cases.set(`case ${file}: ${c.name}`, c);
    }

    /** What each core shows, compared: `canonicalShows`, with the kinds a
     * graph lists named alike where each core's renderers draw the same
     * thing under another name (a parabola is the cells core's curve, a best
     * fit line its line). */
    const SAME_IN_GRAPH: Record<string, string> = {
        parabola: "curve",
        bestFitLine: "line",
    };
    function compared(s: string) {
        return canonicalShows(s).replace(
            /\[graph:([^\]]*)\]/g,
            (_, kinds: string) =>
                `[graph:${kinds
                    .split(",")
                    .map((k) => SAME_IN_GRAPH[k] ?? k)
                    .join(",")}]`,
        );
    }

    function matches(expected: string | undefined, got: string | undefined) {
        if (expected === undefined || got === undefined) return null;
        try {
            return showsMatch(expected, got, new Map());
        } catch {
            return null;
        }
    }

    // The lines of `raw-only.jsonl` (`run.mjs --only`) replace the last
    // run's for the same documents.
    const docs = new Map<string, string[]>();
    for (const f of fs.readdirSync(outDir).sort()) {
        if (!/^raw-[\w-]+\.jsonl$/.test(f)) continue;
        for (const line of fs
            .readFileSync(path.join(outDir, f), "utf8")
            .split("\n")) {
            if (!line) continue;
            const doc = JSON.parse(line);
            if (doc.js && doc.cells) {
                const n = Math.min(doc.js.shows.length, doc.cells.shows.length);
                doc.same = [...Array(n).keys()].map(
                    (i) =>
                        compared(doc.js.shows[i]) ===
                        compared(doc.cells.shows[i]),
                );
                const c = cases.get(doc.key);
                if (c) {
                    const expected = [
                        c.expect?.shows,
                        ...(c.steps ?? []).map((s) => s.expect?.shows),
                    ];
                    doc.spec = [...Array(n).keys()].map((i) => ({
                        js: matches(expected[i], doc.js.shows[i]),
                        cells: matches(expected[i], doc.cells.shows[i]),
                    }));
                    doc.markers = Object.keys(c.expectedFailures ?? {});
                }
            }
            // Two documents can share a key (two cases of one name); a line
            // from `raw-only.jsonl` replaces each.
            if (f === "raw-only.jsonl" || !docs.has(doc.key)) {
                docs.set(doc.key, [JSON.stringify(doc)]);
            } else {
                docs.get(doc.key)!.push(JSON.stringify(doc));
            }
        }
    }
    const lines = [...docs.values()].flat();
    fs.writeFileSync(
        path.join(outDir, "annotated.jsonl"),
        lines.join("\n") + "\n",
    );
    console.log(`annotated ${lines.length} documents`);
});
