/**
 * The cells document through the core API alone (ADR 0120, migration step
 * 3): load, the reads, state, the host's calls, requests, verbs and credit.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import { fileURLToPath } from "node:url";
import {
    loadCore,
    NotRenderedError,
    type Update,
    type DoenetCore,
    type DoenetDocument,
    type Element,
} from "../src";

const WASM = fileURLToPath(
    new URL("../../cells-core/pkg-test/cells_wasm_bg.wasm", import.meta.url),
);

let core: DoenetCore;
beforeAll(async () => {
    core = await loadCore({ wasm: fs.readFileSync(WASM) });
});

/** The props an `editableProperties` names. */
function names(editable: { property: string }[]): string[] {
    return editable.map(({ property }) => property);
}

/** The elements a result's changes send whole, by type. */
function named(result: Update, name: string): Element[] {
    return Object.values(result.tree?.elements ?? {}).flatMap((u) =>
        "element" in u &&
        u.element.kind === "component" &&
        u.element.type === name
            ? [u.element]
            : [],
    );
}

describe("load", () => {
    it("returns the whole flat DAST as a diff from an empty document", () => {
        const doc = core.createDocument();
        const result = doc.load({
            source: `<p name="p">Hello <math name="m">x+1</math></p>`,
        });
        expect(result.ok).toBe(true);
        // The root, the document element, is among them (A2).
        const tree = doc.getTree();
        expect(result.tree?.elements[tree.root]).toHaveProperty("element");
        expect(named(result, "p")).toHaveLength(1);
        const [math] = named(result, "math");
        expect(math.kind === "component" && math.properties).toHaveProperty(
            "latex",
        );
        // The whole of it is what `getTree` holds.
        const flat = doc.getTree();
        expect(Object.keys(flat.elements).sort()).toEqual(
            Object.keys(result.tree!.elements).sort(),
        );
        expect(result.diagnostics).toEqual([]);
        expect(result.snapshotChanged).toBe(false);
        doc.dispose();
    });

    it("returns no diff from a document that does not render", () => {
        const doc = core.createDocument({ render: false });
        const result = doc.load({ source: `<number name="n">3</number>` });
        expect(result.ok).toBe(true);
        expect(result.tree).toBeUndefined();
        doc.dispose();
    });

    it("lists the external references it was not given, and expands those it was", () => {
        const doc = core.createDocument();
        const source = `<p copy="doenet:abc" />`;
        const missing = doc.load({ source });
        expect(missing.unresolvedExternals).toEqual([
            expect.objectContaining({ uri: "doenet:abc" }),
        ]);
        const given = doc.load({
            source,
            externals: { "doenet:abc": `<p>Fetched</p>` },
        });
        expect(given.unresolvedExternals).toBeUndefined();
        expect(JSON.stringify(given.tree)).toContain("Fetched");
        doc.dispose();
    });

    it("reports the document's diagnostics", () => {
        const doc = core.createDocument();
        const result = doc.load({ source: `<p>$nowhere</p>` });
        expect(result.diagnostics?.length).toBeGreaterThan(0);
        expect(doc.getDiagnostics()).toEqual(result.diagnostics);
        doc.dispose();
    });
});

describe("reads", () => {
    const source = `<section name="s"><title>T</title><number name="n">5</number><boolean name="b">true</boolean></section>`;

    it("resolves a path to a component, and says when nothing answers", () => {
        const doc = core.createDocument({ render: false });
        doc.load({ source });
        const found = doc.resolvePath("$s.n");
        expect(found).toEqual({
            status: "resolved",
            component: expect.objectContaining({ componentType: "number" }),
        });
        expect(doc.resolvePath([{ name: "s", index: [] }])).toMatchObject({
            status: "resolved",
        });
        expect(doc.resolvePath("nowhere")).toEqual({ status: "notFound" });
        doc.dispose();
    });

    it("reads a substitute's value, a text's as text (#4754)", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<substitute name="m" match="x" replacement="y">x+1</substitute>
<substitute name="n" match="x" replacement="2">x</substitute>
<substitute name="t" type="text" match="x" replacement="3">x</substitute>
<substitute name="c" copy="$m" type="text"/>`,
        });
        const value = (name: string) => {
            const found = doc.resolvePath(name);
            if (found.status !== "resolved") throw Error(name);
            return doc.readProperties(found.component.component, ["value"]);
        };
        expect(value("m")).toEqual({ value: "y + 1" });
        expect(value("n")).toEqual({ value: 2 });
        expect(value("t")).toEqual({ value: "3" });
        expect(value("c")).toEqual({ value: "y+1" });
        doc.dispose();
    });

    it("reads children and public properties, by the schema's types", () => {
        const doc = core.createDocument({ render: false });
        doc.load({ source });
        const s = doc.resolvePath("s");
        if (s.status !== "resolved") throw Error("no s");
        const types = doc
            .getChildren(s.component.component)
            .map((c) => c.componentType);
        expect(types).toEqual(
            expect.arrayContaining(["title", "number", "boolean"]),
        );
        const n = doc.resolvePath("n");
        const b = doc.resolvePath("b");
        if (n.status !== "resolved" || b.status !== "resolved") {
            throw Error("no n or b");
        }
        expect(
            doc.readProperties(n.component.component, ["value", "notAProp"]),
        ).toEqual({ value: 5 });
        expect(doc.readProperties(b.component.component, ["value"])).toEqual({
            value: true,
        });
        doc.dispose();
    });

    it("refuses a property a pruned document does not compute, and reads it unpruned", () => {
        const source = `<number name="n">5</number>`;
        const rendering = core.createDocument();
        rendering.load({ source });
        const n = rendering.resolvePath("n");
        if (n.status !== "resolved") throw Error("no n");
        const idx = n.component.component;
        // What a renderer reads is computed.
        expect(rendering.readProperties(idx, ["value"])).toEqual({ value: 5 });
        // Some property no renderer reads is not, and is refused by name.
        // A `<number>`'s `fixed` and `fixLocation` are, outside a graph.
        const names = ["fixed", "fixLocation"];
        expect(() => rendering.readProperties(idx, names)).toThrow(
            /pruned[^]*render: false/,
        );
        const reading = core.createDocument({ render: false });
        reading.load({ source });
        expect(reading.readProperties(idx, names)).toEqual({
            fixed: false,
            fixLocation: false,
        });
        rendering.dispose();
        reading.dispose();
    });

    it("tells its variant and structure", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<variantControl numVariants="3"/><selectFromSequence name="n" length="100"/>`,
            variantIndex: 2,
        });
        expect(doc.variant).toMatchObject({ index: 2, count: 3 });
        expect(doc.getDocumentStructure().allPossibleVariants).toHaveLength(3);
        doc.dispose();
    });
});

describe("state and the host's calls", () => {
    const source = `<textInput name="t" prefill="start"/><p name="p">$t</p>`;

    it("saves its state in the envelope, which a load restores", () => {
        const doc = core.createDocument();
        doc.load({ source, attempt: { attemptNumber: 2 } });
        const saved = doc.snapshot();
        expect(saved).toMatchObject({
            coreKind: "cells",
            variantIndex: 1,
            attempt: { attemptNumber: 2 },
        });
        expect(saved.data_format_version).toMatch(/^cells-/);
        const again = core.createDocument();
        expect(again.load({ source, snapshot: saved }).ok).toBe(true);
        expect(again.snapshot().state).toEqual(saved.state);
        doc.dispose();
        again.dispose();
    });

    it("refuses another core's state, and loads fresh with why", () => {
        const doc = core.createDocument();
        const result = doc.load({
            source,
            // The JavaScript core's state, which names no core.
            snapshot: {
                data_format_version: "0.8.0",
                coreState: "{}",
            } as any,
        });
        expect(result.ok).toBe(true);
        expect(result.diagnostics?.[0]).toMatchObject({
            type: "warning",
            message: expect.stringContaining("another core"),
        });
        const refused = doc.restore({
            ...doc.snapshot(),
            release: "another",
        });
        expect(refused.ok).toBe(false);
        doc.dispose();
    });

    it("returns what a flag hides as a diff, and only that", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<p>Before</p><hint name="h"><p>A hint</p></hint>`,
        });
        const hidden = doc.setFlags({ showHints: false });
        expect(hidden.ok).toBe(true);
        expect(Object.keys(hidden.tree!.elements).length).toBeGreaterThan(0);
        expect(JSON.stringify(doc.getTree())).not.toContain("A hint");
        // Setting it again changes nothing.
        expect(doc.setFlags({ showHints: false }).tree).toEqual({
            elements: {},
        });
        doc.dispose();
    });

    it("draws as the draw flags say: every graph by its renderer, every cascade's steps", () => {
        const doc = core.createDocument();
        const source = `<graph name="g" renderer="doenet"/><cascade name="c"><section><answer>x</answer></section><section><p>two</p></section></cascade>`;
        doc.load({ source });
        const props = (name: string) => {
            const r = doc.resolvePath(name);
            if (r.status !== "resolved") throw Error(name);
            const e = doc.getTree().elements[r.component.component];
            return e?.kind === "component" ? e.properties : undefined;
        };
        const hidden = JSON.stringify(doc.getTree());
        expect(hidden).not.toContain("two");
        const result = doc.setFlags({
            graphRenderer: "prefigure",
            revealCascades: true,
        });
        expect(result.ok).toBe(true);
        // What a graph drawn by PreTeXt's renderer is sent (its
        // `prefigureXML`) is #2952's; the flag is taken.
        expect(props("g")).toBeDefined();
        expect(JSON.stringify(doc.getTree())).toContain("two");
        doc.dispose();
    });

    it("loads another variant, and a new locale at the same state", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<variantControl numVariants="2"/><selectFromSequence name="n" length="100"/>`,
        });
        expect(doc.variant.index).toBe(1);
        expect(doc.setVariant(2).ok).toBe(true);
        expect(doc.variant.index).toBe(2);
        const relocated = doc.setLocale({ locale: "en", resources: {} });
        expect(relocated.ok).toBe(true);
        // The same document in the same language sends nothing new.
        expect(relocated.tree).toEqual({ elements: {} });
        doc.dispose();
    });
});

describe("a document that does not render", () => {
    it("refuses a flat DAST read, and turns no view on", () => {
        const doc = core.createDocument({ render: false });
        expect(
            doc.load({ source: `<math name="m">x+1</math>` }).tree,
        ).toBeUndefined();
        expect(() => doc.getTree()).toThrow(NotRenderedError);
        try {
            doc.getTree();
        } catch (e) {
            expect((e as NotRenderedError).code).toBe("notRendered");
        }
        // The read left the view off: the next call still returns no diff,
        // and the core holds no flat DAST.
        expect(doc.setFlags({ showHints: false }).tree).toBeUndefined();
        const bridge = (
            doc as unknown as {
                _bridge: {
                    core: { view_tree_json(): string | undefined };
                };
            }
        )._bridge;
        expect(bridge.core.view_tree_json()).toBeFalsy();
        doc.dispose();
    });
});

