/**
 * The descriptions of what a graph draws (`./graphics.ts`), on props
 * written by hand in the form each core sends them, and how a `renders`
 * check compares one. The cases run them on both cores' own flat DAST.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessFlatDast, HeadlessFlatDastElement } from "@doenet/utils";
import {
    adaptedInGraphs,
    describe as describeDrawn,
    describeAngle,
    describeCircle,
    describeCobweb,
    describeCurve,
    describeGraph,
    describeLegend,
    describeLine,
    describeLineSegment,
    describePoint,
    describePolygon,
    describePolyline,
    describeRay,
    describeVector,
    elementInGraph,
    kindOf,
    placeInGraph,
    rendersDifferences,
} from "./graphics";
import { cssSize } from "./correctness";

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

    it("reads the entities of a label's underscore and caret as the characters drawn", () => {
        const label = "x&UnderBar;1 and x&Hat;2 and \\(x_1^2\\) & y";
        const drawn = "x_1 and x^2 and \\(x_1^2\\) & y";
        expect(describePoint({ labelForGraph: label }).label).toBe(drawn);
        expect(describeLine({ labelForGraph: label }).label).toBe(drawn);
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

const style2 = {
    lineColor: "#D4042D",
    lineColorDarkMode: "#F1466A",
    lineWidth: 2,
    lineStyle: "solid",
    lineOpacity: 0.7,
    fillColor: "#00A000",
    fillColorDarkMode: "#80E080",
    fillOpacity: 0.3,
    markerColor: "#D4042D",
    textColor: "#D4042D",
};

/** The style a line-like description gives `style2`, without a fill. */
const line2 = {
    lineColor: "#D4042D",
    lineColorDarkMode: "#F1466A",
    lineWidth: 2,
    lineStyle: "solid",
    lineOpacity: 0.7,
};

describe("describeLine", () => {
    it("describes a line from the JavaScript core's props", () => {
        expect(
            describeLine({
                draggable: false,
                fixed: false,
                fixLocation: false,
                labelPosition: "upperleft",
                labelForGraph: "L",
                labelHasLatex: false,
                applyStyleToLabel: false,
                numericalPoints: [
                    [1, 2],
                    [3, 5],
                ],
                selectedStyle: style2,
                labelTextStyle: {
                    textColor: "#D4042D",
                    textColorDarkMode: "#FF7A7A",
                },
            }),
        ).toEqual({
            kind: "line",
            points: [
                [1, 2],
                [3, 5],
            ],
            label: "L",
            labelHasLatex: false,
            labelPosition: "upperleft",
            movable: false,
            style: {
                ...line2,
                labelColor: "#D4042D",
                labelColorDarkMode: "#FF7A7A",
            },
        });
    });

    it("holds a line still with fixed or fixLocation, and draws a dotted line style dotted", () => {
        const base = {
            draggable: true,
            numericalPoints: [
                [1, 2],
                [3, 5],
            ],
        };
        expect(describeLine(base).movable).toBe(true);
        expect(describeLine({ ...base, fixed: true }).movable).toBe(false);
        expect(describeLine({ ...base, fixLocation: true }).movable).toBe(
            false,
        );
        expect(
            describeLine({
                ...base,
                selectedStyle: { ...style2, lineStyle: "dotted" },
            }).style.lineStyle,
        ).toBe("dotted");
    });

    it("describes a line from the cells core's props: draggable, as its renderer draws it, and no style", () => {
        expect(
            describeLine({
                labelForGraph: "",
                labelHasLatex: false,
                labelPosition: "center",
                numericalPoints: [
                    [-0.8, -0.6],
                    [-0.6, -0.2],
                ],
            }),
        ).toEqual({
            kind: "line",
            points: [
                [-0.8, -0.6],
                [-0.6, -0.2],
            ],
            label: "",
            labelHasLatex: false,
            labelPosition: "center",
            movable: true,
            style: {},
        });
        // A point that is not a number.
        expect(
            describeLine({
                numericalPoints: [
                    [NaN, 1],
                    [2, 3],
                ],
            }).points,
        ).toEqual([
            [null, 1],
            [2, 3],
        ]);
    });
});

describe("describeLineSegment", () => {
    it("describes a line segment from the cells core's props: no style", () => {
        const sent = {
            draggable: true,
            endpointsDraggable: true,
            labelForGraph: "\\(s\\)",
            labelHasLatex: true,
            labelPosition: "center",
            numericalEndpoints: [
                [1, 2],
                [3, 5],
            ],
        };
        expect(describeLineSegment(sent)).toEqual({
            kind: "lineSegment",
            endpoints: [
                [1, 2],
                [3, 5],
            ],
            label: "\\(s\\)",
            labelHasLatex: true,
            labelPosition: "center",
            movable: true,
            endpointsMovable: true,
            style: {},
        });
    });

    it("holds its ends with endpointsDraggable false, and the whole and its ends with fixed or fixLocation", () => {
        const base = {
            draggable: true,
            endpointsDraggable: true,
            numericalEndpoints: [
                [1, 2],
                [3, 5],
            ],
        };
        expect(
            describeLineSegment({ ...base, endpointsDraggable: false }),
        ).toMatchObject({ movable: true, endpointsMovable: false });
        expect(
            describeLineSegment({ ...base, draggable: false }),
        ).toMatchObject({ movable: false, endpointsMovable: true });
        for (const hold of [{ fixed: true }, { fixLocation: true }]) {
            expect(describeLineSegment({ ...base, ...hold })).toMatchObject({
                movable: false,
                endpointsMovable: false,
            });
        }
    });

    it("draws the label in the line's color with applyStyleToLabel; it has no fill", () => {
        const style = describeLineSegment({
            labelForGraph: "s",
            applyStyleToLabel: true,
            selectedStyle: style2,
            numericalEndpoints: [],
        }).style;
        expect(style).toEqual({
            ...line2,
            labelColor: "#D4042D",
            labelColorDarkMode: "#F1466A",
        });
    });
});

describe("describeRay", () => {
    it("describes a ray from the cells core's props: draggable, as its renderer draws it, and no style", () => {
        expect(
            describeRay({
                labelForGraph: "",
                labelHasLatex: false,
                labelPosition: "center",
                numericalEndpoint: [1, 2],
                numericalThroughpoint: [2, 3],
            }),
        ).toEqual({
            kind: "ray",
            endpoint: [1, 2],
            through: [2, 3],
            label: "",
            labelHasLatex: false,
            labelPosition: "center",
            movable: true,
            style: {},
        });
    });

    it("holds a ray still with fixed, and reads no dashed", () => {
        const base = {
            draggable: true,
            numericalEndpoint: [1, 2],
            numericalThroughpoint: [3, 5],
            selectedStyle: style2,
            dashed: true,
        };
        expect(describeRay(base).movable).toBe(true);
        expect(describeRay({ ...base, fixed: true }).movable).toBe(false);
        expect(describeRay(base).style.lineStyle).toBe("solid");
    });
});

