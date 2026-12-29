import { describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { createJavascriptHeadlessCore } from "../headless";
import { flatDastUpdateFromJS } from "./flatDastUpdateFromJS";
import type { UpdateInstruction } from "./flatDastFromJS";

const wasm = fs.readFileSync(
    path.resolve(
        import.meta.dirname,
        "../../../doenetml-worker-rust/lib-js-wasm-binding/pkg/lib_doenetml_worker_bg.wasm",
    ),
);

type Core = Awaited<ReturnType<typeof createJavascriptHeadlessCore>>;
type Element = {
    type: "element";
    name: string;
    children: unknown[];
    data: { id: number; adapted_from?: number; [key: string]: unknown };
};

function create(doenetML: string) {
    return createJavascriptHeadlessCore({ doenetML, wasm });
}

async function idxOf(core: Core, path: string) {
    const resolution = await core.resolvePath(path);
    if (resolution.status !== "resolved") {
        throw Error(`${path} is ${resolution.status}`);
    }
    return resolution.component.componentIdx;
}

async function elements(core: Core) {
    return (await core.getFlatDast()).elements as (
        Element | { type: "error" } | null | undefined
    )[];
}

/** The elements a graph element draws, through any `<asList>` wrapper. */
async function drawnIn(core: Core, graphIdx: number): Promise<Element[]> {
    const all = await elements(core);
    const drawn: Element[] = [];
    function visit(idx: number) {
        const found = all[idx];
        if (found?.type !== "element") {
            return;
        }
        if (found.name === "asList") {
            found.children.forEach(visitChild);
        } else {
            drawn.push(found);
        }
    }
    function visitChild(child: unknown) {
        if (typeof child === "object" && child) {
            visit((child as { id: number }).id);
        }
    }
    const graph = all[graphIdx];
    if (graph?.type !== "element") {
        throw Error(`No element ${graphIdx}`);
    }
    graph.children.forEach(visitChild);
    return drawn;
}

/** The graph elements of the flat DAST, in id order. */
async function graphs(core: Core): Promise<Element[]> {
    return (await elements(core)).filter(
        (e): e is Element => e?.type === "element" && e.name === "graph",
    );
}

/**
 * A copied function, as the core reads it. (A graph's children are the
 * curves it draws, not the functions, so the copy has no path to it; this
 * reads it by the index the link gives.)
 */
async function readFunction(core: Core, idx: number) {
    return core.readProperties(idx, ["styleNumber", "formula"]);
}

describe("Flat DAST from the JavaScript core: the component an element was adapted from @group4", () => {
    it("links a function's curve to the function, and nothing drawn as itself", async () => {
        const core = await create(`
<graph name="g">
    <function name="f">x^2</function>
    <point name="P">(1,2)</point>
    <lineSegment name="l" />
    <curve name="c"><function>x</function></curve>
</graph>`);
        const f = await idxOf(core, "f");
        const drawn = await drawnIn(core, await idxOf(core, "g"));
        expect(drawn.map((e) => e.name)).toEqual([
            "curve",
            "point",
            "lineSegment",
            "curve",
        ]);

        const [fCurve, point, lineSegment, curve] = drawn;
        // The function is drawn by a curve of its own, adapted from it.
        expect(fCurve.data.id).not.toBe(f);
        expect(fCurve.data.adapted_from).toBe(f);

        // Drawn as themselves: no link, not even an `undefined` key.
        for (const [e, name] of [
            [point, "P"],
            [lineSegment, "l"],
            [curve, "c"],
        ] as const) {
            expect(e.data.id).toBe(await idxOf(core, name));
            expect("adapted_from" in e.data).toBe(false);
        }
        // Nor anything else in the document.
        const linked = (await elements(core)).filter(
            (e): e is Element =>
                e?.type === "element" && "adapted_from" in e.data,
        );
        expect(linked.map((e) => e.data.id)).toEqual([fCurve.data.id]);
        await core.terminate();
    });

    it("links each section's curve to its own function, a copy's to the copy", async () => {
        const core = await create(`
<section name="s1"><graph><function name="f" styleNumber="2">x^2</function></graph></section>
<section name="s2">
    <setup><graph><function name="f" styleNumber="3">x^2</function></graph></setup>
    <graph>$f</graph>
</section>`);
        const s1f = await idxOf(core, "s1.f");
        const s2f = await idxOf(core, "s2.f");
        const [g1, g2] = await graphs(core);

        const [curve1] = await drawnIn(core, g1.data.id);
        expect(curve1.data.adapted_from).toBe(s1f);

        // `$f` in the second graph is a function of its own, copied from
        // `s2.f` (the one in the setup, which is not drawn); its curve links
        // to that copy, which has the setup function's style.
        const [curve2] = await drawnIn(core, g2.data.id);
        const copy = curve2.data.adapted_from!;
        expect(copy).toEqual(expect.any(Number));
        expect([s1f, s2f, curve1.data.id, curve2.data.id]).not.toContain(copy);
        expect((await readFunction(core, copy)).styleNumber).toBe(3);
        expect((await readFunction(core, s1f)).styleNumber).toBe(2);
        await core.terminate();
    });

    it("links each repeat instance's curve to that instance's function", async () => {
        const core = await create(`
<setup><graph><function name="f">x^2</function></graph></setup>
<graph name="g"><repeat name="r" for="1 2" valueName="v"><function name="f">x^2</function></repeat></graph>`);
        const r1f = await idxOf(core, "r[1].f");
        const r2f = await idxOf(core, "r[2].f");
        const setupF = await idxOf(core, "f");
        const drawn = await drawnIn(core, await idxOf(core, "g"));
        expect(drawn.map((e) => e.name)).toEqual(["curve", "curve"]);
        expect(drawn.map((e) => e.data.adapted_from)).toEqual([r1f, r2f]);
        expect([r1f, r2f]).not.toContain(setupF);
        await core.terminate();
    });

    it("links the curve of a copied graph to the copy's function", async () => {
        const core = await create(`
<setup><graph name="G"><function name="f">x^2</function></graph></setup>
$G`);
        const original = await idxOf(core, "G.f");
        const [copiedGraph] = await graphs(core);
        expect(copiedGraph.data.id).not.toBe(await idxOf(core, "G"));

        // `$G` is a graph of its own, with a function of its own, copied
        // from `G.f`; its curve links to that copy.
        const [curve] = await drawnIn(core, copiedGraph.data.id);
        expect(curve.name).toBe("curve");
        const copy = curve.data.adapted_from!;
        expect(copy).toEqual(expect.any(Number));
        expect([original, curve.data.id]).not.toContain(copy);
        expect(String((await readFunction(core, copy)).formula)).toBe(
            String((await readFunction(core, original)).formula),
        );
        await core.terminate();
    });

    it("keeps the link when the function's formula changes", async () => {
        const core = await create(`
<mathInput name="mi" prefill="x^2" />
<graph name="g"><function name="f">$mi</function></graph>`);
        const f = await idxOf(core, "f");
        const g = await idxOf(core, "g");
        const [before] = await drawnIn(core, g);
        expect(before.data.adapted_from).toBe(f);

        const mi = await idxOf(core, "mi");
        await core.dispatchAction({
            componentIdx: mi,
            actionName: "updateRawValue",
            args: { rawRendererValue: "x^3" },
        });
        await core.dispatchAction({
            componentIdx: mi,
            actionName: "updateValue",
        });
        expect(
            String((await core.readProperties(f, ["formula"])).formula),
        ).toContain("3");
        const [after] = await drawnIn(core, g);
        expect(after.data.id).toBe(before.data.id);
        expect(after.data.adapted_from).toBe(f);
        await core.terminate();
    });
});

describe("flatDastUpdateFromJS: the component an element was adapted from @group4", () => {
    const curveInstruction = {
        actions: {},
        componentIdx: 13,
        componentType: "curve",
        effectiveIdx: 2,
        id: "_curve13",
        rendererType: "curve",
    };

    it("records the link on an element shipped whole", () => {
        const batches: UpdateInstruction[] = [
            {
                instructionType: "updateRendererStates",
                rendererStatesToUpdate: [
                    {
                        componentIdx: 13,
                        stateValues: { curveType: "function" },
                    },
                    {
                        componentIdx: 1,
                        stateValues: {},
                        childrenInstructions: [curveInstruction, null],
                    },
                ],
            },
        ];
        const updates = flatDastUpdateFromJS(
            batches,
            { 1: "graph", 13: "curve" },
            {},
            new Set([1]),
        );
        expect(updates[13].newFlatDastElement?.data).toEqual({
            id: 13,
            props: { curveType: "function" },
            action_names: [],
            adapted_from: 2,
        });
        // The graph is known: an update, which carries no element data.
        expect(updates[1].newFlatDastElement).toBeUndefined();
        expect(updates[1].newChildren).toEqual([
            { id: 13, annotation: "original" },
        ]);
    });

    it("records no link for an element drawn as itself, and sends none for a known one", () => {
        const batches: UpdateInstruction[] = [
            {
                instructionType: "updateRendererStates",
                rendererStatesToUpdate: [
                    { componentIdx: 3, stateValues: { hidden: false } },
                    {
                        componentIdx: 13,
                        stateValues: { curveType: "function" },
                    },
                    {
                        componentIdx: 1,
                        stateValues: {},
                        childrenInstructions: [
                            curveInstruction,
                            {
                                ...curveInstruction,
                                componentIdx: 3,
                                effectiveIdx: 3,
                                componentType: "lineSegment",
                                rendererType: "lineSegment",
                                id: "l",
                            },
                        ],
                    },
                ],
            },
        ];
        const updates = flatDastUpdateFromJS(
            batches,
            { 1: "graph", 13: "curve", 3: "lineSegment" },
            {},
            new Set([1, 13]),
        );
        const lineSegment = updates[3].newFlatDastElement!;
        expect(lineSegment.name).toBe("lineSegment");
        expect("adapted_from" in lineSegment.data).toBe(false);
        expect(updates[13].newFlatDastElement).toBeUndefined();
        expect(updates[13]).toEqual({
            changedState: { curveType: "function" },
        });
    });
});