describe("a panic", () => {
    it("is the fatal result of the call that met it, until a reload", () => {
        const doc = core.createDocument();
        const source = `<p name="p">hi</p>`;
        doc.load({ source });
        const saved = doc.snapshot();
        // The test build's deliberate panic, reached through the document's
        // core: no call of the API panics on purpose.
        const bridge = (doc as any)._bridge;
        const result = (doc as any)._run(() =>
            bridge.core.panic_for_test("on purpose"),
        );
        expect(result.ok).toBe(false);
        expect(result.failure.message).toContain("stopped");
        expect(doc.setFlags({ showHints: false })).toBe(result);
        expect(() => doc.getTree()).toThrow(/load the document again/);
        doc.dispose();
    });

    it("leaves a new document to load from the saved state once the core restarted", async () => {
        // The restart's new instance is ready after a turn of the event loop.
        await new Promise((r) => setTimeout(r, 0));
        const doc = core.createDocument();
        expect(doc.load({ source: `<p name="p">again</p>` }).ok).toBe(true);
        doc.dispose();
    });

    it("is what the stack running out in the core is too (#3939)", async () => {
        const doc = core.createDocument();
        doc.load({ source: `<p name="p">hi</p>` });
        const generation = (doc as any)._core.generation();
        const result = (doc as any)._run(() => {
            throw new RangeError("Maximum call stack size exceeded");
        });
        expect(result.failure.code).toBe("cells-fatal");
        expect((doc as any)._core.generation()).toBeGreaterThan(generation);
        doc.dispose();
        await new Promise((r) => setTimeout(r, 0));
        const next = core.createDocument();
        expect(next.load({ source: `<p name="p">again</p>` }).ok).toBe(true);
        // Any other range error is the call's own, and stops nothing.
        const refused = (next as any)._run(() => {
            throw new RangeError("Invalid array length");
        });
        expect(refused.failure.code).not.toBe("cells-fatal");
        next.dispose();
    });
});

