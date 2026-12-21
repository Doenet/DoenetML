/**
 * The cells core's own flat DAST (ADR 0120, step 5) against the bridge's:
 * each principle case and docs example is loaded on the cells core, the
 * core keeps its view (`Core.view_enable`) beside the TypeScript bridge,
 * and after the load and after each step what the two send must be the
 * same: the whole flat DAST, and each step's diff.
 *
 * The bridge's output is read as the API sends it (`cells_core::api`): an
 * element has no `attributes`, and `writable` is empty. NaN, which the
 * bridge's props may hold, is sent as null: JSON has no NaN.
 *
 * The view is ported type by type. A document that shows a type the
 * bridge has a contract for and the view does not yet
 * (`Core.view_ported_tags_json`) is skipped; the number compared may only
 * rise (`COMPARED_AT_LEAST`).
 *
 * Under exam flags (every display flag off) the principle cases are
 * compared again, and every id the view sends must name an element it
 * sent (#3307): a dangling id would tell the viewer that something it may
 * not see exists.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { lezerToDast, normalizeDocumentDast } from "@doenet/parser";
import { Core } from "@doenet/cells-core/pkg/cells_wasm.js";
import {
    initCellsCore,
    loadCellsDocument,
} from "../../../../doenetml-worker/src/cells/loadCellsCore";
import {
    CellsBridge,
    SHOW_EVERYTHING,
    type DisplayFlags,
} from "../../../../doenetml-worker/src/cells/bridge";
import { CONTRACTS } from "../../../../doenetml-worker/src/cells/contracts";
import { readCaseFiles, type Step } from "./specCases";
import { namedFailuresProblem, type NamedFailure } from "./namedFailures";
import { placesChosenIn, stepActions } from "./runCase";
import {
    EXPECT_ERROR_MARKER,
    docsFiles,
    examplesInFiles,
    exampleName,
} from "../docsExamples/docsExamples";

/** Every display flag off: what an exam would set. */
const EXAM: DisplayFlags = {
    showCorrectness: false,
    showFeedback: false,
    showHints: false,
    solutionDisplayMode: "none",
};

/** The number of sources compared, which porting may only raise. */
const COMPARED_AT_LEAST = 2856;

/**
 * Sources whose difference from the bridge is known, by source name: each
 * names the #3307 audit row it answers (`ref`), what the bridge does that
 * the view does not port (`reason`), and what differs (`fails`, as
 * `./namedFailures.ts` reads them).
 */
