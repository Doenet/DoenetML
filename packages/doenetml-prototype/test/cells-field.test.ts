import { describe, expect, it } from "vitest";
import {
    fieldFunction,
    slopeFieldData,
    vectorFieldData,
} from "../src/renderers/doenet/jsxgraph/field";

const sampling = {
    bounds: { xMin: -2, xMax: 2, yMin: -2, yMax: 2 },
    grid: { dx: 1, dy: 1, xoffset: 0, yoffset: 0 },
    scale: { unitX: 10, unitY: 10 },
    markLength: 10,
    maxMarks: 1000,
};

describe("slope and vector fields (ADR 0092)", () => {
    it("compile the formula the bridge sends", () => {
        const f = fieldFunction({
            functionType: "formula",
            formula: ["+", "y", ["-", "x"]],
            variables: ["x", "y"],
            numInputs: 2,
            numOutputs: 1,
            domain: null,
            component: 0,
        });
        expect(f(1, 3)).toBe(2);
        const v = fieldFunction({
            functionType: "formula",
            formula: ["tuple", ["-", "y"], "x"],
            variables: ["x", "y"],
            numInputs: 2,
            numOutputs: 2,
            domain: null,
            component: 1,
        });
        expect(v(4, 5)).toBe(4);
    });

    it("leave out a one-input function's marks outside its domain", () => {
        const f = fieldFunction({
            functionType: "formula",
            formula: "x",
            variables: ["x"],
            numInputs: 1,
            numOutputs: 1,
            domain: [["interval", ["tuple", 0, 1], ["tuple", false, true]]],
            component: 0,
        });
        expect(f(0.5, 9)).toBe(0.5);
        expect(f(0, 9)).toBeNaN();
        expect(f(2, 9)).toBeNaN();
    });

    it("draw a mark on every lattice point in view, pen-up between", () => {
        const { dataX } = slopeFieldData(() => 1, sampling);
        // 5 × 5 points, two ends and a NaN each.
        expect(dataX.length).toBe(75);
        expect(dataX.filter(Number.isNaN).length).toBe(25);
    });

    it("thin the lattice to its most marks", () => {
        const { dataX } = slopeFieldData(() => 1, { ...sampling, maxMarks: 4 });
        expect(dataX.filter(Number.isNaN).length).toBeLessThanOrEqual(4);
    });

    it("draw each arrow as a shaft and two barbs, none for zero", () => {
        const { dataX } = vectorFieldData(
            (x) => x,
            () => 0,
            true,
            sampling,
        );
        // 20 points with x ≠ 0, three strokes each.
        expect(dataX.filter(Number.isNaN).length).toBe(60);
    });
});