describe("property requests", () => {
    /** The component a path names. */
    function idOf(doc: DoenetDocument, path: string): number {
        const r = doc.resolvePath(path);
        if (r.status !== "resolved") throw Error(`${path} ${r.status}`);
        return r.component.component;
    }

    /** The element `id` as the flat DAST has it. */
    function element(doc: DoenetDocument, id: number) {
        const e = doc.getTree().elements[id];
        if (e?.kind !== "component") throw Error(`${id} is no element`);
        return e;
    }

    it("writes an input's value in the encoding it is read in, and lists what is writable", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<mathInput name="mi"/><textInput name="ti"/><booleanInput name="bi"/><math name="m">x</math>`,
        });
        const [mi, ti, bi, m] = ["mi", "ti", "bi", "m"].map((p) =>
            idOf(doc, p),
        );
        expect(names(element(doc, mi).editableProperties)).toContain("value");
        // A math's value is computed from what is written; only where it
        // is drawn in a graph does its anchor take a request. Here it is
        // in none: its anchor is a constant nothing draws or drags (ADR
        // 0019), as a text's out of a graph.
        expect(names(element(doc, m).editableProperties)).toEqual([]);
        const result = doc.request([
            { component: mi, property: "value", value: "x+1" },
            { component: ti, property: "value", value: "hello" },
            { component: bi, property: "value", value: true },
        ]);
        expect(result.ok).toBe(true);
        expect(result.snapshotChanged).toBe(true);
        expect(result.refusedRequests).toEqual([]);
        expect(doc.readProperties(mi, ["value"])).toEqual({ value: "x + 1" });
        expect(doc.readProperties(ti, ["value"])).toEqual({ value: "hello" });
        expect(doc.readProperties(bi, ["value"])).toEqual({ value: true });
        doc.dispose();
    });

    it("refuses what may not be written, with why", () => {
        const source = `<math name="m">x</math><mathInput name="mi"/><graph><point name="p" fixed>(1,2)</point><point name="q">(3,4)</point></graph>`;
        // What is writable is read from the flat DAST, so from a document
        // that renders; the requests go to one that computes every prop.
        const shown = core.createDocument();
        shown.load({ source });
        const doc = core.createDocument({ render: false });
        doc.load({ source });
        const [m, mi, p, q] = ["m", "mi", "p", "q"].map((n) => idOf(doc, n));
        expect(names(element(shown, q).editableProperties)).toEqual(
            expect.arrayContaining(["x", "y"]),
        );
        expect(names(element(shown, p).editableProperties)).not.toContain("x");
        shown.dispose();
        const result = doc.request([
            { component: m, property: "value", value: "y" },
            { component: mi, property: "nonsense", value: 1 },
            { component: mi, property: "value", value: { x: 1 } },
            { component: p, property: "x", value: 5 },
        ]);
        expect(result.ok).toBe(true);
        expect(result.snapshotChanged).toBe(false);
        expect(result.refusedRequests).toEqual([
            { component: m, property: "value", reason: "notEditable" },
            { component: mi, property: "nonsense", reason: "notEditable" },
            { component: mi, property: "value", reason: "invalidValue" },
            { component: p, property: "x", reason: "fixed" },
        ]);
        doc.dispose();
    });

    it("says what is fixed is, where its cells are another's: a reference in a fixed graph, a polygon over a repeat (#5802)", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<graph>
                <point name="q">(3,4)</point><point name="d" draggable="false">(1,1)</point>
                <repeat name="r" for="0 1 2" valueName="v"><point x="$v" y="$v^2"/></repeat>
                <polygon name="pg" fixed vertices="$r"/>
                <text name="t" anchor="(1,2)">a</text>
            </graph>
            <graph name="held" fixed>$q$t</graph>`,
        });
        const at = (path: string) => idOf(doc, path);
        const reasons = (
            changes: { component: number; property: string; value: unknown }[],
        ) =>
            changes.map(
                (change) =>
                    doc.request([change] as any).refusedRequests[0]?.reason,
            );
        const moves = (q: number, pg: number, t: number) => [
            { component: q, property: "coords", value: [5, 6] },
            {
                component: pg,
                property: "vertices",
                value: [
                    [1, 0],
                    [2, 1],
                    [3, 4],
                ],
            },
            { component: t, property: "anchor", value: [5, 6] },
        ];
        expect(reasons(moves(at("held[1]"), at("pg"), at("held[2]")))).toEqual([
            "fixed",
            "fixed",
            "fixed",
        ]);
        // One that its `draggable` alone holds is no fixed one.
        expect(
            reasons([
                { component: at("d"), property: "coords", value: [5, 6] },
            ]),
        ).toEqual(["notEditable"]);
        doc.dispose();
    });

    it("moves a point", () => {
        const doc = core.createDocument();
        doc.load({ source: `<graph><point name="q">(3,4)</point></graph>` });
        const q = idOf(doc, "q");
        doc.request([
            { component: q, property: "x", value: 5 },
            { component: q, property: "y", value: -1 },
        ]);
        expect(doc.readProperties(q, ["x", "y"])).toEqual({ x: 5, y: -1 });
        doc.dispose();
    });

    it("moves a point with one coordinate fixed by the other, and lists its coordinates writable (#3812)", () => {
        const source = `<number name="a">1</number><graph><point name="P">($a, <number fixed>0.5</number>)</point></graph>`;
        const shown = core.createDocument();
        shown.load({ source });
        expect(
            names(element(shown, idOf(shown, "P")).editableProperties),
        ).toEqual(expect.arrayContaining(["coords"]));
        shown.dispose();
        const doc = core.createDocument({ render: false });
        doc.load({ source });
        const [a, P] = ["a", "P"].map((n) => idOf(doc, n));
        const result = doc.request([
            { component: P, property: "coords", value: [6, 3] },
        ]);
        expect(result.refusedRequests).toEqual([]);
        expect(doc.readProperties(a, ["value"])).toEqual({ value: 6 });
        expect(doc.readProperties(P, ["x", "y"])).toEqual({ x: 6, y: 0.5 });
        doc.dispose();
    });

    it("refuses every change, and writes nothing, on a read-only document", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<mathInput name="mi"/><answer name="a">x</answer>`,
            flags: { readOnly: true },
        });
        const mi = idOf(doc, "mi");
        expect(element(doc, mi).editableProperties).toEqual([]);
        expect(
            doc.request([{ component: mi, property: "value", value: "x" }])
                .refusedRequests,
        ).toEqual([{ component: mi, property: "value", reason: "readOnly" }]);
        expect(doc.submit().ok).toBe(false);
        doc.dispose();
    });

    it("works out writable after a tick only for what the tick touched, not the whole document", () => {
        const doc = core.createDocument();
        const points = Array.from(
            { length: 30 },
            (_, i) => `<point name="p${i}">(${i},0)</point>`,
        ).join("");
        doc.load({
            source: `<textInput name="t"/><graph>${points}</graph>`,
        });
        const t = idOf(doc, "t");
        const cells = doc as unknown as {
            _writable: (...args: unknown[]) => unknown;
        };
        const writable = cells._writable.bind(doc);
        const asked: unknown[] = [];
        cells._writable = (bridge: unknown, c: unknown) => {
            asked.push(c);
            return writable(bridge, c);
        };
        doc.request([{ component: t, property: "immediateValue", value: "a" }]);
        // The text input's own, at most: none of the points it left alone.
        expect(asked.length).toBeLessThanOrEqual(1);
        doc.dispose();
    });

    it("sends what became writable in the diff", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<booleanInput name="b"/><graph><point name="q" fixed="$b">(3,4)</point></graph>`,
        });
        const [b, q] = ["b", "q"].map((n) => idOf(doc, n));
        expect(names(element(doc, q).editableProperties)).toContain("x");
        const result = doc.request([
            { component: b, property: "value", value: true },
        ]);
        const update = result.tree?.elements[q]?.element;
        expect(
            update?.kind === "component" && names(update.editableProperties),
        ).toEqual(expect.not.arrayContaining(["x"]));
        doc.dispose();
    });
    it("takes an edit typed into a math input on a document that renders", () => {
        const doc = core.createDocument();
        doc.load({ source: `<mathInput name="mi"/>` });
        const mi = idOf(doc, "mi");
        const typed = doc.request([
            { component: mi, property: "immediateValue", value: "x+" },
        ]);
        expect(typed.refusedRequests).toEqual([]);
        expect(typed.snapshotChanged).toBe(true);
        doc.request([{ component: mi, property: "value", value: "x+1" }]);
        expect(doc.readProperties(mi, ["value"])).toEqual({ value: "x + 1" });
        doc.dispose();
    });

    it("keeps an edit typed apart from the value until it is entered", () => {
        const source = `<textInput name="ti"/><mathInput name="mi"/><text name="t">$ti</text>`;
        const shown = core.createDocument();
        shown.load({ source });
        const doc = core.createDocument({ render: false });
        doc.load({ source });
        const [ti, mi, t] = ["ti", "mi", "t"].map((p) => idOf(doc, p));
        expect(names(element(shown, ti).editableProperties)).toContain(
            "immediateValue",
        );
        expect(names(element(shown, mi).editableProperties)).toContain(
            "immediateValue",
        );
        shown.dispose();
        const typed = doc.request([
            { component: ti, property: "immediateValue", value: "hel" },
            { component: mi, property: "immediateValue", value: "x+" },
        ]);
        expect(typed.refusedRequests).toEqual([]);
        expect(typed.snapshotChanged).toBe(true);
        expect(doc.readProperties(ti, ["value", "immediateValue"])).toEqual({
            value: "",
            immediateValue: "hel",
        });
        expect(doc.readProperties(t, ["value"])).toEqual({ value: "" });
        expect(doc.readProperties(mi, ["value"])).toEqual({ value: null });
        // Entered: a request for `value`.
        doc.request([{ component: ti, property: "value", value: "hello" }]);
        expect(doc.readProperties(ti, ["value", "immediateValue"])).toEqual({
            value: "hello",
            immediateValue: "hello",
        });
        expect(doc.readProperties(t, ["value"])).toEqual({ value: "hello" });
        expect(
            doc.request([
                { component: ti, property: "immediateValue", value: 3 },
            ]).refusedRequests,
        ).toEqual([
            {
                component: ti,
                property: "immediateValue",
                reason: "invalidValue",
            },
        ]);
        doc.dispose();
    });

    // #3597: what a math input's editor holds, read as the input reads it.
    // The LaTeX typed goes with the edit (#3627): the box holds it as
    // typed, even where it can't be read, which is the blank, and
    // unrounded. (`rawRendererValue` is planned where it is read.)
    it("sends the LaTeX typed into a math input with its edit, which the box holds as typed", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<mathInput name="mi" displayDigits="5"/><p>$mi.rawRendererValue</p>`,
        });
        const mi = idOf(doc, "mi");
        const read = () =>
            doc.readProperties(mi, ["rawRendererValue", "immediateValue"]);
        doc.request([
            {
                component: mi,
                property: "immediateValue",
                value: { latex: "x-y@" },
            },
        ]);
        expect(read()).toEqual({
            rawRendererValue: "x-y@",
            immediateValue: "＿",
        });
        doc.request([
            {
                component: mi,
                property: "immediateValue",
                value: { latex: "345.15389319x" },
            },
        ]);
        expect(read().rawRendererValue).toBe("345.15389319x");
        doc.dispose();
    });

    // An input bound to a math that is constant (a formula with nothing to
    // change it) takes what is typed as its edit, as any math input does
    // (#3627), and so does one bound to a number (#3460).
    it("takes a typed edit into an input bound to a constant formula", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<math name="m" simplify>1+<math>3x</math></math><mathInput name="mi" bindValueTo="$m"/><number name="n">1</number><mathInput name="mn" bindValueTo="$n"/>`,
        });
        const mi = idOf(doc, "mi");
        doc.request([
            {
                component: mi,
                property: "immediateValue",
                value: { latex: "xy" },
            },
        ]);
        expect(doc.readProperties(mi, ["value", "immediateValue"])).toEqual({
            value: "3 x + 1",
            immediateValue: "x y",
        });
        const mn = idOf(doc, "mn");
        expect(
            doc.request([
                {
                    component: mn,
                    property: "immediateValue",
                    value: { latex: "5" },
                },
            ]).snapshotChanged,
        ).toBe(true);
        expect(doc.readProperties(mn, ["value", "immediateValue"])).toEqual({
            value: 1,
            immediateValue: 5,
        });
        doc.dispose();
    });

    it("takes a math as the LaTeX a math input's editor holds", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<mathInput name="mi" prefill="3"/><mathInput name="mf" functionSymbols="h"/><number name="n">1</number><mathInput name="mn" bindValueTo="$n"/>`,
        });
        const [mi, mf, mn] = ["mi", "mf", "mn"].map((p) => idOf(doc, p));
        const read = (c: number) =>
            doc.readProperties(c, ["value", "immediateValue"]);
        // Typed: the edit, not the value.
        doc.request([
            {
                component: mi,
                property: "immediateValue",
                value: { latex: "\\frac{1}{2}+\\sqrt{4}" },
            },
        ]);
        expect(read(mi)).toEqual({
            value: 3,
            immediateValue: "1/2 + sqrt(4)",
        });
        // Typed and entered.
        doc.request([
            { component: mi, property: "value", value: { latex: "x^{2}" } },
        ]);
        expect(read(mi)).toEqual({ value: "x^2", immediateValue: "x^2" });
        // With the input's options.
        doc.request([
            { component: mf, property: "value", value: { latex: "h(q)" } },
        ]);
        expect(read(mf).value).toBe("h(q)");
        // LaTeX that doesn't parse, and a list in a plain input, are the
        // blank, as the editor makes them.
        for (const latex of ["a@", "1,2"]) {
            doc.request([{ component: mi, property: "value", value: "y" }]);
            const result = doc.request([
                { component: mi, property: "value", value: { latex } },
            ]);
            expect(result.refusedRequests).toEqual([]);
            expect(read(mi).value).toBe("＿");
        }
        // Text keeps its meaning: read as text.
        doc.request([{ component: mi, property: "value", value: "sqrt(4)" }]);
        expect(read(mi).value).toBe("sqrt(4)");
        // Bound to a number: the edit, and the number typed.
        const typed = doc.request([
            {
                component: mn,
                property: "immediateValue",
                value: { latex: "5" },
            },
        ]);
        expect(typed.refusedRequests).toEqual([]);
        expect(typed.snapshotChanged).toBe(true);
        expect(doc.readProperties(idOf(doc, "n"), ["value"])).toEqual({
            value: 1,
        });
        doc.request([
            { component: mn, property: "value", value: { latex: "5" } },
        ]);
        expect(doc.readProperties(idOf(doc, "n"), ["value"])).toEqual({
            value: 5,
        });
        expect(
            doc.request([
                { component: mn, property: "value", value: { latex: "x" } },
            ]).refusedRequests,
        ).toEqual([
            { component: mn, property: "value", reason: "invalidValue" },
        ]);
        // Only `{ latex }` with a string is LaTeX.
        expect(
            doc.request([
                {
                    component: mi,
                    property: "value",
                    value: { latex: "x", y: 1 },
                },
            ]).refusedRequests,
        ).toEqual([
            { component: mi, property: "value", reason: "invalidValue" },
        ]);
        doc.dispose();
    });

    // #3675: a container's check-work button.
    it("submits the answers of a container with section-wide check work", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<section name="s" sectionWideCheckWork><answer name="a">x</answer><answer name="b">y</answer></section><section name="t"><answer name="c">z</answer></section>`,
        });
        const [s, t, a, c] = ["s", "t", "a", "c"].map((p) => idOf(doc, p));
        expect(doc.submit(s).ok).toBe(true);
        expect(doc.readProperties(s, ["numSubmissions"])).toEqual({
            numSubmissions: 1,
        });
        expect(doc.readProperties(a, ["numSubmissions"])).toEqual({
            numSubmissions: 1,
        });
        // A container with no check-work button has none to click.
        const refused = doc.submit(t);
        expect(refused.ok).toBe(false);
        expect(refused.failure?.message).toMatch(
            /not an answer or a container with section-wide check work/,
        );
        expect(doc.readProperties(c, ["numSubmissions"])).toEqual({
            numSubmissions: 0,
        });
        doc.dispose();
    });

    // A document that renders leaves a literal `sectionWideCheckWork`
    // uncomputed; its button is there.
    it("submits a container's answers on a document that renders", () => {
        for (const source of [
            `<section name="s" sectionWideCheckWork><answer name="a">x</answer></section>`,
            `<document name="s" sectionWideCheckWork><answer name="a">x</answer></document>`,
        ]) {
            const doc = core.createDocument({ render: true });
            doc.load({ source });
            const [s, a] = ["s", "a"].map((p) => idOf(doc, p));
            expect(doc.submit(s).ok).toBe(true);
            expect(doc.readProperties(a, ["numSubmissions"])).toEqual({
                numSubmissions: 1,
            });
            doc.dispose();
        }
    });

    it("refuses moving what a draggable flag forbids, and leaves it out of writable", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<graph>
                <point name="q">(1,2)</point>
                <point name="p" draggable="false">$q</point>
                <polygon name="g" draggable="false" verticesDraggable="true" vertices="(0,0) (2,0) (0,2)"/>
                <vector name="v" headDraggable="false" tail="(0,0)" head="(1,1)"/>
            </graph>`,
        });
        const [q, p, g, v] = ["q", "p", "g", "v"].map((n) => idOf(doc, n));
        expect(element(doc, p).editableProperties).toEqual([]);
        // A whole polygon may not move, one vertex may; `center` moves the
        // whole.
        expect(element(doc, g).editableProperties).toEqual([
            { property: "vertices", whole: false },
        ]);
        expect(element(doc, v).editableProperties).toEqual([
            { property: "tail" },
        ]);
        const result = doc.request([
            { component: p, property: "coords", value: [5, 5] },
            {
                component: g,
                property: "vertices",
                value: [
                    [1, 1],
                    [3, 1],
                    [1, 3],
                ],
            },
            { component: g, property: "center", value: [1, 1] },
            { component: g, property: "vertices", index: 2, value: [4, 0] },
        ]);
        expect(result.refusedRequests).toEqual([
            { component: p, property: "coords", reason: "notEditable" },
            { component: g, property: "vertices", reason: "notEditable" },
            { component: g, property: "center", reason: "notEditable" },
        ]);
        // One end of `v` alone, as its own flag allows.
        expect(
            doc.request([{ component: v, property: "head", value: [2, 2] }])
                .refusedRequests,
        ).toEqual([{ component: v, property: "head", reason: "notEditable" }]);
        doc.request([{ component: v, property: "tail", value: [-1, 0] }]);
        expect(doc.readProperties(g, ["vertices"])).toEqual({
            vertices: [0, 0, 4, 0, 0, 2],
        });
        expect(doc.readProperties(v, ["tail", "head"])).toEqual({
            tail: [-1, 0],
            head: [1, 1],
        });
        // The flag governs requests on its own component only: the point
        // it shows still moves with the one it copies.
        doc.request([{ component: q, property: "coords", value: [3, 4] }]);
        expect(doc.readProperties(p, ["x", "y"])).toEqual({ x: 3, y: 4 });
        doc.dispose();
    });

    it("keeps a sort's order through one drag, until it ends (A20, #4314)", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<graph>
                <point name="A">(1,1)</point>
                <point name="B">(3,1)</point>
                <sort name="s" sortByComponent="1">$A $B</sort>
            </graph>
            <point name="P" extend="$s[1]" />`,
        });
        const [A, B, P] = ["A", "B", "P"].map((n) => idOf(doc, n));
        const x = (c: number) => doc.readProperties(c, ["x"]).x;
        const drag = { id: 7 };
        doc.request([{ component: P, property: "coords", value: [4, 5] }], {
            drag,
        });
        expect([x(A), x(B), x(P)]).toEqual([4, 3, 4]);
        // Past B, the drag still moves the point it started on.
        doc.request([{ component: P, property: "coords", value: [5, 5] }], {
            drag,
        });
        expect([x(A), x(B), x(P)]).toEqual([5, 3, 5]);
        // An end of a drag that isn't open does nothing.
        doc.request([], { drag: { id: 8, end: true } });
        expect(x(P)).toBe(5);
        // Its end lets the sort follow its operands again.
        doc.request([], { drag: { ...drag, end: true } });
        expect(x(P)).toBe(3);
        // A request of no drag ends an open one, as any verb does.
        doc.request([{ component: P, property: "coords", value: [6, 1] }], {
            drag: { id: 9 },
        });
        expect([x(A), x(B), x(P)]).toEqual([5, 6, 6]);
        doc.request([]);
        expect(x(P)).toBe(5);
    });

    it("says per item what may be written where a list's items differ", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<graph>
                <polygon name="g" verticesDraggable="false" vertices="(0,0) (2,0) (0,2)"/>
                <point name="A" fixed>(0,0)</point>
                <polygon name="h" vertices="$A (2,0) (0,2)"/>
            </graph>`,
        });
        const [g, h] = ["g", "h"].map((n) => idOf(doc, n));
        // The whole moves, no vertex alone.
        expect(
            element(doc, g).editableProperties.find(
                (w) => w.property === "vertices",
            ),
        ).toEqual({ property: "vertices", items: [] });
        // A vertex written from a fixed point can't move: the others can,
        // alone, and the whole can't.
        expect(
            element(doc, h).editableProperties.find(
                (w) => w.property === "vertices",
            ),
        ).toEqual({ property: "vertices", items: [2, 3], whole: false });
        doc.dispose();
    });

    it("governs a part moved alone by its own flag, and more than one by draggable", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<graph>
                <vector name="v" draggable="false" headDraggable tailDraggable tail="(0,0)" head="(1,1)"/>
                <vector name="w" tailDraggable="false" tail="(0,0)" head="(1,1)"/>
            </graph>`,
        });
        const [v, w] = ["v", "w"].map((n) => idOf(doc, n));
        // Both ends of `v` at once are the whole vector, which may not move.
        expect(
            doc.request([
                { component: v, property: "tail", value: [2, 2] },
                { component: v, property: "head", value: [3, 3] },
            ]).refusedRequests,
        ).toEqual([
            { component: v, property: "tail", reason: "notEditable" },
            { component: v, property: "head", reason: "notEditable" },
        ]);
        doc.request([{ component: v, property: "head", value: [3, 3] }]);
        // `w` moves whole, though its tail alone may not.
        const result = doc.request([
            { component: w, property: "tail", value: [2, 2] },
            { component: w, property: "head", value: [3, 3] },
        ]);
        expect(result.refusedRequests).toEqual([]);
        expect(doc.readProperties(v, ["tail", "head"])).toEqual({
            tail: [0, 0],
            head: [3, 3],
        });
        expect(doc.readProperties(w, ["tail", "head"])).toEqual({
            tail: [2, 2],
            head: [3, 3],
        });
        doc.dispose();
    });

    it("sends what a draggable flag made writable in the diff", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<booleanInput name="b"/><graph><point name="q" draggable="$b">(3,4)</point></graph>`,
        });
        const [b, q] = ["b", "q"].map((n) => idOf(doc, n));
        expect(element(doc, q).editableProperties).toEqual([]);
        const result = doc.request([
            { component: b, property: "value", value: true },
        ]);
        // Sent as the element's new `editableProperties`, or with the element whole.
        const update = result.tree?.elements[q];
        const whole = update?.element;
        const writable =
            update?.editableProperties ??
            (whole?.kind === "component" ? whole.editableProperties : []);
        expect(names(writable)).toEqual(expect.arrayContaining(["x", "y"]));
        expect(
            doc.request([{ component: q, property: "x", value: 5 }])
                .refusedRequests,
        ).toEqual([]);
        doc.dispose();
    });
});

describe("widget edits (ADR 0120, Decision 4)", () => {
    function idOf(doc: DoenetDocument, path: string): number {
        const r = doc.resolvePath(path);
        if (r.status !== "resolved") throw Error(`${path} ${r.status}`);
        return r.component.component;
    }

    function writable(doc: DoenetDocument, id: number): string[] {
        const e = doc.getTree().elements[id];
        if (e?.kind !== "component") throw Error(`${id} is no element`);
        return names(e.editableProperties ?? []);
    }

    it("types into a text input, then enters it", () => {
        const doc = core.createDocument();
        doc.load({ source: `<textInput name="ti"/><text name="t">$ti</text>` });
        const [ti, t] = ["ti", "t"].map((n) => idOf(doc, n));
        expect(writable(doc, ti)).toEqual(
            expect.arrayContaining(["value", "immediateValue"]),
        );
        const typed = doc.request([
            { component: ti, property: "immediateValue", value: "hel" },
        ]);
        expect(typed.refusedRequests).toEqual([]);
        expect(typed.snapshotChanged).toBe(true);
        expect(doc.readProperties(ti, ["immediateValue", "value"])).toEqual({
            immediateValue: "hel",
            value: "",
        });
        doc.request([{ component: ti, property: "value", value: "hel" }]);
        expect(doc.readProperties(t, ["value"])).toEqual({ value: "hel" });
        doc.dispose();
    });

    it("refuses typing into a fixed text input, and a value that is no text", () => {
        const source = `<textInput name="f" fixed/><textInput name="ti"/>`;
        const shown = core.createDocument();
        shown.load({ source });
        const doc = core.createDocument({ render: false });
        doc.load({ source });
        const [f, ti] = ["f", "ti"].map((n) => idOf(doc, n));
        expect(writable(shown, f)).not.toContain("immediateValue");
        shown.dispose();
        expect(
            doc.request([
                { component: f, property: "immediateValue", value: "a" },
                { component: ti, property: "immediateValue", value: 3 },
                {
                    component: ti,
                    property: "immediateValue",
                    index: 1,
                    value: "a",
                },
            ]).refusedRequests,
        ).toEqual([
            { component: f, property: "immediateValue", reason: "fixed" },
            {
                component: ti,
                property: "immediateValue",
                reason: "invalidValue",
            },
            {
                component: ti,
                property: "immediateValue",
                index: 1,
                reason: "notEditable",
            },
        ]);
        doc.dispose();
    });

    it("chooses one place, or several in the order chosen", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<choiceInput name="one"><choice>a</choice><choice>b</choice></choiceInput>
<choiceInput name="many" selectMultiple><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>`,
        });
        const [one, many] = ["one", "many"].map((n) => idOf(doc, n));
        expect(writable(doc, many)).toContain("selectedIndices");
        doc.request([
            { component: one, property: "selectedIndices", value: [2] },
            { component: many, property: "selectedIndices", value: [3, 1] },
        ]);
        expect(doc.readProperties(one, ["selectedIndex"])).toEqual({
            selectedIndex: 2,
        });
        // The read has a cell per choice, the ones not chosen missing
        // (`null`), so only the places chosen are compared.
        const chosen = doc.readProperties(many, ["selectedIndices"])
            .selectedIndices as (number | null)[];
        expect(chosen.filter((k) => k !== null)).toEqual([3, 1]);
        expect(
            doc.request([
                { component: one, property: "selectedIndices", value: [0] },
            ]).refusedRequests,
        ).toEqual([
            {
                component: one,
                property: "selectedIndices",
                reason: "invalidValue",
            },
        ]);
        doc.dispose();
    });

    it("enters a number, and empties it", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<numberInput name="ni"/><number name="n">$ni</number>`,
        });
        const [ni, n] = ["ni", "n"].map((p) => idOf(doc, p));
        expect(writable(doc, ni)).toContain("value");
        doc.request([{ component: ni, property: "value", value: 7 }]);
        expect(doc.readProperties(n, ["value"])).toEqual({ value: 7 });
        // The input is bound to nothing, so its blank is its value, and
        // a number reading it is the blank, not NaN (a bound one refuses
        // a blank, INTERACTION-1.1).
        doc.request([{ component: ni, property: "value", value: null }]);
        expect(doc.readProperties(n, ["value"])).toEqual({ value: null });
        doc.dispose();
    });

    it("opens and closes a collapsible section", () => {
        const source = `<section name="s" collapsible><p>z</p></section>`;
        const shown = core.createDocument();
        shown.load({ source });
        const doc = core.createDocument({ render: false });
        doc.load({ source });
        const s = idOf(doc, "s");
        expect(writable(shown, s)).toContain("open");
        shown.dispose();
        doc.request([{ component: s, property: "open", value: false }]);
        expect(doc.readProperties(s, ["open"])).toEqual({ open: false });
        doc.request([{ component: s, property: "open", value: true }]);
        expect(doc.readProperties(s, ["open"])).toEqual({ open: true });
        doc.dispose();
    });

    it("turns a page, held to the pages there are", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<paginator name="pg"><page>a</page><page>b</page></paginator>`,
        });
        const pg = idOf(doc, "pg");
        expect(writable(doc, pg)).toContain("currentPage");
        doc.request([{ component: pg, property: "currentPage", value: 2 }]);
        expect(doc.readProperties(pg, ["currentPage"])).toEqual({
            currentPage: 2,
        });
        doc.request([{ component: pg, property: "currentPage", value: 5 }]);
        expect(doc.readProperties(pg, ["currentPage"])).toEqual({
            currentPage: 2,
        });
        doc.dispose();
    });

    it("turns an animation on and off", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<animateFromSequence name="an" from="1" to="5"/>`,
        });
        const an = idOf(doc, "an");
        expect(writable(doc, an)).toContain("animationOn");
        doc.request([{ component: an, property: "animationOn", value: true }]);
        expect(doc.readProperties(an, ["animationOn"])).toEqual({
            animationOn: true,
        });
        doc.request([{ component: an, property: "animationOn", value: false }]);
        expect(doc.readProperties(an, ["animationOn"])).toEqual({
            animationOn: false,
        });
        doc.dispose();
    });

    it("drags a value in a graph by its anchor, and a point it is anchored at", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<graph><text name="t" anchor="(1,2)">hi</text><point name="P">(3,4)</point><text name="l" anchor="$P">at P</text></graph>
<text name="out" anchor="(1,2)">no graph</text>`,
        });
        const [t, P, l, out] = ["t", "P", "l", "out"].map((n) => idOf(doc, n));
        expect(writable(doc, t)).toContain("anchor");
        expect(writable(doc, out)).not.toContain("anchor");
        doc.request([
            { component: t, property: "anchor", value: [5, -1] },
            { component: l, property: "anchor", value: [0, 6] },
        ]);
        expect(doc.readProperties(t, ["anchor"])).toEqual({
            anchor: [5, -1],
        });
        expect(doc.readProperties(P, ["x", "y"])).toEqual({ x: 0, y: 6 });
        expect(
            doc.request([
                { component: out, property: "anchor", value: [1, 1] },
                { component: t, property: "anchor", value: [1] },
            ]).refusedRequests,
        ).toEqual([
            { component: out, property: "anchor", reason: "notEditable" },
            { component: t, property: "anchor", reason: "invalidValue" },
        ]);
        doc.dispose();
    });

    it("selects an orbital diagram's row and box", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<orbitalDiagramInput name="od" prefill="(u,d) (u)" />`,
        });
        const od = idOf(doc, "od");
        expect(writable(doc, od)).toEqual(
            expect.arrayContaining(["selectedRowIndex", "selectedBoxIndex"]),
        );
        doc.request([
            { component: od, property: "selectedRowIndex", value: 1 },
            { component: od, property: "selectedBoxIndex", value: 2 },
        ]);
        expect(
            doc.readProperties(od, ["selectedRowIndex", "selectedBoxIndex"]),
        ).toEqual({ selectedRowIndex: 1, selectedBoxIndex: 2 });
        doc.request([
            { component: od, property: "selectedRowIndex", value: 0 },
        ]);
        expect(doc.readProperties(od, ["selectedRowIndex"])).toEqual({
            selectedRowIndex: 0,
        });
        doc.dispose();
    });

    it("arranges a Parsons problem's blocks, in the places they are shown", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<parsons name="pa" shuffle="false" maxIndent="3"><block>a</block><block>b</block><block>c</block></parsons>`,
        });
        const pa = idOf(doc, "pa");
        expect(writable(doc, pa)).toEqual(
            expect.arrayContaining(["solutionOrder", "solutionIndents"]),
        );
        doc.request([
            { component: pa, property: "solutionOrder", value: [2, 0, 1] },
        ]);
        const read = () =>
            doc.readProperties(pa, ["solutionOrder", "solutionIndents"]);
        const nonNull = (xs: unknown) =>
            (xs as (number | null)[]).filter((x) => x !== null);
        // The read lists the blocks placed, the empty row left out.
        expect(nonNull(read().solutionOrder)).toEqual([2, 1]);
        // The indents of the rows as they are; each block keeps its own when
        // the rows change.
        doc.request([
            { component: pa, property: "solutionIndents", value: [1, 0, 2] },
        ]);
        doc.request([
            { component: pa, property: "solutionOrder", value: [1, 2] },
        ]);
        expect(nonNull(read().solutionOrder)).toEqual([1, 2]);
        expect(nonNull(read().solutionIndents).slice(0, 2)).toEqual([2, 1]);
        expect(
            doc.request([
                { component: pa, property: "solutionOrder", value: [4] },
                { component: pa, property: "solutionIndents", value: ["x"] },
            ]).refusedRequests,
        ).toEqual([
            {
                component: pa,
                property: "solutionOrder",
                reason: "invalidValue",
            },
            {
                component: pa,
                property: "solutionIndents",
                reason: "invalidValue",
            },
        ]);
        doc.dispose();
    });

    it("lists no widget edit on a read-only document but a reader's navigation", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<textInput name="ti"/><paginator name="pg"><page>a</page><page>b</page></paginator>`,
            flags: { readOnly: true },
        });
        const [ti, pg] = ["ti", "pg"].map((n) => idOf(doc, n));
        expect(writable(doc, ti)).toEqual([]);
        // Turning a page changes no work (CORE-REQUESTS row 78).
        expect(writable(doc, pg)).toEqual(["currentPage"]);
        expect(
            doc.request([{ component: pg, property: "currentPage", value: 2 }])
                .refusedRequests,
        ).toEqual([]);
        expect(
            doc.request([{ component: ti, property: "value", value: "x" }])
                .refusedRequests,
        ).toEqual([{ component: ti, property: "value", reason: "readOnly" }]);
        doc.dispose();
    });

    it("leaves enabled, on a read-only document, a button that only turns a page or opens a hint (#5504)", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<paginator name="pg"><p>a</p><p>b</p><p>c</p></paginator><hint name="h"><p>k</p></hint><number name="n">1</number>
                <callAction name="go" target="$pg" actionName="setPage" number="2"/>
                <triggerSet name="both"><label>both</label><callAction target="$pg" actionName="setPage" number="3"/><callAction target="$h" actionName="revealHint"/></triggerSet>
                <triggerSet name="mixed"><callAction target="$pg" actionName="setPage" number="1"/><updateValue target="$n" newValue="2"/></triggerSet>
                <updateValue name="uv" target="$n" newValue="2"/>
                <callAction name="off" target="$pg" actionName="setPage" number="1" disabled/>
                <section disabled><callAction name="offIn" target="$pg" actionName="setPage" number="1"/></section>
                <updateValue target="$n" newValue="5" triggerWith="$go"/>`,
            flags: { readOnly: true },
        });
        const page = () =>
            doc.readProperties(idOf(doc, "pg"), ["currentPage"]).currentPage;
        const drawn = (name: string) =>
            (doc.getTree().elements[idOf(doc, name)] as any).properties
                .disabled;
        expect(drawn("go")).toBe(false);
        expect(doc.trigger(idOf(doc, "go")).ok).toBe(true);
        expect(page()).toBe(2);
        expect(drawn("both")).toBe(false);
        expect(doc.trigger(idOf(doc, "both")).ok).toBe(true);
        expect(page()).toBe(3);
        expect(doc.readProperties(idOf(doc, "h"), ["open"]).open).toBe(true);
        for (const name of ["mixed", "uv", "off", "offIn"]) {
            expect(drawn(name), name).toBe(true);
            expect(doc.trigger(idOf(doc, name)).ok, name).toBe(false);
        }
        expect(page()).toBe(3);
        // What the press triggers besides is work, and is not done.
        expect(doc.readProperties(idOf(doc, "n"), ["value"]).value).toBe(1);
        doc.dispose();
    });
});