const ALLOWED: Map<string, NamedFailure> = new Map([
    [
        "principles/choices.md: a selectRandomNumbers in an iteration keeps its values when the iteration is removed and made again",
        {
            ref: "#3739",
            reason: "the bridge sends the refused repeat's error element again in a step's diff; the view doesn't",
            fails: [
                "after step 1 (typeMath), its diff: /5",
                "after step 2 (typeMath), its diff: /5",
                "after step 3 (typeMath), its diff: /5",
                "after step 4 (typeMath), its diff: /5",
                "after step 5 (typeMath), its diff: /5",
                "after step 6 (typeMath), its diff: /5",
            ],
        },
    ],
    [
        "principles/choices.md: a sampler in an iteration that reads nothing keeps its draw when the iteration is removed and made again",
        {
            ref: "#3739",
            reason: "the bridge sends the refused repeat's error element again in a step's diff; the view doesn't",
            fails: [
                "after step 1 (typeMath), its diff: /5",
                "after step 2 (typeMath), its diff: /5",
                "after step 3 (typeMath), its diff: /5",
                "after step 4 (typeMath), its diff: /5",
                "after step 5 (typeMath), its diff: /5",
                "after step 6 (typeMath), its diff: /5",
            ],
        },
    ],
    [
        "tags/answer.md: a list of points from a repeat, however many, each point a part",
        {
            ref: "#3739",
            reason: "the bridge sends the refused answer's error element again in a step's diff; the view doesn't",
            fails: ["after step 1 (typeMath), its diff: /10"],
        },
    ],
    [
        "tags/answer.md: a list of points from a repeat in a repeat",
        {
            ref: "#3739",
            reason: "the bridge sends the refused answer's error element again in a step's diff; the view doesn't",
            fails: [
                "after step 1 (typeMath), its diff: /11",
                "after step 4 (typeMath), its diff: /11",
                "after step 7 (typeMath), its diff: /11",
                "after step 10 (typeMath), its diff: /11",
            ],
        },
    ],
    [
        "principles/lists.md: numItems follows the number of items as it changes",
        {
            ref: "#3739",
            reason: "the bridge sends the error element again in a step's diff; the view doesn't",
            fails: ["after step 1 (typeMath), its diff: /13"],
        },
    ],
    [
        "principles/placement.md: an extend of a group, and an extend of that, show its repeat's items as their number changes, from none",
        {
            ref: "#3739",
            reason: "the bridge sends the error element again in a step's diff; the view doesn't",
            fails: ["after step 3 (typeMath), its diff: /8"],
        },
    ],
    [
        "tags/collect.md: a collect follows a repeat's count, and a repeat over it, and a collect of that",
        {
            ref: "#3739",
            reason: "the bridge sends the error element again in a step's diff; the view doesn't",
            fails: [
                "after step 1 (typeMath), its diff: /13",
                "after step 3 (typeMath), its diff: /13",
            ],
        },
    ],
    [
        "principles/references.md: an extend of a repeat and a reference to it follow it from no items",
        {
            ref: "#3739",
            reason: "the bridge sends a refused tag's error element again in a step's diff; the view doesn't",
            fails: [
                "after step 3 (typeMath), its diff: /9",
                "after step 5 (typeMath), its diff: /9",
            ],
        },
    ],
    [
        "tags/collect.md: a maxNumber from an input is followed as it and the count change",
        {
            ref: "#3739",
            reason: "the bridge sends the error element again in a step's diff; the view doesn't",
            fails: [
                "after step 2 (typeMath), its diff: /9",
                "after step 4 (typeMath), its diff: /9",
            ],
        },
    ],
    [
        "principles/references.md: extends of two repeats that read each other follow them from no items",
        {
            ref: "#3739",
            reason: "the bridge sends a refused tag's error element again in a step's diff; the view doesn't",
            fails: [
                "after step 1 (typeMath), its diff: /8",
                "after step 2 (typeMath), its diff: /8",
            ],
        },
    ],
    [
        "principles/references.md: an extend, a copy and a bare reference of a repeat follow the input its attributes read",
        {
            ref: "#3739",
            reason: "the bridge sends a refused tag's error element again in a step's diff; the view doesn't",
            fails: ["after step 1 (typeMath), its diff: /8"],
        },
    ],
    [
        "principles/repeats.md: an extend of an iteration is blank while it is withheld, and follows it back",
        {
            ref: "#3739",
            reason: "the bridge sends a refused tag's error element again in a step's diff; the view doesn't",
            fails: [
                "after step 1 (typeMath), its diff: /10",
                "after step 2 (typeMath), its diff: /10",
            ],
        },
    ],
    [
        "tags/repeat.md: the iterations follow a for whose lists change length",
        {
            ref: "#3739",
            reason: "the bridge sends a refused tag's error element again in a step's diff; the view doesn't",
            fails: [
                "after step 1 (typeMath), its diff: /9",
                "after step 2 (typeMath), its diff: /9",
                "after step 3 (typeMath), its diff: /9",
            ],
        },
    ],
    [
        "tags/collect.md: a collect follows what it collects as it changes",
        {
            ref: "#3739",
            reason: "the bridge sends the error element again in a step's diff; the view doesn't",
            fails: [
                "after step 1 (typeMath), its diff: /17",
                "after step 2 (typeMath), its diff: /17",
                "after step 3 (typeMath), its diff: /17",
            ],
        },
    ],
    [
        "tags/repeat.md: a group holding a repeat gives its iterations as items, as they change",
        {
            ref: "#3739",
            reason: "the bridge sends a refused tag's error element again in a step's diff; the view doesn't",
            fails: ["after step 1 (typeMath), its diff: /7"],
        },
    ],
    [
        "principles/copies.md: a copy of a repeat of answers has answers of its own, and reads the same values",
        {
            ref: "#3739",
            reason: "the bridge sends the refused copy's error element again in a step's diff; the view doesn't",
            fails: ["after step 3 (typeMath), its diff: /5"],
        },
    ],
    [
        "principles/references.md: an extend of a repeat, and of a paragraph holding it, follow its values",
        {
            ref: "#3739",
            reason: "the bridge sends the refused extend's error element again in a step's diff; the view doesn't",
            fails: [
                "after step 1 (typeMath), its diff: /5",
                "after step 2 (typeMath), its diff: /5",
            ],
        },
    ],
    [
        "principles/interaction.md: a vector of three dimensions dragged by two coordinates keeps its third",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: [
                "after the load: /elements/2/data/props/numericalEndpoints/0/2",
                "after step 1 (drag), its diff: /2/changedState/numericalEndpoints/0/2",
                "after step 1 (drag): /elements/2/data/props/numericalEndpoints/0/2",
                "after step 2 (drag): /elements/2/data/props/numericalEndpoints/0/2",
                "after step 3 (drag): /elements/2/data/props/numericalEndpoints/0/2",
            ],
        },
    ],
    [
        "principles/values.md: a vector's displacement or xs comes before its content, and x, y and z before both",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: ["after the load: /elements/7/data/props/latex"],
        },
    ],
    [
        "tags/point.md: three coordinates",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: ["after the load: /elements/1/data/props/coordsLatex"],
        },
    ],
    [
        "tags/point.md: one value is a point of one dimension",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: ["after the load: /elements/1/data/props/coordsLatex"],
        },
    ],
    [
        "tags/point.md: xs or coords of one value is a point of one dimension",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: ["after the load: /elements/1/data/props/coordsLatex"],
        },
    ],
    [
        "tags/point.md: z after a shorter xs leaves the coordinates between at 0",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: ["after the load: /elements/1/data/props/coordsLatex"],
        },
    ],
    [
        "tags/point.md: a single value x overrides entirely isn't used, with a warning",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: ["after the load: /elements/1/data/props/coordsLatex"],
        },
    ],
    [
        "tags/point.md: the third coordinate of a point of three dimensions",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: ["after the load: /elements/1/data/props/coordsLatex"],
        },
    ],
    [
        "tags/point.md: numDimensions of points of one and three dimensions",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: ["after the load: /elements/1/data/props/coordsLatex"],
        },
    ],
    [
        "tags/vector.md: pieces with different numbers of coordinates give no value, with a warning",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: ["after the load: /elements/1/data/props/latex"],
        },
    ],
    [
        "tags/vector.md: an x giving two components and a head with three give no value, and a tail that isn't coordinates gives only its own warning",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: ["after the load: /elements/1/data/props/latex"],
        },
    ],
    [
        "tags/vector.md: one value is a vector of one dimension; three, of three",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: ["after the load: /elements/1/data/props/latex"],
        },
    ],
    [
        "tags/vector.md: a z written on a vector of a point in the plane stays its own when dragged, and a vector of one dimension drags along its axis",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: [
                "after the load: /elements/3/data/props/numericalEndpoints/0/2",
                "after step 1 (drag), its diff: /3/changedState/numericalEndpoints/0/2",
                "after step 1 (drag): /elements/3/data/props/numericalEndpoints/0/2",
                "after step 2 (drag), its diff: /4/changedState/numericalEndpoints/0/1",
                "after step 2 (drag): /elements/3/data/props/numericalEndpoints/0/2",
            ],
        },
    ],
    [
        "tags/vector.md: the parts and components as properties",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: ["after the load: /elements/2/data/props/latex"],
        },
    ],
    [
        "tags/vector.md: a vector with parts that aren't numbers shows its math and isn't drawn",
        {
            ref: "#2989",
            reason: "the bridge draws a point's or a vector's first two coordinates; the view draws as many as it has, and a vector with no value as the blank",
            fails: [
                "after the load: /elements/2/data/props/numericalEndpoints/0/1",
            ],
        },
    ],
]);

