/**
 * The widget edits a viewer computes as whole values (ADR 0120, Decision
 * 4), each through the core: the edit formed from the line or diagram the
 * flat DAST shows, requested, and read back. The cases are the cells
 * core's for the actions of the same names (`subset_of_reals_input.spec.rs`,
 * `orbital_diagram_input.spec.rs`), which carry out the current core's.
 */
import { beforeAll, describe, expect, it } from "vitest";
import fs from "node:fs";
import { fileURLToPath } from "node:url";
import {
    loadCore,
    numberLineEdit,
    numberLineShown,
    orbitalDiagramEdit,
    type DoenetCore,
    type DoenetDocument,
    type NumberLine,
    type NumberLineEdit,
    type OrbitalDiagram,
    type OrbitalDiagramEdit,
} from "../src";

const WASM = fileURLToPath(
    new URL("../../cells-core/pkg-test/cells_wasm_bg.wasm", import.meta.url),
);

let core: DoenetCore;
beforeAll(async () => {
    core = await loadCore({ wasm: fs.readFileSync(WASM) });
});

/** A document of `source`, and the component `name` names in it. */
function load(source: string, name: string): [DoenetDocument, number] {
    const doc = core.createDocument();
    doc.load({ source });
    const r = doc.resolvePath(name);
    if (r.status !== "resolved") throw Error(`${name} ${r.status}`);
    return [doc, r.component.component];
}

/** The props the flat DAST shows of component `id`. */
function propsOf(doc: DoenetDocument, id: number): Record<string, any> {
    const e = doc.getFlatDast().elements[id];
    if (e?.type !== "element") throw Error(`${id} is no element`);
    return e.data.props as Record<string, any>;
}