describe("points and items", () => {
    function idOf(doc: DoenetDocument, path: string): number {
        const r = doc.resolvePath(path);
        if (r.status !== "resolved") throw Error(`${path} ${r.status}`);
        return r.component.component;
    }

    it("writes one item of a list with an index, and leaves the others", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<graph><triangle name="t" vertices="(0,0) (2,0) (0,2)"/></graph>`,
        });
        const t = idOf(doc, "t");
        const result = doc.request([
            { component: t, property: "vertices", index: 3, value: [1, 3] },
        ]);
        expect(result.refusedRequests).toEqual([]);
        expect(doc.readProperties(t, ["vertices"])).toEqual({
            vertices: [0, 0, 2, 0, 1, 3],
        });
        expect(
            doc.request([
                { component: t, property: "vertices", index: 9, value: [1, 3] },
            ]).refusedRequests,
        ).toEqual([
            {
                component: t,
                property: "vertices",
                index: 9,
                reason: "notEditable",
            },
        ]);
        doc.dispose();
    });

    it("moves a circle by its center, as a drag of it does", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<graph><circle name="c" center="(0,0)" radius="1"/></graph>`,
        });
        const c = idOf(doc, "c");
        const result = doc.request([
            { component: c, property: "center", value: [2, 2] },
        ]);
        expect(result.refusedRequests).toEqual([]);
        expect(doc.readProperties(c, ["center"])).toEqual({ center: [2, 2] });
        doc.dispose();
    });

    it("reads and writes a polygon's vertices over a repeat's points as the points' (#4388)", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<graph><setup><sequence from="1" to="3" name="s"/></setup>
                <repeat hide for="$s" name="r" valueName="x"><point name="P">($x + <math>0</math>, 2$x + <math>0</math>)</point></repeat>
                <polygon vertices="$r" name="pg"/></graph>`,
        });
        const pg = idOf(doc, "pg");
        expect(doc.readProperties(pg, ["vertices"])).toEqual({
            vertices: [1, 2, 2, 4, 3, 6],
        });
        const whole = doc.request([
            {
                component: pg,
                property: "vertices",
                value: [
                    [5, 6],
                    [2, 4],
                    [3, 6],
                ],
            },
        ]);
        expect(whole.refusedRequests).toEqual([]);
        doc.request([
            { component: pg, property: "vertices", index: 3, value: [-1, 0] },
        ]);
        expect(doc.readProperties(pg, ["vertices"])).toEqual({
            vertices: [5, 6, 2, 4, -1, 0],
        });
        doc.dispose();
    });

    it("moves no part of a whole vector when a hold keeps one (#2870)", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<graph><point name="A" fixed>(1,2)</point><point name="B">(3,4)</point><vector name="v" tail="$A" head="$B"/></graph>`,
        });
        const [B, v] = ["B", "v"].map((n) => idOf(doc, n));
        const result = doc.request([
            { component: v, property: "tail", value: [2, 2] },
            { component: v, property: "head", value: [4, 4] },
        ]);
        expect(result.refusedRequests.map((r) => r.property)).toEqual([
            "tail",
            "head",
        ]);
        expect(doc.readProperties(B, ["coords"])).toEqual({ coords: [3, 4] });
        doc.dispose();
    });

    it("marks an input a reader writes changed, unless the entry is its value (#3612)", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<booleanInput name="c"/><booleanInput name="d"/>`,
        });
        const [c, d] = ["c", "d"].map((n) => idOf(doc, n));
        doc.request([
            { component: c, property: "value", value: true },
            { component: d, property: "value", value: false },
        ]);
        expect(doc.readProperties(c, ["valueChanged"])).toEqual({
            valueChanged: true,
        });
        expect(doc.readProperties(d, ["valueChanged"])).toEqual({
            valueChanged: false,
        });
        doc.dispose();
    });

    it("takes no renderer action's change to a disabled input", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<booleanInput name="d" disabled/><booleanInput name="e"/>`,
        });
        const [d, e] = ["d", "e"].map((n) => idOf(doc, n));
        const toggle = (componentIdx: number) =>
            (doc as any)._rendererAction({
                componentIdx,
                actionName: "updateBoolean",
                args: { boolean: true },
            });
        expect(toggle(d).snapshotChanged).toBe(false);
        expect(doc.readProperties(d, ["value"])).toEqual({ value: false });
        toggle(e);
        expect(doc.readProperties(e, ["value"])).toEqual({ value: true });
        doc.dispose();
    });

    it("moves no point of a segment's whole renderer drag when a hold keeps one (#2870)", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<graph><point name="A" fixed>(0,0)</point><point name="B">(1,1)</point><lineSegment name="s" endpoints="$A $B"/></graph>`,
        });
        const [B, s] = ["B", "s"].map((n) => idOf(doc, n));
        (doc as any)._rendererAction({
            componentIdx: s,
            actionName: "moveLineSegment",
            args: { point1coords: [1, 0], point2coords: [2, 1] },
        });
        expect(doc.readProperties(B, ["coords"])).toEqual({ coords: [1, 1] });
        doc.dispose();
    });

    it("moves a whole shape in the free direction when a hold keeps one coordinate, whatever the pointer does in the other (#6025)", () => {
        // Each is dragged 3 to the right, by a pointer that also went up
        // by `dy`, or strayed by a rounding error converting pixels.
        const P = `<number name="f" fixed>1</number><point name="P">(2,4)</point>`;
        const shapes: [
            string,
            string,
            (at: number[][]) => object,
            number[][],
        ][] = [
            [
                `<lineSegment name="s" endpoints="$P ($P.x,$f)"/>`,
                "moveLineSegment",
                ([a, b]) => ({ point1coords: a, point2coords: b }),
                [
                    [2, 4],
                    [2, 1],
                ],
            ],
            [
                `<line name="s" through="$P ($P.x,$f)"/>`,
                "moveLine",
                ([a, b]) => ({ point1coords: a, point2coords: b }),
                [
                    [2, 4],
                    [2, 1],
                ],
            ],
            [
                `<polygon name="s" vertices="$P ($P.x,$f) (6,$f)"/>`,
                "movePolygon",
                (at) => ({ pointCoords: { ...at } }),
                [
                    [2, 4],
                    [2, 1],
                    [6, 1],
                ],
            ],
            [
                `<polyline name="s" vertices="$P ($P.x,$f) (6,$f)"/>`,
                "movePolyline",
                (at) => ({ pointCoords: { ...at } }),
                [
                    [2, 4],
                    [2, 1],
                    [6, 1],
                ],
            ],
        ];
        const drag = (doc: any, actionName: string, args: object) =>
            doc._rendererAction({
                componentIdx: idOf(doc, "s"),
                actionName,
                args,
            });
        for (const [shape, action, args, at] of shapes) {
            for (const dy of [0, 1.5, -2e-16, 4e-16]) {
                const doc = core.createDocument();
                doc.load({ source: `${P}<graph>$P${shape}</graph>` });
                drag(doc, action, args(at.map(([x, y]) => [x + 3, y + dy])));
                expect(
                    doc.readProperties(idOf(doc, "P"), ["coords"]),
                    `${shape} ${dy}`,
                ).toEqual({ coords: [5, 4] });
                doc.dispose();
            }
            // A whole point held still keeps the shape where it is.
            const doc = core.createDocument();
            doc.load({
                source: `${P}<graph>$P${shape.replace("($P.x,$f)", "($f,$f)")}</graph>`,
            });
            drag(
                doc,
                action,
                args(at.map(([x, y], i) => [i === 1 ? 4 : x + 3, y])),
            );
            expect(
                doc.readProperties(idOf(doc, "P"), ["coords"]),
                `${shape} held`,
            ).toEqual({ coords: [2, 4] });
            doc.dispose();
        }
    });

    it("reads a choice input's selection as the places selected, not its empty slots", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<choiceInput name="c" selectMultiple><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>`,
        });
        const c = idOf(doc, "c");
        doc.request([
            { component: c, property: "selectedIndices", value: [1, 3] },
        ]);
        expect(
            doc.readProperties(c, ["selectedIndices", "selectedValues"]),
        ).toEqual({ selectedIndices: [1, 3], selectedValues: ["a", "c"] });
        doc.dispose();
    });

    it("takes 3/4 typed into a math input bound to a number as 0.75, and refuses what is no number (row 173)", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<number name="n" valueOnNaN="5"/><mathInput name="mi">$n</mathInput>`,
        });
        const [n, mi] = ["n", "mi"].map((name) => idOf(doc, name));
        doc.request([
            {
                component: mi,
                property: "value",
                value: { latex: "\\frac{3}{4}" },
            },
        ]);
        expect(doc.readProperties(n, ["value"])).toEqual({ value: 0.75 });
        doc.request([{ component: mi, property: "value", value: "1/4" }]);
        expect(doc.readProperties(n, ["value"])).toEqual({ value: 0.25 });
        const refused = doc.request([
            { component: mi, property: "value", value: { latex: "x" } },
        ]);
        expect(refused.refusedRequests.map((r) => r.reason)).toEqual([
            "invalidValue",
        ]);
        expect(doc.readProperties(n, ["value"])).toEqual({ value: 0.25 });
        doc.dispose();
    });

    it("holds a ray's other point where it is when one point moves", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<graph><ray name="r" endpoint="(0,0)" direction="(1,1)"/></graph>`,
        });
        const r = idOf(doc, "r");
        doc.request([{ component: r, property: "endpoint", value: [2, 0] }]);
        expect(doc.readProperties(r, ["endpoint", "through"])).toEqual({
            endpoint: [2, 0],
            through: [1, 1],
        });
        doc.dispose();
    });

    it("moves a line given by a slope by its first point, as a drag of it does", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<graph><line name="l" through="(1,1)" slope="2"/></graph>`,
        });
        const l = idOf(doc, "l");
        const result = doc.request([
            {
                component: l,
                property: "points",
                value: [
                    [2, 2],
                    [6, 7],
                ],
            },
        ]);
        expect(result.refusedRequests).toEqual([]);
        const { points, slope } = doc.readProperties(l, ["points", "slope"]);
        expect((points as number[]).slice(0, 2)).toEqual([2, 2]);
        expect(slope).toBe(2);
        doc.dispose();
    });

    it("moves points and plain values in one tick", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<graph><point name="p">(1,2)</point></graph><mathInput name="mi"/>`,
        });
        const [p, mi] = ["p", "mi"].map((n) => idOf(doc, n));
        const result = doc.request([
            { component: p, property: "coords", value: [3, 4] },
            { component: mi, property: "value", value: "y" },
        ]);
        expect(result.refusedRequests).toEqual([]);
        expect(doc.readProperties(p, ["x", "y"])).toEqual({ x: 3, y: 4 });
        expect(doc.readProperties(mi, ["value"])).toEqual({ value: "y" });
        doc.dispose();
    });
});

