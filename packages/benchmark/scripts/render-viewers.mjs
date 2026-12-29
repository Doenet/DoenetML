// The run's `viewers.md`: the cells viewer against the JS viewer on the
// real documents (src/viewers.mjs), for criterion 6 of
// packages/cells-core/docs/exit-criteria.md. Also printed by
// scripts/viewer-check.mjs, which CI runs.
import {
    DRAWN_SHARE,
    NEW,
    OLD,
    compareViewers,
    drawn,
    summarize,
} from "../src/viewers.mjs";
import { coreName, header, table } from "./page.mjs";

function ms(x) {
    if (x == null) return "";
    return x >= 1000
        ? `${(x / 1000).toFixed(x >= 10_000 ? 0 : 1)} s`
        : x >= 10
          ? `${x.toFixed(0)} ms`
          : `${x.toFixed(1)} ms`;
}

function ratio(x) {
    return x == null ? "" : `${x.toFixed(2)}×${x > 1 ? " ⚠" : ""}`;
}

/** The comparison's tables, without the page's title and header. */
export function viewerTables(records, bundle = []) {
    const { rows, failures } = compareViewers(records);
    const draws = drawn(records);
    const drew = new Map(draws.map((d) => [d.fixture, d.comparable]));
    const isComparable = (r) => drew.get(r.fixture) !== false;
    const nComparable = draws.filter((d) => d.comparable === true).length;
    const all = summarize(rows);
    const kept = summarize(rows, isComparable);
    const out = [];
    out.push(
        "Each measure is the median of the run's rounds; under 1× the cells viewer is faster. ⚠: the cells viewer is slower.",
        "",
        "## Summary",
        "",
        `The median over the documents of each kind's ratio, cells/JS, and how many of the measures the cells viewer is slower on: over every document, and over the comparable ones only (${nComparable} of ${draws.length}): those where the cells viewer drew at least ${DRAWN_SHARE * 100}% of the JS viewer's elements and no error box the JS page lacks ("What each viewer drew" below).`,
        "",
        table(
            [
                "Kind",
                "Median cells/JS",
                "Slower on",
                "Comparable: median",
                "Slower on",
            ],
            all
                .map((s, i) => [s, kept[i]])
                .filter(([s]) => s.n)
                .map(([s, k]) => [
                    s.kind,
                    ratio(s.median),
                    `${s.slower} of ${s.n}`,
                    ratio(k.median),
                    k.n ? `${k.slower} of ${k.n}` : "",
                ]),
        ),
        "",
        "## By document",
        "",
        "First render: from the render call to the later of the document's element on screen and the page's last change before a second of quiet. Drag: from a pointer move to the frame that showed the point where the core put it. Action: a step through the core, to its next frame. Key and Enter: a real keystroke into the input, to the frame after the page's last change, the core's answer included.",
        "",
        table(
            [
                "Document",
                "Measure",
                coreName(OLD),
                "cells",
                "cells/JS",
                "Rounds",
            ],
            rows.map((r) => [
                r.fixture,
                r.name,
                ms(r.old),
                ms(r.new),
                isComparable(r) || r.ratio == null
                    ? ratio(r.ratio)
                    : `${ratio(r.ratio)} (not comparable)`,
                r.rounds,
            ]),
        ),
        "",
    );
    if (draws.length)
        out.push(
            "## What each viewer drew",
            "",
            `Each viewer's settled page: its elements and its error boxes (a gap in the core, drawn in its element's place). Comparable: the cells viewer drew at least ${DRAWN_SHARE * 100}% of the JS viewer's elements and no error box the JS page lacks; a time compares only there.`,
            "",
            table(
                [
                    "Document",
                    `${coreName(OLD)} elements`,
                    "cells elements",
                    `${coreName(OLD)} error boxes`,
                    "cells error boxes",
                    "Comparable",
                ],
                draws.map((d) => [
                    d.fixture,
                    d.old_nodes ?? "",
                    d.new_nodes ?? "",
                    d.old_errors ?? "",
                    d.new_errors ?? "",
                    d.comparable == null ? "" : d.comparable ? "yes" : "no",
                ]),
            ),
            "",
        );
    if (failures.length)
        out.push(
            "## What did not finish",
            "",
            "A viewer's first record of each document that did not finish; its other measures, if any, are above.",
            "",
            table(
                ["Document", "Viewer", "Status", "Why"],
                failures.map((f) => [
                    f.fixture,
                    f.core === NEW ? "cells" : coreName(f.core),
                    `${f.status} at ${f.stage}`,
                    (f.message ?? "").split("\n")[0].slice(0, 160),
                ]),
            ),
            "",
        );
    const sets = bundle.filter((b) =>
        /^(javascript \(eager set\)|cells \(prototype (viewer page|standalone)\))$/.test(
            b.set,
        ),
    );
    if (sets.length)
        out.push(
            "## Bundle",
            "",
            "What each page fetches before a document renders (`src/bundle.mjs`), brotli at quality 11, and raw.",
            "",
            table(
                ["Page", "Brotli", "Raw"],
                sets.map((b) => [
                    b.set,
                    `${(b.brotli_bytes / 1e6).toFixed(2)} MB`,
                    `${(b.raw_bytes / 1e6).toFixed(2)} MB`,
                ]),
            ),
            "",
        );
    return out.join("\n");
}

/** The whole page for a run. */
export function viewersPage(run) {
    return [
        `# Viewers: ${run.manifest.id}`,
        "",
        header(run.manifest),
        "",
        "The cells core behind the prototype's renderers against the JS viewer, on the real documents in one run of the browser layer: criterion 6 of `packages/cells-core/docs/exit-criteria.md`, that the cells viewer is no slower to first render, to answer a keystroke or a drag, and keeps within its bundle budget.",
        "",
        viewerTables(run.layers.browser ?? [], run.layers.bundle ?? []),
    ].join("\n");
}