describe("numberLineEdit", () => {
    /** Each edit made as a viewer makes it: formed, then requested. */
    function numberLine(source: string) {
        const [doc, s] = load(source, "s");
        const line = (): NumberLine => propsOf(doc, s).line;
        const edit = (e: NumberLineEdit) => {
            const value = numberLineEdit(line(), e);
            if (value === null) return;
            const result = doc.request([
                { component: s, prop: "subsetValue", value: value.subsetValue },
                {
                    component: s,
                    prop: "additionalPoints",
                    value: value.additionalPoints,
                },
            ]);
            expect(result.refusedChanges).toEqual([]);
        };
        // The subset as read, and the additional points as the line shows
        // them (they are no public property).
        const read = () => ({
            subsetValue: doc.readProperties(s, ["subsetValue"]).subsetValue,
            additionalPoints: line().additionalPoints,
        });
        return { doc, line, edit, read };
    }

    it("adds, toggles and deletes points", () => {
        const { doc, edit, read } = numberLine(
            `<subsetOfRealsInput name="s"/>`,
        );
        edit({ kind: "addPoint", value: 2.2 });
        expect(read().subsetValue).toBe("{2}");
        edit({ kind: "addPoint", value: -3 });
        expect(read().subsetValue).toBe("{-3} ∪ {2}");
        edit({ kind: "togglePoint", pointInd: 1 });
        expect(read()).toEqual({ subsetValue: "{-3}", additionalPoints: [2] });
        edit({ kind: "deletePoint", pointInd: 1 });
        expect(read()).toEqual({ subsetValue: "{-3}", additionalPoints: [] });
        doc.dispose();
    });

    it("toggles intervals between shown points", () => {
        const { doc, edit, read } = numberLine(
            `<subsetOfRealsInput name="s"/>`,
        );
        edit({ kind: "addPoint", value: 1 });
        edit({ kind: "addPoint", value: 4 });
        // The line: (-∞, 1), 1, (1, 4), 4, (4, ∞).
        edit({ kind: "toggleInterval", intervalInd: 1 });
        expect(read().subsetValue).toBe("[1, 4]");
        edit({ kind: "toggleInterval", intervalInd: 2 });
        expect(read().subsetValue).toBe("[1, ∞)");
        edit({ kind: "togglePoint", pointInd: 0 });
        expect(read().subsetValue).toBe("(1, ∞)");
        edit({ kind: "toggleInterval", intervalInd: 0 });
        expect(read().subsetValue).toBe("(-∞, 1) ∪ (1, ∞)");
        doc.dispose();
    });

    it("shows a point inside an interval, and splits it when toggled", () => {
        const { doc, edit, read } = numberLine(
            `<subsetOfRealsInput name="s" prefill="(0, 5)"/>`,
        );
        edit({ kind: "addPoint", value: 2 });
        expect(read()).toEqual({
            subsetValue: "(0, 5)",
            additionalPoints: [2],
        });
        edit({ kind: "togglePoint", pointInd: 1 });
        expect(read()).toEqual({
            subsetValue: "(0, 2) ∪ (2, 5)",
            additionalPoints: [],
        });
        edit({ kind: "movePoint", pointInd: 0, value: -1.3 });
        expect(read().subsetValue).toBe("(-1.5, 2) ∪ (2, 5)");
        doc.dispose();
    });

    it("clears the line, and makes it the whole line", () => {
        const { doc, edit, read } = numberLine(
            `<subsetOfRealsInput name="s" prefill="[1,2] union {7}"/>`,
        );
        edit({ kind: "setToR" });
        expect(read().subsetValue).toBe("R");
        edit({ kind: "clear" });
        expect(read().subsetValue).toBe("∅");
        doc.dispose();
    });

    it("holds a point to the line and rounds it to dx", () => {
        const { doc, edit, read } = numberLine(
            `<subsetOfRealsInput name="s" prefill="[1,2) union {5}" xMin="-2" xMax="3" dx="0.25"/>`,
        );
        edit({ kind: "addPoint", value: -7 });
        expect(read().subsetValue).toBe("{-2} ∪ [1, 2) ∪ {5}");
        edit({ kind: "addPoint", value: 0.4 });
        expect(read().subsetValue).toBe("{-2} ∪ {0.5} ∪ [1, 2) ∪ {5}");
        doc.dispose();
    });

    it("carries out the bridge's run of edits, as the actions did", () => {
        const { doc, line, edit, read } = numberLine(
            `<subsetOfRealsInput name="s" prefill="(0, 5)" xMin="-4" xMax="6"/>`,
        );
        edit({ kind: "addPoint", value: 2.2 });
        expect(numberLineShown(line()).points).toEqual([
            { value: 0, inSubset: false },
            { value: 2, inSubset: true, additional: 0 },
            { value: 5, inSubset: false },
        ]);
        edit({ kind: "togglePoint", pointInd: 1 });
        expect(read().subsetValue).toBe("(0, 2) ∪ (2, 5)");
        edit({ kind: "togglePoint", pointInd: 0 });
        edit({ kind: "movePoint", pointInd: 2, value: 3.6 });
        edit({ kind: "toggleInterval", intervalInd: 3 });
        expect(read().subsetValue).toBe("[0, 2) ∪ (2, 3.5) ∪ (3.5, ∞)");
        // Taken in, the point joins the intervals and stays shown.
        edit({ kind: "togglePoint", pointInd: 2 });
        expect(read().subsetValue).toBe("[0, 2) ∪ (2, ∞)");
        expect(numberLineShown(line()).points).toEqual([
            { value: 0, inSubset: true },
            { value: 2, inSubset: false },
            { value: 3.5, inSubset: true, additional: 0 },
        ]);
        edit({ kind: "deletePoint", pointInd: 1 });
        expect(read().subsetValue).toBe("[0, ∞)");
        doc.dispose();
    });

    it("changes nothing for an index that names nothing", () => {
        const line: NumberLine = {
            points: [],
            intervals: [],
            additionalPoints: [],
            dx: 0.5,
            xMin: -10,
            xMax: 10,
        };
        expect(numberLineEdit(line, { kind: "deletePoint", pointInd: 0 })).toBe(
            null,
        );
        expect(
            numberLineEdit(line, { kind: "toggleInterval", intervalInd: 1.5 }),
        ).toBe(null);
        expect(numberLineEdit(line, { kind: "addPoint", value: NaN })).toBe(
            null,
        );
        expect(numberLineEdit(line, { kind: "clear" })).toEqual({
            subsetValue: "",
            additionalPoints: [],
        });
    });
    it("reads an end that comes as null as infinite", () => {
        const line = (ends: [number | null, number | null]): NumberLine => ({
            points: [{ value: 1, inSubset: true }],
            intervals: [ends],
            additionalPoints: [],
            dx: 0.5,
            xMin: -10,
            xMax: 10,
        });
        for (const ends of [
            [1, Infinity],
            [1, null],
        ] as [number, number | null][]) {
            expect(
                numberLineEdit(line(ends), {
                    kind: "togglePoint",
                    pointInd: 0,
                }),
            ).toEqual({ subsetValue: "(1, ∞)", additionalPoints: [] });
        }
    });
});