describe("verbs and credit", () => {
    function idOf(doc: DoenetDocument, path: string): number {
        const r = doc.resolvePath(path);
        if (r.status !== "resolved") throw Error(`${path} ${r.status}`);
        return r.component.component;
    }

    // A matching's premise and response named by their places shown, the
    // core's `setMatch` by their places written (#3349). Where it renders,
    // the orders are computed when its renderer reads them.
    it("lists a part scored as a whole among the answers, in place of the answers inside it", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<answer name="a">1</answer><pretzel name="pz">
                <problem><statement><p>1+1?</p></statement><answer>2</answer></problem>
                <problem><statement><p>1+2?</p></statement><answer>3</answer></problem>
            </pretzel><answer name="b">2</answer>`,
        });
        expect(
            doc.getAnswers().map((a) => [a.name, a.componentType ?? "answer"]),
        ).toEqual([
            ["a", "answer"],
            ["pz", "pretzel"],
            ["b", "answer"],
        ]);
        doc.dispose();
    });

    it("sets and clears a matching's matches by the places the renderer names", () => {
        const source = (
            shuffle: boolean,
        ) => `<matching name="m" shuffleOrder="${shuffle}">
<match><premise>A</premise><response>1</response></match>
<match><premise>B</premise><response>2</response></match>
<match><premise>C</premise><response>3</response></match>
<match><premise>D</premise><response>4</response></match>
</matching>`;
        const open = (shuffle: boolean) => {
            const doc = core.createDocument({ render: false });
            doc.load({ source: source(shuffle) });
            const m = idOf(doc, "m");
            const send = (
                actionName: string,
                args: Record<string, unknown> = {},
            ) => doc._rendererAction({ componentIdx: m, actionName, args });
            const read = (name: string) =>
                doc.readProperties(m, [name])[name] as unknown;
            // The matches, as the core keeps them: a premise's responses as
            // the bits of its entry.
            const matches = () => {
                const bridge = (doc as any)._bridge;
                const c = bridge._componentById.get(m);
                return Array.from(
                    bridge.core.prop_cells(c, "matchState") as Uint32Array,
                ).map((cell) => bridge.table.value(cell));
            };
            return { doc, send, read, matches };
        };
        {
            const { doc, send, matches } = open(false);
            send("setMatch", {
                premiseSlot: 2,
                responseSlot: 3,
                matched: true,
            });
            send("setMatch", { premiseSlot: 1, responseSlot: 1 });
            // Premise 2 to response 3, premise 1 to response 1, as bits.
            expect(matches()).toEqual([1, 4, 0, 0]);
            send("setMatch", {
                premiseSlot: 2,
                responseSlot: 3,
                matched: false,
            });
            expect(matches()).toEqual([1, 0, 0, 0]);
            // A place out of range, or a card sort's pile, changes nothing.
            send("setMatch", { premiseSlot: 5, responseSlot: 1 });
            send("setMatch", { premiseSlot: 3, pile: "new", matched: true });
            expect(matches()).toEqual([1, 0, 0, 0]);
            send("clearMatches");
            expect(matches()).toEqual([0, 0, 0, 0]);
            doc.dispose();
        }
        {
            // Shuffled: the slot shown is read back as the place written.
            const { doc, send, read, matches } = open(true);
            const premises = read("premiseOrder") as number[];
            const responses = String((read("responseOrder") as string[])[0])
                .split(",")
                .map(Number);
            send("setMatch", { premiseSlot: 1, responseSlot: 4 });
            const expected = [0, 0, 0, 0];
            expected[premises[0] - 1] = 1 << (responses[3] - 1);
            expect(matches()).toEqual(expected);
            doc.dispose();
        }
    });

    it("gives each error box the position its diagnostic has, though two say the same", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<text name="s">a</text>
<graph><point name="P" extend="$s"/>
<point name="Q" extend="$s"/></graph>`,
        });
        const boxes = Object.values(doc.getTree().elements).filter(
            (e) => e.kind === "error",
        );
        expect(boxes).toHaveLength(2);
        const positions = new Set(
            doc
                .getDiagnostics()
                .flatMap((d) =>
                    d.position ? [JSON.stringify(d.position)] : [],
                ),
        );
        for (const box of boxes) {
            expect(box.kind === "error" && box.position).toBeTruthy();
            if (box.kind !== "error") continue;
            expect(positions).toContain(JSON.stringify(box.position));
            // The view's index of the diagnostic goes no further.
            expect(box).not.toHaveProperty("diagnostic");
        }
        const lines = boxes.map(
            (b) => b.kind === "error" && b.position?.start.line,
        );
        expect(lines.sort()).toEqual([2, 3]);
        doc.dispose();
    });

    it("gives an error box the code and args of its diagnostic, so a viewer can translate it (#1568)", () => {
        const doc = core.createDocument();
        doc.load({ source: `\n<abc></abc>` });
        const boxes = Object.values(doc.getTree().elements).filter(
            (e) => e.kind === "error",
        );
        expect(boxes).toHaveLength(1);
        const [diagnostic] = doc
            .getDiagnostics()
            .filter((d) => d.type === "error");
        expect(diagnostic.code).toBe("doenet-e0002");
        expect(boxes[0]).toMatchObject({
            message: diagnostic.message,
            code: "doenet-e0002",
            args: { componentType: "abc" },
        });
        doc.dispose();
    });

    it("gives an answer in a case its path while the case shows", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<booleanInput name="b"/><conditionalContent name="c"><case condition="$b"><answer name="a">4</answer></case><else><answer name="e">5</answer></else></conditionalContent>`,
        });
        const paths = () => doc.getAnswers().map((x) => x.path);
        const b = doc.resolvePath("b");
        if (b.status !== "resolved") throw Error("no b");
        const set = (value: boolean) =>
            doc.request([
                { component: b.component.component, property: "value", value },
            ]);
        expect(paths()).toEqual([undefined, "c.e"]);
        expect(set(true).ok).toBe(true);
        expect(paths()).toEqual(["c.a", undefined]);
        set(false);
        expect(paths()).toEqual([undefined, "c.e"]);
        doc.dispose();
    });

    it("gives each answer its path and position, and refuses a name several components bear", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<repeatForSequence name="r" length="3" valueName="v"><group name="g"><answer name="a"><mathInput name="mi" /><award><when>$mi = $v</when></award></answer></group></repeatForSequence>
<p><mathInput name="dup" /></p><p><mathInput name="dup" /></p>`,
        });
        const answers = doc.getAnswers();
        expect(answers.map((x) => x.path)).toEqual([
            "r[1].a",
            "r[2].a",
            "r[3].a",
        ]);
        for (const answer of answers) {
            const resolved = doc.resolvePath(answer.path!);
            expect(resolved.status).toBe("resolved");
            if (resolved.status === "resolved") {
                expect(resolved.component.component).toBe(answer.component);
            }
            // Each made from the one written: its position.
            expect(answer.position?.start).toMatchObject({ line: 1 });
        }
        // A bare name reaches nothing a repeat makes, and two of a name
        // are not unique (NAMES-1.2).
        expect(doc.resolvePath("a")).toEqual({ status: "notUnique" });
        expect(doc.resolvePath("dup")).toEqual({ status: "notUnique" });
        expect(doc.resolvePath("r[4].a")).toEqual({ status: "notFound" });
        expect(doc.resolvePath("nothing")).toEqual({ status: "notFound" });
        doc.dispose();
    });

    it("submits an answer, reporting what it submitted and its credit", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<answer name="a"><mathInput name="mi"/><award>x+1</award></answer><answer name="b">2</answer>`,
        });
        const [a, mi] = ["a", "mi"].map((n) => idOf(doc, n));
        const typed = doc.request([
            { component: mi, property: "value", value: "x+1" },
        ]);
        // Typing is not submitting: no credit yet.
        expect(typed.credit).toEqual({ creditAchieved: 0 });
        expect(typed.answers?.some((x) => x.submitted)).toBeFalsy();
        const result = doc.submit(a);
        expect(result.ok).toBe(true);
        expect(result.snapshotChanged).toBe(true);
        expect(result.credit.creditAchieved).toBe(0.5);
        expect(result.answers).toEqual([
            {
                component: a,
                answerNumber: 1,
                name: "a",
                rootName: "a",
                creditAchieved: 1,
                numSubmissions: 1,
                submitted: {
                    response: [["+", "x", 1]],
                    responseText: ["x + 1"],
                    // Named by the path a field of the responses reaches it by.
                    responseSources: ["mi"],
                    componentTypes: ["math"],
                    context: {
                        componentNumber: 1,
                        componentCreditAchieved: 1,
                        docCreditAchieved: 0.5,
                    },
                },
            },
        ]);
        expect(doc.getAnswers()).toEqual([
            {
                component: a,
                answerNumber: 1,
                name: "a",
                rootName: "a",
                path: "a",
                position: expect.objectContaining({
                    start: expect.objectContaining({ line: 1, column: 1 }),
                }),
                creditAchieved: 1,
                numSubmissions: 1,
            },
            expect.objectContaining({ answerNumber: 2, creditAchieved: 0 }),
        ]);
        expect(doc.getDocumentCredit()).toEqual({ creditAchieved: 0.5 });
        // Submitting all submits the other, and leaves what is just
        // submitted.
        const all = doc.submit();
        expect(all.answers?.map((x) => x.name)).toEqual(["b"]);
        expect(doc.submit().answers).toBeUndefined();
        expect(doc.submit(mi).ok).toBe(false);
        doc.dispose();
    });

    it("triggers a button", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<number name="n">1</number><updateValue name="u" target="$n" newValue="$n+1" type="number"/>`,
        });
        const [n, u] = ["n", "u"].map((p) => idOf(doc, p));
        expect(doc.trigger(u).snapshotChanged).toBe(true);
        expect(doc.readProperties(n, ["value"])).toEqual({ value: 2 });
        expect(doc.trigger(idOf(doc, "n")).ok).toBe(true);
        doc.dispose();
    });

    it("opens a solution, asking the host first when it must", () => {
        const source = `<solution name="s">It is 2.</solution>`;
        const open = core.createDocument({ render: false });
        open.load({ source });
        const s = idOf(open, "s");
        expect(open.revealSolution(s).snapshotChanged).toBe(true);
        expect(open.readProperties(s, ["open"])).toEqual({ open: true });
        // Closing is a request; opening is not.
        expect(
            open.request([{ component: s, property: "open", value: false }])
                .refusedRequests,
        ).toEqual([]);
        expect(
            open.request([{ component: s, property: "open", value: true }])
                .refusedRequests,
        ).toEqual([{ component: s, property: "open", reason: "notEditable" }]);
        open.dispose();

        const asks = core.createDocument({ render: false });
        asks.load({
            source,
            flags: { solutionDisplayMode: "buttonRequirePermission" },
        });
        const result = asks.revealSolution(s);
        expect(result.questions).toEqual([
            { type: "solutionView", component: s },
        ]);
        expect(result.snapshotChanged).toBe(false);
        expect(asks.readProperties(s, ["open"])).toEqual({ open: false });
        asks.grantSolutionView(s);
        expect(asks.readProperties(s, ["open"])).toEqual({ open: true });
        asks.dispose();
    });
});