/**
 * Fields of an element's `data` (and props of its `props`) the view does
 * not compare, each with why. `htmlId`: the bridge's is an interim rule
 * (#3354, a bare `name` when it is unique in the table); the view's comes
 * from the core's own name resolution, as the JavaScript core's
 * `getRendererId` (`tests/html_ids.rs`), so the two differ by design until
 * the bridge is retired.
 */
const NOT_COMPARED: Map<string, string> = new Map([
    ["htmlId", "the bridge's rule is interim (#3354); the view resolves names"],
]);

/** `value` without the fields of `NOT_COMPARED`, wherever an element's
 * data or props appear. */
function withoutUncompared(value: any): any {
    if (Array.isArray(value)) return value.map(withoutUncompared);
    if (typeof value !== "object" || value === null) return value;
    const out: any = {};
    for (const [k, v] of Object.entries(value)) {
        if (k === "data" && v && typeof v === "object") {
            out[k] = withoutUncompared(
                Object.fromEntries(
                    Object.entries(v).filter(([f]) => !NOT_COMPARED.has(f)),
                ),
            );
        } else if (
            (k === "props" || k === "changedState") &&
            v &&
            typeof v === "object"
        ) {
            out[k] = Object.fromEntries(
                Object.entries(v).filter(([p]) => !NOT_COMPARED.has(p)),
            );
            if (k === "changedState" && Object.keys(out[k]).length === 0) {
                delete out[k];
            }
        } else {
            out[k] = withoutUncompared(v);
        }
    }
    return out;
}

