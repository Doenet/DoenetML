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
        // Between reversed bounds, the same multiples.
        const reversed = describeOf(
            `<grid spacings="((-4,2,4),(-10,2,10))" />`,
            "",
            "(5,-10,-5,10)",
        );
        expect(reversed).toMatchObject({ grid: [2, 2], xRange: [5, -5] });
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

    it("has a shape's line and its fill, its pattern as an author writes it", () => {
        const shape = (attributes: string, name = "polygon") =>
            describeOf(
                `<${name} at="s" stroke="blue" stroke-opacity="0.6" ${attributes} />`,
            ).draws[0];
        expect(
            shape(
                `closed="yes" fill-pattern="dot" fill="green" fill-opacity="0.8"`,
            ),
        ).toEqual({
            kind: "polygon",
            color: "blue",
            opacity: 0.6,
            fillColor: "green",
            fillOpacity: 0.8,
            fillStyle: "dots",
        });
        expect(shape(`fill="green"`, "circle").fillStyle).toBe("solid");
        expect(shape(`closed="no"`)).toMatchObject({
            kind: "polyline",
            fillColor: null,
            fillOpacity: null,
            fillStyle: null,
        });
        expect(shape("", "graph").kind).toBe("curve");
        // The converter gives a line a fill, which nothing shows.
        expect(shape(`fill="blue" fill-opacity="0.3"`, "line")).toMatchObject({
            kind: "line",
            fillColor: null,
            fillOpacity: null,
            fillStyle: null,
        });
        expect(shape("", "parametric-curve").kind).toBe("curve");
    });

    it("has an object drawn in pieces once, and refuses what isn't described", () => {
        const curve = (handle: string) =>
            `<graph at="${handle}" stroke="blue" />`;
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
                `<group at="g">${curve("c")}<graph at="d" stroke="red" /></group>`,
            ),
        ).toThrow(/pieces that aren't alike/);
        expect(() => describeOf(`<group at="g"></group>`)).toThrow(/a group/);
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
        expect(() => describeOf(`<vector at="v" />`)).toThrow(
            /<vector>, which isn't described yet/,
        );
        expect(() => describeOf(`<line at="v" infinite="no" />`)).toThrow(
            /isn't described yet/,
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
                draws: [{ kind: "text", at: [1, 2], side: null }],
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
                draws: [{ at: 3, colour: "red" }],
                spoken: { about: "P", parts: [{ said: "a" }, 1] },
            }),
        ).toEqual([
            'unknown field "xmin"',
            'unknown field "toString"',
            "grid is not what it is written as",
            "xRange is not what it is written as",
            "draws[1]: at is not what it is written as",
            'draws[1]: unknown field "colour"',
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