describe("time", () => {
    const animated = `<number name="n">1</number>
<animateFromSequence name="a" target="$n" from="1" to="9" animationInterval="250" animationOn/>`;

    function valueOf(doc: DoenetDocument, path: string): unknown {
        const r = doc.resolvePath(path);
        if (r.status !== "resolved") throw Error(`${path} ${r.status}`);
        return doc.readProperties(r.component.component, ["value"]).value;
    }

    it("asks to hear the time at once when an animation is on, then at each step", () => {
        const doc = core.createDocument();
        expect(doc.load({ source: animated }).nextWakeAt).toBe(0);
        const learned = doc.setTime(1000);
        expect(learned.ok).toBe(true);
        expect(learned.snapshotChanged).toBe(true);
        expect(learned.nextWakeAt).toBe(1250);
        expect(valueOf(doc, "n")).toBe(1);
        // Not yet due: nothing changes.
        const early = doc.setTime(1200);
        expect(early.snapshotChanged).toBe(false);
        expect(early.nextWakeAt).toBe(1250);
        // Two intervals passed: two steps, counted from when each was due.
        const late = doc.setTime(1600);
        expect(late.snapshotChanged).toBe(true);
        expect(late.tree).toBeDefined();
        expect(valueOf(doc, "n")).toBe(3);
        expect(late.nextWakeAt).toBe(1750);
        doc.dispose();
    });

    it("does not ask for the time when nothing animates", () => {
        const doc = core.createDocument({ render: false });
        const result = doc.load({
            source: `<number name="n">1</number>
<animateFromSequence name="a" target="$n" from="1" to="9"/>`,
        });
        expect(result.nextWakeAt).toBeNull();
        const told = doc.setTime(5000);
        expect(told.ok).toBe(true);
        expect(told.snapshotChanged).toBe(false);
        expect(told.nextWakeAt).toBeNull();
        expect(valueOf(doc, "n")).toBe(1);
        doc.dispose();
    });

    it("refuses a time that is not a number", () => {
        const doc = core.createDocument({ render: false });
        doc.load({ source: animated });
        expect(doc.setTime(NaN).ok).toBe(false);
        expect(doc.setTime(Infinity).ok).toBe(false);
        doc.dispose();
    });

    it("keeps the time across a saved state", () => {
        const doc = core.createDocument({ render: false });
        doc.load({ source: animated });
        doc.setTime(0);
        doc.setTime(600);
        const saved = doc.snapshot();
        const again = core.createDocument({ render: false });
        again.load({ source: animated });
        const restored = again.restore(saved);
        expect(valueOf(again, "n")).toBe(3);
        expect(restored.nextWakeAt).toBe(750);
        doc.dispose();
        again.dispose();
    });

    it("does not ask a read-only document's host for the time", () => {
        const doc = core.createDocument({ render: false });
        const result = doc.load({
            source: animated,
            flags: { readOnly: true },
        });
        expect(result.nextWakeAt).toBeNull();
        expect(doc.setTime(250).snapshotChanged).toBe(false);
        expect(valueOf(doc, "n")).toBe(1);
        doc.dispose();
    });
});