/** Props that name another element by its id. */
const ID_PROPS = new Set(["title", "captionChild"]);

type Source = {
    name: string;
    doenetML: string;
    steps?: Step[];
    variant?: number;
    /** Renderer actions sent after the steps, on the component a name
     * names: for the types no step drives (a solution's reveal). */
    actions?: { name: string; actionName: string; args?: object }[];
};

/** The API's flags for the bridge's display flags. */
function apiFlags(d: DisplayFlags) {
    return {
        showCorrectness: d.showCorrectness,
        showFeedback: d.showFeedback,
        showHints: d.showHints,
        solutionDisplayMode: d.solutionDisplayMode,
    };
}

/** JSON data as JSON sends it: NaN as null, no undefined fields. */
function asJson<T>(v: T): T {
    return JSON.parse(JSON.stringify(v));
}

/** A bridge element as the API sends it. */
function apiElement(e: any): any {
    if (e.type === "error") {
        const out: any = { type: "error", message: e.message, data: e.data };
        if (e.error_type) out.error_type = e.error_type;
        if (e.children?.length) out.children = e.children;
        return out;
    }
    return {
        type: "element",
        name: e.name,
        children: e.children,
        data: { id: e.data.id, props: e.data.props ?? {}, writable: [] },
    };
}

/** The bridge's flat DAST as the API sends it. */
function apiRoot(root: any) {
    const elements: Record<number, unknown> = {};
    root.elements.forEach((e: any, id: number) => {
        if (e) elements[id] = apiElement(e);
    });
    return asJson({ children: root.children, elements });
}

/** The bridge's updates as the API sends them. */
function apiUpdates(payload: Record<number, any>) {
    const out: Record<number, unknown> = {};
    for (const [id, u] of Object.entries(payload)) {
        const update: any = {};
        if (u.newFlatDastElement) {
            update.newFlatDastElement = apiElement(u.newFlatDastElement);
        }
        if (u.newChildren) update.newChildren = u.newChildren;
        if (u.changedState) update.changedState = u.changedState;
        out[Number(id)] = update;
    }
    return asJson(out);
}

/** The first place `a` and `b` differ, as a path; null when they are equal. */
function firstDifference(a: unknown, b: unknown): string | null {
    return difference(withoutUncompared(a), withoutUncompared(b));
}

function difference(a: unknown, b: unknown, at = ""): string | null {
    if (a === b) return null;
    if (
        typeof a !== "object" ||
        typeof b !== "object" ||
        a === null ||
        b === null ||
        Array.isArray(a) !== Array.isArray(b)
    ) {
        return `${at || "/"}: bridge ${JSON.stringify(a)?.slice(0, 200)}, view ${JSON.stringify(b)?.slice(0, 200)}`;
    }
    const keys = new Set([...Object.keys(a), ...Object.keys(b)]);
    for (const k of keys) {
        const d = difference((a as any)[k], (b as any)[k], `${at}/${k}`);
        if (d) return d;
    }
    return null;
}

/** The ids `root`'s elements name that it does not hold. */
function danglingIds(root: any): string[] {
    const out: string[] = [];
    const known = (id: unknown) =>
        typeof id !== "number" || root.elements[id] !== undefined;
    for (const [id, e] of Object.entries<any>(root.elements)) {
        for (const c of e.children ?? []) {
            if (typeof c !== "string" && !known(c.id)) {
                out.push(`${id} has child ${c.id}`);
            }
        }
        for (const [k, v] of Object.entries(e.data?.props ?? {})) {
            if (ID_PROPS.has(k) && !known(v)) out.push(`${id}.${k} = ${v}`);
        }
    }
    return out;
}

