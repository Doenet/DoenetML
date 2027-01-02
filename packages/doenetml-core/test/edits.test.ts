/**
 * The widget edits a viewer computes as whole values (ADR 0120, Decision
 * 4). Each case is a step of the cells core's spec cases for the actions
 * of the same names (`subset_of_reals_input.spec.rs`,
 * `orbital_diagram_input.spec.rs`), which carry out the current core's:
 * the line or diagram the core holds before the step, and what the edit
 * asks for. The core merges a subset's pieces as it reads them, so
 * `(1, 4) ∪ {1} ∪ {4}` is its `[1, 4]`.
 */
import { describe, expect, it } from "vitest";
import {
    numberLineEdit,
    numberLineShown,
    orbitalDiagramEdit,
    type NumberLine,
    type OrbitalDiagram,
} from "../src";

/** A line from -10 to 10, a point every 0.5, as written by default. */
function line(parts: Partial<NumberLine> = {}): NumberLine {
    return {
        points: [],
        intervals: [],
        additionalPoints: [],
        dx: 0.5,
        xMin: -10,
        xMax: 10,
        ...parts,
    };
}

const at = (value: number, inSubset = true) => ({ value, inSubset });

describe("numberLineEdit", () => {
    it("adds a point, rounded to dx", () => {
        expect(
            numberLineEdit(line(), { kind: "addPoint", value: 2.2 }),
        ).toEqual({ subsetValue: "{2}", additionalPoints: [] });
        expect(
            numberLineEdit(line({ points: [at(2)] }), {
                kind: "addPoint",
                value: -3,
            }),
        ).toEqual({ subsetValue: "{2} ∪ {-3}", additionalPoints: [] });
    });

    it("holds a point on a line written reversed (#5984)", () => {
        const reversed = line({ xMin: 5, xMax: -5 });
        for (const [value, subsetValue] of [
            [2, "{2}"],
            [8, "{5}"],
            [-8, "{-5}"],
        ] as const) {
            expect(
                numberLineEdit(reversed, { kind: "addPoint", value }),
            ).toEqual({ subsetValue, additionalPoints: [] });
        }
    });

    it("toggles a point out, still shown, and deletes it", () => {
        expect(
            numberLineEdit(line({ points: [at(-3), at(2)] }), {
                kind: "togglePoint",
                pointInd: 1,
            }),
        ).toEqual({ subsetValue: "{-3}", additionalPoints: [2] });
        expect(
            numberLineEdit(line({ points: [at(-3)], additionalPoints: [2] }), {
                kind: "deletePoint",
                pointInd: 1,
            }),
        ).toEqual({ subsetValue: "{-3}", additionalPoints: [] });
    });

    it("toggles intervals between shown points", () => {
        // The line: (-∞, 1), 1, (1, 4), 4, (4, ∞).
        expect(
            numberLineEdit(line({ points: [at(1), at(4)] }), {
                kind: "toggleInterval",
                intervalInd: 1,
            }),
        ).toEqual({
            subsetValue: "(1, 4) ∪ {1} ∪ {4}",
            additionalPoints: [],
        });
        // [1, 4]: (4, ∞) taken in makes it [1, ∞), 4 still shown inside.
        expect(
            numberLineEdit(
                line({ points: [at(1), at(4)], intervals: [[1, 4]] }),
                { kind: "toggleInterval", intervalInd: 2 },
            ),
        ).toEqual({ subsetValue: "(1, ∞) ∪ {1} ∪ {4}", additionalPoints: [4] });
        // (1, ∞): (-∞, 1) taken in leaves 1 out.
        expect(
            numberLineEdit(
                line({ points: [at(1, false)], intervals: [[1, Infinity]] }),
                { kind: "toggleInterval", intervalInd: 0 },
            ),
        ).toEqual({
            subsetValue: "(-∞, 1) ∪ (1, ∞)",
            additionalPoints: [],
        });
    });

    it("shows a point inside an interval, splits it when toggled, and moves an end", () => {
        const open05 = line({
            points: [at(0, false), at(5, false)],
            intervals: [[0, 5]],
        });
        expect(numberLineEdit(open05, { kind: "addPoint", value: 2 })).toEqual({
            subsetValue: "(0, 5)",
            additionalPoints: [2],
        });
        expect(
            numberLineEdit(
                { ...open05, additionalPoints: [2] },
                { kind: "togglePoint", pointInd: 1 },
            ),
        ).toEqual({ subsetValue: "(0, 2) ∪ (2, 5)", additionalPoints: [] });
        expect(
            numberLineEdit(
                line({
                    points: [at(0, false), at(2, false), at(5, false)],
                    intervals: [
                        [0, 2],
                        [2, 5],
                    ],
                }),
                { kind: "movePoint", pointInd: 0, value: -1.3 },
            ),
        ).toEqual({
            subsetValue: "(-1.5, 2) ∪ (2, 5)",
            additionalPoints: [],
        });
    });

    it("keeps a moved point dx from its neighbors", () => {
        expect(
            numberLineEdit(line({ points: [at(0), at(2)] }), {
                kind: "movePoint",
                pointInd: 0,
                value: 7,
            }),
        ).toEqual({ subsetValue: "{1.5} ∪ {2}", additionalPoints: [] });
    });

    it("clears the line, and makes it the whole line", () => {
        const some = line({
            points: [at(1), at(2), at(7)],
            intervals: [[1, 2]],
        });
        expect(numberLineEdit(some, { kind: "setToR" })).toEqual({
            subsetValue: "(-∞, ∞)",
            additionalPoints: [],
        });
        expect(numberLineEdit(some, { kind: "clear" })).toEqual({
            subsetValue: "",
            additionalPoints: [],
        });
    });

    it("holds a point to the line and rounds it to dx", () => {
        const l = line({ xMin: -2, xMax: 3, dx: 0.25 });
        expect(numberLineEdit(l, { kind: "addPoint", value: -7 })).toEqual({
            subsetValue: "{-2}",
            additionalPoints: [],
        });
        expect(numberLineEdit(l, { kind: "addPoint", value: 0.4 })).toEqual({
            subsetValue: "{0.5}",
            additionalPoints: [],
        });
    });

    it("shows the points and intervals the actions index, as the bridge's", () => {
        expect(
            numberLineShown(
                line({
                    points: [at(0, false), at(5, false)],
                    intervals: [[0, 5]],
                    additionalPoints: [2],
                }),
            ),
        ).toEqual({
            points: [
                { value: 0, inSubset: false },
                { value: 2, inSubset: true, additional: 0 },
                { value: 5, inSubset: false },
            ],
            intervals: [
                { left: -Infinity, right: 0, inSubset: false },
                { left: 0, right: 2, inSubset: true },
                { left: 2, right: 5, inSubset: true },
                { left: 5, right: Infinity, inSubset: false },
            ],
        });
    });

    it("reads an end that comes as null as infinite", () => {
        for (const hi of [Infinity, null]) {
            expect(
                numberLineEdit(
                    line({ points: [at(1)], intervals: [[1, hi]] }),
                    { kind: "togglePoint", pointInd: 0 },
                ),
            ).toEqual({ subsetValue: "(1, ∞)", additionalPoints: [] });
        }
    });

    it("changes nothing for an index that names nothing, or a point already there", () => {
        expect(
            numberLineEdit(line(), { kind: "deletePoint", pointInd: 0 }),
        ).toBe(null);
        expect(
            numberLineEdit(line(), {
                kind: "toggleInterval",
                intervalInd: 1.5,
            }),
        ).toBe(null);
        expect(numberLineEdit(line(), { kind: "addPoint", value: NaN })).toBe(
            null,
        );
        expect(
            numberLineEdit(line({ points: [at(1)] }), {
                kind: "addPoint",
                value: 1.1,
            }),
        ).toBe(null);
    });
});

