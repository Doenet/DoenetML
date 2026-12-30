import { describe, expect, it } from "vitest";
import { clockwise } from "../src/renderers/doenet/jsxgraph/angle-direction";

describe("which way an angle is drawn (#5427)", () => {
    const o: [number, number] = [0, 0];
    it("turns counterclockwise to a third point counterclockwise of the first", () => {
        expect(clockwise([1, 0], o, [0, 1], Math.PI / 2)).toBe(false);
    });
    it("turns clockwise to a third point clockwise of the first", () => {
        expect(clockwise([1, 0], o, [0, -1], Math.PI / 2)).toBe(true);
    });
    it("draws a reflex angle the long way round", () => {
        expect(clockwise([1, 0], o, [0, 1], (3 * Math.PI) / 2)).toBe(true);
        expect(clockwise([1, 0], o, [0, -1], (3 * Math.PI) / 2)).toBe(false);
    });
    it("turns counterclockwise with no third point to go by", () => {
        expect(clockwise([1, 0], o, undefined, Math.PI / 2)).toBe(false);
        expect(clockwise([1, 0], o, [0, 0], Math.PI / 2)).toBe(false);
        expect(clockwise([1, 0], o, [NaN, 1], Math.PI / 2)).toBe(false);
    });
});
