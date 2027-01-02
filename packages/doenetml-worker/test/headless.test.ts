/**
 * The cells core's `HeadlessCore` over the core API (`../src/cells/headless.ts`):
 * what a headless caller relies on beyond what a document shows. The
 * principle cases and the docs examples run the cells core through it too.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import { fileURLToPath } from "node:url";
import type { HeadlessCoreFactory } from "@doenet/utils";
import { createCellsApiHeadlessCoreFactory } from "../src/cells/headless";

const WASM = fileURLToPath(
    new URL("../../cells-core/pkg-test/cells_wasm_bg.wasm", import.meta.url),
);

let factory: HeadlessCoreFactory;

beforeAll(async () => {
    factory = await createCellsApiHeadlessCoreFactory({
        wasm: fs.readFileSync(WASM),
    });
});

async function componentIdx(
    core: Awaited<ReturnType<HeadlessCoreFactory["create"]>>,
    name: string,
) {
    const resolved = await core.resolvePath(name);
    if (resolved.status !== "resolved") {
        throw Error(`${name} did not resolve`);
    }
    return resolved.component.componentIdx;
}

describe("cells headless core", () => {
    it("says what it supports", async () => {
        // It shows the references declared when it is made, and only
        // those (`./showReference.ts`).
        const core = await factory.create({
            doenetML: `<p name="p">hi</p><number name="n">3</number>`,
            references: [{ ref: "$n", at: "$p" }],
        });
        expect(core.capabilities).toEqual({
            loadState: false,
            grading: true,
            showReference: true,
            clock: true,
            // A reader's style overrides (#2929, CORE-REQUESTS row 115).
            styleOverrides: true,
        });
        expect((await core.showReference("$n", "$p")).value).toEqual([
            { componentType: "number", value: 3 },
        ]);
        await expect(core.showReference("$n")).rejects.toThrow(/declared/);
        expect(factory.dataFormatVersion).toMatch(/^cells-/);
        // It grades, which the cells worker's `HeadlessCore` did not.
        expect(await core.getAnswers()).toEqual([]);
        expect((await core.getDocumentCredit()).creditAchievedIfSubmit).toBe(1);
        await core.terminate();
    });

    it("resolves paths, reads public properties, and takes actions", async () => {
        const core = await factory.create({
            doenetML: `<mathInput name="mi" /><math name="m">$mi + 1</math>`,
        });
        expect(await core.resolvePath("nothing")).toEqual({
            status: "notFound",
        });
        const mi = await componentIdx(core, "mi");
        const m = await componentIdx(core, "m");
        expect(
            await core.readProperties(m, ["value", "noSuchProperty"]),
        ).toEqual({ value: "＿ + 1" });

        await core.dispatchAction({
            componentIdx: mi,
            actionName: "updateValue",
            args: { text: "x" },
        });
        expect(await core.readProperties(m, ["value"])).toEqual({
            value: "x + 1",
        });
        await expect(
            core.dispatchAction({ componentIdx: m, actionName: "noSuch" }),
        ).rejects.toThrow();
        await core.terminate();
    });

    it("drags a point by the current core's movePoint, as by its own move", async () => {
        const core = await factory.create({
            doenetML: `<graph><point name="P">(1,2)</point><point name="Q">(0,0)</point></graph>`,
        });
        const P = await componentIdx(core, "P");
        const Q = await componentIdx(core, "Q");
        await core.dispatchAction({
            componentIdx: P,
            actionName: "movePoint",
            args: { x: 3, y: 4 },
        });
        await core.dispatchAction({
            componentIdx: Q,
            actionName: "move",
            args: { x: -1, y: 5 },
        });
        expect(await core.readProperties(P, ["coords"])).toEqual({
            coords: [3, 4],
        });
        expect(await core.readProperties(Q, ["coords"])).toEqual({
            coords: [-1, 5],
        });
        await core.terminate();
    });

    it("drags a point of a curve, and a control vector of one, as its renderer drags them", async () => {
        const core = await factory.create({
            doenetML: `<graph><curve name="c" through="(1,2) (3,4) (-5,6)"><bezierControls>(3,1) (-1,5) (5,3)</bezierControls></curve><curve name="held" through="(1,2) (3,4)" draggable="false" /></graph>
<p><number name="px" extend="$c.throughPoints[1][1]" /> <number name="py" extend="$c.throughPoints[1][2]" /></p>
<p><number name="hx" extend="$held.throughPoints[1][1]" /></p>
<p><number name="v1" extend="$c.controlVectors[2][1].x" /> <number name="v2" extend="$c.controlVectors[2][2].x" /></p>`,
        });
        const c = await componentIdx(core, "c");
        const value = async (name: string) =>
            (
                await core.readProperties(await componentIdx(core, name), [
                    "value",
                ])
            ).value;
        await core.dispatchAction({
            componentIdx: c,
            actionName: "moveThroughPoint",
            args: { throughPointInd: 0, throughPoint: [7, -2] },
        });
        expect([await value("px"), await value("py")]).toEqual([7, -2]);
        await core.dispatchAction({
            componentIdx: c,
            actionName: "moveControlVector",
            args: { controlVectorInds: [1, 1], controlVector: [4, -1] },
        });
        expect([await value("v1"), await value("v2")]).toEqual([-4, 4]);
        // The core refuses it for a curve that isn't draggable.
        await core.dispatchAction({
            componentIdx: await componentIdx(core, "held"),
            actionName: "moveThroughPoint",
            args: { throughPointInd: 0, throughPoint: [7, -2] },
        });
        expect(await value("hx")).toBe(1);
        await core.terminate();
    });

    it("switches an equilibrium object that is switchable alone, and drags an equilibrium point, an equilibrium line and a cobweb's vertex", async () => {
        const core = await factory.create({
            doenetML: `<setup><function name="f">x/2</function></setup><graph>
<equilibriumPoint name="p" switchable>(1,2)</equilibriumPoint><equilibriumPoint name="p0">(1,3)</equilibriumPoint>
<equilibriumLine name="l" switchable through="(0,0) (1,2)"/><equilibriumLine name="l0" draggable="false" through="(0,0) (1,2)"/>
<equilibriumCurve name="c" switchable through="(0,0) (1,2)"/><equilibriumCurve name="c0" through="(0,0) (1,2)"/>
<cobwebPolyline name="cw" function="$f" numPoints="2" initialPoint="(4,0)"/></graph>
<p><number name="v" extend="$cw.vertices[2][1]"/></p>`,
        });
        const act = async (
            name: string,
            actionName: string,
            args: Record<string, unknown> = {},
        ) =>
            core.dispatchAction({
                componentIdx: await componentIdx(core, name),
                actionName,
                args,
            });
        const read = async (name: string, property: string) =>
            (
                await core.readProperties(await componentIdx(core, name), [
                    property,
                ])
            )[property];
        for (const [name, action] of [
            ["p", "switchPoint"],
            ["l", "switchLine"],
            ["c", "switchCurve"],
        ]) {
            await act(name, action);
            await act(`${name}0`, action);
            expect(await read(name, "stable")).toBe(false);
            expect(await read(`${name}0`, "stable")).toBe(true);
        }
        await act("p", "move", { x: 5, y: 6 });
        expect(await read("p", "coords")).toEqual([5, 6]);
        const to = { point1coords: [1, 1], point2coords: [2, 3] };
        await act("l", "moveLine", to);
        await act("l0", "moveLine", to);
        expect(await read("l", "points")).toEqual([1, 1, 2, 3]);
        expect(await read("l0", "points")).toEqual([0, 0, 1, 2]);
        await act("cw", "movePolyline", { pointCoords: { 1: [7, 7] } });
        expect(await read("v", "value")).toBe(7);
        await core.terminate();
    });

    it("says what refuses a switch or a drag of an equilibrium object, or a cobweb's drag, that is fixed, and nothing of one that isn't switchable", async () => {
        const core = await factory.create({
            doenetML: `<setup><function name="f">x/2</function></setup><booleanInput name="b" fixed/><graph>
<cobwebPolyline name="cw" function="$f" fixed/>
<equilibriumPoint name="p" switchable fixed>(1,2)</equilibriumPoint><equilibriumPoint name="p0" fixed>(1,3)</equilibriumPoint>
<equilibriumPoint name="pb" switchable stable="$b">(1,4)</equilibriumPoint><equilibriumPoint name="pl" fixLocation>(1,5)</equilibriumPoint>
<equilibriumLine name="l" switchable fixed through="(0,0) (1,2)"/><equilibriumCurve name="c" switchable fixed through="(0,0) (1,2)"/></graph>`,
        });
        const refused = async (
            name: string,
            actionName: string,
            args: Record<string, unknown> = {},
        ) =>
            (
                await core.dispatchAction({
                    componentIdx: await componentIdx(core, name),
                    actionName,
                    args,
                })
            ).refusedChanges.map(
                ({ stateVariable, reason }) => `${stateVariable} ${reason}`,
            );
        const line = { point1coords: [1, 1], point2coords: [2, 3] };
        expect(await refused("p", "switchPoint")).toEqual(["stable fixed"]);
        expect(await refused("p0", "switchPoint")).toEqual([]);
        expect(await refused("pb", "switchPoint")).toEqual(["stable fixed"]);
        expect(await refused("l", "switchLine")).toEqual(["stable fixed"]);
        expect(await refused("c", "switchCurve")).toEqual(["stable fixed"]);
        expect(await refused("p", "move", { x: 5, y: 6 })).toEqual([
            "coords fixed",
        ]);
        expect(await refused("pl", "move", { x: 5, y: 6 })).toEqual([
            "coords fixLocation",
        ]);
        expect(await refused("l", "moveLine", line)).toEqual(["points fixed"]);
        expect(
            await refused("cw", "movePolyline", { pointCoords: { 0: [7, 7] } }),
        ).toEqual(["vertices fixed"]);
        await core.terminate();
    });

    it("gives a matrix input's boxes as its children, row by row, typed into as its renderer types", async () => {
        const core = await factory.create({
            doenetML: `<matrixInput name="m" numRows="2" numColumns="2"/><math name="v">$m</math>`,
        });
        const m = await componentIdx(core, "m");
        const boxes = await core.getChildren(m);
        expect(boxes.map((b) => b.componentType)).toEqual(
            Array(4).fill("_matrixComponentInput"),
        );
        // LaTeX typed into the second box (row 1, column 2), then entered.
        await core.dispatchAction({
            componentIdx: boxes[1].componentIdx,
            actionName: "updateRawValue",
            args: { rawRendererValue: "\\frac{1}{2}" },
        });
        await core.dispatchAction({
            componentIdx: boxes[1].componentIdx,
            actionName: "updateValue",
        });
        const v = await componentIdx(core, "v");
        expect(await core.readProperties(v, ["value"])).toEqual({
            value: "[[＿, 1/2], [＿, ＿]]",
        });
        await core.terminate();
    });

    it("takes the renderer actions of a matching, a card sort and a subset of the reals", async () => {
        const core = await factory.create({
            doenetML: `<matching name="mt" shuffleOrder="false"><match><premise>a</premise><response>1</response></match><match><premise>b</premise><response>2</response></match></matching>
<cardSort name="cs" shuffleOrder="false"><card>x</card><card>y</card></cardSort>
<subsetOfRealsInput name="s"/>`,
        });
        const read = async (name: string, props: string[]) =>
            core.readProperties(await componentIdx(core, name), props);
        const act = async (name: string, actionName: string, args = {}) =>
            core.dispatchAction({
                componentIdx: await componentIdx(core, name),
                actionName,
                args,
            });
        await act("mt", "setMatch", { premiseSlot: 1, responseSlot: 1 });
        await act("mt", "setMatch", { premiseSlot: 2, responseSlot: 2 });
        await act("mt", "submitAnswer");
        await act("cs", "setMatchWith", { premiseSlot: 1, ontoPremiseSlot: 2 });
        await act("s", "addPoint", { value: 3 });
        expect(await read("mt", ["creditAchieved"])).toEqual({
            creditAchieved: 1,
        });
        // The two cards in one pile.
        expect(await read("cs", ["currentResponses"])).toEqual({
            currentResponses: [1, 1],
        });
        expect(await read("s", ["subsetValue"])).toEqual({
            subsetValue: "{3}",
        });
        await core.terminate();
    });

    it("reads the properties of a list with a type, which are a <list>'s", async () => {
        const core = await factory.create({
            doenetML: `<list type="number" name="l">1 2 3</list><list type="point" name="pl">(1,2) (3,4)</list>`,
        });
        expect(
            await core.readProperties(await componentIdx(core, "l"), [
                "numItems",
            ]),
        ).toEqual({ numItems: 3 });
        expect(
            await core.readProperties(await componentIdx(core, "pl"), [
                "numItems",
            ]),
        ).toEqual({ numItems: 2 });
        await core.terminate();
    });

    it("reads a component's children, and leaves out a prop the core keeps for itself", async () => {
        const core = await factory.create({
            doenetML: `<p name="p">a <text name="t">b</text> <math name="m">x</math></p>`,
        });
        const p = await componentIdx(core, "p");
        expect(await core.getChildren(p)).toEqual([
            {
                componentIdx: await componentIdx(core, "t"),
                componentType: "text",
            },
            {
                componentIdx: await componentIdx(core, "m"),
                componentType: "math",
            },
        ]);
        // `expr` is a prop of the core's math, not a property of the
        // document's: absent, as an unknown name is.
        const m = await componentIdx(core, "m");
        expect(await core.readProperties(m, ["value", "expr"])).toEqual({
            value: "x",
        });
        await core.terminate();
    });

    it("says which variant it loaded, and how many there are", async () => {
        const doenetML = `<selectFromSequence from="1" to="3" />`;
        const first = await factory.create({ doenetML });
        expect(first.variantIndex).toBe(1);
        expect(first.numVariants).toBe(3);
        await first.terminate();
        const third = await factory.create({ doenetML, variantIndex: 3 });
        expect(third.variantIndex).toBe(3);
        await third.terminate();
        const named = await factory.create({
            doenetML: `<variantControl numVariants="3" variantNames="cat dog" />${doenetML}`,
        });
        expect(named.variantNames).toEqual(["cat", "dog", "c"]);
        await named.terminate();
    });

    it("refuses every call once terminated", async () => {
        const core = await factory.create({
            doenetML: `<text name="t">a</text>`,
        });
        const t = await componentIdx(core, "t");
        await core.terminate();
        await core.terminate();
        await expect(core.resolvePath("t")).rejects.toThrow(/terminated/);
        await expect(core.readProperties(t, ["value"])).rejects.toThrow(
            /terminated/,
        );
        await expect(core.getFlatDast()).rejects.toThrow(/terminated/);
    });

    it("reads a property the schema gives no type, and an array property of one entry as an array", async () => {
        const core = await factory.create({
            doenetML: `<slider name="s" from="0" to="10" /><choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>`,
        });
        const s = await componentIdx(core, "s");
        const ci = await componentIdx(core, "ci");
        await core.dispatchAction({
            componentIdx: s,
            actionName: "changeValue",
            args: { value: 3 },
        });
        await core.dispatchAction({
            componentIdx: ci,
            actionName: "updateSelectedIndices",
            args: { selectedIndices: [2] },
        });
        expect(await core.readProperties(s, ["value"])).toEqual({ value: 3 });
        expect(
            await core.readProperties(ci, ["selectedValue", "selectedIndex"]),
        ).toEqual({ selectedValue: "b", selectedIndex: 2 });
        await core.terminate();

        // `selectedValues` is an array property (`isArray` in the schema):
        // of an input with one choice it is an array of one.
        const one = await factory.create({
            doenetML: `<choiceInput name="ci"><choice>a</choice></choiceInput>`,
        });
        const ci1 = await componentIdx(one, "ci");
        await one.dispatchAction({
            componentIdx: ci1,
            actionName: "updateSelectedIndices",
            args: { selectedIndices: [1] },
        });
        expect(await one.readProperties(ci1, ["selectedValues"])).toEqual({
            selectedValues: ["a"],
        });
        await one.terminate();
    });

    it("gives the document as flat DAST", async () => {
        const core = await factory.create({
            doenetML: `<p><text name="t">hello</text></p>`,
        });
        const t = await componentIdx(core, "t");
        const dast = await core.getFlatDast();
        expect(dast.type).toBe("root");
        expect(
            dast.elements.find((e) => e?.type === "element" && e.data.id === t),
        ).toMatchObject({ type: "element", name: "text" });
        await core.terminate();
    });

    it("reports diagnostics with their level and position", async () => {
        const doenetML = `<p>$nothing</p>`;
        const core = await factory.create({ doenetML });
        const diagnostics = await core.getDiagnostics();
        const error = diagnostics.find((d) => d.type === "error");
        expect(error).toBeDefined();
        expect(error!.position).toBeDefined();
        const { start, end } = error!.position!;
        expect(doenetML.slice(start.offset, end.offset)).toBe("$nothing");
        await core.terminate();
    });

    it("keeps no diagnostic of a tick: a refused update adds none", async () => {
        const core = await factory.create({
            // Fixed through an input, so the update can act in principle
            // (one that never can is an error at load) and its tick refuses it.
            doenetML: `<booleanInput name="f" prefill="true"/><text name="t" fixed="$f">a</text><updateValue name="u" target="$t" newValue="b" type="text" /><textInput name="ti" />`,
        });
        // What a click refuses is said in its call's update alone, never
        // among the diagnostics, which are the load's (step D).
        const diagnostics = async () =>
            JSON.stringify(await core.getDiagnostics());
        const loaded = await diagnostics();
        await core.dispatchAction({
            componentIdx: await componentIdx(core, "u"),
            actionName: "updateValue",
        });
        expect(await diagnostics()).toBe(loaded);
        await core.dispatchAction({
            componentIdx: await componentIdx(core, "ti"),
            actionName: "updateValue",
        });
        expect(await diagnostics()).toBe(loaded);
        await core.terminate();
    });

    it("restores a saved state", async () => {
        const doenetML = `<mathInput name="mi" /><math name="m">$mi</math>`;
        const core = await factory.create({ doenetML });
        await core.dispatchAction({
            componentIdx: await componentIdx(core, "mi"),
            actionName: "updateValue",
            args: { text: "y" },
        });
        const savedState = await core.serializeState();
        await core.terminate();

        const restored = await factory.create({ doenetML, savedState });
        expect(
            await restored.readProperties(await componentIdx(restored, "m"), [
                "value",
            ]),
        ).toEqual({ value: "y" });
        await restored.terminate();
    });

    // LaTeX typed and not entered (#3359) is entered on a reload
    // (SAVING-2.4), so the input shows its value, not a blank: into an
    // empty input too, whose `immediateValue` reads null (#3782).
    it("enters LaTeX typed and not entered on a reload", async () => {
        const doenetML = `<mathInput name="mi" /><math name="m">$mi</math>`;
        const core = await factory.create({ doenetML });
        await core.dispatchAction({
            componentIdx: await componentIdx(core, "mi"),
            actionName: "updateRawValue",
            args: { rawRendererValue: "\\frac{y}{2}" },
        });
        const savedState = await core.serializeState();
        await core.terminate();

        const restored = await factory.create({ doenetML, savedState });
        expect(
            await restored.readProperties(await componentIdx(restored, "m"), [
                "value",
            ]),
        ).toEqual({ value: "y/2" });
        await restored.terminate();
    });

    // #3597: the editor's keystroke is the edit; Enter enters the LaTeX
    // typed, read as the input reads it.
    it("takes a math input's keystrokes as its edit, and Enter as their entry", async () => {
        const core = await factory.create({
            doenetML: `<mathInput name="mi" prefill="x+1"/><math name="m">$mi</math><number name="n">1</number><mathInput name="mn" bindValueTo="$n"/>`,
        });
        const [mi, m, mn, n] = await Promise.all(
            ["mi", "m", "mn", "n"].map((name) => componentIdx(core, name)),
        );
        const act = (
            componentIdx: number,
            actionName: string,
            args?: Record<string, unknown>,
        ) => core.dispatchAction({ componentIdx, actionName, args });
        await act(mi, "updateRawValue", { rawRendererValue: "\\frac{1}{2}" });
        expect(await core.readProperties(mi, ["immediateValue"])).toEqual({
            immediateValue: "1/2",
        });
        expect(await core.readProperties(m, ["value"])).toEqual({
            value: "x + 1",
        });
        await act(mi, "updateValue");
        expect(await core.readProperties(m, ["value"])).toEqual({
            value: "1/2",
        });
        // A keystroke that doesn't parse is the blank, entered as one.
        await act(mi, "updateRawValue", { rawRendererValue: "a@" });
        await act(mi, "updateValue");
        expect(await core.readProperties(m, ["value"])).toEqual({
            value: "＿",
        });
        // Bound to a number: the LaTeX waits for Enter.
        await act(mn, "updateRawValue", { rawRendererValue: "5" });
        expect(await core.readProperties(n, ["value"])).toEqual({ value: 1 });
        await act(mn, "updateValue");
        expect(await core.readProperties(n, ["value"])).toEqual({ value: 5 });
        await core.terminate();
    });

    // #3597: a change of the value drops an edit typed before it, so a
    // later Enter enters nothing.
    it("drops LaTeX typed when the input's value changes before Enter", async () => {
        const core = await factory.create({
            doenetML: `<mathInput name="mi" prefill="x"/><updateValue name="u" target="$mi" newValue="z" type="math"/>`,
        });
        const [mi, u] = await Promise.all(
            ["mi", "u"].map((name) => componentIdx(core, name)),
        );
        await core.dispatchAction({
            componentIdx: mi,
            actionName: "updateRawValue",
            args: { rawRendererValue: "y" },
        });
        expect(await core.readProperties(mi, ["immediateValue"])).toEqual({
            immediateValue: "y",
        });
        await core.dispatchAction({
            componentIdx: u,
            actionName: "updateValue",
        });
        await core.dispatchAction({
            componentIdx: mi,
            actionName: "updateValue",
        });
        expect(
            await core.readProperties(mi, ["value", "immediateValue"]),
        ).toEqual({ value: "z", immediateValue: "z" });
        await core.terminate();
    });

    // As the JavaScript core, which keeps 7.
    it("drops LaTeX typed into one bound to a number when the number changes before Enter", async () => {
        const core = await factory.create({
            doenetML: `<number name="t">3</number><mathInput name="mi" bindValueTo="$t"/><updateValue name="u" target="$t" newValue="7"/>`,
        });
        const [t, mi, u] = await Promise.all(
            ["t", "mi", "u"].map((name) => componentIdx(core, name)),
        );
        await core.dispatchAction({
            componentIdx: mi,
            actionName: "updateRawValue",
            args: { rawRendererValue: "5" },
        });
        await core.dispatchAction({
            componentIdx: u,
            actionName: "updateValue",
        });
        await core.dispatchAction({
            componentIdx: mi,
            actionName: "updateValue",
        });
        expect(await core.readProperties(t, ["value"])).toEqual({ value: 7 });
        // Typed and entered with no change between, it is entered.
        await core.dispatchAction({
            componentIdx: mi,
            actionName: "updateRawValue",
            args: { rawRendererValue: "5" },
        });
        await core.dispatchAction({
            componentIdx: mi,
            actionName: "updateValue",
        });
        expect(await core.readProperties(t, ["value"])).toEqual({ value: 5 });
        await core.terminate();
    });

    // Enter with nothing typed (a renderer's blur) leaves the number as it
    // is, as the JavaScript core does; it isn't entered as no number. A
    // keystroke not entered before a reload is entered by it (SAVING-2.4).
    it("leaves a number bound to a math input as it is on Enter with nothing typed", async () => {
        const doenetML = `<number name="t">3</number><mathInput name="mi" bindValueTo="$t"/>`;
        const core = await factory.create({ doenetML });
        const [t, mi] = await Promise.all(
            ["t", "mi"].map((name) => componentIdx(core, name)),
        );
        await core.dispatchAction({
            componentIdx: mi,
            actionName: "updateValue",
        });
        expect(await core.readProperties(t, ["value"])).toEqual({ value: 3 });
        await core.dispatchAction({
            componentIdx: mi,
            actionName: "updateRawValue",
            args: { rawRendererValue: "5" },
        });
        const savedState = await core.serializeState();
        await core.terminate();

        const restored = await factory.create({ doenetML, savedState });
        await restored.dispatchAction({
            componentIdx: await componentIdx(restored, "mi"),
            actionName: "updateValue",
        });
        expect(
            await restored.readProperties(await componentIdx(restored, "t"), [
                "value",
            ]),
        ).toEqual({ value: 5 });
        await restored.terminate();
    });

    // #3675: the host's cap on attempts.
    it.each([
        [2, 2],
        ["1", 1],
        [1.5, 1],
        [-Infinity, 0],
        [null, Infinity],
        [Infinity, Infinity],
    ])(
        "takes the host's maxNumAttempts flag %s as a cap of %s",
        async (flag, cap) => {
            const doenetML = `<answer name="a">x</answer>`;
            const flags = { maxNumAttempts: flag as number | null };
            const core = await factory.create({ doenetML, flags });
            const a = await componentIdx(core, "a");
            const left = async (c: typeof core) =>
                (await c.readProperties(a, ["numAttemptsLeft"]))
                    .numAttemptsLeft;
            expect(await left(core)).toBe(cap);
            const savedState = await core.serializeState();
            await core.terminate();
            // and after a reload
            const restored = await factory.create({
                doenetML,
                flags,
                savedState,
            });
            expect(await left(restored)).toBe(cap);
            await restored.terminate();
        },
    );

    it("takes the host's cap from this session's flags after a reload", async () => {
        const doenetML = `<answer name="a">x</answer>`;
        const core = await factory.create({
            doenetML,
            flags: { maxNumAttempts: 2 },
        });
        const a = await componentIdx(core, "a");
        const savedState = await core.serializeState();
        await core.terminate();
        for (const [maxNumAttempts, left] of [
            [null, Infinity],
            [1, 1],
            [5, 5],
        ]) {
            const restored = await factory.create({
                doenetML,
                flags: { maxNumAttempts },
                savedState,
            });
            expect(await componentIdx(restored, "a")).toBe(a);
            expect(
                (await restored.readProperties(a, ["numAttemptsLeft"]))
                    .numAttemptsLeft,
            ).toBe(left);
            await restored.terminate();
        }
    });

    it("reports the credit an answer would get, whatever the host's cap", async () => {
        const doenetML = `<answer name="a">x</answer>`;
        // Entered before the cap: with no attempt left, the answer's box is
        // disabled and takes no entry, in the JavaScript core too.
        const before = await factory.create({ doenetML });
        const [input] = (await before.getAnswers())[0].inputs;
        await before.dispatchAction({
            componentIdx: input.componentIdx,
            actionName: "updateRawValue",
            args: { rawRendererValue: "x" },
        });
        await before.dispatchAction({
            componentIdx: input.componentIdx,
            actionName: "updateValue",
        });
        const savedState = await before.serializeState();
        await before.terminate();
        const core = await factory.create({
            doenetML,
            flags: { maxNumAttempts: 0 },
            savedState,
        });
        const a = await componentIdx(core, "a");
        await core.dispatchAction({
            componentIdx: a,
            actionName: "submitAnswer",
        });
        const [answer] = await core.getAnswers();
        expect(answer.stored.numSubmissions).toBe(0);
        expect(answer.creditAchievedIfSubmit).toBe(1);
        await core.terminate();

        // Typed under the cap: refused, so there is nothing to grade.
        const capped = await factory.create({
            doenetML,
            flags: { maxNumAttempts: 0 },
        });
        const [box] = (await capped.getAnswers())[0].inputs;
        await capped.dispatchAction({
            componentIdx: box.componentIdx,
            actionName: "updateRawValue",
            args: { rawRendererValue: "x" },
        });
        await capped.dispatchAction({
            componentIdx: box.componentIdx,
            actionName: "updateValue",
        });
        expect((await capped.getAnswers())[0].creditAchievedIfSubmit).toBe(0);
        await capped.terminate();
    });

    // #3675: a container's check-work button.
    it("translates a container's check-work button", async () => {
        const core = await factory.create({
            doenetML: `<section name="s" sectionWideCheckWork><answer name="a">x</answer></section><p name="p"><answer name="b">y</answer></p>`,
        });
        const [s, p] = await Promise.all(
            ["s", "p"].map((name) => componentIdx(core, name)),
        );
        await core.dispatchAction({
            componentIdx: s,
            actionName: "submitAllAnswers",
        });
        expect(await core.readProperties(s, ["numSubmissions"])).toEqual({
            numSubmissions: 1,
        });
        await expect(
            core.dispatchAction({
                componentIdx: p,
                actionName: "submitAllAnswers",
            }),
        ).rejects.toThrow(/section-wide check work/);
        await core.terminate();
    });

    it("translates a renderer's actions on widgets into requests", async () => {
        const core = await factory.create({
            doenetML: `<graph name="g" /><hint name="h"><p>x</p></hint><solution name="so"><p>y</p></solution><matrixInput name="mi" /><orbitalDiagramInput name="oi" /><codeEditor name="ce" /><paginator name="pg"><p>a</p><p>b</p></paginator>`,
        });
        const at = (name: string) => componentIdx(core, name);
        const act = async (
            name: string,
            actionName: string,
            args?: Record<string, unknown>,
        ) =>
            core.dispatchAction({
                componentIdx: await at(name),
                actionName,
                args,
            });
        const read = async (name: string, props: string[]) =>
            core.readProperties(await at(name), props);

        await act("g", "changeBoundingBox", {
            xMin: -2,
            xMax: 3,
            yMin: -4,
            yMax: 5,
        });
        expect(await read("g", ["xMin", "xMax", "yMin", "yMax"])).toEqual({
            xMin: -2,
            xMax: 3,
            yMin: -4,
            yMax: 5,
        });
        await act("pg", "setPage", { number: 2 });
        expect(await read("pg", ["currentPage"])).toEqual({ currentPage: 2 });
        await act("h", "revealHint");
        expect(await read("h", ["open"])).toEqual({ open: true });
        await act("h", "toggle", { open: false });
        expect(await read("h", ["open"])).toEqual({ open: false });
        await act("so", "revealSolution");
        expect(await read("so", ["open"])).toEqual({ open: true });
        await act("so", "closeSolution");
        expect(await read("so", ["open"])).toEqual({ open: false });
        await act("mi", "updateNumRows", { numRows: 2 });
        await act("mi", "updateNumColumns", { numColumns: 3 });
        expect(await read("mi", ["numRows", "numColumns"])).toEqual({
            numRows: 2,
            numColumns: 3,
        });
        await act("oi", "selectRow", { index: 1 });
        expect(await read("oi", ["selectedRowIndex"])).toEqual({
            selectedRowIndex: 1,
        });
        await act("ce", "updateImmediateValue", { text: "abc" });
        await act("ce", "updateValue");
        expect(await read("ce", ["value"])).toEqual({ value: "abc" });
        await core.terminate();
    });

    it("arranges a Parsons problem's blocks, in the places they are shown", async () => {
        const core = await factory.create({
            doenetML: `<parsons name="pa"><block>a</block><block>b</block></parsons>`,
        });
        const pa = await componentIdx(core, "pa");
        await core.dispatchAction({
            componentIdx: pa,
            actionName: "updateArrangement",
            args: { order: [2, 1], indents: [0, 1] },
        });
        expect(await core.readProperties(pa, ["solutionIndents"])).toEqual({
            solutionIndents: [0, 1],
        });
        await core.terminate();
    });

    it("goes on from a state another clock saved", async () => {
        const doenetML = `<number name="n">1</number><animateFromSequence name="a" target="$n" from="1" to="9" animationInterval="100"/><callAction name="start" target="$a" actionName="startAnimation"/>`;
        const value = async (
            core: Awaited<ReturnType<HeadlessCoreFactory["create"]>>,
        ) =>
            (
                await core.readProperties(await componentIdx(core, "n"), [
                    "value",
                ])
            ).value;
        const viewer = await factory.create({ doenetML });
        await viewer.advanceTime!(500_000);
        await viewer.dispatchAction({
            componentIdx: await componentIdx(viewer, "start"),
            actionName: "callAction",
        });
        await viewer.advanceTime!(250);
        expect(await value(viewer)).toBe(3);
        const saved = await viewer.serializeState();
        await viewer.terminate();

        // By its own clock, the next step is 50 ms on.
        const own = await factory.create({ doenetML, savedState: saved });
        await own.advanceTime!(49);
        expect(await value(own)).toBe(3);
        await own.advanceTime!(1);
        expect(await value(own)).toBe(4);
        await own.terminate();

        // A viewer's state doesn't say what its clock was: the next step is
        // due at once, not 500 seconds on.
        const { time, ...coreInfo } = JSON.parse(saved.coreInfo as string);
        expect(time).toBe(500_250);
        const other = await factory.create({
            doenetML,
            savedState: { ...saved, coreInfo: JSON.stringify(coreInfo) },
        });
        expect(await value(other)).toBe(3);
        await other.advanceTime!(100);
        expect(await value(other)).toBe(5);
        await other.terminate();
    });

    it("rejects a time in which too many steps are due", async () => {
        const core = await factory.create({
            doenetML: `<number name="n">1</number><animateFromSequence name="a" target="$n" from="1" to="2" animationInterval="0.00001"/><callAction name="start" target="$a" actionName="startAnimation"/>`,
        });
        await core.dispatchAction({
            componentIdx: await componentIdx(core, "start"),
            actionName: "callAction",
        });
        await expect(core.advanceTime!(1)).rejects.toThrow(/animation steps/);
        await core.terminate();
    });

    describe("the credit if submitted, of answers made since the load", () => {
        const answer = (name: string, value: number) =>
            `<p><answer name="${name}"><mathInput name="${name}i"/>${value}</answer></p>`;
        /** Each answer's key and credit if submitted, once `entries` are
         * entered, and the same from the state saved then. */
        async function credits(doenetML: string, entries: [string, string][]) {
            const core = await factory.create({ doenetML });
            await core.getAnswers();
            for (const [path, text] of entries) {
                await core.dispatchAction({
                    componentIdx: await componentIdx(core, path),
                    actionName: "updateValue",
                    args: { text },
                });
            }
            const saved = await factory.create({
                doenetML,
                savedState: await core.serializeState(),
            });
            const read = async (c: typeof core) =>
                Object.fromEntries(
                    (await c.getAnswers()).map((a) => [
                        a.stableKey,
                        a.creditAchievedIfSubmit,
                    ]),
                );
            const both = { live: await read(core), saved: await read(saved) };
            await core.terminate();
            await saved.terminate();
            return both;
        }

        it("is each answer's own after a repeat has grown", async () => {
            const { live, saved } = await credits(
                `<mathInput name="n" prefill="1"/><repeatForSequence name="r" length="$n">${answer("a", 4)}</repeatForSequence>${answer("z", 5)}`,
                [
                    ["n", "3"],
                    ["r[2].ai", "4"],
                ],
            );
            expect(live).toEqual({
                "r[1].a": 0,
                "r[2].a": 1,
                "r[3].a": 0,
                z: 0,
            });
            expect(saved).toEqual(live);
        });

        it("is under the answer's key once the case it is in shows, and under none once it doesn't", async () => {
            const source = `<mathInput name="n" prefill="0"/><conditionalContent name="c"><case condition="$n>1">${answer("a", 4)}</case><else>${answer("e", 7)}</else></conditionalContent>${answer("z", 5)}`;
            const shown = await credits(source, [
                ["n", "3"],
                ["c.ai", "4"],
                ["zi", "5"],
            ]);
            expect(shown.live).toEqual({ "c.a": 1, null: 0, z: 1 });
            expect(shown.saved).toEqual(shown.live);
        });

        it("is not disturbed by an answer a submission shows", async () => {
            const { live } = await credits(
                `${answer("a", 4)}<conditionalContent name="c"><case condition="$a.numSubmissions>0">${answer("b", 4)}</case></conditionalContent>${answer("z", 5)}`,
                [
                    ["ai", "4"],
                    ["zi", "5"],
                ],
            );
            expect(live).toMatchObject({ a: 1, z: 1 });
        });
    });
});
