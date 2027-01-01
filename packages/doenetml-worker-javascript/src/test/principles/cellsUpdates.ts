/**
 * The check that what the cells core sends after each step is all that
 * changed, of the spec cases of a folder (`cellsUpdates*.test.ts`: a file for
 * each, so that they run side by side).
 *
 * A page draws the document from its load and then from the changes each
 * action returns (`Update`). A case's checks read the core afresh, so they
 * pass when the core has a value right and doesn't send it, as a text that
 * never became clickable did (#5809). Here each spec case with steps is run
 * on the cells core, and after each change the elements a page would then
 * hold are compared with the tree described afresh.
 *
 * What a case is known to miss is in `./cellsUpdatesKnown.ts`. A case that
 * misses anything else fails, and so does a listed one that no longer
 * misses what is listed, so the list can only shrink. A crash is never
 * listed.
 *
 * One case, by its name:
 *
 *     npx vitest run src/test/principles/cellsUpdates -t "<name>"
 */
import {
    afterAll,
    afterEach,
    beforeAll,
    describe,
    expect,
    it,
    vi,
} from "vitest";
import {
    CellsDocument,
    FATAL_PREFIX,
} from "../../../../doenetml-core/src/cells/document";
import { parseView } from "../../../../doenetml-core/src/cells/bridge/viewJson";
import type { Tree, TreeChanges } from "../../../../doenetml-core/src/index";
import { KNOWN_MISSED } from "./cellsUpdatesKnown";
import { runCase } from "./runCase";
import { readCaseFiles } from "./specCases";

/** An element, as far as it is compared. */
type Held = {
    id: number;
    type?: string;
    properties?: Record<string, unknown>;
    children?: unknown[];
};

/** What was missed, by its kind (a property's name, `children`, or
 * `new element`), with what the page has and what it should. */
let missed: Map<string, string>;
let comparisons = 0;

/** A value written out, the numbers JSON has no form for included. */
function written(value: unknown): string {
    return (
        JSON.stringify(value, (_key, v) =>
            typeof v === "number" && !Number.isFinite(v) ? `number ${v}` : v,
        ) ?? "undefined"
    );
}

/** Whether two values are the same, a property that is undefined and one that
 * is absent included. */
function same(a: unknown, b: unknown): boolean {
    if (Object.is(a, b) || a === b) return true;
    if (!a || !b || typeof a !== "object" || typeof b !== "object") {
        return false;
    }
    if (Array.isArray(a) || Array.isArray(b)) {
        return (
            Array.isArray(a) &&
            Array.isArray(b) &&
            a.length === b.length &&
            a.every((v, i) => same(v, b[i]))
        );
    }
    const [x, y] = [a as Record<string, unknown>, b as Record<string, unknown>];
    return (
        Object.keys(x).every((k) => same(x[k], y[k])) &&
        Object.keys(y).every((k) => k in x || y[k] === undefined)
    );
}

/** Apply `changes` to the elements a page holds, as a page does. */
function apply(page: Map<number, Held>, changes: TreeChanges) {
    for (const [id, change] of Object.entries(changes.elements)) {
        if ("element" in change) {
            page.set(Number(id), structuredClone(change.element) as Held);
            continue;
        }
        const held = page.get(Number(id));
        if (!held) continue;
        const { properties, children } = structuredClone(change);
        held.properties = { ...held.properties, ...properties };
        if (children) held.children = children;
    }
}

/** Compare what a page holds with `fresh`, note each difference, and give
 * the page what it missed, so that each is noted once. */
function compare(page: Map<number, Held>, fresh: Tree) {
    comparisons++;
    const note = (kind: string, e: Held, has: unknown, should: unknown) => {
        if (missed.has(kind)) return;
        const cut = (v: unknown) => written(v).slice(0, 200);
        missed.set(
            kind,
            `<${e.type ?? "error"}> ${e.id} ${kind}: the page has ${cut(has)}, not ${cut(should)}`,
        );
    };
    for (const e of Object.values(fresh.elements) as Held[]) {
        const held = page.get(e.id);
        if (same(held, e)) continue;
        if (!held) {
            note("new element", e, undefined, e);
        } else {
            const has = held.properties ?? {};
            const should = e.properties ?? {};
            for (const name of Object.keys({ ...has, ...should })) {
                if (!same(has[name], should[name])) {
                    note(name, e, has[name], should[name]);
                }
            }
            if (!same(held.children, e.children)) {
                note("children", e, held.children, e.children);
            }
        }
        page.set(e.id, structuredClone(e));
    }
}

/** Check the cases of the files under `folder`, `principles/` or `tags/`. */
export function checkUpdates(folder: "principles/" | "tags/") {
    beforeAll(() => {
        const pages = new WeakMap<CellsDocument, Map<number, Held>>();
        const diff = CellsDocument.prototype._diff;
        vi.spyOn(CellsDocument.prototype, "_diff").mockImplementation(function (
            this: CellsDocument,
            bridge,
        ) {
            const changes = diff.call(this, bridge);
            const page = pages.get(this) ?? new Map<number, Held>();
            pages.set(this, page);
            apply(page, changes);
            const json = bridge.core.view_tree_json();
            if (json) compare(page, parseView(json) as Tree);
            return changes;
        });
    });
    // The spy keeps each call's document and changes, so without this every
    // case's core stayed in memory to the end of the run: gigabytes.
    afterEach(() => {
        vi.mocked(CellsDocument.prototype._diff).mockClear();
    });
    afterAll(() => {
        vi.restoreAllMocks();
    });

    describe.skipIf(process.env.DOENET_TEST_CORE === "rust")(
        `Each change the cells core makes is sent (${folder})`,
        { tags: ["internal"] },
        () => {
            const names = new Set<string>();
            for (const { file, cases } of readCaseFiles()) {
                if (!file.startsWith(folder)) continue;
                for (const c of cases) {
                    if (!c.steps?.length) continue;
                    const name = `${file}: ${c.name}`;
                    names.add(name);
                    it(name, async () => {
                        missed = new Map();
                        const before = comparisons;
                        const failures = await runCase(c, "cells");
                        expect(
                            failures.filter((f) => f.includes(FATAL_PREFIX)),
                            "a crash",
                        ).toEqual([]);
                        // A source the core doesn't load (a failure its
                        // `expectedFailures` marks) sends nothing.
                        if (
                            !failures.some((f) => f.startsWith("does not load"))
                        ) {
                            expect(comparisons).toBeGreaterThan(before);
                        }
                        expect(
                            [...missed.keys()].sort(),
                            [...missed.values()].join("\n"),
                        ).toEqual(KNOWN_MISSED[name] ?? []);
                    });
                }
            }
            it("the known ones name cases that have steps", () => {
                expect(
                    Object.keys(KNOWN_MISSED).filter(
                        (name) => name.startsWith(folder) && !names.has(name),
                    ),
                ).toEqual([]);
            });
        },
    );
}