describe("showReference", () => {
    const source = `<number name="n">5</number>
        <repeatForSequence name="r" length="3" valueName="v"><p name="q">$v</p></repeatForSequence>
        <select name="s"><option><p>a</p></option><option><p>b</p></option></select>`;
    const references = [
        { ref: "$n" },
        { ref: "$v", at: "$r[2]" },
        { ref: "$nope" },
    ];

    it("shows a declared reference, live, apart from the document", () => {
        const doc = core.createDocument({ render: false });
        doc.load({ source, references });
        expect(doc.showReference("$n").value).toEqual([
            { componentType: "number", value: 5 },
        ]);
        expect(doc.showReference("$v", "$r[2]").value).toEqual([
            expect.objectContaining({ value: 2 }),
        ]);
        expect(doc.showReference("$nope").diagnostics).toEqual([
            expect.objectContaining({ type: "error", inReference: true }),
        ]);
        expect(() => doc.showReference("$n", "$r[2]")).toThrow(/declared/);
        expect(() => doc.showReference("$n $n")).toThrow(/not one reference/);
        doc.dispose();
    });

    // A value tag is its value (REFERENCES-1.3): a round of an expression
    // is the rounded expression, as its `value` is (#4677).
    it("shows a round of an expression as its expression", () => {
        const doc = core.createDocument({ render: false });
        doc.load({
            source: `<round name="q">x+1.6</round><round name="n">3.456</round>`,
            references: [{ ref: "$q" }, { ref: "$q.value" }, { ref: "$n" }],
        });
        expect(doc.showReference("$q").value).toEqual([
            { componentType: "round", value: "x + 2" },
        ]);
        expect(doc.showReference("$q").value[0].value).toEqual(
            doc.showReference("$q.value").value[0].value,
        );
        expect(doc.showReference("$n").value).toEqual([
            { componentType: "round", value: 3 },
        ]);
        doc.dispose();
    });

    it("changes nothing the document shows, saves or reports", () => {
        for (const variantIndex of [1, 2]) {
            const plain = core.createDocument();
            const declared = core.createDocument();
            const a = plain.load({ source, variantIndex });
            const b = declared.load({ source, variantIndex, references });
            expect(b.tree).toEqual(a.tree);
            expect(declared.getDiagnostics()).toEqual(plain.getDiagnostics());
            // Each load has a seed of its own for what samples without
            // `variantDeterminesSeed` (#3011), saved with the state; this
            // document samples nothing, so the rest is the same.
            expect(withoutSampleSeed(declared.snapshot())).toEqual(
                withoutSampleSeed(plain.snapshot()),
            );
            expect(declared.getTree()).toEqual(plain.getTree());
            plain.dispose();
            declared.dispose();
        }
    });
});

