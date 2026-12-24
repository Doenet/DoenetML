import { describe, expect, it } from "vitest";
import {
    chartInputFromView,
    chartToPrefigure,
} from "../src/prefigure/cells/charts";
import type { CellsFlatDastElement } from "../src/prefigure/cells";

function chart(props: Record<string, unknown>): CellsFlatDastElement {
    return {
        type: "element",
        name: "chart",
        children: [],
        data: { id: 1, props },
    };
}

describe("a chart of the cells view, as the JS core's chart", () => {
    it("names positions past the written categories by number", () => {
        const input = chartInputFromView(
            chart({ chartType: "bar", categories: ["A"], values: [4, 9, 2] }),
            {},
        );
        expect(input.categories).toEqual(["A", "2", "3"]);
        expect(input.seriesData).toHaveLength(1);
        expect(input.seriesData[0].values).toEqual([4, 9, 2]);
    });

    it("names no position on a box plot or a histogram", () => {
        for (const chartType of ["box", "histogram"]) {
            const input = chartInputFromView(
                chart({ chartType, categories: ["A"], values: [4, 9] }),
                {},
            );
            expect(input.categories).toEqual([]);
        }
    });

    it("reads a value the view sent as null as no number", () => {
        const input = chartInputFromView(
            chart({ chartType: "bar", values: [4, null] }),
            {},
        );
        expect(input.seriesData[0].values).toEqual([4, NaN]);
    });

    it("lower-cases a legend position, as the JS core holds it", () => {
        const input = chartInputFromView(
            chart({ chartType: "bar", legendPosition: "upperLeft" }),
            {},
        );
        expect(input.legendPosition).toBe("upperleft");
    });

    it("draws bars, and nothing without a chart type", () => {
        const view = (chartType: string | null) => ({
            elements: { 1: chart({ chartType, values: [41, 78] }) },
            graphId: 1,
        });
        const bars = chartToPrefigure(view("bar"), 1);
        expect(bars.xml).toContain('<rectangle at="bar-1-1"');
        expect(bars.xml).toContain('<rectangle at="bar-1-2"');
        expect(bars.hasAuthorAnnotations).toBe(true);
        expect(chartToPrefigure(view(null), 1).xml).toBeNull();
    });
});