/** The html ids `root` gives more than one element. */
function sharedHtmlIds(root: any): string[] {
    const seen = new Set<string>();
    const shared = new Set<string>();
    for (const e of Object.values<any>(root.elements)) {
        const id = e.data?.htmlId;
        if (typeof id !== "string") continue;
        if (seen.has(id)) shared.add(id);
        seen.add(id);
    }
    return [...shared];
}

let ported: Set<string>;

/** How many diffs were compared, and how many of them changed something. */
let diffsCompared = 0;
let diffsChanging = 0;

/** The bridge-contract types `bridge` shows that the view does not port. */
function unported(bridge: CellsBridge): string[] {
    const out = new Set<string>();
    for (const id of bridge._sent.keys()) {
        const c = bridge._componentById.get(id);
        if (c === undefined) continue;
        const type = bridge.table.componentType(c);
        if (CONTRACTS[type] && !ported.has(type)) out.add(type);
    }
    return [...out];
}

type Outcome =
    | { kind: "compared"; differences: string[] }
    | { kind: "skipped"; why: string };

/** Load `source` under `display`, run its steps, and compare. */
async function compare(
    source: Source,
    display: DisplayFlags,
): Promise<Outcome> {
    let bridge: CellsBridge;
    try {
        bridge = await loadCellsDocument(
            normalizeDocumentDast(lezerToDast(source.doenetML)),
            { variant: source.variant },
        );
    } catch {
        return { kind: "skipped", why: "does not load" };
    }
    const core = bridge.core;
    try {
        bridge.display = display;
        core.view_enable(
            JSON.stringify(apiFlags(display)),
            JSON.stringify(bridge.words),
            Math.random(),
        );
        const differences: string[] = [];
        const compareRoots = (when: string) => {
            const ts = apiRoot(bridge.flatDast());
            const rs = JSON.parse(core.view_flat_dast_json()!);
            const d = firstDifference(ts, rs);
            if (d) differences.push(`${when}: ${d}`);
            for (const id of danglingIds(rs)) {
                differences.push(`${when}: dangling id, ${id}`);
            }
            for (const id of sharedHtmlIds(rs)) {
                differences.push(`${when}: html id ${id} on two elements`);
            }
        };
        compareRoots("after the load");
        const missing = unported(bridge);
        if (missing.length > 0) {
            return { kind: "skipped", why: missing.join(", ") };
        }
        for (const [i, step] of (source.steps ?? []).entries()) {
            if (step.do === "load" || step.do === "reload") break;
            const when = `after step ${i + 1} (${step.do})`;
            const id = bridge.resolveName(step.name);
            const c = bridge._componentById.get(id);
            if (c === undefined) break;
            const type = bridge.table.componentType(c);
            try {
                const places =
                    step.do === "choose"
                        ? placesChosenIn(bridge.flatDast(), id, type, step)
                        : undefined;
                for (const action of stepActions(
                    "cells",
                    step,
                    id,
                    type,
                    places,
                )) {
                    const { payload } = bridge.dispatch(
                        {
                            component: type,
                            componentIdx: action.componentIdx,
                            actionName: action.actionName,
                            args: action.args ?? {},
                        },
                        { strict: false },
                    );
                    const taken = core.view_take_diff_json();
                    diffsCompared++;
                    const rs = taken ? JSON.parse(taken).elements : {};
                    if (Object.keys(rs).length > 0) diffsChanging++;
                    const d = firstDifference(
                        apiUpdates(payload as Record<number, any>),
                        rs,
                    );
                    if (d) differences.push(`${when}, its diff: ${d}`);
                }
            } catch {
                break;
            }
            compareRoots(when);
            const now = unported(bridge);
            if (now.length > 0) {
                return { kind: "skipped", why: now.join(", ") };
            }
        }
        for (const [i, a] of (source.actions ?? []).entries()) {
            const id = bridge.resolveName(a.name);
            const c = bridge._componentById.get(id);
            if (c === undefined) break;
            const { payload } = bridge.dispatch(
                {
                    component: bridge.table.componentType(c),
                    componentIdx: id,
                    actionName: a.actionName,
                    args: a.args ?? {},
                },
                { strict: true },
            );
            const taken = core.view_take_diff_json();
            diffsCompared++;
            const rs = taken ? JSON.parse(taken).elements : {};
            if (Object.keys(rs).length > 0) diffsChanging++;
            const when = `after action ${i + 1} (${a.actionName})`;
            const d = firstDifference(
                apiUpdates(payload as Record<number, any>),
                rs,
            );
            if (d) differences.push(`${when}, its diff: ${d}`);
            compareRoots(when);
        }
        return { kind: "compared", differences };
    } finally {
        core.free();
    }
}

