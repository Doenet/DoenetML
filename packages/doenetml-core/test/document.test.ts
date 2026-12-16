/**
 * The cells document through the core API alone (ADR 0120, migration step
 * 3, its first part): load, the reads, state and the host's calls.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import { fileURLToPath } from "node:url";
import {
    loadCore,
    type CallResult,
    type DoenetCore,
    type FlatDastElement,
} from "../src";

const WASM = fileURLToPath(
    new URL("../../cells-core/pkg-test/cells_wasm_bg.wasm", import.meta.url),
);

let core: DoenetCore;
beforeAll(async () => {
    core = await loadCore({ wasm: fs.readFileSync(WASM) });
});

/** The elements of a result's diff, by name. */
function named(result: CallResult, name: string): FlatDastElement[] {
    return Object.values(result.diff?.elements ?? {}).flatMap((u) =>
        u.newFlatDastElement?.type === "element" &&
        u.newFlatDastElement.name === name
            ? [u.newFlatDastElement]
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
        expect(result.diff?.root).toHaveLength(1);
        expect(named(result, "p")).toHaveLength(1);
        const [math] = named(result, "math");
        expect(math.type === "element" && math.data.props).toHaveProperty(
            "latex",
        );
        // The whole of it is what `getFlatDast` holds.
        const flat = doc.getFlatDast();
        expect(Object.keys(flat.elements).sort()).toEqual(
            Object.keys(result.diff!.elements).sort(),
        );
        expect(result.diagnostics).toEqual([]);
        expect(result.stateChanged).toBe(false);
        doc.dispose();
    });

    it("returns no diff from a document that does not render", () => {
        const doc = core.createDocument({ render: false });
        const result = doc.load({ source: `<number name="n">3</number>` });
        expect(result.ok).toBe(true);
        expect(result.diff).toBeUndefined();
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
        expect(JSON.stringify(given.diff)).toContain("Fetched");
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
        const saved = doc.saveState();
        expect(saved).toMatchObject({
            coreKind: "cells",
            variantIndex: 1,
            attempt: { attemptNumber: 2 },
        });
        expect(saved.data_format_version).toMatch(/^cells-/);
        const again = core.createDocument();
        expect(again.load({ source, savedState: saved }).ok).toBe(true);
        expect(again.saveState().state).toEqual(saved.state);
        doc.dispose();
        again.dispose();
    });

    it("refuses another core's state, and loads fresh with why", () => {
        const doc = core.createDocument();
        const result = doc.load({
            source,
            // The JavaScript core's state, which names no core.
            savedState: {
                data_format_version: "0.8.0",
                coreState: "{}",
            } as any,
        });
        expect(result.ok).toBe(true);
        expect(result.diagnostics?.[0]).toMatchObject({
            type: "warning",
            message: expect.stringContaining("another core"),
        });
        const refused = doc.loadState({
            ...doc.saveState(),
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
        expect(Object.keys(hidden.diff!.elements).length).toBeGreaterThan(0);
        expect(JSON.stringify(doc.getFlatDast())).not.toContain("A hint");
        // Setting it again changes nothing.
        expect(doc.setFlags({ showHints: false }).diff).toEqual({
            elements: {},
        });
        doc.dispose();
    });

    it("refuses the flags that come with the flat DAST in Rust", () => {
        const doc = core.createDocument();
        const result = doc.load({
            source: `<graph/>`,
            flags: { graphRenderer: "prefigure" },
        });
        expect(result.ok).toBe(false);
        expect(result.diagnostics?.[0].message).toContain("graphRenderer");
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
        expect(relocated.diff).toEqual({ elements: {} });
        doc.dispose();
    });
});

describe("a panic", () => {
    it("is the fatal result of the call that met it, until a reload", () => {
        const doc = core.createDocument();
        const source = `<p name="p">hi</p>`;
        doc.load({ source });
        const saved = doc.saveState();
        // The test build's deliberate panic, reached through the document's
        // core: no call of the API panics on purpose.
        const bridge = (doc as any)._bridge;
        const result = (doc as any)._run(() =>
            bridge.core.panic_for_test("on purpose"),
        );
        expect(result.ok).toBe(false);
        expect(result.diagnostics[0].message).toContain("stopped");
        expect(doc.setFlags({ showHints: false })).toBe(result);
        expect(() => doc.getFlatDast()).toThrow(/load the document again/);
        doc.dispose();
    });

    it("leaves a new document to load from the saved state once the core restarted", async () => {
        // The restart's new instance is ready after a turn of the event loop.
        await new Promise((r) => setTimeout(r, 0));
        const doc = core.createDocument();
        expect(doc.load({ source: `<p name="p">again</p>` }).ok).toBe(true);
        doc.dispose();
    });
});

describe("calls not implemented yet", () => {
    it("are refused, naming the part of step 3 that brings them", () => {
        const doc = core.createDocument();
        doc.load({ source: `<p/>` });
        expect(doc.request([]).diagnostics?.[0].message).toContain("3c+3d");
        expect(doc.setTime(0).diagnostics?.[0].message).toContain("3f");
        expect(() => doc.getAnswers()).toThrow(/3c\+3d/);
        doc.dispose();
    });
});
