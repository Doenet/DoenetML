import { describe, expect, it } from "vitest";
import { functionRange } from "./functionRange";

describe("functionRange", () => {
    it("is a tenth past each side of the graph, within the domain", () => {
        expect(functionRange(-10, 10, -Infinity, Infinity)).toEqual([-12, 12]);
        expect(functionRange(-10, 10, 0, 3)).toEqual([0, 3]);
    });

    it("is the same between bounds from the larger to the smaller (#5649)", () => {
        expect(functionRange(10, -10, -Infinity, Infinity)).toEqual([-12, 12]);
        expect(functionRange(10, -10, 0, 3)).toEqual([0, 3]);
        expect(functionRange(10, -10, 0, Infinity)).toEqual([0, 12]);
    });
});