const CASES: Source[] = readCaseFiles().flatMap(({ file, cases }) =>
    cases.map((c) => ({
        name: `${file}: ${c.name}`,
        doenetML: c.doenetML,
        steps: c.steps,
        variant: c.variants?.[0],
    })),
);

/** Documents whose elements change by the actions of the types ported,
 * so that the diffs are compared before any input type is. */
const ACTED: Source[] = [
    {
        name: "a solution revealed, closed and revealed again",
        doenetML: `<p>Before</p>
<solution name="s"><p>Inside <em>it</em></p><p>And more</p></solution>
<p>After</p>`,
        actions: [
            { name: "s", actionName: "revealSolution" },
            { name: "s", actionName: "closeSolution" },
            { name: "s", actionName: "revealSolution" },
        ],
    },
    {
        name: "a collapsible section opened and closed",
        doenetML: `<section name="sec" collapsible><title>Title</title><p>Body</p></section>
<aside name="a"><title>Aside</title><p>Inside</p></aside>
<proof name="pf"><p>Proved</p></proof>`,
        actions: [
            { name: "sec", actionName: "revealSection" },
            { name: "a", actionName: "revealSection" },
            { name: "pf", actionName: "revealSection" },
            { name: "sec", actionName: "closeSection" },
        ],
    },
    {
        name: "a hint opened and closed",
        doenetML: `<hint name="h"><title>Try this</title><p>Look closer</p></hint>`,
        actions: [
            { name: "h", actionName: "toggle", args: { open: true } },
            { name: "h", actionName: "toggle", args: { open: false } },
        ],
    },
];

const EXAMPLES: Source[] = examplesInFiles(docsFiles())
    .filter((e) => !e.meta.includes(EXPECT_ERROR_MARKER))
    .map((e) => ({ name: exampleName(e), doenetML: e.source }));

beforeAll(async () => {
    CellsBridge.strict = false;
    await initCellsCore(
        fs.readFileSync(
            path.resolve(
                import.meta.dirname,
                "../../../../cells-core/pkg/cells_wasm_bg.wasm",
            ),
        ),
    );
    ported = new Set(JSON.parse(Core.view_ported_tags_json()));
});

/** Every difference of `sources` under `display`, and how many compared. */
async function differencesOf(sources: Source[], display: DisplayFlags) {
    const out: string[] = [];
    let compared = 0;
    for (const source of sources) {
        const outcome = await compare(source, display);
        if (outcome.kind === "skipped") continue;
        compared++;
        const allowed = ALLOWED.get(source.name);
        if (allowed) {
            const problem = namedFailuresProblem(
                outcome.differences,
                allowed,
                `ALLOWED "${source.name}"`,
            );
            if (problem) out.push(`${source.name}: ${problem}`);
            continue;
        }
        if (outcome.differences.length === 0) continue;
        out.push(`${source.name}:\n  ${outcome.differences.join("\n  ")}`);
    }
    return { out, compared };
}

describe("the cells core's flat DAST against the bridge's (ADR 0120, step 5)", () => {
    it("sends what the bridge sends", async () => {
        const { out, compared } = await differencesOf(
            [...ACTED, ...CASES, ...EXAMPLES],
            SHOW_EVERYTHING,
        );
        console.log(
            `view parity: ${compared} sources compared, ${diffsCompared} diffs`,
        );
        expect(out).toEqual([]);
        expect(compared).toBeGreaterThanOrEqual(COMPARED_AT_LEAST);
        // The diffs are compared, not only the whole flat DAST.
        expect(diffsChanging).toBeGreaterThan(0);
    }, 600_000);

    it("sends what the bridge sends under exam flags", async () => {
        const { out } = await differencesOf([...ACTED, ...CASES], EXAM);
        expect(out).toEqual([]);
    }, 600_000);
});
