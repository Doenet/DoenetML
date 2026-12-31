/**
 * The self-tests of what a graph drawn by PreFigure is described as
 * (`./prefigureGraphs.ts`): read from the diagrams the converter makes for
 * each core, and compared to a check.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessFlatDast } from "@doenet/utils";
import {
    describePrefigureDiagram,
    isPrefigureCheck,
    prefigureDifferences,
    prefigureFailures,
    prefigureFieldsProblems,
} from "./prefigureGraphs";

/** The diagram of a graph from -10 to 10, holding `drawing`. */
const diagram = (drawing: string, spoken = "", bbox = "(-10,-10,10,10)") =>
    `<diagram dimensions="(425,425)"><coordinates bbox="${bbox}">${drawing}</coordinates><annotations>${spoken}</annotations></diagram>`;
const describeOf = (...args: Parameters<typeof diagram>) =>
    describePrefigureDiagram(diagram(...args));
const point = (handle: string, more = "", label = "") =>
    `<point at="${handle}" p="(1,2)" style="circle" size="5" stroke="#1F5DFF" fill="#1F5DFF" fill-opacity="0.7" stroke-opacity="0.7" thickness="4"${more}>${label}</point>`;

/** A flat DAST of one element. */
const dast = (name: string, props: Record<string, unknown>) =>
    ({
        type: "root",
        children: [{ id: 0, annotation: "original" }],
        elements: [
            { type: "element", name, children: [], data: { id: 0, props } },
        ],
    }) as unknown as HeadlessFlatDast;