describe("orbitalDiagramEdit", () => {
    const diagram = (
        rows: OrbitalDiagram["rows"],
        selectedRowIndex = 0,
        selectedBoxIndex = 0,
    ): OrbitalDiagram => ({ rows, selectedRowIndex, selectedBoxIndex });

    it("adds a row on top, and a box and arrows to the top row", () => {
        const empty = diagram([{ orbitalText: "", boxes: [] }]);
        expect(orbitalDiagramEdit(empty, { kind: "addRow" }).rows).toEqual([
            { orbitalText: "", boxes: [] },
            { orbitalText: "", boxes: [] },
        ]);
        const boxed = orbitalDiagramEdit(empty, { kind: "addBox" });
        expect(boxed.rows).toEqual([{ orbitalText: "", boxes: [""] }]);
        const up = orbitalDiagramEdit(boxed, { kind: "addUpArrow" });
        expect(
            orbitalDiagramEdit(up, { kind: "addDownArrow" }).rows[0].boxes,
        ).toEqual(["UD"]);
    });

    it("edits the selected row and box, and clears the selection as the actions do", () => {
        const d = diagram(
            [
                { orbitalText: "1s", boxes: ["U", "D"] },
                { orbitalText: "2s", boxes: ["U"] },
            ],
            1,
            1,
        );
        expect(
            orbitalDiagramEdit(d, { kind: "removeArrow" }).rows[0].boxes,
        ).toEqual(["", "D"]);
        // A box added where a row is selected leaves no box selected.
        expect(orbitalDiagramEdit(d, { kind: "addBox" })).toMatchObject({
            rows: [{ boxes: ["U", "D", ""] }, { boxes: ["U"] }],
            selectedRowIndex: 1,
            selectedBoxIndex: 0,
        });
        expect(orbitalDiagramEdit(d, { kind: "removeBox" })).toMatchObject({
            rows: [{ boxes: ["D"] }, { boxes: ["U"] }],
            selectedBoxIndex: 0,
        });
        expect(orbitalDiagramEdit(d, { kind: "removeRow" })).toEqual(
            diagram([{ orbitalText: "2s", boxes: ["U"] }]),
        );
        expect(
            orbitalDiagramEdit(d, { kind: "updateRowText", text: "3d" }).rows[0]
                .orbitalText,
        ).toBe("3d");
    });

    it("never removes the last row, and holds no more than three arrows", () => {
        const d = diagram([{ orbitalText: "", boxes: ["UUU"] }]);
        expect(orbitalDiagramEdit(d, { kind: "removeRow" }).rows).toEqual(
            d.rows,
        );
        expect(orbitalDiagramEdit(d, { kind: "addUpArrow" }).rows).toEqual(
            d.rows,
        );
    });

    it("changes no arrow past the selected row's boxes", () => {
        const d = diagram([{ orbitalText: "", boxes: ["U"] }], 1, 3);
        expect(orbitalDiagramEdit(d, { kind: "addUpArrow" })).toBe(d);
    });
});