describe("describeAngle", () => {
    const js = {
        labelForGraph: "",
        labelHasLatex: false,
        numericalPoints: [
            [1, 0],
            [0, 0],
            [0, 1],
        ],
        numericalRadius: 2,
        swapPointOrder: false,
        emphasizeRightAngle: true,
    };

    it("describes an angle from either core's props alike: its vertex, its two sides, its radius, a square for a right angle", () => {
        const described = {
            kind: "angle",
            vertex: [0, 0],
            arc: [0, 90],
            radius: 2,
            square: true,
            label: "",
            labelHasLatex: false,
            style: {},
        };
        const fromJs = describeAngle(js);
        expect(fromJs).toEqual({ ...described, arc: fromJs.arc });
        const fromCells = describeAngle({
            numericalFirstPoint: [1, 0],
            numericalVertex: [0, 0],
            radians: Math.PI / 2,
            radius: 2,
        });
        expect(fromCells).toEqual({ ...described, arc: fromCells.arc });
        for (const { arc } of [fromJs, fromCells]) {
            expect(arc![0]).toBeCloseTo(0, 9);
            expect(arc![1]).toBeCloseTo(90, 9);
        }
    });

    it("draws the arc from the second side when the core swaps them, and turns the first by the measure", () => {
        expect(describeAngle({ ...js, swapPointOrder: true }).arc).toEqual([
            90, 0,
        ]);
        const down = describeAngle({
            numericalFirstPoint: [0, -1],
            numericalVertex: [0, 0],
            radians: Math.PI / 2,
            radius: 1,
        });
        expect(down.arc![0]).toBeCloseTo(270, 9);
        expect(down.arc![1]).toBeCloseTo(0, 9);
        expect(down.square).toBe(true);
    });

    it("draws no square with emphasizeRightAngle false, nor for the reflex angle of a right one", () => {
        expect(
            describeAngle({ ...js, emphasizeRightAngle: false }).square,
        ).toBe(false);
        expect(describeAngle({ ...js, swapPointOrder: true }).square).toBe(
            false,
        );
    });

    it("draws the square within a degree of a right angle, as JSXGraph does", () => {
        const square = (degrees: number) =>
            describeAngle({
                numericalFirstPoint: [1, 0],
                numericalVertex: [0, 0],
                radians: (degrees * Math.PI) / 180,
                radius: 1,
            }).square;
        expect([88.9, 89, 91, 91.1].map(square)).toEqual([
            false,
            true,
            true,
            false,
        ]);
    });

    it("has no arc when a side has no direction: a coordinate or a measure that isn't a number, or its first side's point at the vertex", () => {
        const blank = describeAngle({
            ...js,
            numericalPoints: [
                [1, 0],
                [0, 0],
                [NaN, NaN],
            ],
        });
        expect(blank).toMatchObject({
            vertex: [0, 0],
            arc: null,
            square: false,
        });
        expect(
            describeAngle({
                ...js,
                numericalPoints: [
                    [0, 0],
                    [0, 0],
                    [0, 1],
                ],
            }).arc,
        ).toBe(null);
        expect(
            describeAngle({
                numericalFirstPoint: [0, 0],
                numericalVertex: [0, 0],
                radians: 1,
                radius: 1,
            }).arc,
        ).toBe(null);
        expect(
            describeAngle({
                numericalFirstPoint: [1, 0],
                numericalVertex: [0, 0],
                radians: NaN,
                radius: NaN,
            }),
        ).toMatchObject({ vertex: [0, 0], arc: null, radius: null });
    });

    it("has an arc to direction 0 from the JavaScript core when the side it is drawn to has its point at the vertex, as JSXGraph draws it", () => {
        const down = [0, -1];
        const vertex = [0, 0];
        expect(
            describeAngle({ ...js, numericalPoints: [down, vertex, vertex] })
                .arc,
        ).toEqual([270, 0]);
        const swapped = { ...js, swapPointOrder: true };
        expect(
            describeAngle({
                ...swapped,
                numericalPoints: [vertex, vertex, down],
            }).arc,
        ).toEqual([270, 0]);
        expect(
            describeAngle({
                ...swapped,
                numericalPoints: [down, vertex, vertex],
            }).arc,
        ).toBe(null);
    });

    it("has the style its renderer reads: the line's color, the fill, the label's color", () => {
        const selectedStyle = {
            lineColor: "#111111",
            lineColorDarkMode: "#222222",
            lineWidth: 4,
            lineStyle: "dashed",
            lineOpacity: 0.7,
            fillColor: "#333333",
            fillColorDarkMode: "#444444",
            fillOpacity: 0.3,
        };
        expect(describeAngle({ ...js, selectedStyle }).style).toEqual({
            lineColor: "#111111",
            lineColorDarkMode: "#222222",
            fillColor: "#333333",
            fillColorDarkMode: "#444444",
            fillOpacity: 0.3,
        });
        expect(
            describeAngle({
                ...js,
                selectedStyle,
                labelForGraph: "A",
                labelTextStyle: { textColor: "black", textColorDarkMode: "w" },
            }).style.labelColor,
        ).toBe("black");
    });

    it("is what describe gives an angle's element, whose fields a check compares", () => {
        const drawn = describeDrawn({
            type: "element",
            name: "angle",
            children: [],
            data: { id: 1, props: js },
        } as any);
        expect(
            rendersDifferences(
                { arc: [0, 45], square: false, radius: 2, movable: true },
                drawn,
            ),
        ).toEqual([
            "arc is [0,90], expected [0,45]",
            "square is true, expected false",
            "it is drawn as an angle, which has no movable",
        ]);
    });
});

describe("describeCircle", () => {
    it("describes a filled circle from the JavaScript core's props, with its fill", () => {
        expect(
            describeCircle({
                draggable: true,
                fixed: false,
                fixLocation: false,
                labelPosition: "upperright",
                filled: true,
                applyStyleToLabel: true,
                labelForGraph: "C",
                labelHasLatex: false,
                numericalCenter: [1, 2],
                numericalRadius: 3,
                selectedStyle: style2,
            }),
        ).toEqual({
            kind: "circle",
            center: [1, 2],
            radius: 3,
            filled: true,
            label: "C",
            labelHasLatex: false,
            movable: true,
            style: {
                ...line2,
                fillColor: "#00A000",
                fillColorDarkMode: "#80E080",
                fillOpacity: 0.3,
                labelColor: "#D4042D",
                labelColorDarkMode: "#F1466A",
            },
        });
    });

    it("has no fill when not filled, and is held by fixed or draggable false", () => {
        const base = {
            draggable: true,
            numericalCenter: [1, 2],
            numericalRadius: 3,
            selectedStyle: style2,
        };
        expect(describeCircle(base)).toMatchObject({
            filled: false,
            movable: true,
            style: line2,
        });
        expect(describeCircle(base).style).not.toHaveProperty("fillColor");
        expect(describeCircle({ ...base, fixed: true }).movable).toBe(false);
        expect(describeCircle({ ...base, draggable: false }).movable).toBe(
            false,
        );
    });

    it("describes a circle from the cells core's props: draggable, no style, a radius that isn't a number is null", () => {
        expect(
            describeCircle({
                labelForGraph: "",
                labelHasLatex: false,
                numericalCenter: [3.1, 1.9],
                numericalRadius: 2.102379604162864,
            }),
        ).toEqual({
            kind: "circle",
            center: [3.1, 1.9],
            radius: 2.102379604162864,
            filled: false,
            label: "",
            labelHasLatex: false,
            movable: true,
            style: {},
        });
        expect(
            describeCircle({ numericalCenter: [0, 0], numericalRadius: NaN })
                .radius,
        ).toBe(null);
    });
});

describe("describePolygon", () => {
    const vertices = [
        [0, 0],
        [3, 0],
        [1, 2],
    ];

    it("describes a filled polygon from the JavaScript core's props", () => {
        expect(
            describePolygon("polygon", {
                draggable: true,
                fixed: false,
                fixLocation: false,
                filled: true,
                labelForGraph: "P",
                labelHasLatex: false,
                verticesDraggable: false,
                vertexIndicesDraggable: [],
                numVertices: 3,
                numericalVertices: vertices,
                selectedStyle: style2,
                labelTextStyle: {
                    textColor: "#2963FF",
                    textColorDarkMode: "#92B4FF",
                },
            }),
        ).toEqual({
            kind: "polygon",
            vertices,
            filled: true,
            label: "P",
            labelHasLatex: false,
            movable: true,
            verticesMovable: [false, false, false],
            style: {
                ...line2,
                fillColor: "#00A000",
                fillColorDarkMode: "#80E080",
                fillOpacity: 0.3,
                labelColor: "#2963FF",
                labelColorDarkMode: "#92B4FF",
            },
        });
    });

    it("offers a handle at the vertices a core sends in vertexIndicesDraggable, at every vertex where it sends none", () => {
        const square = [
            [1, 0],
            [0, 1],
            [-1, 0],
            [0, -1],
        ];
        // The JavaScript core's regular polygon.
        expect(
            describePolygon("regularPolygon", {
                draggable: true,
                verticesDraggable: true,
                vertexIndicesDraggable: [0],
                numericalVertices: square,
            }).verticesMovable,
        ).toEqual([true, false, false, false]);
        // The cells core's.
        expect(
            describePolygon("regularPolygon", {
                draggable: true,
                verticesDraggable: true,
                numericalVertices: square,
            }).verticesMovable,
        ).toEqual([true, true, true, true]);
    });

    it("holds the whole with draggable false, the vertices with verticesDraggable false, and both with fixed or fixLocation", () => {
        const base = {
            draggable: true,
            verticesDraggable: true,
            numericalVertices: vertices,
        };
        expect(
            describePolygon("polygon", { ...base, draggable: false }),
        ).toMatchObject({
            movable: false,
            verticesMovable: [true, true, true],
        });
        expect(
            describePolygon("polygon", { ...base, verticesDraggable: false }),
        ).toMatchObject({
            movable: true,
            verticesMovable: [false, false, false],
        });
        for (const hold of [{ fixed: true }, { fixLocation: true }]) {
            expect(
                describePolygon("polygon", { ...base, ...hold }),
            ).toMatchObject({
                movable: false,
                verticesMovable: [false, false, false],
            });
        }
    });

    it("describes a polygon from the cells core's props: no fill when filled isn't sent, no style", () => {
        expect(
            describePolygon("triangle", {
                draggable: true,
                labelForGraph: "",
                labelHasLatex: false,
                numericalVertices: vertices,
                verticesDraggable: true,
            }),
        ).toEqual({
            kind: "triangle",
            vertices,
            filled: false,
            label: "",
            labelHasLatex: false,
            movable: true,
            verticesMovable: [true, true, true],
            style: {},
        });
    });
});

