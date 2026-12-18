/**
 * The cells core's `HeadlessCore` over the core API (`../src/headless.ts`):
 * what a headless caller relies on beyond what a document shows. The
 * principle cases and the docs examples run the cells core through it too.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import { fileURLToPath } from "node:url";
import type { HeadlessCoreFactory } from "@doenet/utils";
import { createCellsApiHeadlessCoreFactory } from "../src/headless";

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

    it("reports a tick's warning once, though a later action runs no tick", async () => {
        const core = await factory.create({
            doenetML: `<text name="t" fixed>a</text><updateValue name="u" target="$t" newValue="b" type="text" /><textInput name="ti" />`,
        });
        const warnings = async () =>
            (await core.getDiagnostics()).filter((d) => d.type === "warning");
        await core.dispatchAction({
            componentIdx: await componentIdx(core, "u"),
            actionName: "updateValue",
        });
        expect(await warnings()).toHaveLength(1);
        // A text input's `updateValue` changes nothing on the cells core.
        await core.dispatchAction({
            componentIdx: await componentIdx(core, "ti"),
            actionName: "updateValue",
        });
        expect(await warnings()).toHaveLength(1);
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
    // (SAVING-2.4), so the input shows its value, not a blank. Not yet
    // through the API: a known gap, #3456.
    it.fails("enters LaTeX typed and not entered on a reload", async () => {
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

    it("translates a renderer's actions on widgets into requests", async () => {
        const core = await factory.create({
            doenetML: `<graph name="g" /><hint name="h"><p>x</p></hint><solution name="so"><p>y</p></solution><matrixInput name="mi" /><orbitalDiagramInput name="oi" /><codeEditor name="ce" />`,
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
});
