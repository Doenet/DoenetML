import { describe, expect, it, vi } from "vitest";
import { createXAxis, createYAxis } from "./jsxgraph";

function createMockBoard() {
    let lastCreated: { type: string; points: number[][]; options: any } | null =
        null;
    const mockBoard: any = {
        suspendUpdate: vi.fn(),
        unsuspendUpdate: vi.fn(),
        create: vi.fn((type: string, points: number[][], options: any) => {
            lastCreated = { type, points, options };
            const mockAxis: any = {
                defaultTicks: {
                    getDistanceMajorTicks: () => 2,
                    visProp: { scale: 1 },
                    setAttribute: vi.fn(),
                    fullUpdate: vi.fn(),
                },
            };
            return mockAxis;
        }),
    };
    return {
        mockBoard,
        getLastCreated: () => lastCreated,
    };
}

describe("createYAxis label positioning", () => {
    it("places default (top) label at 'rt' near [0, 1] for full and positiveOnly axes", () => {
        const { mockBoard, getLastCreated } = createMockBoard();
        const yaxisRef = { current: null };
        const previousYaxisWithLabelRef = { current: false };

        createYAxis({
            theBoard: mockBoard,
            SVs: {
                yLabel: "y",
                displayYAxis: true,
                yAxisPortion: "full",
                displayXAxis: true,
                xAxisPortion: "full",
                yTickScaleFactor: null,
                grid: null,
                displayYAxisTicks: true,
                displayYAxisTickLabels: true,
            },
            yaxisRef,
            previousYaxisWithLabelRef,
        });

        const created = getLastCreated()!;
        expect(created.points).toEqual([
            [0, 0],
            [0, 1],
        ]);
        expect(created.options.label.position).toBe("rt");
        expect(created.options.label.offset).toEqual([-10, -5]);
    });

    it("places bottom label at 'lft' for full and positiveOnly axes", () => {
        const { mockBoard, getLastCreated } = createMockBoard();
        const yaxisRef = { current: null };
        const previousYaxisWithLabelRef = { current: false };

        createYAxis({
            theBoard: mockBoard,
            SVs: {
                yLabel: "y",
                yLabelPosition: "bottom",
                displayYAxis: true,
                yAxisPortion: "positiveOnly",
                displayXAxis: true,
                xAxisPortion: "full",
                yTickScaleFactor: null,
                grid: null,
                displayYAxisTicks: true,
                displayYAxisTickLabels: true,
            },
            yaxisRef,
            previousYaxisWithLabelRef,
        });

        const created = getLastCreated()!;
        expect(created.points).toEqual([
            [0, 0],
            [0, 1],
        ]);
        expect(created.options.label.position).toBe("lft");
        expect(created.options.label.offset).toEqual([-10, 5]);
    });

    it("inverts position for negativeOnly axis: bottom label maps to 'rt' (towards [0, -1])", () => {
        const { mockBoard, getLastCreated } = createMockBoard();
        const yaxisRef = { current: null };
        const previousYaxisWithLabelRef = { current: false };

        createYAxis({
            theBoard: mockBoard,
            SVs: {
                yLabel: "y",
                yLabelPosition: "bottom",
                displayYAxis: true,
                yAxisPortion: "negativeOnly",
                displayXAxis: true,
                xAxisPortion: "negativeOnly",
                yTickScaleFactor: null,
                grid: null,
                displayYAxisTicks: true,
                displayYAxisTickLabels: true,
            },
            yaxisRef,
            previousYaxisWithLabelRef,
        });

        const created = getLastCreated()!;
        expect(created.points).toEqual([
            [0, 0],
            [0, -1],
        ]);
        // On negative-only axis, [0, -1] is the bottom arrow head, so "rt" lands at the bottom
        expect(created.options.label.position).toBe("rt");
        expect(created.options.label.offset).toEqual([-10, 5]);
    });

    it("inverts position for negativeOnly axis: default (top) label maps to 'lft' (towards [0, 0])", () => {
        const { mockBoard, getLastCreated } = createMockBoard();
        const yaxisRef = { current: null };
        const previousYaxisWithLabelRef = { current: false };

        createYAxis({
            theBoard: mockBoard,
            SVs: {
                yLabel: "y",
                displayYAxis: true,
                yAxisPortion: "negativeOnly",
                displayXAxis: true,
                xAxisPortion: "full",
                yTickScaleFactor: null,
                grid: null,
                displayYAxisTicks: true,
                displayYAxisTickLabels: true,
            },
            yaxisRef,
            previousYaxisWithLabelRef,
        });

        const created = getLastCreated()!;
        expect(created.points).toEqual([
            [0, 0],
            [0, -1],
        ]);
        // On negative-only axis, [0, 0] is the top (origin), so "lft" lands at the top
        expect(created.options.label.position).toBe("lft");
        expect(created.options.label.offset).toEqual([-10, -5]);
    });
});