describe("describePolyline", () => {
    it("describes a polyline from the JavaScript core's props: no fill, a vertex handle by vertexIndicesDraggable", () => {
        expect(
            describePolyline({
                draggable: true,
                fixed: false,
                fixLocation: false,
                filled: true,
                labelForGraph: "",
                labelHasLatex: false,
                verticesDraggable: true,
                vertexIndicesDraggable: [0, 2],
                numericalVertices: [
                    [0, 0],
                    [3, 0],
                    [1, 2],
                ],
                selectedStyle: style2,
            }),
        ).toEqual({
            kind: "polyline",
            vertices: [
                [0, 0],
                [3, 0],
                [1, 2],
            ],
            label: "",
            labelHasLatex: false,
            movable: true,
            verticesMovable: [true, false, true],
            style: line2,
        });
    });

    it("holds a polyline with fixLocation, which the cells core doesn't send", () => {
        const sent = {
            draggable: true,
            verticesDraggable: true,
            numericalVertices: [[0, 0]],
        };
        expect(describePolyline(sent)).toMatchObject({
            movable: true,
            verticesMovable: [true],
        });
        expect(describePolyline({ ...sent, fixLocation: true })).toMatchObject({
            movable: false,
            verticesMovable: [false],
        });
    });
});

describe("describeCobweb", () => {
    const selectedStyle = {
        lineColor: "#D4042D",
        lineColorDarkMode: "#FF7A7A",
        lineWidth: 3,
        lineStyle: "solid",
        lineOpacity: 0.7,
    };

    it("describes a cobweb from the JavaScript core's props: its function's definition, and its last vertex's label from the variable", () => {
        const cobweb = describeCobweb({
            labelForGraph: "w",
            labelHasLatex: false,
            draggable: true,
            fixed: false,
            variable: { math_object: "z" },
            numericalVertices: [
                [4, 0],
                [4, 2],
                [NaN, 2],
            ],
            fDefinition: {
                functionType: "formula",
                formula: ["/", "z", 2],
                variables: ["z"],
                numInputs: 1,
                numOutputs: 1,
                domain: null,
                component: 0,
            },
            selectedStyle,
            labelTextStyle: { textColor: "black", textColorDarkMode: "white" },
        });
        expect(cobweb).toMatchObject({
            kind: "cobwebPolyline",
            vertices: [
                [4, 0],
                [4, 2],
                [null, 2],
            ],
            label: "w",
            lastVertexMovable: true,
            lastVertexLabel: "(z_{1}, z_{1})",
            style: { lineColor: "#D4042D", lineStyle: "solid" },
        });
        expect(rendersDifferences({ passesThrough: [[4, 2]] }, cobweb)).toEqual(
            [],
        );
        expect(
            rendersDifferences({ passesThrough: [[4, 3]] }, cobweb),
        ).toHaveLength(1);
    });

    it("describes a cobweb from the cells core's props: points along its function's curve, and the labels it sends", () => {
        const cobweb = describeCobweb({
            draggable: true,
            numericalVertices: [
                [4, 0],
                [4, 2],
            ],
            vertexLabels: ["(z_0,0)", "(z_{0}, z_{1})"],
            numericalCurve: [
                [-10, -5],
                [10, 5],
            ],
            selectedStyle,
        });
        expect(cobweb).toMatchObject({
            lastVertexMovable: true,
            lastVertexLabel: "(z_{0}, z_{1})",
            label: "",
        });
        expect(rendersDifferences({ passesThrough: [[4, 2]] }, cobweb)).toEqual(
            [],
        );
    });

    it("labels each vertex as the renderer does", () => {
        const label = (count: number) =>
            describeCobweb({
                variable: { math_object: "x" },
                numericalVertices: Array.from({ length: count }, () => [0, 0]),
            }).lastVertexLabel;
        expect([0, 1, 2, 3, 4].map(label)).toEqual([
            "",
            "(x_0,0)",
            "(x_{0}, x_{1})",
            "(x_{1}, x_{1})",
            "(x_{1}, x_{2})",
        ]);
    });

    it("writes a variable sent as its tree as the renderer does", () => {
        const label = (variable: unknown) =>
            describeCobweb({ variable, numericalVertices: [[0, 0]] })
                .lastVertexLabel;
        expect(label("x")).toBe("(x_0,0)");
        expect(label("theta")).toBe("(θ_0,0)");
        expect(label(["_", "x", 1])).toBe("(x_1_0,0)");
        expect(label(undefined)).toBe("(_0,0)");
    });

    it("has a last vertex no reader can drag with no vertex, or while it isn't draggable, when neither the handle nor its label is drawn, or is held", () => {
        const at = (props: Record<string, unknown>) => {
            const { lastVertexMovable, lastVertexLabel } = describeCobweb({
                variable: { math_object: "x" },
                numericalVertices: [[0, 0]],
                draggable: true,
                ...props,
            });
            return [lastVertexMovable, lastVertexLabel];
        };
        expect(at({})).toEqual([true, "(x_0,0)"]);
        expect(at({ numericalVertices: [] })).toEqual([false, ""]);
        expect(at({ draggable: false })).toEqual([false, ""]);
        expect(at({ fixed: true })).toEqual([false, "(x_0,0)"]);
    });

    it("is drawn nowhere through its function when none is sent", () => {
        const cobweb = describeCobweb({ numericalVertices: [[0, 0]] });
        expect(
            rendersDifferences({ passesThrough: [[1, 1]] }, cobweb),
        ).toHaveLength(1);
    });

    it("has no field a polyline has and a cobweb doesn't", () => {
        expect(
            rendersDifferences(
                { movable: true },
                describeCobweb({ numericalVertices: [] }),
            ),
        ).toEqual(["it is drawn as a cobwebPolyline, which has no movable"]);
    });

    it("has no line opacity or label color in its style, which its renderer doesn't read", () => {
        const cobweb = describeCobweb({
            labelForGraph: "w",
            numericalVertices: [[0, 0]],
            selectedStyle: { ...selectedStyle, lineOpacity: 0.2 },
        });
        for (const field of ["lineOpacity", "labelColor"]) {
            expect(
                rendersDifferences({ style: { [field]: 0.2 } }, cobweb),
            ).toEqual([
                `it is drawn as a cobwebPolyline, whose style has no ${field}`,
            ]);
        }
    });
});