describe("orbitalDiagramEdit", () => {
    /** Each edit made as a viewer makes it: formed, then requested. */
    function diagram(source: string) {
        const [doc, od] = load(source, "od");
        const state = (): OrbitalDiagram => {
            const p = doc.readProperties(od, [
                "value",
                "selectedRowIndex",
                "selectedBoxIndex",
            ]);
            return {
                rows: JSON.parse(p.value as string),
                selectedRowIndex: p.selectedRowIndex as number,
                selectedBoxIndex: p.selectedBoxIndex as number,
            };
        };
        const edit = (e: OrbitalDiagramEdit) => {
            const d = orbitalDiagramEdit(state(), e);
            const result = doc.request([
                { component: od, prop: "value", value: d.rows },
                {
                    component: od,
                    prop: "selectedRowIndex",
                    value: d.selectedRowIndex,
                },
                {
                    component: od,
                    prop: "selectedBoxIndex",
                    value: d.selectedBoxIndex,
                },
            ]);
            expect(result.refusedChanges).toEqual([]);
        };
        const select = (row: number, box: number) =>
            doc.request([
                { component: od, prop: "selectedRowIndex", value: row },
                { component: od, prop: "selectedBoxIndex", value: box },
            ]);
        return { doc, state, edit, select };
    }

    it("adds a row on top and boxes and arrows to it", () => {
        const { doc, state, edit } = diagram(
            `<orbitalDiagramInput name="od"/>`,
        );
        edit({ kind: "addBox" });
        edit({ kind: "addUpArrow" });
        edit({ kind: "addDownArrow" });
        edit({ kind: "addRow" });
        edit({ kind: "updateRowText", text: "2s" });
        edit({ kind: "addBox" });
        edit({ kind: "addUpArrow" });
        expect(state().rows).toEqual([
            { orbitalText: "", boxes: ["UD"] },
            { orbitalText: "2s", boxes: ["U"] },
        ]);
        doc.dispose();
    });

    it("edits the selected row and box, and clears the selection as the actions do", () => {
        const { doc, state, edit, select } = diagram(
            `<orbitalDiagramInput name="od" prefill="(u,d) (u)" />`,
        );
        select(1, 1);
        edit({ kind: "addDownArrow" });
        edit({ kind: "removeArrow" });
        edit({ kind: "removeArrow" });
        expect(state().rows[0].boxes).toEqual(["", "D"]);
        // A box added where a row is selected leaves no box selected.
        edit({ kind: "addBox" });
        expect(state()).toMatchObject({
            selectedRowIndex: 1,
            selectedBoxIndex: 0,
        });
        edit({ kind: "removeBox" });
        expect(state().rows[0].boxes).toEqual(["", "D"]);
        edit({ kind: "removeRow" });
        expect(state()).toEqual({
            rows: [{ orbitalText: "", boxes: ["U"] }],
            selectedRowIndex: 0,
            selectedBoxIndex: 0,
        });
        // Never the last row; no more than three arrows.
        edit({ kind: "removeRow" });
        edit({ kind: "addUpArrow" });
        edit({ kind: "addUpArrow" });
        edit({ kind: "addUpArrow" });
        expect(state().rows).toEqual([{ orbitalText: "", boxes: ["UUU"] }]);
        doc.dispose();
    });
});
