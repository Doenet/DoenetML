/**
 * The descriptions of what a graph draws (`./graphics.ts`), on props
 * written by hand in the form each core sends them, and how a `renders`
 * check compares one. The cases run them on both cores' own flat DAST.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessFlatDast, HeadlessFlatDastElement } from "@doenet/utils";
import {
    describe as describeDrawn,
    describePoint,
    describeVector,
    elementInGraph,
    kindOf,
    rendersDifferences,
} from "./graphics";

const style1 = {
    markerColor: "#1f5dff",
    markerColorDarkMode: "#648FFF",
    markerStyle: "circle",
    markerSize: 5,
    markerFilled: true,
    markerOpacity: 0.7,
};

describe("describePoint", () => {
    it("describes a point from the JavaScript core's props", () => {
        expect(
            describePoint({
                x: { math_object: "1" },
                y: { math_object: "2" },
                labelForGraph: "\\(\\alpha\\)",
                labelHasLatex: true,
                labelPosition: "lowerleft",
                movable: false,
                draggable: true,
                selectedStyle: style1,
                labelTextStyle: {
                    textColor: "#2963FF",
                    textColorDarkMode: "#92B4FF",
                },
            }),
        ).toEqual({
            kind: "point",
            coords: [1, 2],
            label: "\\(\\alpha\\)",
            labelHasLatex: true,
            labelPosition: "lowerleft",
            movable: false,
            style: {
                markerColor: "#1f5dff",
                markerColorDarkMode: "#648FFF",
                markerStyle: "circle",
                markerSize: 5,
                filled: true,
                markerOpacity: 0.7,
                labelColor: "#2963FF",
                labelColorDarkMode: "#92B4FF",
            },
        });
    });

    it("draws the label in the marker's color with applyStyleToLabel, and no label color without a label", () => {
        const labeled = describePoint({
            x: { math_object: "1" },
            labelForGraph: "A",
            applyStyleToLabel: true,
            selectedStyle: style1,
        });
        expect(labeled.style.labelColor).toBe("#1f5dff");
        expect(labeled.style.labelColorDarkMode).toBe("#648FFF");
        const unlabeled = describePoint({
            x: { math_object: "1" },
            selectedStyle: style1,
        });
        expect("labelColor" in unlabeled.style).toBe(false);
    });

    it("draws a point open when markerFilled is false, when it is open, and for a cross", () => {
        for (const props of [
            { selectedStyle: { ...style1, markerFilled: false } },
            { open: true, selectedStyle: style1 },
            { selectedStyle: { ...style1, markerStyle: "cross" } },
        ]) {
            expect(describePoint(props).style.filled).toBe(false);
        }
        // An endpoint's `open` decides over markerFilled.
        expect(
            describePoint({
                open: false,
                selectedStyle: { ...style1, markerFilled: false },
            }).style.filled,
        ).toBe(true);
    });

    it("describes triangleup, the renderer's name for a triangle, as triangle", () => {
        expect(
            describePoint({
                selectedStyle: { ...style1, markerStyle: "triangleup" },
            }).style.markerStyle,
        ).toBe("triangle");
    });

    it("describes a point from the cells core's props: defaults where it sends one only when it differs, nothing it doesn't send", () => {
        expect(
            describePoint({
                x: { math_object: "1" },
                y: { math_object: "NaN" },
            }),
        ).toEqual({
            kind: "point",
            coords: [1, null],
            label: "",
            labelHasLatex: false,
            labelPosition: "upperright",
            movable: true,
            style: {},
        });
        // `draggable: false` is what its renderer reads as not movable.
        expect(
            describePoint({ x: { math_object: "1" }, draggable: false })
                .movable,
        ).toBe(false);
    });
});

const lineStyle1 = {
    lineColor: "#648FFF",
    lineColorDarkMode: "#648FFF",
    lineWidth: 4,
    lineStyle: "solid",
    lineOpacity: 0.7,
};

describe("describeVector", () => {
    it("describes a vector from the JavaScript core's props", () => {
        expect(
            describeVector({
                numericalEndpoints: [
                    [1, 2],
                    [3, 4],
                ],
                labelForGraph: "\\(\\vec{v}\\)",
                labelHasLatex: true,
                labelPosition: "upperLeft",
                draggable: true,
                headDraggable: true,
                tailDraggable: false,
                fixed: false,
                fixLocation: false,
                selectedStyle: { ...lineStyle1, lineStyle: "dashed" },
                labelTextStyle: {
                    textColor: "#2963FF",
                    textColorDarkMode: "#92B4FF",
                },
            }),
        ).toEqual({
            kind: "vector",
            tail: [1, 2],
            head: [3, 4],
            label: "\\(\\vec{v}\\)",
            labelHasLatex: true,
            labelPosition: "upperleft",
            movable: true,
            headMovable: true,
            tailMovable: false,
            style: {
                lineColor: "#648FFF",
                lineColorDarkMode: "#648FFF",
                lineWidth: 4,
                lineStyle: "dashed",
                lineOpacity: 0.7,
                labelColor: "#2963FF",
                labelColorDarkMode: "#92B4FF",
            },
        });
    });

    it("holds every part still with fixed or fixLocation, and the whole with draggable false", () => {
        const parts = (props: Record<string, unknown>) => {
            const d = describeVector({
                numericalEndpoints: [
                    [0, 0],
                    [1, 0],
                ],
                draggable: true,
                headDraggable: true,
                tailDraggable: true,
                ...props,
            });
            return [d.movable, d.headMovable, d.tailMovable];
        };
        expect(parts({})).toEqual([true, true, true]);
        expect(parts({ fixed: true })).toEqual([false, false, false]);
        expect(parts({ fixLocation: true })).toEqual([false, false, false]);
        // the ends have their own flags: the renderer reads them alone
        expect(parts({ draggable: false })).toEqual([false, true, true]);
        expect(parts({ headDraggable: false, tailDraggable: false })).toEqual([
            true,
            false,
            false,
        ]);
    });

    it("draws the label in the line's color with applyStyleToLabel; a line style it doesn't draw is solid", () => {
        const d = describeVector({
            numericalEndpoints: [
                [0, 0],
                [1, 0],
            ],
            labelForGraph: "v",
            applyStyleToLabel: true,
            selectedStyle: {
                ...lineStyle1,
                lineColor: "#D4042D",
                lineStyle: "wavy",
            },
        });
        expect(d.style.labelColor).toBe("#D4042D");
        expect(d.style.lineStyle).toBe("solid");
        expect(
            "labelColor" in describeVector({ selectedStyle: lineStyle1 }).style,
        ).toBe(false);
    });

    it("describes a vector from the cells core's props: no label, the default label position, no style", () => {
        expect(
            describeVector({
                numericalEndpoints: [
                    [0, 0],
                    [NaN, 2],
                ],
                draggable: true,
                headDraggable: true,
                tailDraggable: true,
            }),
        ).toEqual({
            kind: "vector",
            tail: [0, 0],
            head: [null, 2],
            label: "",
            labelHasLatex: false,
            labelPosition: "center",
            movable: true,
            headMovable: true,
            tailMovable: true,
            style: {},
        });
        // a vector of one dimension sends a number for each end
        expect(describeVector({ numericalEndpoints: [0, 1] })).toMatchObject({
            tail: [0],
            head: [1],
        });
    });
});

describe("kindOf", () => {
    function element(name: string): HeadlessFlatDastElement {
        return {
            type: "element",
            name,
            attributes: {},
            children: [],
            data: {
                id: 1,
                props: { x: { math_object: "3" }, y: { math_object: "4" } },
            },
        };
    }

    it("is a point for what the point's renderer draws, whatever a core names it", () => {
        for (const name of ["point", "endpoint", "equilibriumPoint"]) {
            expect(kindOf(element(name))).toBe("point");
            expect(describeDrawn(element(name))).toMatchObject({
                kind: "point",
                coords: [3, 4],
            });
        }
    });

    it("is the element's name for anything else", () => {
        expect(kindOf(element("circle"))).toBe("circle");
        expect(describeDrawn(element("curve"))).toEqual({ kind: "curve" });
    });
});

describe("rendersDifferences", () => {
    const point = describePoint({
        x: { math_object: "1" },
        y: { math_object: "2" },
        labelForGraph: "A",
        movable: true,
        selectedStyle: style1,
    });

    it("compares only the fields named", () => {
        expect(rendersDifferences({ coords: [1, 2] }, point)).toEqual([]);
        expect(
            rendersDifferences(
                { kind: "point", label: "A", movable: true },
                point,
            ),
        ).toEqual([]);
    });

    it("says which field differs", () => {
        expect(
            rendersDifferences(
                { coords: [3, 2], style: { markerStyle: "square" } },
                point,
            ),
        ).toEqual([
            "coords is [1,2], expected [3,2]",
            'style.markerStyle is "circle", expected "square"',
        ]);
    });

    it("compares a color without case, and says when a field isn't sent", () => {
        expect(
            rendersDifferences({ style: { markerColor: "#1F5DFF" } }, point),
        ).toEqual([]);
        expect(
            rendersDifferences(
                { style: { markerColor: "#1f5dff" } },
                describePoint({ x: { math_object: "1" } }),
            ),
        ).toEqual(['style.markerColor is not sent, expected "#1f5dff"']);
    });

    it("compares a number to within 1e-9, of its size when it is larger than 1", () => {
        const far = describePoint({
            x: { math_object: "1000000" },
            y: { math_object: "0.3" },
            selectedStyle: style1,
        });
        expect(
            rendersDifferences(
                {
                    coords: [1000000.0001, 0.1 + 0.2],
                    style: { markerOpacity: 0.7 + 1e-12 },
                },
                far,
            ),
        ).toEqual([]);
        expect(
            rendersDifferences(
                {
                    coords: [1000000.01, 0.3 + 1e-8],
                    style: { markerOpacity: 0.71 },
                },
                far,
            ),
        ).toEqual([
            "coords is [1000000,0.3], expected [1000000.01,0.30000001]",
            "style.markerOpacity is 0.7, expected 0.71",
        ]);
    });

    it("says when a field or a style field isn't one of what is drawn", () => {
        const vector = describeVector({
            numericalEndpoints: [
                [0, 0],
                [1, 0],
            ],
            selectedStyle: lineStyle1,
        });
        expect(
            rendersDifferences(
                { coords: [0, 0], style: { markerColor: "#1f5dff" } },
                vector,
            ),
        ).toEqual([
            "it is drawn as a vector, which has no coords",
            "it is drawn as a vector, whose style has no markerColor",
        ]);
        expect(rendersDifferences({ head: [1, 0] }, vector)).toEqual([]);
        expect(rendersDifferences({ head: [0, 1] }, point)).toEqual([
            "it is drawn as a point, which has no head",
        ]);
    });

    it("says what a component with no description yet is drawn as", () => {
        expect(
            rendersDifferences(
                { kind: "point", coords: [0, 0] },
                { kind: "circle" },
            ),
        ).toEqual([
            "it is drawn as a circle, expected a point",
            "it is drawn as a circle, which has no description yet: no coords to check",
        ]);
    });
});

describe("elementInGraph", () => {
    // ids: 0 a graph, 1 a point in it, 2 a hidden point in it, 3 a list's
    // wrapper in it, 4 a point in the wrapper, 5 a point outside a graph,
    // 6 a hidden section, 7 a graph in it, 8 a point in that graph.
    function element(
        id: number,
        name: string,
        children: number[] = [],
        props: Record<string, unknown> = {},
    ): HeadlessFlatDastElement {
        return {
            type: "element",
            name,
            attributes: {},
            children: children.map((c) => ({ id: c })),
            data: { id, props },
        };
    }
    const flatDast: HeadlessFlatDast = {
        type: "root",
        children: [{ id: 0 }, { id: 5 }, { id: 6 }],
        elements: [
            element(0, "graph", [1, 2, 3]),
            element(1, "point"),
            element(2, "point", [], { hidden: true }),
            element(3, "asList", [4]),
            element(4, "point"),
            element(5, "point"),
            element(6, "section", [7], { hidden: true }),
            element(7, "graph", [8]),
            element(8, "point"),
        ],
    };

    it("finds a component drawn in a graph, through a list's wrapper", () => {
        expect(elementInGraph(flatDast, 1)?.data.id).toBe(1);
        expect(elementInGraph(flatDast, 4)?.data.id).toBe(4);
    });

    it("finds none for a component hidden, inside something hidden, or outside a graph", () => {
        expect(elementInGraph(flatDast, 2)).toBe(null);
        expect(elementInGraph(flatDast, 8)).toBe(null);
        expect(elementInGraph(flatDast, 5)).toBe(null);
        expect(elementInGraph(flatDast, 99)).toBe(null);
    });
});