describe("what is placed at an anchor", () => {
    const drawn = (name: string, props: Record<string, any>) =>
        describeDrawn(
            { type: "element", name, children: [], data: { props } } as any,
            () => "hi",
        );

    it("is described alike from the JavaScript core's anchor and the cells core's", () => {
        const want = {
            kind: "text",
            anchor: [3, -0.5],
            positionFromAnchor: "upperleft",
            text: "hi",
            movable: true,
        };
        expect(
            drawn("text", {
                anchor: ["vector", 3, ["-", ["/", 1, 2]]],
                positionFromAnchor: "upperLeft",
                draggable: true,
                fixed: false,
                fixLocation: false,
            }),
        ).toEqual(want);
        expect(
            drawn("text", {
                numericalAnchor: [3, -0.5],
                positionFromAnchor: "upperleft",
            }),
        ).toEqual(want);
    });

    it("has a null coordinate for one that isn't a number, and a null anchor for one that isn't a point", () => {
        expect(drawn("math", { anchor: ["vector", 3, "a"] })).toMatchObject({
            anchor: [3, null],
        });
        expect(drawn("math", { numericalAnchor: [NaN, 1] })).toMatchObject({
            anchor: [null, 1],
        });
        expect(drawn("math", { anchor: "x" })).toMatchObject({ anchor: null });
    });

    it("isn't movable when draggable, fixed or fixLocation holds it", () => {
        for (const held of [
            { draggable: false },
            { fixed: true },
            { fixLocation: true },
        ]) {
            expect(
                drawn("number", { numericalAnchor: [0, 0], ...held }),
            ).toMatchObject({ movable: false });
        }
    });

    it("is described by its kind alone when its core sends no anchor", () => {
        expect(drawn("textInput", {})).toEqual({ kind: "textInput" });
    });

    it("compares its text as shows does, and has no other field", () => {
        const text = drawn("text", { numericalAnchor: [0, 0] });
        expect(rendersDifferences({ text: "hi" }, text)).toEqual([]);
        expect(rendersDifferences({ text: "ho" }, text)).toHaveLength(1);
        expect(rendersDifferences({ label: "hi" }, text)).toEqual([
            "it is drawn as a text, which has no label",
        ]);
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

    it("is a line for the JavaScript core's best-fit line, which the line's renderer draws", () => {
        expect(kindOf(element("bestFitLine"))).toBe("line");
        expect(describeDrawn(element("bestFitLine"))).toMatchObject({
            kind: "line",
            points: [],
        });
    });

    it("is a line for an equilibrium line and a curve for an equilibrium curve, dashed while unstable whatever the style", () => {
        const drawn = (name: string, dashed: boolean, lineStyle: string) => {
            const el = element(name);
            el.data.props = {
                dashed,
                selectedStyle: { lineColor: "#1f5dff", lineStyle },
            };
            return describeDrawn(el);
        };
        for (const [name, kind] of [
            ["equilibriumLine", "line"],
            ["equilibriumCurve", "curve"],
        ]) {
            expect(kindOf(element(name))).toBe(kind);
            expect(drawn(name, true, "dotted")).toMatchObject({
                kind,
                style: { lineStyle: "dashed" },
            });
            expect(drawn(name, false, "solid")).toMatchObject({
                kind,
                style: { lineStyle: "solid" },
            });
        }
    });

    it("is a curve for the cells core's polyline sent without draggable, which its renderer draws as a curve", () => {
        const sampled: HeadlessFlatDastElement = {
            type: "element",
            name: "polyline",
            attributes: {},
            children: [],
            data: {
                id: 1,
                props: {
                    labelForGraph: "",
                    numericalVertices: [
                        [-10, 100],
                        [10, 100],
                    ],
                },
            },
        };
        expect(kindOf(sampled)).toBe("curve");
        expect(describeDrawn(sampled)).toMatchObject({
            kind: "curve",
            extent: [-10, 10],
        });
        // A `<polyline>`, which both cores send with `draggable`.
        const polyline = {
            ...sampled,
            data: {
                id: 1,
                props: { ...sampled.data!.props, draggable: true },
            },
        };
        expect(kindOf(polyline)).toBe("polyline");
        expect(describeDrawn(polyline)).toMatchObject({ kind: "polyline" });
    });

    it("is the element's name for anything else", () => {
        expect(kindOf(element("circle"))).toBe("circle");
        expect(kindOf(element("triangle"))).toBe("triangle");
        expect(describeDrawn(element("curve"))).toMatchObject({
            kind: "curve",
            extent: undefined,
        });
        expect(describeDrawn(element("chart"))).toEqual({ kind: "chart" });
    });

    it("describes each kind drawn by the polygon's renderer as a polygon, keeping its kind", () => {
        for (const name of [
            "polygon",
            "triangle",
            "rectangle",
            "regularPolygon",
        ]) {
            const el: HeadlessFlatDastElement = {
                ...element(name),
                data: {
                    id: 1,
                    props: {
                        numericalVertices: [
                            [0, 0],
                            [1, 0],
                            [0, 1],
                        ],
                    },
                },
            };
            expect(describeDrawn(el)).toMatchObject({
                kind: name,
                vertices: [
                    [0, 0],
                    [1, 0],
                    [0, 1],
                ],
            });
        }
    });

    it("describes a line, a line segment, a ray, a circle and a polyline by their own descriptions", () => {
        const props: Record<string, Record<string, unknown>> = {
            line: {
                numericalPoints: [
                    [1, 2],
                    [3, 5],
                ],
            },
            lineSegment: {
                numericalEndpoints: [
                    [1, 2],
                    [3, 5],
                ],
            },
            ray: { numericalEndpoint: [1, 2], numericalThroughpoint: [3, 5] },
            circle: { numericalCenter: [1, 2], numericalRadius: 3 },
            polyline: { draggable: true, numericalVertices: [[0, 0]] },
        };
        const field: Record<string, string> = {
            line: "points",
            lineSegment: "endpoints",
            ray: "endpoint",
            circle: "center",
            polyline: "vertices",
        };
        for (const [name, p] of Object.entries(props)) {
            const drawn = describeDrawn({
                ...element(name),
                data: { id: 1, props: p },
            });
            expect(drawn.kind).toBe(name);
            expect(drawn).toHaveProperty(field[name]);
        }
    });
});

/** What the JavaScript core sends a default graph, `<graph name="g"/>`, as
 * probed (`graphicalDescendants` and the like left out, which no field
 * reads). */
const JS_GRAPH = {
    displayMode: "block",
    horizontalAlign: "center",
    displayXAxis: true,
    displayYAxis: true,
    displayXAxisTicks: true,
    displayYAxisTicks: true,
    displayXAxisTickLabels: true,
    displayYAxisTickLabels: true,
    xTickScaleFactor: null,
    yTickScaleFactor: null,
    xLabel: "",
    xLabelHasLatex: false,
    yLabel: "",
    yLabelHasLatex: false,
    xLabelPosition: "right",
    yLabelPosition: "top",
    yLabelAlignment: "left",
    showNavigation: true,
    showBorder: true,
    fixAxes: false,
    grid: "none",
    xMin: -10,
    xMax: 10,
    yMin: -10,
    yMax: 10,
    boundingbox: [-10, 10, 10, -10],
    width: { isAbsolute: true, size: 425 },
    aspectRatio: 1,
    addControls: "none",
    controlsPosition: "left",
    decorative: false,
    renderer: "doenet",
    effectiveRenderer: "doenet",
    prefigureXML: null,
    hidden: false,
    disabled: false,
    fixed: false,
    fixLocation: false,
    haveGraphParent: false,
    shortDescription: "",
};

/** What the cells core sends the same graph: no axis labels, no
 * placements. */
const CELLS_GRAPH = {
    aspectRatio: 1,
    displayMode: "block",
    horizontalAlign: "center",
    displayXAxis: true,
    displayYAxis: true,
    displayXAxisTicks: true,
    displayYAxisTicks: true,
    displayXAxisTickLabels: true,
    displayYAxisTickLabels: true,
    fixAxes: false,
    grid: "none",
    showBorder: true,
    showNavigation: true,
    width: { isAbsolute: true, size: 425 },
    xMin: -10,
    xMax: 10,
    yMin: -10,
    yMax: 10,
};

const DEFAULT_GRAPH = {
    kind: "graph",
    xMin: -10,
    xMax: 10,
    yMin: -10,
    yMax: 10,
    xAxis: true,
    yAxis: true,
    xTicks: true,
    yTicks: true,
    xTickLabels: true,
    yTickLabels: true,
    xLabel: "",
    xLabelHasLatex: false,
    yLabel: "",
    yLabelHasLatex: false,
    xLabelPosition: "right",
    yLabelPosition: "top",
    yLabelAlignment: "left",
    grid: "none",
    renderer: "doenet",
    border: true,
    navigable: true,
    navigationBar: true,
    width: "425px",
    aspectRatio: 1,
    displayMode: "block",
    horizontalAlign: "center",
    description: "",
    shortDescription: "",
    decorative: false,
};

describe("describeGraph", () => {
    it("describes the default graph alike from the JavaScript core's props and the cells core's", () => {
        expect(describeGraph(JS_GRAPH)).toEqual(DEFAULT_GRAPH);
        expect(
            describeGraph({ ...JS_GRAPH, renderer: "prefigure" }),
        ).toMatchObject({
            renderer: "prefigure",
            navigable: false,
            navigationBar: false,
        });
        // The cells core sends no short description (#3345): not sent.
        expect(describeGraph(CELLS_GRAPH)).toEqual({
            ...DEFAULT_GRAPH,
            shortDescription: undefined,
        });
    });

    it("has the short description sent, apart from one not sent, and whether it is decorative", () => {
        const named = describeGraph({
            ...JS_GRAPH,
            shortDescription: "A parabola",
        });
        expect(named).toMatchObject({
            shortDescription: "A parabola",
            decorative: false,
        });
        expect(describeGraph({ ...JS_GRAPH, decorative: true })).toMatchObject({
            shortDescription: "",
            decorative: true,
        });
        // The cells core sends neither: not sent, and not decorative.
        const cells = describeGraph(CELLS_GRAPH);
        expect(cells).toHaveProperty("shortDescription", undefined);
        expect(cells).toHaveProperty("decorative", false);
        expect(
            rendersDifferences({ shortDescription: "A parabola" }, cells),
        ).toEqual(['shortDescription is not sent, expected "A parabola"']);
        expect(
            rendersDifferences(
                { shortDescription: "A parabola" },
                describeGraph(JS_GRAPH),
            ),
        ).toEqual(['shortDescription is "", expected "A parabola"']);
        expect(
            rendersDifferences({ shortDescription: "A parabola" }, named),
        ).toEqual([]);
    });

    it("has the description its caller reads from the graph's element", () => {
        expect(describeGraph(JS_GRAPH, "A long description")).toEqual({
            ...DEFAULT_GRAPH,
            description: "A long description",
        });
    });

    it("reads each setting from its prop", () => {
        const g = describeGraph({
            ...CELLS_GRAPH,
            xMin: -5,
            xMax: 5,
            yMin: -2,
            yMax: 8,
            displayXAxisTicks: false,
            displayXAxisTickLabels: false,
            displayYAxisTickLabels: false,
            grid: [1, 1.5707963267948966],
            showBorder: false,
            width: { isAbsolute: true, size: 255 },
            aspectRatio: 2,
            displayMode: "inline",
            horizontalAlign: "left",
        });
        expect(g).toMatchObject({
            xMin: -5,
            xMax: 5,
            yMin: -2,
            yMax: 8,
            xTicks: false,
            yTicks: true,
            xTickLabels: false,
            yTickLabels: false,
            grid: [1, 1.5707963267948966],
            border: false,
            width: "255px",
            aspectRatio: 2,
            displayMode: "inline",
            horizontalAlign: "left",
        });
        expect(describeGraph({ ...CELLS_GRAPH, grid: "Dense" }).grid).toBe(
            "dense",
        );
        expect(
            describeGraph({ ...CELLS_GRAPH, displayYAxis: false }).yAxis,
        ).toBe(false);
    });

    it("reads the axis labels and their placements the JavaScript core sends", () => {
        expect(
            describeGraph({
                ...JS_GRAPH,
                xLabel: "\\(x^2\\)",
                xLabelHasLatex: true,
                yLabel: "the \\(\\frac{y}{2}\\)",
                yLabelHasLatex: true,
                xLabelPosition: "left",
                yLabelPosition: "bottom",
                yLabelAlignment: "right",
            }),
        ).toMatchObject({
            xLabel: "\\(x^2\\)",
            xLabelHasLatex: true,
            yLabel: "the \\(\\frac{y}{2}\\)",
            yLabelHasLatex: true,
            xLabelPosition: "left",
            yLabelPosition: "bottom",
            yLabelAlignment: "right",
        });
    });

    it("draws no label on an axis that isn't drawn", () => {
        const g = describeGraph({
            ...JS_GRAPH,
            displayXAxis: false,
            xLabel: "\\(t\\)",
            xLabelHasLatex: true,
            yLabel: "y",
        });
        expect(g.xLabel).toBe("");
        expect(g.xLabelHasLatex).toBe(false);
        expect(g.yLabel).toBe("y");
    });

    it("is navigable unless fixAxes holds, with the zoom buttons only then and with showNavigation", () => {
        const fixed = describeGraph({ ...CELLS_GRAPH, fixAxes: true });
        expect(fixed.navigable).toBe(false);
        expect(fixed.navigationBar).toBe(false);
        const noBar = describeGraph({ ...JS_GRAPH, showNavigation: false });
        expect(noBar.navigable).toBe(true);
        expect(noBar.navigationBar).toBe(false);
        // The JavaScript core sends `fixed` with `fixAxes`; `fixAxes` decides.
        expect(
            describeGraph({ ...JS_GRAPH, fixed: true, fixAxes: true })
                .navigable,
        ).toBe(false);
    });

    it("reads an aspect ratio or a bound that isn't a number as null, and what isn't sent as not sent", () => {
        expect(
            describeGraph({ ...CELLS_GRAPH, aspectRatio: null }).aspectRatio,
        ).toBe(null);
        expect(
            describeGraph({ ...JS_GRAPH, aspectRatio: NaN }).aspectRatio,
        ).toBe(null);
        expect(describeGraph({ ...JS_GRAPH, xMin: NaN }).xMin).toBe(null);
        const bare = describeGraph({});
        expect(bare.xMin).toBe(undefined);
        expect(bare.xAxis).toBe(undefined);
        expect(bare.width).toBe(undefined);
        expect(bare.grid).toBe(undefined);
        expect(rendersDifferences({ border: true }, bare)).toEqual([
            "border is not sent, expected true",
        ]);
    });
});

describe("cssSize", () => {
    it("writes a size as a CSS length", () => {
        expect(cssSize({ isAbsolute: true, size: 255 })).toBe("255px");
        expect(cssSize({ isAbsolute: false, size: 50 })).toBe("50%");
        expect(cssSize(425)).toBe(undefined);
        expect(cssSize({ isAbsolute: true })).toBe(undefined);
    });
});

/** The JavaScript core's `legendElements` for a line (style 1) and a point
 * (style 2) labeled `first` and `second`, as probed. */
const JS_LEGEND_ELEMENTS = [
    {
        swatchType: "line",
        lineStyle: "solid",
        lineColor: "#1f5dff",
        lineColorDarkMode: "#648FFF",
        lineWidth: 4,
        lineOpacity: 0.7,
        label: { value: "first", hasLatex: false },
    },
    {
        swatchType: "marker",
        markerStyle: "square",
        markerColor: "#D4042D",
        markerColorDarkMode: "#F1466A",
        markerSize: 5,
        lineOpacity: 0.7,
        label: { value: "second", hasLatex: false },
    },
];

describe("describeLegend", () => {
    it("describes a legend from the JavaScript core's props", () => {
        expect(
            describeLegend({
                position: "lowerleft",
                boxed: true,
                label: "second",
                labelHasLatex: false,
                legendElements: JS_LEGEND_ELEMENTS,
            }),
        ).toEqual({
            kind: "legend",
            position: "lowerleft",
            boxed: true,
            entries: [
                {
                    swatch: "line",
                    label: "first",
                    labelHasLatex: false,
                    style: {
                        lineColor: "#1f5dff",
                        lineColorDarkMode: "#648FFF",
                        lineWidth: 4,
                        lineStyle: "solid",
                        lineOpacity: 0.7,
                    },
                },
                {
                    swatch: "marker",
                    label: "second",
                    labelHasLatex: false,
                    style: {
                        markerStyle: "square",
                        markerColor: "#D4042D",
                        markerColorDarkMode: "#F1466A",
                        markerSize: 5,
                    },
                },
            ],
        });
    });

    it("reads a label with math, triangleup as triangle, a dash it doesn't draw as solid, and a rectangle's fill only when filled", () => {
        const { entries } = describeLegend({
            legendElements: [
                {
                    swatchType: "marker",
                    markerStyle: "triangleup",
                    label: { value: "\\(y=x\\)", hasLatex: true },
                },
                { swatchType: "line", lineStyle: "dashdot" },
                {
                    swatchType: "rectangle",
                    lineStyle: "dotted",
                    filled: true,
                    fillColor: "#1f5dff",
                    fillColorDarkMode: "#648FFF",
                    fillOpacity: 0.3,
                },
                { swatchType: "rectangle", filled: false, fillColor: "x" },
            ],
        });
        expect(entries[0]).toMatchObject({
            label: "\\(y=x\\)",
            labelHasLatex: true,
            style: { markerStyle: "triangle" },
        });
        expect(entries[1].style.lineStyle).toBe("solid");
        expect(entries[2].style).toMatchObject({
            lineStyle: "dotted",
            filled: true,
            fillColor: "#1f5dff",
            fillOpacity: 0.3,
        });
        expect(entries[3].style.fillColor).toBe(undefined);
        expect(
            rendersDifferences(
                { entries: [{}, {}, {}, { style: { fillColor: "x" } }] },
                describeLegend({
                    legendElements: [
                        {},
                        {},
                        {},
                        { swatchType: "rectangle", filled: false },
                    ],
                }),
            ),
        ).toEqual([
            'entry 4: its swatch is not filled: no style.fillColor, expected "x"',
        ]);
    });

    it("describes the cells core's legend: the default corner, not boxed, every entry a line with no style", () => {
        const cells = describeLegend({
            legendElements: [
                {
                    label: { hasLatex: false, value: "first" },
                    swatchType: "line",
                },
                {
                    label: { hasLatex: false, value: "second" },
                    swatchType: "line",
                },
            ],
        });
        expect(cells).toEqual({
            kind: "legend",
            position: "upperright",
            boxed: false,
            entries: [
                {
                    swatch: "line",
                    label: "first",
                    labelHasLatex: false,
                    style: {},
                },
                {
                    swatch: "line",
                    label: "second",
                    labelHasLatex: false,
                    style: {},
                },
            ],
        });
        expect(
            rendersDifferences(
                {
                    entries: [
                        { label: "first", style: { lineColor: "#1f5dff" } },
                        { swatch: "marker", label: "second" },
                    ],
                },
                cells,
            ),
        ).toEqual([
            'entry 1: style.lineColor is not sent, expected "#1f5dff"',
            'entry 2: swatch is "line", expected "marker"',
        ]);
    });

    it("compares the number of entries first, then each entry by the fields named", () => {
        const js = describeLegend({ legendElements: JS_LEGEND_ELEMENTS });
        expect(
            rendersDifferences(
                {
                    entries: [
                        { swatch: "line", style: { lineColor: "#1F5DFF" } },
                        { swatch: "marker", style: { markerColor: "#D4042D" } },
                    ],
                },
                js,
            ),
        ).toEqual([]);
        expect(rendersDifferences({ entries: [{}] }, js)).toEqual([
            'entries has 2 entries (["first","second"]), expected 1',
        ]);
        expect(
            rendersDifferences(
                { entries: [{ style: { markerColor: "red" } }, {}] },
                js,
            ),
        ).toEqual([
            "entry 1: its swatch is a line, whose style has no markerColor",
        ]);
    });

    it("is found by describe for a legend element drawn in a graph", () => {
        expect(
            describeDrawn({
                type: "element",
                name: "legend",
                attributes: {},
                children: [],
                data: { id: 1, props: { legendElements: JS_LEGEND_ELEMENTS } },
            }),
        ).toMatchObject({ kind: "legend", entries: [{ label: "first" }, {}] });
    });
});

describe("a graph drawn in a graph", () => {
    const inner: HeadlessFlatDastElement = {
        type: "element",
        name: "graph",
        attributes: {},
        children: [],
        data: { id: 1, props: { ...JS_GRAPH, haveGraphParent: true } },
    };

    it("is described by its kind alone", () => {
        expect(describeDrawn(inner)).toEqual({ kind: "graph" });
    });

    it("fails a check of another field, saying so", () => {
        expect(
            rendersDifferences(
                { kind: "graph", xMin: -10 },
                describeDrawn(inner),
            ),
        ).toEqual([
            "it is drawn as a graph inside a graph, which is described by its kind alone: no xMin to check",
        ]);
    });

    it("isn't said of a graph drawn outside a graph, for a field it doesn't have", () => {
        expect(
            rendersDifferences(
                { position: "upperleft" },
                describeGraph(JS_GRAPH),
            ),
        ).toEqual(["it is drawn as a graph, which has no position"]);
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
                { kind: "image" },
            ),
        ).toEqual([
            "it is drawn as an image, expected a point",
            "it is drawn as an image, which has no description yet: no coords to check",
        ]);
    });

    it("compares lists of points, a radius and a list of booleans; says a fill isn't drawn when it isn't filled", () => {
        const circle = describeCircle({
            numericalCenter: [1, 2],
            numericalRadius: 3,
            selectedStyle: style2,
        });
        expect(
            rendersDifferences(
                { center: [1, 2], radius: 3, style: { fillColor: "#D4042D" } },
                circle,
            ),
        ).toEqual(['it is not filled: no style.fillColor, expected "#D4042D"']);
        expect(rendersDifferences({ radius: 2 }, circle)).toEqual([
            "radius is 3, expected 2",
        ]);
        expect(rendersDifferences({ labelPosition: "center" }, circle)).toEqual(
            ["it is drawn as a circle, which has no labelPosition"],
        );
        const polygon = describePolygon("polygon", {
            numericalVertices: [
                [0, 0],
                [3, 0],
                [1, 2],
            ],
            vertexIndicesDraggable: [0],
        });
        expect(
            rendersDifferences(
                {
                    vertices: [
                        [0, 0],
                        [3, 0],
                        [1, 2],
                    ],
                    verticesMovable: [true, false, false],
                },
                polygon,
            ),
        ).toEqual([]);
        expect(
            rendersDifferences(
                {
                    vertices: [
                        [0, 0],
                        [3, 0],
                    ],
                    verticesMovable: [true, true, true],
                },
                polygon,
            ),
        ).toEqual([
            "vertices is [[0,0],[3,0],[1,2]], expected [[0,0],[3,0]]",
            "verticesMovable is [true,false,false], expected [true,true,true]",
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

/** The height at `x` of a curve described by its heights, a function's. */
function heightAt(
    { passesThrough }: ReturnType<typeof describeCurve>,
    x: number,
) {
    if (typeof passesThrough !== "function") throw Error("it has no heights");
    return passesThrough(x);
}

describe("describeCurve", () => {
    const style2 = {
        lineColor: "#D4042D",
        lineColorDarkMode: "#F1466A",
        lineWidth: 5,
        lineStyle: "solid",
        lineOpacity: 0.7,
    };
    // `x^2+1` over [0, 2], as the JavaScript core sends a function's curve.
    const jsProps = {
        curveType: "function",
        fDefinitions: [
            {
                functionType: "formula",
                formula: ["+", ["^", "x", 2], 1],
                variables: ["x"],
                numInputs: 1,
            },
        ],
        parMin: 0,
        parMax: 2,
        graphXmin: -10,
        graphXmax: 10,
        labelForGraph: "f",
        labelHasLatex: false,
        labelPosition: "upperright",
        draggable: true,
        selectedStyle: style2,
        labelTextStyle: { textColor: "#000", textColorDarkMode: "#fff" },
    };
    // The same, as the cells core sends it: 201 points along it.
    const samples = Array.from({ length: 201 }, (_, i) => {
        const x = i / 100;
        return [x, x * x + 1];
    });
    const cellsProps = {
        numericalVertices: samples,
        labelForGraph: "f",
        labelHasLatex: false,
        labelPosition: "upperright",
        movable: true,
        selectedStyle: style2,
        labelTextStyle: { textColor: "#000", textColorDarkMode: "#fff" },
    };

    it("describes a function's curve from either core's props alike", () => {
        for (const described of [
            describeCurve(jsProps),
            describeCurve(cellsProps, { xMin: -10, xMax: 10 }),
        ]) {
            const { passesThrough, ...rest } = described;
            expect(rest).toEqual({
                kind: "curve",
                label: "f",
                labelHasLatex: false,
                labelPosition: "upperright",
                style: {
                    ...style2,
                    labelColor: "#000",
                    labelColorDarkMode: "#fff",
                },
                extent: [0, 2],
            });
            expect(passesThrough(1)).toBeCloseTo(2, 3);
            expect(passesThrough(1.5)).toBeCloseTo(3.25, 3);
            expect(passesThrough(3)).toBe(null);
            expect(passesThrough(-1)).toBe(null);
        }
    });

    it("reads the heights of each kind of function from its definition", () => {
        // The line through (3, 4) and (4, 5), as the JavaScript core sends
        // it.
        const interpolated = {
            functionType: "interpolated",
            xs: [3, 4],
            coeffs: [[4, 1, 0, 0]],
            interpolationPoints: [
                { type: "point", x: 3, y: 4, slope: 1 },
                { type: "point", x: 4, y: 5, slope: 1 },
            ],
            domain: null,
        };
        const line = describeCurve({
            ...jsProps,
            fDefinitions: [interpolated],
            parMax: 5,
        });
        expect(heightAt(line, 3)).toBe(4);
        expect(heightAt(line, 3.5)).toBe(4.5);
        expect(heightAt(line, 6)).toBe(null);
        // A piecewise function: that line on (3, 4), 1 at 4 and past it.
        const pieces = describeCurve({
            ...jsProps,
            fDefinitions: [
                {
                    functionType: "piecewise",
                    fDefinitionsOfChildren: [
                        interpolated,
                        {
                            functionType: "formula",
                            formula: 1,
                            variables: ["x"],
                            numInputs: 1,
                        },
                    ],
                    numericalDomainsOfChildren: [
                        [
                            [3, 4],
                            [false, false],
                        ],
                        [
                            [4, Infinity],
                            [true, false],
                        ],
                    ],
                    domain: null,
                },
            ],
            parMax: 5,
        });
        expect(heightAt(pieces, 3.5)).toBe(4.5);
        expect(heightAt(pieces, 4)).toBe(1);
        expect(heightAt(pieces, 2)).toBe(null);
        // One made of points at one x is no number anywhere.
        expect(
            describeCurve({
                ...jsProps,
                fDefinitions: [
                    { ...interpolated, xs: null, interpolationPoints: null },
                ],
            }).passesThrough(1),
        ).toBe(null);
        // At an end the domain leaves out, one with a formula has none.
        const open = describeCurve({
            ...jsProps,
            fDefinitions: [
                {
                    ...jsProps.fDefinitions[0],
                    domain: [
                        ["interval", ["tuple", 0, 2], ["tuple", false, true]],
                    ],
                },
            ],
        });
        expect(heightAt(open, 0)).toBe(null);
        expect(heightAt(open, 1)).toBe(2);
        expect(heightAt(open, 2)).toBe(5);
        // A definition of another kind can't be read, nor one no function
        // can be made from.
        expect(
            describeCurve({
                ...jsProps,
                fDefinitions: [{ functionType: "bezier" }],
            }).passesThrough(1),
        ).toBe(undefined);
        expect(
            describeCurve({
                ...jsProps,
                fDefinitions: [{ functionType: "piecewise" }],
            }).passesThrough(1),
        ).toBe(undefined);
    });

    it("gives an end at or past the graph's edge as null", () => {
        expect(
            describeCurve({ ...jsProps, parMin: -12, parMax: 12 }).extent,
        ).toEqual([null, null]);
        expect(
            describeCurve(
                {
                    ...cellsProps,
                    numericalVertices: [
                        [-10, 1],
                        [0, 2],
                        [3, 4],
                    ],
                },
                { xMin: -10, xMax: 10 },
            ).extent,
        ).toEqual([null, 3]);
    });

    it("gives the extent of a curve drawn over no x range within the graph as null", () => {
        // A domain past the right edge, past the left edge, and empty, as
        // the JavaScript core sends them: `parMin` past `parMax`.
        for (const [parMin, parMax] of [
            [12, 10],
            [-10, -12],
            [2, 1],
        ]) {
            expect(describeCurve({ ...jsProps, parMin, parMax }).extent).toBe(
                null,
            );
        }
        // As the cells core sends them: samples from the domain's start back
        // to the graph's edge (a domain [12, 20] in a graph to 10), all of
        // a domain [-20, -12] past the left edge from -10 back to -12, and
        // an empty domain (2, 1) from 2 back to 1.
        for (const numericalVertices of [
            [
                [12, 12],
                [11, null],
                [10, null],
            ],
            [
                [-10, null],
                [-11, null],
                [-12, -12],
            ],
            [
                [2, null],
                [1.5, null],
                [1, null],
            ],
        ]) {
            expect(
                describeCurve(
                    { ...cellsProps, numericalVertices },
                    { xMin: -10, xMax: 10 },
                ).extent,
            ).toBe(null);
        }
        // A domain from the right edge on draws only a point at the edge.
        expect(
            describeCurve(
                { ...jsProps, parMin: 10, parMax: 20 },
                { xMin: -10, xMax: 10 },
            ).extent,
        ).toBe(null);
        expect(
            rendersDifferences(
                { extent: [0, 2] },
                describeCurve({ ...jsProps, parMin: 12, parMax: 10 }),
            ),
        ).toEqual(["extent is null, expected [0,2]"]);
    });

    it("can't read a height or an extent from a curve drawn otherwise", () => {
        const drawn = describeCurve({
            curveType: "parameterization",
            fDefinitions: [{ functionType: "formula", formula: "t" }],
            parMin: 0,
            parMax: 1,
        });
        expect(drawn.extent).toBe(undefined);
        expect(heightAt(drawn, 0.5)).toBe(undefined);
    });

    it("reads no height next to a sample that isn't a number, and none of a cells core's empty curve", () => {
        const drawn = describeCurve(
            {
                numericalVertices: [
                    [0, 0],
                    [1, null],
                    [2, 2],
                ],
            },
            {},
        );
        expect(heightAt(drawn, 0.5)).toBe(null);
        expect(heightAt(drawn, 2)).toBe(2);
        const empty = describeCurve({ numericalVertices: [] }, {});
        expect(empty.extent).toBe(undefined);
        expect(heightAt(empty, 0)).toBe(null);
    });

    it("compares the points a curve passes through within a tolerance", () => {
        const drawn = describeCurve(cellsProps, { xMin: -10, xMax: 10 });
        expect(
            rendersDifferences(
                {
                    kind: "curve",
                    extent: [0, 2],
                    passesThrough: [
                        [1, 2],
                        [1.234, 2.5228],
                        [5, null],
                    ],
                },
                drawn,
            ),
        ).toEqual([]);
        expect(
            rendersDifferences(
                {
                    extent: [0, 3],
                    passesThrough: [
                        [1, 3],
                        [5, 26],
                        [1.5, null],
                    ],
                },
                drawn,
            ),
        ).toEqual([
            "extent is [0,2], expected [0,3]",
            "passesThrough: it is drawn at (1, 2), expected (1, 3)",
            "passesThrough: it isn't drawn at x = 5, expected 26",
            "passesThrough: it is drawn at (1.5, 3.25), expected none at x = 1.5",
        ]);
        expect(
            rendersDifferences(
                { extent: [0, 2], passesThrough: [[0.5, 1]] },
                describeCurve({ curveType: "parameterization" }),
            ),
        ).toEqual([
            "extent is not sent, expected [0,2]",
            "passesThrough: its height at x = 0.5 can't be read from what is sent",
        ]);
    });

    // The unit circle, as each core sends it: a parametrized curve.
    const formula = (f: unknown) => ({
        functionType: "formula",
        formula: f,
        variables: ["t"],
        numInputs: 1,
    });
    const jsCircle = {
        curveType: "parameterization",
        fDefinitions: [
            formula(["apply", "cos", "t"]),
            formula(["apply", "sin", "t"]),
        ],
        parMin: 0,
        parMax: 7,
    };
    const cellsCircle = {
        curveType: "parameterization",
        numericalVertices: Array.from({ length: 201 }, (_, i) => [
            Math.cos(i / 30),
            Math.sin(i / 30),
        ]),
    };

    it("compares the points of a parametrized curve in any direction, from either core's props", () => {
        for (const props of [jsCircle, cellsCircle]) {
            const drawn = describeCurve(props, { xMin: -10, xMax: 10 });
            expect(drawn.extent).toBe(undefined);
            expect(
                rendersDifferences(
                    {
                        passesThrough: [
                            [1, 0],
                            [-1, 0],
                            [0, 1],
                            [0, -1],
                            [0.6, 0.8],
                            [0.6, -0.8],
                            [1.1, null],
                        ],
                    },
                    drawn,
                ),
            ).toEqual([]);
            const wrong = rendersDifferences(
                {
                    passesThrough: [
                        [2, 0],
                        [0.5, null],
                    ],
                },
                drawn,
            );
            expect(wrong[0]).toMatch(
                /^passesThrough: it isn't drawn at \(2, 0\), only as near as \((1|0\.9999\d*), /,
            );
            expect(wrong[1]).toMatch(
                /^passesThrough: it is drawn at \(0\.5, 0\.86\d*\), expected none at x = 0\.5$/,
            );
        }
    });

    it("reads a flipped function's curve by its points, from either core's props", () => {
        // x = y^2 + 1 for y from 0 to 2.
        for (const props of [
            { ...jsProps, flipFunction: true },
            {
                ...cellsProps,
                curveType: "function",
                flipFunction: true,
                numericalVertices: samples.map(([x, y]) => [y, x]),
            },
        ]) {
            expect(
                rendersDifferences(
                    {
                        passesThrough: [
                            [1, 0],
                            [2, 1],
                            [5, 2],
                            [0, null],
                            [6, null],
                        ],
                    },
                    describeCurve(props, { xMin: -10, xMax: 10 }),
                ),
            ).toEqual([]);
            expect(describeCurve(props, { xMin: -10, xMax: 10 }).extent).toBe(
                undefined,
            );
        }
    });

    it("breaks a path where a coordinate isn't a number, and finds nothing drawn of one with none", () => {
        const drawn = describeCurve({
            curveType: "bezier",
            numericalVertices: [
                [0, 0],
                [1, 1],
                [null, 2],
                [3, 3],
                [4, 4],
            ],
        });
        expect(
            rendersDifferences(
                {
                    passesThrough: [
                        [0.5, 0.5],
                        [2, null],
                        [3.5, 3.5],
                    ],
                },
                drawn,
            ),
        ).toEqual([]);
        for (const props of [
            { curveType: "bezier", numericalVertices: [] },
            { ...jsCircle, parMin: 3, parMax: 2 },
        ]) {
            expect(
                rendersDifferences(
                    {
                        passesThrough: [
                            [0, null],
                            [1, 1],
                        ],
                    },
                    describeCurve(props),
                ),
            ).toEqual([
                "passesThrough: nothing of it is drawn, expected (1, 1)",
            ]);
        }
    });

    it("reads which controls of a spline have a handle", () => {
        const spline = {
            curveType: "bezier",
            vectorControlDirections: [
                "symmetric",
                "previous",
                "next",
                "both",
                "none",
                "both",
            ],
            parMin: 0,
            parMax: 5,
        };
        const handles = (props: Record<string, any>) =>
            describeCurve({ ...spline, ...props }).handles;
        expect(handles({})).toEqual([
            "next",
            "previous",
            "next",
            "both",
            "none",
            "previous",
        ]);
        // Extrapolated at each end.
        expect(handles({ parMin: -5, parMax: 10 })).toEqual([
            "both",
            "previous",
            "next",
            "both",
            "none",
            "both",
        ]);
        expect(
            handles({
                hiddenControls: [true, false, false, true, false, false],
            }),
        ).toEqual(["none", "previous", "next", "none", "none", "previous"]);
        for (const held of [
            { draggable: false },
            { fixed: true },
            { fixLocation: true },
            { movable: false },
        ]) {
            expect(handles(held)).toEqual(Array(6).fill("none"));
        }
        // None for a function's curve, whose directions the JavaScript core
        // sends as an empty list.
        expect(describeCurve(jsProps).handles).toBe(undefined);
        expect(
            describeCurve({ ...jsProps, vectorControlDirections: [] }).handles,
        ).toBe(undefined);
    });

    it("describes the cells core's sampled polyline as a curve, with its graph's bounds", () => {
        const polyline: HeadlessFlatDastElement = {
            type: "element",
            name: "polyline",
            attributes: {},
            children: [],
            data: { id: 2, props: cellsProps },
        };
        const graph: HeadlessFlatDastElement = {
            type: "element",
            name: "graph",
            attributes: {},
            children: [{ id: 2 }],
            data: { id: 1, props: { xMin: 0, xMax: 5 } },
        };
        expect(describeDrawn(polyline, undefined, graph)).toMatchObject({
            kind: "curve",
            extent: [null, 2],
        });
    });
});

describe("adaptedInGraphs", () => {
    function element(
        id: number,
        name: string,
        children: number[] = [],
        data: Record<string, unknown> = {},
    ): HeadlessFlatDastElement {
        return {
            type: "element",
            name,
            attributes: {},
            children: children.map((c) => ({ id: c })),
            data: { id, props: {}, ...data },
        } as HeadlessFlatDastElement;
    }
    // ids: 0 a graph drawing 1, a curve adapted from 10, and 5, a point; 3
    // a second graph drawing 4, a curve adapted from 11, and 6, a hidden
    // curve adapted from 12; 7 a section (not a graph) holding 8, a curve
    // adapted from 13; 9 a curve adapted from 10 again, in graph 3.
    const flatDast: HeadlessFlatDast = {
        type: "root",
        children: [{ id: 0 }, { id: 3 }, { id: 7 }],
        elements: [
            element(0, "graph", [1, 5]),
            element(1, "curve", [], { adapted_from: 10 }),
            element(2, "curve", [], { adapted_from: 14 }),
            element(3, "graph", [4, 6, 9]),
            element(4, "curve", [], { adapted_from: 11 }),
            element(5, "point"),
            element(6, "curve", [], {
                adapted_from: 12,
                props: { hidden: true },
            }),
            element(7, "section", [8]),
            element(8, "curve", [], { adapted_from: 13 }),
            element(9, "curve", [], { adapted_from: 10 }),
        ],
    };
    const ids = (componentIdx: number) =>
        adaptedInGraphs(flatDast, componentIdx).map(({ element, graph }) => [
            element.data.id,
            graph.data.id,
        ]);

    it("finds the element drawn in a graph for the component it was adapted from, with its graph", () => {
        expect(ids(11)).toEqual([[4, 3]]);
        // Each one, in document order, when several are.
        expect(ids(10)).toEqual([
            [1, 0],
            [9, 3],
        ]);
    });

    it("finds none for a component nothing drawn was adapted from, a hidden one, one outside a graph or one not drawn at all", () => {
        expect(ids(5)).toEqual([]);
        expect(ids(12)).toEqual([]);
        expect(ids(13)).toEqual([]);
        expect(ids(14)).toEqual([]);
    });

    it("finds a component's own element with the graph it is in", () => {
        expect(placeInGraph(flatDast, 4)?.graph.data.id).toBe(3);
        expect(placeInGraph(flatDast, 99)).toBe(null);
    });
});
