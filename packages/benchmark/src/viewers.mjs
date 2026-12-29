// The viewers compared (criterion 6 of packages/cells-core/docs/exit-criteria.md):
// the cells core behind the prototype's renderers against the JS viewer,
// on the same documents in the same run of the browser layer. Read by the
// run's `viewers.md` page (scripts/render.mjs) and by the check CI runs
// (scripts/viewer-check.mjs). A run may hold several rounds, each a record
// per (viewer, document); a measure is the median of the rounds that
// measured it.
import { median } from "./stats.mjs";

/** The old viewer, and the one that replaces it. */
export const OLD = "javascript";
export const NEW = "cells-prototype";

/**
 * The kinds of measure, in the order the page gives them. Each kind is
 * what criterion 6 names: the first render, a drag, an action through the
 * core, and a keystroke, either a character or Enter (which commits the
 * input and, in an answer, submits it).
 */
export const KINDS = ["first render", "drag", "action", "key", "Enter"];

/**
 * What a record measured, by name, each with its kind and time in ms:
 * - `first render`: the later of `load_ms` (the element the fixture waits
 *   for is on screen) and `settled_ms` (the page stopped changing), so the
 *   document is both there and drawn;
 * - `drag`: the median latency from a pointer move to the frame that showed
 *   the point moved;
 * - an action through the core (`steps`), to its next frame;
 * - a keystroke into an input (`keys`): to the frame after the page's last
 *   change, the core's answer included.
 */
export function measures(r) {
    const out = [];
    if (r.load_ms != null)
        out.push({
            name: "first render",
            kind: "first render",
            ms: Math.max(r.load_ms, r.settled_ms ?? 0),
        });
    if (r.drag?.latency?.n)
        out.push({ name: "drag", kind: "drag", ms: r.drag.latency.p50_ms });
    for (const s of r.steps ?? [])
        if (s.frame?.n)
            out.push({ name: s.label, kind: "action", ms: s.frame.p50_ms });
    for (const k of r.keys ?? [])
        if (k.settle?.n)
            out.push({
                name: `${k.target} ${k.key === "Enter" ? "Enter" : "key"}`,
                kind: k.key === "Enter" ? "Enter" : "key",
                ms: k.settle.p50_ms,
            });
    return out;
}

/**
 * The comparison of a run's browser records: a row per document and
 * measure that either viewer measured, with each viewer's median over its
 * rounds and the ratio new/old where both have one; and each viewer's
 * failures by document (a record that did not finish, with its stage).
 */
export function compareViewers(records) {
    const by = new Map();
    const failures = new Map();
    for (const r of records) {
        if (r.core !== OLD && r.core !== NEW) continue;
        if (r.status !== "ok") {
            const key = `${r.core}/${r.fixture}`;
            if (!failures.has(key))
                failures.set(key, {
                    core: r.core,
                    fixture: r.fixture,
                    status: r.status,
                    stage: r.stage,
                    message: r.message,
                });
        }
        for (const m of measures(r)) {
            const key = `${r.fixture}\u0000${m.name}`;
            if (!by.has(key))
                by.set(key, {
                    fixture: r.fixture,
                    name: m.name,
                    kind: m.kind,
                    [OLD]: [],
                    [NEW]: [],
                });
            by.get(key)[r.core].push(m.ms);
        }
    }
    const rows = [...by.values()].map((row) => {
        const old = row[OLD].length ? median(row[OLD]) : null;
        const now = row[NEW].length ? median(row[NEW]) : null;
        return {
            fixture: row.fixture,
            name: row.name,
            kind: row.kind,
            old,
            new: now,
            rounds: Math.min(row[OLD].length, row[NEW].length),
            ratio: old != null && now != null && old > 0 ? now / old : null,
        };
    });
    rows.sort(
        (a, b) =>
            a.fixture.localeCompare(b.fixture) ||
            KINDS.indexOf(a.kind) - KINDS.indexOf(b.kind) ||
            a.name.localeCompare(b.name),
    );
    return { rows, failures: [...failures.values()] };
}

/** Each kind's median ratio new/old over the rows that have one, with
 * how many rows it is over and how many of them the new viewer is slower. */
export function summarize(rows, keep = () => true) {
    return KINDS.map((kind) => {
        const ratios = rows
            .filter((r) => r.kind === kind && r.ratio != null && keep(r))
            .map((r) => r.ratio);
        return {
            kind,
            n: ratios.length,
            median: ratios.length ? median(ratios) : null,
            slower: ratios.filter((x) => x > 1).length,
        };
    });
}

/**
 * What each viewer drew of each document, the median over its rounds of
 * its settled page's elements (`dom_nodes`) and error boxes
 * (`error_boxes`): times compare only where both drew the document.
 */
export function drawn(records) {
    const by = new Map();
    for (const r of records) {
        if ((r.core !== OLD && r.core !== NEW) || r.dom_nodes == null) continue;
        if (!by.has(r.fixture))
            by.set(r.fixture, {
                fixture: r.fixture,
                [OLD]: { nodes: [], errors: [] },
                [NEW]: { nodes: [], errors: [] },
            });
        const v = by.get(r.fixture)[r.core];
        v.nodes.push(r.dom_nodes);
        v.errors.push(r.error_boxes ?? 0);
    }
    const mid = (xs) => (xs.length ? median(xs) : null);
    return [...by.values()]
        .map((d) => {
            const row = {
                fixture: d.fixture,
                old_nodes: mid(d[OLD].nodes),
                new_nodes: mid(d[NEW].nodes),
                old_errors: mid(d[OLD].errors),
                new_errors: mid(d[NEW].errors),
            };
            return { ...row, comparable: comparable(row) };
        })
        .sort((a, b) => a.fixture.localeCompare(b.fixture));
}

/** The share of the JS viewer's elements the cells viewer must draw for
 * their times to compare. */
export const DRAWN_SHARE = 0.9;

/**
 * Whether the two viewers' times of a document compare: the cells viewer
 * drew at least `DRAWN_SHARE` of the JS viewer's elements and no error box
 * the JS viewer's page lacks. Null where either viewer has no count.
 */
export function comparable(d) {
    if (d.old_nodes == null || d.new_nodes == null) return null;
    return (
        d.new_nodes >= DRAWN_SHARE * d.old_nodes &&
        (d.new_errors ?? 0) <= (d.old_errors ?? 0)
    );
}
