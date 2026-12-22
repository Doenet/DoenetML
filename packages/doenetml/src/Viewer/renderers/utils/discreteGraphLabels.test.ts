import { describe, expect, it } from "vitest";
import { bestLabelOffsets, bestWeightSpots } from "./discreteGraphLabels";

describe("bestLabelOffsets", () => {
    it("puts a lone label above its vertex", () => {
        const [[dx, dy]] = bestLabelOffsets({
            vertices: [[100, 100]],
            edges: [],
            labels: ["A"],
            vertexRadius: 4,
        });
        expect(dx).eq(0);
        expect(dy).toBeGreaterThan(0);
    });

    it("moves a label off an edge going up and off a nearby vertex", () => {
        // an edge straight up from A, and vertex C just to A's upper left
        const [[dx, dy]] = bestLabelOffsets({
            vertices: [
                [100, 100],
                [100, 20],
                [80, 80],
            ],
            edges: [[0, 1]],
            labels: ["A", "B", "C"],
            vertexRadius: 4,
        });
        // ends up on the right or below, away from both
        expect(dx > 0 || dy < 0).eq(true);
        expect(dx === 0 && dy > 0).eq(false);
    });
});

describe("bestLabelOffsets and the board", () => {
    it("keeps a label off a tick number and the axis", () => {
        // a tick number just above the vertex, and a vertical axis to its left
        const [[dx, dy]] = bestLabelOffsets({
            vertices: [[100, 100]],
            edges: [],
            labels: ["D"],
            vertexRadius: 4,
            lines: [
                [
                    [88, -1000],
                    [88, 1000],
                ],
            ],
            obstacles: [{ center: [100, 78], radius: 8 }],
        });
        expect(dy > 0 && Math.abs(dx) < 10).eq(false);
        expect(dx).toBeGreaterThanOrEqual(0);
    });
});

describe("bestWeightSpots", () => {
    const edge: [[number, number], [number, number]] = [
        [0, 0],
        [0, 200],
    ];
    it("puts a weight at the middle of a clear edge", () => {
        expect(
            bestWeightSpots({
                vertices: edge,
                edges: [edge],
                weights: [{ edge: 0, text: "5" }],
                vertexRadius: 4,
            }),
        ).eqls([0.5]);
    });
    it("slides a weight along its edge, off a tick number", () => {
        const [t] = bestWeightSpots({
            vertices: edge,
            edges: [edge],
            weights: [{ edge: 0, text: "5" }],
            vertexRadius: 4,
            obstacles: [{ center: [0, 100], radius: 10 }],
        });
        // the weight (radius 8.5) no longer overlaps the number (radius 10)
        expect(Math.abs(t * 200 - 100)).toBeGreaterThanOrEqual(18.5);
    });
});