describe("what the core's view sends", () => {
    /** The elements of a flat DAST of `name`, and the text under each. */
    function elementsOf(doc: DoenetDocument, name: string) {
        const els = doc.getTree().elements;
        const text = (id: number): string => {
            const e = els[id];
            return (e?.children ?? [])
                .map((c) => (typeof c === "string" ? c : text(c.id)))
                .join("");
        };
        return Object.values(els)
            .filter((e) => e.kind === "component" && e.type === name)
            .map((e) => ({
                element: e as Element,
                text: text(e.id),
            }));
    }

    it("loads a math and a text substitute in one document", () => {
        const doc = core.createDocument();
        const result = doc.load({
            source: `<substitute>x</substitute><substitute type="text">a</substitute>`,
        });
        expect(result.ok).toBe(true);
        doc.dispose();
    });

    it("sends a shuffled choice input's texts in the order shown (#3307)", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<choiceInput name="ci" shuffleOrder><choice>a</choice><choice>b</choice><choice>c</choice><choice>d</choice></choiceInput>`,
            variantIndex: 2,
        });
        const [ci] = elementsOf(doc, "choiceInput");
        const shown = elementsOf(doc, "choice")
            .sort((p, q) => p.element.id - q.element.id)
            .map((c) => c.text);
        expect(shown).not.toEqual(["a", "b", "c", "d"]);
        expect(
            ci.element.kind === "component" &&
                ci.element.properties.choiceTexts,
        ).toEqual(shown);
        doc.dispose();
    });

    it("names an instance of a repeat only through the repeat (NAMES-1.2)", () => {
        const doc = core.createDocument();
        doc.load({
            source: `<repeat for="1 2" valueName="v"><p name="line">$v</p></repeat><repeat name="r" for="1 2" valueName="v"><p name="item">$v</p></repeat>`,
        });
        const ids = elementsOf(doc, "p").map(
            ({ element }) => element.kind === "component" && element.htmlId,
        );
        expect(ids).not.toContain("line");
        expect(ids).not.toContain("item");
        expect(ids).toEqual(expect.arrayContaining(["r:1.item", "r:2.item"]));
        doc.dispose();
    });
});

/** A saved state without the load's own seed (`sampleSeed`, #3011). */
function withoutSampleSeed(saved: { state: string }) {
    const { sampleSeed: _, ...state } = JSON.parse(saved.state);
    return { ...saved, state };
}

// ADR 0120, A11: the same release, load input and calls give the same
// results.
describe("a load replayed", () => {
    const source = `<p name="s"><samplePrimeNumbers numSamples="5" to="10000"/></p>
<p><sampleRandomNumbers numSamples="3"/></p>
<choiceInput name="ci" shuffleOrder><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>
<answer name="a"><mathInput name="mi"/><award><when>$mi = 2</when></award></answer>
<graph><point name="P">(1,2)</point></graph>`;

    function idOf(doc: DoenetDocument, path: string): number {
        const r = doc.resolvePath(path);
        if (r.status !== "resolved") throw Error(`${path} ${r.status}`);
        return r.component.component;
    }

    /** Load `input` into a new document, make the same calls, and give
     * every result and what it then saves and shows. */
    function run(input: Parameters<DoenetDocument["load"]>[0]) {
        const doc = core.createDocument();
        const loaded = doc.load(input);
        const results: unknown[] = [loaded];
        results.push(
            doc.request([
                { component: idOf(doc, "mi"), property: "value", value: "2" },
                { component: idOf(doc, "P"), property: "x", value: 3 },
            ]),
        );
        results.push(doc.submit(idOf(doc, "a")));
        results.push(doc.snapshot(), doc.getTree());
        doc.dispose();
        return { loaded, results };
    }

    it("reports the seed and anchor salt a load drew, and gives the same results given them", () => {
        const first = run({ source, variantIndex: 2 });
        expect(typeof first.loaded.seed).toBe("number");
        expect(typeof first.loaded.anchorSalt).toBe("number");
        const replayed = run({
            source,
            variantIndex: 2,
            seed: first.loaded.seed,
            anchorSalt: first.loaded.anchorSalt,
        });
        expect(replayed.results).toEqual(first.results);
    });

    it("draws again on a load given no seed", () => {
        const draws = (seed?: number) => {
            const doc = core.createDocument();
            doc.load({
                source,
                anchorSalt: 0.5,
                ...(seed !== undefined ? { seed } : {}),
            });
            const tree = JSON.stringify(doc.getTree());
            doc.dispose();
            return tree;
        };
        expect(draws(7)).toEqual(draws(7));
        expect(draws()).not.toEqual(draws());
    });
});

// What a click refuses is said in its call's update alone (step D): a
// refused request with its code and message, placed in the source, and
// never among the diagnostics, which only a compile makes.
describe("what a call refuses", () => {
    function idOf(doc: DoenetDocument, path: string): number {
        const r = doc.resolvePath(path);
        if (r.status !== "resolved") throw Error(`${path} ${r.status}`);
        return r.component.component;
    }

    it("is an update's refused request, once, and no diagnostic", () => {
        const doc = core.createDocument({ render: true });
        doc.load({
            source: `<booleanInput name="f" prefill="true"/><text name="t" fixed="$f">a</text><updateValue name="u" target="$t" newValue="b" type="text" />`,
        });
        const diagnostics = JSON.stringify(doc.getDiagnostics());
        const u = idOf(doc, "u");
        const clicked = doc.trigger(u);
        expect(clicked.ok).toBe(true);
        expect(clicked.diagnostics).toBeUndefined();
        expect(clicked.refusedRequests).toHaveLength(1);
        const said = clicked.refusedRequests[0];
        expect(said).toMatchObject({
            component: u,
            reason: "changedNothing",
            code: "doenet-w0223",
        });
        expect(said.message).toMatch(/changes nothing/);
        expect(said.position?.start.column).toBeGreaterThan(1);
        expect(JSON.stringify(doc.getDiagnostics())).toBe(diagnostics);
        // The next call is told of what it refused, not of this.
        expect(doc.setTime(0).refusedRequests).toEqual([]);
        doc.dispose();
    });

    it("refuses a renderer action the element doesn't have, and one on no element", () => {
        const doc = core.createDocument({ render: true });
        doc.load({ source: `<text name="t">a</text>` });
        const diagnostics = JSON.stringify(doc.getDiagnostics());
        const t = idOf(doc, "t");
        const unknown = (doc as any)._rendererAction({
            componentIdx: t,
            actionName: "noSuchAction",
        });
        expect(unknown.ok).toBe(true);
        expect(unknown.refusedRequests).toEqual([
            expect.objectContaining({
                component: t,
                reason: "notAllowedNow",
                code: "cells-action-unknown",
            }),
        ]);
        expect(unknown.refusedRequests[0].message).toMatch(/noSuchAction/);
        const nowhere = (doc as any)._rendererAction({
            componentIdx: 99999,
            actionName: "updateValue",
        });
        expect(nowhere.refusedRequests).toEqual([
            expect.objectContaining({
                component: 99999,
                reason: "notAllowedNow",
                code: "cells-action-no-element",
            }),
        ]);
        expect(JSON.stringify(doc.getDiagnostics())).toBe(diagnostics);
        doc.dispose();
    });
});