describe("createXAxis label positioning", () => {
    it("places default (right) label at 'rt' near [1, 0] for full and positiveOnly axes", () => {
        const { mockBoard, getLastCreated } = createMockBoard();
        const xaxisRef = { current: null };
        const previousXaxisWithLabelRef = { current: false };

        createXAxis({
            theBoard: mockBoard,
            SVs: {
                xLabel: "x",
                displayXAxis: true,
                xAxisPortion: "full",
                displayYAxis: true,
                yAxisPortion: "full",
                xTickScaleFactor: null,
                grid: null,
                displayXAxisTicks: true,
                displayXAxisTickLabels: true,
            },
            xaxisRef,
            previousXaxisWithLabelRef,
        });

        const created = getLastCreated()!;
        expect(created.points).toEqual([
            [0, 0],
            [1, 0],
        ]);
        expect(created.options.label.position).toBe("rt");
        expect(created.options.label.offset).toEqual([5, 10]);
        expect(created.options.label.anchorx).toBe("right");
    });

    it("places left label at 'lft' for full and positiveOnly axes", () => {
        const { mockBoard, getLastCreated } = createMockBoard();
        const xaxisRef = { current: null };
        const previousXaxisWithLabelRef = { current: false };

        createXAxis({
            theBoard: mockBoard,
            SVs: {
                xLabel: "x",
                xLabelPosition: "left",
                displayXAxis: true,
                xAxisPortion: "positiveOnly",
                displayYAxis: true,
                yAxisPortion: "full",
                xTickScaleFactor: null,
                grid: null,
                displayXAxisTicks: true,
                displayXAxisTickLabels: true,
            },
            xaxisRef,
            previousXaxisWithLabelRef,
        });

        const created = getLastCreated()!;
        expect(created.points).toEqual([
            [0, 0],
            [1, 0],
        ]);
        expect(created.options.label.position).toBe("lft");
        expect(created.options.label.offset).toEqual([-5, 10]);
        expect(created.options.label.anchorx).toBe("left");
    });

    it("keeps the left label at 'lft' for a negativeOnly axis, though it points left", () => {
        const { mockBoard, getLastCreated } = createMockBoard();
        const xaxisRef = { current: null };
        const previousXaxisWithLabelRef = { current: false };

        createXAxis({
            theBoard: mockBoard,
            SVs: {
                xLabel: "x",
                xLabelPosition: "left",
                displayXAxis: true,
                xAxisPortion: "negativeOnly",
                displayYAxis: true,
                yAxisPortion: "full",
                xTickScaleFactor: null,
                grid: null,
                displayXAxisTicks: true,
                displayXAxisTickLabels: true,
            },
            xaxisRef,
            previousXaxisWithLabelRef,
        });

        const created = getLastCreated()!;
        expect(created.points).toEqual([
            [0, 0],
            [-1, 0],
        ]);
        // JSXGraph resolves "lft" by position on the screen, not point order
        expect(created.options.label.position).toBe("lft");
        expect(created.options.label.offset).toEqual([-5, 10]);
        expect(created.options.label.anchorx).toBe("left");
    });

    it("keeps the default (right) label at 'rt' for a negativeOnly axis", () => {
        const { mockBoard, getLastCreated } = createMockBoard();
        const xaxisRef = { current: null };
        const previousXaxisWithLabelRef = { current: false };

        createXAxis({
            theBoard: mockBoard,
            SVs: {
                xLabel: "x",
                displayXAxis: true,
                xAxisPortion: "negativeOnly",
                displayYAxis: true,
                yAxisPortion: "full",
                xTickScaleFactor: null,
                grid: null,
                displayXAxisTicks: true,
                displayXAxisTickLabels: true,
            },
            xaxisRef,
            previousXaxisWithLabelRef,
        });

        const created = getLastCreated()!;
        expect(created.points).toEqual([
            [0, 0],
            [-1, 0],
        ]);
        // The right end of a negative-only axis is the origin
        expect(created.options.label.position).toBe("rt");
        expect(created.options.label.offset).toEqual([5, 10]);
        expect(created.options.label.anchorx).toBe("right");
    });
});