describe("what a graph's diagram draws", () => {
    it("has its size, region, axes and their labels", () => {
        const d = describePrefigureDiagram(
            `<diagram dimensions="(850,425)"><coordinates bbox="(0,-1,5,1)"><axes axes="horizontal"><xlabel alignment="nw">x &amp; <m>y^2</m></xlabel></axes></coordinates><annotations></annotations></diagram>`,
        );
        expect(d).toEqual({
            kind: "prefigure",
            width: "850px",
            aspectRatio: 2,
            xRange: [0, 5],
            yRange: [-1, 1],
            xAxis: true,
            yAxis: false,
            xAxisPortion: "full",
            xLabel: "x & \\(y^2\\)",
            yLabel: "",
            grid: "none",
            draws: [],
            spoken: null,
        });
        const axes = (tag: string) => {
            const { xAxis, yAxis } = describeOf(tag);
            return [xAxis, yAxis];
        };
        expect(axes(`<axes axes="all" />`)).toEqual([true, true]);
        expect(axes(`<axes axes="vertical" />`)).toEqual([false, true]);
        expect(axes("")).toEqual([false, false]);
    });

    it("has how much of each axis is drawn", () => {
        const half = (axis: string, box: string, inside = "") =>
            `<coordinates bbox="${box}" destination="${box}"><axes axes="${axis}" decorations="no">${inside}</axes></coordinates>`;
        const number = (axis: string, at: number, text = `${at}`) =>
            `<tick-mark axis="${axis}" location="${at}"><m>\\text{${text}}</m></tick-mark>`;
        const right = half("horizontal", "(0,-10,10,10)", "<xlabel>a</xlabel>");
        const down = half("vertical", "(-10,-10,10,0)");
        expect(
            describeOf(
                right +
                    number("horizontal", 5) +
                    down +
                    number("vertical", -5) +
                    `<point p="(1,2)" style="circle" size="5" fill="red" stroke="red"/>`,
            ),
        ).toMatchObject({
            xAxis: true,
            xAxisPortion: "positiveOnly",
            xLabel: "a",
            yAxis: true,
            yAxisPortion: "negativeOnly",
            yLabel: "",
            draws: [{ kind: "point" }],
        });
        expect(describeOf(half("vertical", "(-10,-10,10,10)"))).toMatchObject({
            xAxis: false,
            yAxisPortion: "full",
        });
        const refused = (xml: string) =>
            expect(() => describeOf(xml)).toThrow(/axis/);
        refused(half("horizontal", "(1,-10,10,10)"));
        refused(right + right);
        refused(right + number("horizontal", -5));
        refused(right + number("horizontal", 5, "6"));
        refused(right + number("vertical", 5));
        refused(right + number("horizontal", 5) + number("horizontal", 5));
        refused(right + number("horizontal", 15));
    });

    it("has a grid's spacings, and none for one with no line in the graph", () => {
        const grid = (spacings: string, bbox = "(-10,-10,10,10)") =>
            describeOf(`<grid spacings="${spacings}" />`, "", bbox).grid;
        expect(describeOf("<grid />").grid).toBe("medium");
        expect(grid("((-10,2,10),(-10,0.5,10))")).toEqual([2, 0.5]);
        // The last multiple may be rounded.
        expect(
            grid(
                "((0,0.7853981633974483,1.5707963267949),(-0.5,0.5,1.5))",
                "(-0.5,-0.5,2,1.5)",
            ),
        ).toEqual([0.7853981633974483, 0.5]);
        expect(grid("((7,7,7),(-10,1,10))", "(1,-10,6,10)")).toEqual([null, 1]);
        // The start of a range may be a rounding error past a multiple.
        expect(
            grid("((0.3,0.1,0.6),(0,1,1))", "(0.30000000000000004,0,0.6,1)"),
        ).toEqual([0.1, 1]);
        // PreFigure draws no lines across a reversed axis, but in coordinates
        // that turn that axis over.
        const lines = `<grid spacings="((-4,2,8),(-10,2,10))" />`;
        const reversed = "(5,-10,-8,10)";
        expect(grid("((-8,2,4),(-10,2,10))", reversed)).toEqual([null, 2]);
        expect(() => describeOf("<grid />", "", reversed)).toThrow(/reversed/);
        const turnedOver = (xml: string, bbox = "(-5,-10,8,10)") =>
            describeOf(
                `<coordinates bbox="${bbox}">${xml}</coordinates>`,
                "",
                reversed,
            );
        expect(turnedOver(lines)).toMatchObject({
            grid: [2, 2],
            xRange: [5, -8],
        });
        expect(turnedOver("<grid />").grid).toBe("medium");
        expect(() => turnedOver(lines, "(-5,-9,8,10)")).toThrow(/coordinates/);
    });

    it.each([
        ["missing its last line", "((-10,2,8),(-10,1,10))", "(-10,-10,10,10)"],
        ["counted from the edge", "((-9,2,9),(-10,1,10))", "(-9,-10,9,10)"],
        ["with a line at no multiple", "((3,7,3),(0,1,6))", "(1,0,6,6)"],
        ["with no spacing", "((0,0,0),(0,1,6))", "(1,0,6,6)"],
    ])("refuses a grid %s", (_, spacings, bbox) => {
        expect(() =>
            describeOf(`<grid spacings="${spacings}" />`, "", bbox),
        ).toThrow(/grid/);
    });

    it("refuses a drawing of no size", () => {
        expect(() =>
            describePrefigureDiagram(
                diagram("").replace("(425,425)", "(425,0)"),
            ),
        ).toThrow(/425 by 0/);
    });

    it("refuses a grid or axes drawn over something", () => {
        expect(() => describeOf(`${point("p")}<grid />`)).toThrow(/over/);
        expect(() => describeOf(`<axes axes="all" /><grid />`)).toThrow(/over/);
        expect(() => describeOf(`${point("p")}<axes axes="all" />`)).toThrow(
            /over/,
        );
        expect(describeOf(`<grid /><axes axes="all" />`).grid).toBe("medium");
    });

    it("has a point's marker, and its label and the side it is on", () => {
        const [plain, labeled, open, cross, box] = describeOf(
            [
                point("a"),
                point(
                    "b",
                    ` color="currentColor" alignment="nw"`,
                    "A <m>x</m>",
                ),
                `<point at="c" p="(1,2)" style="circle" size="5" stroke="red" />`,
                `<point at="d" p="(1,2)" style="cross" fill="red" stroke="red" />`,
                `<point at="e" p="(1,2)" style="box" fill="red" stroke="red" />`,
            ].join(""),
        ).draws;
        expect(plain).toEqual({
            kind: "point",
            at: [1, 2],
            marker: "circle",
            size: 5,
            filled: true,
            color: "#1F5DFF",
            opacity: 0.7,
            label: "",
            side: null,
        });
        expect(labeled).toMatchObject({
            labelColor: "black",
            label: "A \\(x\\)",
            side: "upperleft",
        });
        expect(open.filled).toBe(false);
        expect(cross).toMatchObject({ marker: "cross", filled: false });
        expect(box.marker).toBe("square");
        expect(
            describeOf(
                `<point at="p" p="(1,2)" style="plus" fill="red" stroke="red" />`,
            ).draws[0],
        ).toMatchObject({ marker: "plus", filled: false });
    });

    it("has a text's place, side and color, the page's color as black", () => {
        const text = (alignment: string, color: string) =>
            describeOf(
                `<label at="t" anchor="(3,4)" alignment="${alignment}" color="${color}">hi</label>`,
            ).draws[0];
        expect(text("c", "currentColor")).toEqual({
            kind: "text",
            at: [3, 4],
            text: "hi",
            side: "center",
            color: "black",
        });
        const sides = {
            n: "top",
            s: "bottom",
            e: "right",
            w: "left",
            ne: "upperright",
            nw: "upperleft",
            se: "lowerright",
            sw: "lowerleft",
            north: "top",
        };
        for (const [alignment, side] of Object.entries(sides)) {
            expect(text(alignment, "red")).toMatchObject({
                side,
                color: "red",
            });
        }
        expect(() => text("x", "red")).toThrow(/aligned/);
    });

    const LINE = `stroke="blue" thickness="3" stroke-opacity="0.6"`;
    const STYLE = {
        color: "blue",
        opacity: 0.6,
        lineWidth: 3,
        lineStyle: "solid",
    };
    const NO_FILL = { fillColor: null, fillOpacity: null, fillStyle: null };
    const NO_LABEL = { label: "", side: null, labelNear: null };

    it("has a shape's place, its line and its fill, its pattern as an author writes it", () => {
        const shape = (name: string, attributes: string) =>
            describeOf(`<${name} at="s" ${LINE} ${attributes} />`).draws[0];
        expect(
            shape(
                "polygon",
                `points="((0,0),(2,0),(1,1))" closed="yes" fill-pattern="dot" fill="green" fill-opacity="0.8"`,
            ),
        ).toEqual({
            kind: "polygon",
            vertices: [
                [0, 0],
                [2, 0],
                [1, 1],
            ],
            ...STYLE,
            fillColor: "green",
            fillOpacity: 0.8,
            fillStyle: "dots",
        });
        expect(
            shape("polygon", `points="((0,0),(2,0))" closed="no" dash="9 9"`),
        ).toEqual({
            kind: "polyline",
            vertices: [
                [0, 0],
                [2, 0],
            ],
            ...STYLE,
            lineStyle: "dashed",
            ...NO_FILL,
        });
        expect(
            shape(
                "circle",
                `center="(1,2)" radius="3" fill="green" dash="4 4"`,
            ),
        ).toMatchObject({
            kind: "circle",
            center: [1, 2],
            radius: 3,
            fillStyle: "solid",
            lineStyle: "dotted",
        });
        expect(() =>
            shape("circle", `center="(1,2)" radius="3" dash="1 2"`),
        ).toThrow(/dashed "1 2"/);
        expect(() => shape("circle", `center="(1,2)" radius="nan"`)).toThrow(
            /nan/,
        );
    });

    it("has a line by two points of it, a segment by its ends, and no fill, which nothing shows", () => {
        const line = (attributes: string, label = "") =>
            describeOf(
                `<line at="s" ${LINE} fill="blue" fill-opacity="0.3" ${attributes}>${label}</line>`,
            ).draws[0];
        expect(line(`endpoints="((0,0),(1,1))" infinite="yes"`)).toEqual({
            kind: "line",
            through: [
                [0, 0],
                [1, 1],
            ],
            ...STYLE,
            ...NO_FILL,
            ...NO_LABEL,
        });
        const segment = `endpoints="((0,0),(1,1))" infinite="no"`;
        expect(line(segment)).toMatchObject({
            kind: "lineSegment",
            ends: [
                [0, 0],
                [1, 1],
            ],
        });
        const near = (more: string, ends = "((0,0),(1,1))") => {
            const { label, side, labelNear } = line(
                `endpoints="${ends}" infinite="no" ${more}`,
                "A",
            );
            return [label, side, labelNear];
        };
        expect(near(`alignment="n"`)).toEqual(["A", "top", "middle"]);
        expect(near(`alignment="s" label-location="0.1"`)).toEqual([
            "A",
            "bottom",
            "left",
        ]);
        expect(near(`alignment="n" label-location="0.9"`)[2]).toBe("right");
        // Nearer an end than a third of the way, or so.
        const parts = ["0.3", "0.4", "0.6", "0.7"].map(
            (along) => near(`alignment="n" label-location="${along}"`)[2],
        );
        expect(parts).toEqual(["left", "middle", "middle", "right"]);
        const up = "((1,-2),(1,2))";
        expect(near(`alignment="n" label-location="0.1"`, up)[2]).toBe(
            "bottom",
        );
        expect(near(`alignment="n" label-location="0.9"`, up)[2]).toBe("top");
        // Of one that runs out of the graph, the part in view.
        const long = "((-30,1),(6,1))";
        expect(near(`alignment="n" label-location="0.7778"`, long)[2]).toBe(
            "middle",
        );
        expect(near(`alignment="n" label-location="0.6"`, long)[2]).toBe(
            "left",
        );
        // One that falls, in view from x = 0 on.
        expect(
            near(`alignment="n" label-location="0.52"`, "((-10,20),(10,0))")[2],
        ).toBe("left");
        // Of a line, it is of the part in the graph whichever points it is by.
        const infinite = line(
            `endpoints="((8,0),(9,0))" infinite="yes" alignment="n" label-location="0.1" color="currentColor"`,
            "A",
        );
        expect(infinite).toMatchObject({
            labelNear: "left",
            labelColor: "black",
        });
        for (const away of [long, "((0,20),(6,20))", "((0,20),(6,21))"]) {
            expect(near(`alignment="n"`, away)[2]).toBe("outside");
        }
        expect(
            near(`alignment="n" label-location="0"`, "((10,3),(12,3))")[2],
        ).toBe("middle");
        // Whichever way it leans, it is above the line or below it.
        expect(near(`alignment="nw"`)[1]).toBe("top");
        expect(near(`alignment="se"`)[1]).toBe("bottom");
        expect(() => near(`alignment="e"`)).toThrow(/aligned "e"/);
        // One written from right to left would be upside down.
        expect(() => near(`alignment="n"`, "((1,1),(0,0))")).toThrow(
            /upside down/,
        );
        expect(() => near(`alignment="n"`, "((1,1),(1,0))")).toThrow(
            /upside down/,
        );
        const reversed = `<line at="s" ${LINE} endpoints="((0,0),(1,0))" infinite="no" alignment="n">A</line>`;
        expect(() => describeOf(reversed, "", "(10,-10,-10,10)")).toThrow(
            /upside down/,
        );
        expect(near(`alignment="n" label-location="1.2"`)[2]).toBe("outside");
    });

    it("has a vector's and an angle's ends and sides, each with the label drawn beside it", () => {
        const vector = `<vector at="v" tail="(3,3)" v="(-3,-3)" ${LINE} fill="blue" />`;
        const arc = `<arc at="a" points="((1,0),(0,0),(0,-1))" radius="1" sector="yes" ${LINE} fill="blue" fill-opacity="0.3" />`;
        const beside = (more: string, label: string) =>
            `<label ${more} color="currentColor">${label}</label>`;
        const { draws } = describeOf(
            [
                vector,
                beside(`p="(2.85,2.85)" alignment="north"`, "V"),
                arc,
                beside(`anchor="(0.8,0.8)"`, "<m>x</m>"),
                arc.replace(`"a"`, `"b"`),
                `<group at="w" />`,
                beside(`p="(2,0)" alignment="north"`, "w"),
            ].join(""),
        );
        expect(draws[0]).toEqual({
            kind: "vector",
            tail: [3, 3],
            head: [0, 0],
            ...STYLE,
            ...NO_FILL,
            label: "V",
            labelColor: "black",
            side: "top",
            labelNear: "right",
        });
        expect(describeOf(vector).draws[0]).toMatchObject(NO_LABEL);
        expect(draws[1]).toEqual({
            kind: "angle",
            vertex: [0, 0],
            arc: [0, 270],
            radius: 1,
            ...STYLE,
            fillColor: "blue",
            fillOpacity: 0.3,
            fillStyle: "solid",
            label: "\\(x\\)",
            labelColor: "black",
        });
        expect(draws[2].label).toBe("");
        // The label of a vector that draws nothing is all there is of it.
        expect(draws[3]).toMatchObject({ kind: "text", at: [2, 0], text: "w" });
        expect(draws).toHaveLength(4);
        const nearOf = (tail: string, v: string, p: string) =>
            describeOf(
                `<vector at="v" tail="${tail}" v="${v}" ${LINE} />${beside(`p="${p}" alignment="north"`, "V")}`,
            ).draws[0].labelNear;
        expect(nearOf("(0,0)", "(40,0)", "(20,0)")).toBe("outside");
        expect(nearOf("(0,0)", "(40,0)", "(5,0)")).toBe("middle");
        expect(nearOf("(1,1)", "(0,0)", "(1,1)")).toBe("middle");
        expect(nearOf("(20,0)", "(5,0)", "(22,0)")).toBe("outside");
        expect(nearOf("(1,6)", "(0,-12)", "(1,5)")).toBe("top");
        expect(
            describeOf(vector + beside(`p="(1,1)" alignment="south"`, "V"))
                .draws[0].side,
        ).toBe("bottom");
        // A label with a name of its own, or a second one, is a text.
        for (const [first, second] of [
            [`at="t" anchor="(1,1)"`, ""],
            [`p="(1,1)" alignment="n"`, `anchor="(2,2)"`],
        ]) {
            expect(
                describeOf(
                    vector +
                        beside(first, "V") +
                        (second && beside(second, "W")),
                ).draws.map(({ kind }) => kind),
            ).toEqual(["vector", "text"]);
        }
        expect(
            describeOf(point("p") + beside(`anchor="(1,1)"`, "V")).draws[0]
                .label,
        ).toBe("");
        expect(() => describeOf(arc.replace("yes", "no"))).toThrow(/rim/);
    });

    it("has where a curve goes, in one piece or several, and what a region covers", () => {
        const curve = (handle: string, f: string, domain: string) =>
            `<graph at="${handle}" function="${handle}_f(x)=${f}" domain="${domain}" ${LINE} />`;
        const passes = (drawing: string, passesThrough: unknown[]) =>
            prefigureDifferences(
                { draws: [{ passesThrough }] },
                describeOf(drawing),
            );
        expect(
            describeOf(curve("c", "x^2", "(-12,12)")).draws[0],
        ).toMatchObject({ kind: "curve", ...STYLE, ...NO_FILL });
        expect(
            passes(curve("c", "x^2", "(-12,12)"), [
                [3, 9],
                [10, 100],
                [11, null],
            ]),
        ).toEqual([]);
        expect(passes(curve("c", "x^2", "(-1,12)"), [[-2, 4]])).toEqual([
            "draws[1].passesThrough: it isn't drawn at x = -2, expected 4",
        ]);
        const pieces = `<group at="c">${curve("c_0", "x", "(-1,1)")}${curve("c_1", "9", "(1,1)")}${curve("c_2", "x^2", "(2,3)")}</group>`;
        expect(
            passes(pieces, [
                [1, 1],
                [1.5, null],
                [3, 9],
            ]),
        ).toEqual([]);
        expect(
            passes(curve("c", "x^2", "(-inf,inf)"), [
                [-10, 100],
                [11, null],
            ]),
        ).toEqual([]);
        // PreFigure draws no curve up a reversed axis.
        expect(
            prefigureDifferences(
                { draws: [{ passesThrough: [[1, null]] }] },
                describeOf(curve("c", "x^2", "(-1,1)"), "", "(-10,10,10,-10)"),
            ),
        ).toEqual([]);
        // In coordinates that turn it over, it draws a curve's negative.
        expect(
            prefigureDifferences(
                { draws: [{ passesThrough: [[1, 1]] }] },
                describeOf(
                    `<coordinates bbox="(-10,-10,10,10)">${curve("c", "-(x^2)", "(-1,1)")}</coordinates>`,
                    "",
                    "(-10,10,10,-10)",
                ),
            ),
        ).toEqual([]);
        const inGraph = (bbox: string, f: string, passesThrough: unknown[]) =>
            prefigureDifferences(
                { draws: [{ passesThrough }] },
                describeOf(curve("c", f, "(-12,12)"), "", bbox),
            );
        expect(
            inGraph("(10,-10,-10,10)", "x", [
                [3, 3],
                [11, null],
            ]),
        ).toEqual([]);
        // One with no value for a while is drawn where it has one, but one
        // that starts at a complex number isn't drawn at all.
        const box = "(-10,-10,10,10)";
        expect(
            inGraph(box, "sqrt(x)", [
                [-1, null],
                [4, 2],
            ]),
        ).toEqual([]);
        expect(
            inGraph(box, "1/x", [
                [0, null],
                [2, 0.5],
            ]),
        ).toEqual([]);
        expect(
            inGraph(box, "x^(1/3)", [
                [-8, null],
                [8, null],
            ]),
        ).toEqual([]);
        expect(
            inGraph(box, "(x^2-9)^(1/3)", [
                [-6, 3],
                [0, null],
                [6, null],
            ]),
        ).toEqual([]);
        expect(
            inGraph(box, "sin(1/x)", [
                [-8, Math.sin(-1 / 8)],
                [8, Math.sin(1 / 8)],
            ]),
        ).toEqual([]);
        const path = `<parametric-curve at="c" function="r(t)=(3*t,t^2)" domain="(-2,3)" ${LINE} />`;
        expect(
            passes(path, [
                [-6, 4],
                [9, 9],
                [10, null],
            ]),
        ).toEqual([]);
        expect(passes(path, [[0, 1]])).toHaveLength(1);
        const piece = (handle: string, r: string, domain: string) =>
            `<parametric-curve at="${handle}" function="${handle}(t)=${r}" domain="${domain}" ${LINE} />`;
        const gap = `<group at="c">${piece("a", "(t,0)", "(0,1)")}${piece("b", "(t,0)", "(2,3)")}</group>`;
        expect(
            passes(gap, [
                [0.5, 0],
                [1.5, null],
                [2.5, 0],
            ]),
        ).toEqual([]);
        // PreFigure stops at a place where one has no value, or one just past
        // its end, where adding up its steps leads.
        for (const r of ["(sqrt(t),t)", "(t^(1/3),t)"]) {
            expect(() => describeOf(piece("a", r, "(-1,1)"))).toThrow(
                /nothing from a curve on/,
            );
        }
        expect(() =>
            describeOf(piece("a", "(sqrt(1-t^2),t)", "(-1,1)")),
        ).toThrow(/nothing from a curve on/);

        const region = `<definition>f1(x)=x^2</definition><definition>f2(x)=x + 1</definition><area-between-curves at="r" function1="f1" function2="f2" domain="(-1,2)" ${LINE} fill="pink" fill-opacity="0.3" />`;
        const { draws } = describeOf(region);
        expect(draws).toHaveLength(1);
        expect(draws[0]).toMatchObject({
            kind: "regionBetweenCurves",
            fillColor: "pink",
        });
        expect(
            prefigureDifferences(
                {
                    draws: [
                        {
                            covers: [
                                [0, 0, 1],
                                [2, 3, 4],
                                [3, null, null],
                            ],
                        },
                    ],
                },
                describeOf(region),
            ),
        ).toEqual([]);
        expect(
            prefigureDifferences(
                { draws: [{ covers: [[0, 0, 2]] }] },
                describeOf(region),
            ),
        ).toEqual(["draws[1].covers at x = 0 is [0,1], expected [0,2]"]);
        // One with a value everywhere, a semicircle, has none just past its end.
        const round = region.replace("(-1,2)", "(-1,1)");
        for (const stopping of [
            region.replace("x^2", "ln(x)"),
            region.replace("x + 1", "ln(x)"),
            round.replace("x^2", "sqrt(1-x^2)"),
        ]) {
            expect(() => describeOf(stopping)).toThrow(
                /nothing from a region on/,
            );
        }
        expect(describeOf(round).draws).toHaveLength(1);
        // One with a complex number is only not drawn.
        expect(
            prefigureDifferences(
                {
                    draws: [
                        {
                            covers: [
                                [1, null, null],
                                [-2, null, null],
                            ],
                        },
                    ],
                },
                describeOf(region.replace("x^2", "x^(1/3)")),
            ),
        ).toEqual([]);
        expect(
            prefigureDifferences(
                { draws: [{ covers: [[-2, 1, 2]] }] },
                describeOf(region),
            ),
        ).toEqual(["draws[1].covers at x = -2 is [null,null], expected [1,2]"]);
        expect(() => describeOf(region.replace("f2(x)", "f3(x)"))).toThrow(
            /f2, which isn't defined/,
        );
        expect(() => describeOf(curve("c", "sign(x)", "(-1,1)"))).toThrow(
            /can't read/,
        );
    });

    it("has a field's marks as they are seen: slopes, and arrows in pixels", () => {
        const field = (
            kind: string,
            f: string,
            more = "",
            spacings = "((-10.0,1.0,10.5),(-9.0,3.0,10.5))",
        ) =>
            `<definition>h(x,y)=${f}</definition><definition>f(x,y)=h(0*x+round(x),y)</definition><${kind}-field at="v" function="f" spacings="${spacings}" ${more} stroke="red" thickness="3" />`;
        const marks = (xml: string, want: unknown[], bbox?: string) =>
            prefigureDifferences(
                { draws: [{ marks: want }] },
                describeOf(xml, "", bbox),
            );
        const slopes = field("slope", "x*y");
        expect(describeOf(slopes).draws).toMatchObject([
            { kind: "slopeField", color: "red", lineWidth: 3, opacity: 1 },
        ]);
        expect(
            marks(slopes, [
                [2, -9, -18],
                [10, 9, 90],
                // Not a line it draws, or out of its lattice.
                [2, 1, null],
                [2.5, 0, null],
                [2, 12, null],
            ]),
        ).toEqual([]);
        expect(marks(slopes, [[2, 3, 5]])).toEqual([
            "draws[1].marks: at (2, 3) it draws 6, expected 5",
        ]);
        expect(
            marks(field("slope", "y/x"), [
                [0, 0, null],
                [0, 3, "upright"],
                [0, -3, "upright"],
            ]),
        ).toEqual([]);
        expect(
            marks(field("slope", "y/x"), [
                [0, 3, null],
                [0, 3, 3],
                [0, 0, "upright"],
                [1, 3, "upright"],
            ]),
        ).toEqual([
            "draws[1].marks: at (0, 3) it draws an upright mark, expected none",
            "draws[1].marks: at (0, 3) it draws an upright mark, expected 3",
            "draws[1].marks: at (0, 0) it draws none, expected an upright mark",
            "draws[1].marks: at (1, 3) it draws 3, expected an upright mark",
        ]);
        // A function that divides by 0 is an upright mark too, but an error in
        // a vector field, which PreFigure stops at.
        expect(marks(field("slope", "csc(x)"), [[0, 3, "upright"]])).toEqual(
            [],
        );
        expect(() =>
            describeOf(field("vector", "(1,cot(x))", 'scale="1"')),
        ).toThrow(/nothing from a field on: no value at \[0,-9\]/);
        expect(() => describeOf(field("slope", "floor(1/x)"))).toThrow(
            /nothing from a field on: no value at \[0,-9\]/,
        );

        const arrows = field("vector", "(x,2*y)", 'scale="0.5"');
        expect(
            marks(arrows, [
                [4, 3, [42.5, 63.75]],
                [-4, 0, [-42.5, 0]],
                [0, 0, null],
            ]),
        ).toEqual([]);
        // Twice as many pixels to a unit up, and a reversed axis.
        expect(marks(arrows, [[4, 3, [42.5, 127.5]]], "(-10,-5,10,5)")).toEqual(
            [],
        );
        expect(
            marks(arrows, [[4, 3, [-42.5, 63.75]]], "(10,-10,-10,10)"),
        ).toEqual([]);
        // PreFigure leaves out one under 2 pixels, or shorter than 1e-10.
        expect(
            marks(field("vector", "(x,0)", 'scale="0.05"'), [
                [1, 0, null],
                [2, 0, [2.125, 0]],
            ]),
        ).toEqual([]);
        expect(
            marks(field("vector", "(2e-11*x,0)", 'scale="1e11"'), [
                [1, 0, null],
                [10, 0, [425, 0]],
            ]),
        ).toEqual([]);
        // It stops at a field with no other arrows, or none but ones whose
        // squares are too large.
        for (const f of ["(1e-12,0)", "(0*x,0)", "(0*x/0,1)", "(1e200,0)"]) {
            expect(() => describeOf(field("vector", f, 'scale="1"'))).toThrow(
                /nothing from a field on: it has no vector/,
            );
        }
        expect(
            marks(field("vector", "(3*y,4*y)", 'exponent="0" scale="1"'), [
                [1, 3, [12.75, 17]],
                [1, -9, [-12.75, -17]],
                [1, 0, null],
            ]),
        ).toEqual([]);
        expect(
            marks(field("vector", "(1/x,0)", 'scale="1"'), [[0, 3, null]]),
        ).toEqual([]);

        // It adds up its steps, which come to more than 2 here, where the
        // function has no value, unless the function rounds them back.
        const tenths = (f: string) =>
            `<definition>f(x,y)=${f}</definition><slope-field at="v" function="f" spacings="((0.0,0.1,2.05),(0.0,1.0,1.5))" stroke="red" thickness="3" />`;
        expect(() => describeOf(tenths("sqrt(2-x)"))).toThrow(
            /no value at \[2.0000000000000004,0\]/,
        );
        expect(marks(tenths("sqrt(2-round(x/0.1)*0.1)"), [[1, 0, 1]])).toEqual(
            [],
        );
        expect(() =>
            describeOf(field("slope", "1", "", "((1e17,1,1e17),(1,1,2))")),
        ).toThrow(/marks from 100000000000000000 by 1/);

        // PreFigure stops at a point where the function raises an error.
        expect(() => describeOf(field("slope", "sqrt(y)"))).toThrow(
            /nothing from a field on: no value at \[-10,-9\]/,
        );
        expect(() => describeOf(field("vector", "(1,ln(x))"))).toThrow(
            /nothing from a field on/,
        );
        expect(() =>
            describeOf(field("vector", "(1,2)", 'exponent="2" scale="1"')),
        ).toThrow(/a power/);
        expect(() =>
            describeOf(field("slope", "1", "", "((1,0,2),(1,1,2))")),
        ).toThrow(/marks at \[1,0,2\]/);
        expect(() =>
            describeOf(
                `<slope-field at="v" function="g" spacings="((1,1,2),(1,1,2))" />`,
            ),
        ).toThrow(/not defined/);
    });

    it("has an object drawn in pieces once, and refuses what isn't described", () => {
        const curve = (handle: string, more = LINE) =>
            `<graph at="${handle}" function="f(x)=x" domain="(0,1)" ${more} />`;
        const { draws, spoken } = describeOf(
            `<group at="c">${curve("c_0")}${curve("c_1")}</group>${point("p")}`,
            `<annotation ref="p" text="P"></annotation>`,
        );
        expect(draws.map(({ kind }) => kind)).toEqual(["curve", "point"]);
        expect(spoken?.about).toBe(2);
        expect(() =>
            describeOf(`<group at="g">${curve("c")}${point("p")}</group>`),
        ).toThrow(/pieces that aren't alike/);
        expect(() =>
            describeOf(
                `<group at="g">${curve("c")}${curve("d", `stroke="red"`)}</group>`,
            ),
        ).toThrow(/pieces that aren't alike/);
        expect(() => describeOf(`<group at="g">${point("p")}</group>`)).toThrow(
            /a group of <point>s/,
        );
        // An empty one draws nothing, and an annotation of it is about nothing.
        const empty = describeOf(
            `<group at="g" />${point("p")}`,
            `<annotation ref="g" text="G"></annotation>`,
        );
        expect(empty.draws).toHaveLength(1);
        expect(empty.spoken?.about).toBeNull();
        expect(() =>
            describeOf(
                `<point at="p" p="(1,2)" style="circle" fill="red" stroke="blue" />`,
            ),
        ).toThrow(/inside/);
        expect(() =>
            describeOf(
                `<point at="p" p="(1,2)" style="circle" fill="red" stroke="red" fill-opacity="0.1" stroke-opacity="0.7" />`,
            ),
        ).toThrow(/inside/);
        expect(() => describeOf(`<riemann-sum at="v" />`)).toThrow(
            /<riemann-sum>, which isn't described yet/,
        );
        expect(() => describeOf(point("p") + point("p"))).toThrow(
            /two objects called p/,
        );
        expect(() =>
            describeOf(`<point at="p" p="(nan,2)" style="circle" />`),
        ).toThrow(/nan/);
    });

    it("says the first annotation and its parts, each about an object, the graph or nothing", () => {
        const spoken = (annotations: string) =>
            describeOf(point("a") + point("b"), annotations).spoken;
        expect(
            spoken(
                `<annotation ref="figure" text="all" circular="yes"><annotation ref="b" text="B" speech="more" sonify="yes"></annotation><annotation ref="annotation_1" text="group"><annotation ref="a" text="A"></annotation></annotation></annotation><annotation ref="a" text="second"></annotation>`,
            ),
        ).toEqual({
            about: "graph",
            text: "all",
            speech: null,
            sonify: false,
            circular: true,
            parts: [
                {
                    about: 2,
                    text: "B",
                    speech: "more",
                    sonify: true,
                    circular: false,
                    parts: [],
                },
                {
                    about: null,
                    text: "group",
                    speech: null,
                    sonify: false,
                    circular: false,
                    parts: [
                        {
                            about: 1,
                            text: "A",
                            speech: null,
                            sonify: false,
                            circular: false,
                            parts: [],
                        },
                    ],
                },
            ],
        });
        expect(() =>
            spoken(`<annotation ref="gone" text="x"></annotation>`),
        ).toThrow(/gone, which isn't drawn/);
    });
});

describe("a graph drawn by PreFigure", () => {
    const want = { kind: "prefigure", draws: [{ kind: "point" }] };

    it("is read from the diagram the JavaScript core sends", () => {
        const failures = (props: Record<string, unknown>, name = "graph") =>
            prefigureFailures(dast(name, props), 0, want);
        const drawn = { renderer: "prefigure" };
        expect(
            failures({ ...drawn, prefigureXML: diagram(point("p")) }),
        ).toEqual([]);
        expect(failures({ renderer: "doenet", prefigureXML: null })).toEqual([
            "it is not drawn by PreFigure",
        ]);
        expect(failures({ ...drawn, prefigureXML: null })).toEqual([
            "PreFigure draws nothing for it",
        ]);
        expect(
            failures({
                ...drawn,
                prefigureXML: diagram(point("p") + point("p")),
            }),
        ).toEqual(["its drawing can't be read: two objects called p"]);
        expect(failures({}, "p")).toEqual([
            "it is drawn as a <p>, expected a graph",
        ]);
        expect(failures({ ...drawn, hidden: true })).toEqual([
            "it is not drawn (it is hidden, or inside something hidden)",
        ]);
    });
});

describe("a check of a graph drawn by PreFigure", () => {
    const got = describeOf(
        `<grid spacings="((-10,2,10),(-10,2,10))" /><axes axes="all" />${point("p", ` alignment="e"`, "<m>a &amp; = \\alpha b</m>")}`,
        `<annotation ref="p" text="P"><annotation ref="figure" text="part"></annotation></annotation>`,
    );
    const differences = (want: Record<string, unknown>) =>
        prefigureDifferences(want, got);

    it("compares the fields it names, colors in any case and math spaces aside", () => {
        expect(
            differences({
                kind: "prefigure",
                xRange: [-10, 10],
                grid: [2, 2],
                draws: [
                    {
                        kind: "point",
                        color: "#1f5dff",
                        label: "\\(a &= \\alpha  b\\)",
                    },
                ],
                spoken: { about: 1, parts: [{ about: "graph" }] },
            }),
        ).toEqual([]);
        // The space that ends a command is its own.
        expect(
            differences({ draws: [{ label: "\\(a&=\\alphab\\)" }] }),
        ).toHaveLength(1);
        // Spaces that show are compared, in math too.
        const alike = (a: string, b: string) =>
            prefigureDifferences(
                { xLabel: `\\(${a}\\)` },
                { ...got, xLabel: `\\(${b}\\)` },
            ).length === 0;
        expect(alike("\\text{a b}", "\\text{ab}")).toBe(false);
        expect(alike("a\\ b", "a\\b")).toBe(false);
        expect(alike("a\\\\b c", "a\\\\bc")).toBe(true);
        expect(alike("\\alpha + 1", "\\alpha+1")).toBe(true);
        expect(alike("\\alpha  x", "\\alpha x")).toBe(true);
        // Outside math a space counts.
        expect(
            prefigureDifferences({ xLabel: "ab" }, { ...got, xLabel: "a b" }),
        ).toHaveLength(1);
    });

    it("takes any two points of a line, and a segment's ends in either order", () => {
        const drawn = (infinite: string) =>
            describeOf(
                `<line at="s" endpoints="((0,1),(2,3))" infinite="${infinite}" stroke="red" />`,
            );
        const through = (points: unknown) =>
            prefigureDifferences({ draws: [{ through: points }] }, drawn("yes"))
                .length;
        expect(
            prefigureDifferences(
                { draws: [{ through: [[5, 5]] }] },
                describeOf(
                    `<line at="s" endpoints="((0,1),(0,1))" infinite="yes" stroke="red" />`,
                ),
            ),
        ).toHaveLength(1);
        const ends = (points: unknown) =>
            prefigureDifferences({ draws: [{ ends: points }] }, drawn("no"))
                .length;
        expect([
            through([
                [-1, 0],
                [9, 10],
            ]),
            through([
                [0, 1],
                [2, 4],
            ]),
        ]).toEqual([0, 1]);
        expect([
            ends([
                [0, 1],
                [2, 3],
            ]),
            ends([
                [2, 3],
                [0, 1],
            ]),
            ends([
                [0, 1],
                [1, 2],
            ]),
        ]).toEqual([0, 0, 1]);
    });

    it("names what differs, and how many are drawn or said", () => {
        expect(
            differences({
                yAxis: false,
                grid: [2, 1],
                draws: [{ at: [1, 3], fillColor: null }],
                spoken: {
                    text: "Q",
                    parts: [{ text: "other", parts: [{}] }],
                },
            }),
        ).toEqual([
            "yAxis is true, expected false",
            "grid is [2,2], expected [2,1]",
            "draws[1].at is [1,2], expected [1,3]",
            "draws[1].fillColor is not sent, expected null",
            'spoken.text is "P", expected "Q"',
            'spoken.parts[1].text is "part", expected "other"',
            "spoken.parts[1].parts: 0 said ([]), expected 1",
        ]);
        expect(differences({ draws: [], spoken: null })).toEqual([
            "draws: 1 drawn (point), expected 0",
            'spoken is "P", expected null',
        ]);
        expect(
            prefigureDifferences(
                { spoken: { text: "P" } },
                { ...got, spoken: null },
            ),
        ).toEqual(['spoken is null, expected {"text":"P"}']);
    });

    it("is one that says kind: prefigure, of its fields, each in its form", () => {
        expect(isPrefigureCheck({ kind: "prefigure" })).toBe(true);
        expect(isPrefigureCheck({ kind: "graph" })).toBe(false);
        expect(isPrefigureCheck(null)).toBe(false);
        expect(
            prefigureFieldsProblems({
                kind: "prefigure",
                grid: [null, 2],
                draws: [
                    { kind: "text", at: [1, 2], side: null },
                    { passesThrough: [[1, null]], covers: [[1, 2, 3]] },
                    {
                        marks: [
                            [1, 2, 3],
                            [1, 2, [3, 4]],
                            [1, 2, null],
                        ],
                    },
                    {
                        ends: [
                            [1, 2],
                            [3, 4],
                        ],
                        arc: [0, 90],
                        labelNear: "left",
                    },
                ],
                spoken: { about: "graph", parts: [{ about: 1, text: "a" }] },
            }),
        ).toEqual([]);
        expect(prefigureFieldsProblems({ spoken: null })).toEqual([]);
        expect(
            prefigureFieldsProblems({
                xmin: 1,
                toString: 1,
                grid: "dense",
                xRange: [1],
                draws: [
                    { at: 3, colour: "red" },
                    { passesThrough: [[1]], covers: [[1, 2]], ends: [1, 2] },
                    { marks: [1, 2] },
                ],
                spoken: { about: "P", parts: [{ said: "a" }, 1] },
            }),
        ).toEqual([
            'unknown field "xmin"',
            'unknown field "toString"',
            "grid is not what it is written as",
            "xRange is not what it is written as",
            "draws[1]: at is not what it is written as",
            'draws[1]: unknown field "colour"',
            "draws[2]: passesThrough is not what it is written as",
            "draws[2]: covers is not what it is written as",
            "draws[2]: ends is not what it is written as",
            "draws[3]: marks is not what it is written as",
            "spoken: about is not what it is written as",
            'spoken.parts[1]: unknown field "said"',
            "spoken.parts[2] is not a mapping",
        ]);
        expect(prefigureFieldsProblems({ draws: 1, spoken: [] })).toEqual([
            "draws is not a list of mappings",
            "spoken is not a mapping",
        ]);
        expect(prefigureFieldsProblems({ spoken: { parts: 1 } })).toEqual([
            "spoken.parts is not a list",
        ]);
    });
});
