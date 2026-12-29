/**
 * The self-tests of what a chart is described as (`./charts.ts`): read from
 * the diagrams the converter makes for each core, and compared to a check.
 */
import { describe, expect, it } from "vitest";
import type { HeadlessFlatDast } from "@doenet/utils";
import {
    chartDifferences,
    chartFailures,
    chartFieldsProblems,
    describeChart,
    describeDiagram,
    isChartCheck,
    parseDiagram,
} from "./charts";

/** A diagram of `drawing`, with a box from (0,0) to (3,10). */
const diagram = (drawing: string, after = "", bbox = "(0,0,3,10)") =>
    `<diagram dimensions="(300,100)" margins="[1,1,1,1]"><coordinates bbox="${bbox}">${drawing}</coordinates>${after}<annotations><annotation ref="figure" text="S"></annotation></annotations></diagram>`;
const AXES = `<axes axes="all" decorations="no" vlabels="(0,5,10)" />`;
const bar = (corner: string, size: string, more = "") =>
    `<rectangle at="b${corner}" lower-left="${corner}" dimensions="${size}" cliptobbox="yes" stroke="#111" fill="#AAA"${more} />`;

/** A flat DAST of one element. */
const dast = (name: string, props: Record<string, unknown>) =>
    ({
        type: "root",
        children: [{ id: 0, annotation: "original" }],
        elements: [
            { type: "element", name, children: [], data: { id: 0, props } },
        ],
    }) as unknown as HeadlessFlatDast;

/** What the cells core sends for `<chart type="bar">`, two series of it. */
const CELLS = {
    chartType: "bar",
    categories: ["A", "B"],
    shortDescription: " two\n series ",
    decorative: false,
    values: [],
    width: { size: 425, isAbsolute: true },
    aspectRatio: 1.5,
    series: [
        {
            label: "first",
            labelHasLatex: false,
            values: [1, 2],
            selectedStyle: { fillColor: "red", lineColor: "blue" },
        },
        {
            label: "",
            labelHasLatex: false,
            values: [3, null],
            selectedStyle: { fillColor: "green", lineColor: "green" },
        },
    ],
};

describe("a diagram's XML", () => {
    it("is read as a tree, its entities as the characters they are", () => {
        expect(
            parseDiagram(`<a b="&lt;1&gt;" c="x > y"><m-n/>p &amp;amp; q</a>`),
        ).toEqual({
            name: "a",
            attributes: { b: "<1>", c: "x > y" },
            children: [
                { name: "m-n", attributes: {}, children: [] },
                "p &amp; q",
            ],
        });
    });

    it.each(["<a>", "<a></b>", "<a/><b/>", "a", "", "<a>1 < 2</a>"])(
        "that isn't one tree is an error: %s",
        (xml) => {
            expect(() => parseDiagram(xml)).toThrow();
        },
    );
});

describe("what a diagram draws", () => {
    it("has the numbers and the names along its axes, and their labels", () => {
        const d = describeDiagram(
            diagram(
                `<axes decorations="no" vlabels="(0,0.1,0.3)" hlabels="(2,2,6)"><xlabel alignment="nw">x &amp; <m>y^2</m></xlabel></axes><tick-mark axis="horizontal" location="1">A</tick-mark><tick-mark axis="horizontal" location="2">B</tick-mark>`,
                "",
                "(0,0,6,10)",
            ),
        );
        const yNumbers = (run: string) =>
            describeDiagram(
                diagram(`<axes decorations="no" vlabels="${run}" />`),
            ).yNumbers;
        // A rounded step still ends at the last number.
        expect(yNumbers("(1,0.333333333333,2)")).toEqual([
            1, 1.33333333333, 1.66666666667, 2,
        ]);
        // One past an end of the axis isn't drawn.
        expect(yNumbers("(0,5,10.000000000000002)")).toEqual([0, 5]);
        for (const run of ["(0,0.001,10)", "(5,1,0)", "(0,0,10)"]) {
            expect(() => yNumbers(run)).toThrow(/an axis numbered in/);
        }
        expect(d).toMatchObject({
            xRange: [0, 6],
            yRange: [0, 10],
            xLabel: "x & \\(y^2\\)",
            yLabel: "",
            xNumbers: [2, 4, 6],
            yNumbers: [0, 0.1, 0.2, 0.3],
            xNames: ["A", "B"],
        });
    });

    it("cuts a bar off at the edges, and leaves out one past them", () => {
        const d = describeDiagram(
            diagram(
                AXES +
                    bar("(0.5,-2)", "(1,5)") +
                    bar("(1.5,-3)", "(1,2)") +
                    bar("(2.5,8)", "(1,9)"),
            ),
        );
        expect(d.bars).toEqual([
            { x: [0.5, 1.5], y: [0, 3], color: "#AAA" },
            { x: [2.5, 3], y: [8, 10], color: "#AAA" },
        ]);
    });

    it("leaves out a number that a later bar is painted over", () => {
        const label = `<label anchor="(1,4)" alignment="north">4</label>`;
        const under = bar("(0.5,0)", "(1,4)");
        const over = bar("(0.5,4)", "(1,2)");
        const printed = (drawing: string) =>
            describeDiagram(diagram(AXES + drawing)).printed;
        expect(printed(under + label + over)).toEqual([]);
        expect(printed(under + over + label)).toEqual([
            { text: "4", at: [1, 4], side: "top" },
        ]);
    });

    it("has a line by its points, in its stroke's color, and points in their fill's", () => {
        const d = describeDiagram(
            diagram(
                `${AXES}<group at="series-1"><polygon at="l" points="[(1,2),(2,-4.5)]" closed="no" cliptobbox="yes" stroke="red" /><point at="p" p="(1,2)" fill="blue" stroke="red" /></group>`,
            ),
        );
        expect(d.lines).toEqual([
            {
                through: [
                    [1, 2],
                    [2, -4.5],
                ],
                color: "red",
            },
        ]);
        expect(d.points).toEqual([{ at: [1, 2], color: "blue" }]);
    });

    it("has a pie's slices clockwise from the top, and no axes, and refuses a pie that isn't round", () => {
        const slices = `<arc at="s" center="(0,0)" radius="1" range="(90,0)" sector="yes" fill="red" /><arc at="t" center="(0,0)" radius="1" range="(0,-270)" sector="yes" fill="blue" />`;
        const d = describeDiagram(diagram(slices, "", "(-3,-1,3,1)"));
        expect(d).toMatchObject({
            xRange: null,
            yRange: null,
            xLabel: null,
            yLabel: null,
            xNumbers: null,
            yNumbers: null,
            slices: [
                { from: 0, to: 90, color: "red" },
                { from: 90, to: 360, color: "blue" },
            ],
        });
        expect(() =>
            describeDiagram(diagram(slices, "", "(-1,-1,1,1)")),
        ).toThrow(/isn't round/);
    });

    it("has a box plot's boxes, with their medians, whiskers and outliers, cut off at the edges", () => {
        const line = (p1: string, p2: string) =>
            `<line p1="${p1}" p2="${p2}" cliptobbox="yes" stroke="red" />`;
        const box =
            bar("(0.75,2)", "(0.5,3)") +
            line("(0.75,4)", "(1.25,4)") +
            line("(1,2)", "(1,1)") +
            line("(0.875,1)", "(1.125,1)") +
            `<point at="o" p="(1,9)" fill="red" />`;
        const boxes = (bbox: string) =>
            describeDiagram(diagram(AXES + box, "", bbox)).boxes;
        const all = {
            over: 1,
            box: [2, 5],
            median: 4,
            whiskers: [1, 5],
            outliers: [9],
            color: "#AAA",
        };
        expect(boxes("(0,0,2,10)")).toEqual([all]);
        expect(boxes("(0,4.5,2,10)")).toEqual([
            { ...all, box: [4.5, 5], median: null, whiskers: [4.5, 5] },
        ]);
        expect(boxes("(0,6,2,10)")).toEqual([
            { ...all, box: null, median: null, whiskers: null },
        ]);
        const d = describeDiagram(diagram(AXES + box, "", "(0,0,2,10)"));
        expect(d.bars).toEqual([]);
        expect(d.points).toEqual([]);
        const body = bar("(0.75,2)", "(0.5,3)");
        const whisker = line("(1,2)", "(1,1)");
        for (const [drawing, message] of [
            [box.replace(/cliptobbox="yes" stroke/, "stroke"), /cut off/],
            [box.replace('yes" stroke="red"', 'yes" fill="red"'), /filled/],
            [box.replace("<point", '<point cliptobbox="yes"'), /cut off/],
            [box.replace("(1,9)", "(2,9)"), /over no box/],
            [line("(0.75,4)", "(1.25,4)") + body, /middle of a box/],
            [body + line("(1.75,4)", "(2.25,4)"), /middle of a box/],
            [body + whisker, /no line across its end/],
            [body + whisker + line("(1,5)", "(1,6)"), /no line across its end/],
            [body + whisker + line("(1,1)", "(1,1)"), /across its end|median/],
            [body + line("(1,5)", "(1,1)"), /no median, whisker/],
            [body + line("(0.75,4)", "(1.25,3)"), /no median, whisker/],
            [body + line("(0.875,1)", "(1.125,1)"), /no median, whisker/],
        ] as [string, RegExp][]) {
            expect(() => describeDiagram(diagram(AXES + drawing))).toThrow(
                message,
            );
        }
    });

    it("tells its title from what is printed beside a mark", () => {
        const d = describeDiagram(
            diagram(
                `${AXES}<label anchor="(1,2)" alignment="southwest">T</label><label anchor="(1.5,10)" alignment="north" scale="1.4">T</label>`,
                "<caption>T</caption>",
            ),
        );
        expect(d.title).toBe("T");
        expect(d.printed).toEqual([
            { text: "T", at: [1, 2], side: "lowerleft" },
        ]);
    });

    it("has a legend's place and entries, each in the color of what it stands for", () => {
        const legend = (anchor: string, alignment: string) =>
            describeDiagram(
                diagram(
                    `${AXES}${bar("(0,0)", "(1,1)")}<polygon at="l" points="[(1,2)]" closed="no" cliptobbox="yes" stroke="red" /><legend anchor="${anchor}" alignment="${alignment}"><item ref="b(0,0)">a <m>b</m></item><item ref="l">c</item></legend>`,
                ),
            ).legend;
        expect(legend("(3,10)", "se")).toEqual({
            position: "outsideright",
            entries: [
                { swatch: "rectangle", label: "a \\(b\\)", color: "#AAA" },
                { swatch: "line", label: "c", color: "red" },
            ],
        });
        const positions = [
            ["(1.5,-3)", "s", "outsidebottom"],
            // Pulled back into the plot, in a chart too small for it.
            ["(1.2,12)", "se", "outsideright"],
            ["(-0.1,12)", "se", "outsideright"],
            ["(0,10)", "se", "upperleft"],
            ["(3,10)", "sw", "upperright"],
            ["(3,0)", "nw", "lowerright"],
            ["(0,0)", "ne", "lowerleft"],
        ];
        for (const [anchor, alignment, position] of positions) {
            expect(legend(anchor, alignment)?.position).toBe(position);
        }
    });

    it("refuses what can't be drawn or isn't described", () => {
        for (const [drawing, message] of [
            [bar("(null,0)", "(1,1)"), /"null" for a number/],
            [bar("(1,1)", "(Infinity,1)"), /"Infinity" for a number/],
            [bar("(1,1e308)", "(1,1.7e308)"), /past the largest number/],
            ["<circle />", /<circle>/],
            [`<tick-mark location="2">B</tick-mark>`, /a name at 2/],
            [
                `<legend anchor="(0,0)"><item ref="q">a</item></legend>`,
                /no mark/,
            ],
            [bar("(0,0)", "(1,1)").replace("cliptobbox", "x"), /cut off/],
            [`<point p="(1,1)" cliptobbox="yes" />`, /point .* is cut off/],
            [`<polygon points="[(1,2)]" closed="no" />`, /line isn't cut off/],
            [`<polygon points="[(1,2)]" cliptobbox="yes" />`, /closed/],
            [
                `<polygon points="[(1,2)]" closed="no" fill="red" />`,
                /filled shape/,
            ],
            [`<arc range="(90,0)" />`, /its rim alone/],
            [
                `<arc center="(0,1)" radius="1" range="(90,0)" sector="yes" />`,
                /the one circle/,
            ],
        ] as [string, RegExp][]) {
            expect(() => describeDiagram(diagram(AXES + drawing))).toThrow(
                message,
            );
        }
        expect(() =>
            describeDiagram(diagram(AXES.replace(' decorations="no"', ""))),
        ).toThrow(/PreFigure's own/);
        for (const bbox of ["(0,1,3,1)", "(2,0,2,1)"]) {
            expect(() => describeDiagram(diagram(AXES, "", bbox))).toThrow(
                /no length/,
            );
        }
        expect(() =>
            describeDiagram(diagram(AXES, "", "(-1e308,0,1e308,1)")),
        ).toThrow(/too long/);
    });
});

describe("a chart", () => {
    it("is read from what the cells core sends, as its renderer draws it", () => {
        const flatDast = dast("chart", CELLS);
        const d = describeChart(flatDast, flatDast.elements[0] as any);
        expect(d).toEqual({
            kind: "chart",
            drawn: true,
            description: "",
            shortDescription: "two series",
            decorative: false,
            width: "425px",
            aspectRatio: 1.5,
            title: "",
            xRange: [0, 3],
            yRange: [0, 4],
            xLabel: "",
            yLabel: "",
            xNumbers: null,
            yNumbers: [0, 1, 2, 3, 4],
            xNames: ["A", "B"],
            bars: [
                { x: [0.6, 1], y: [0, 1], color: "red" },
                { x: [1.6, 2], y: [0, 2], color: "red" },
                { x: [1, 1.4], y: [0, 3], color: "green" },
            ],
            points: [],
            lines: [],
            slices: [],
            boxes: [],
            printed: [],
            legend: {
                position: "outsideright",
                entries: [
                    { swatch: "rectangle", label: "first", color: "red" },
                ],
            },
            spoken: [
                { series: "first", marks: ["A: 1", "B: 2"] },
                { series: "series 2", marks: ["A: 3"] },
            ],
        });
    });

    it("is read from the diagram the JavaScript core sends", () => {
        const flatDast = dast("chart", {
            ...CELLS,
            // With its margins, 302 by 102.
            width: { size: 302, isAbsolute: true },
            aspectRatio: 302 / 102,
            shortDescription: " S ",
            prefigureXML: diagram(AXES + bar("(0,0)", "(1,1)")).replace(
                "</annotation>",
                `<annotation ref="b" text="A: 1" /></annotation>`,
            ),
            hasAuthorAnnotations: true,
        });
        expect(
            chartFailures(flatDast, 0, {
                kind: "chart",
                shortDescription: "S",
                bars: [{ x: [0, 1], y: [0, 1] }],
                spoken: ["A: 1"],
            }),
        ).toEqual([]);
        // A diagram of another size, or with another description, isn't its.
        for (const [other, message] of [
            [{ aspectRatio: 2 }, /isn't as large as its chart/],
            [{ width: { size: 425 } }, /isn't as large as its chart/],
            [{ shortDescription: "T" }, /own description is "S"/],
        ] as [Record<string, unknown>, RegExp][]) {
            const props = (flatDast.elements[0] as any).data.props;
            const [failure] = chartFailures(
                dast("chart", { ...props, ...other }),
                0,
                { kind: "chart" },
            );
            expect(failure).toMatch(message);
        }
        // Its renderer lets a screen reader step through the marks only when
        // the core says so.
        const element = flatDast.elements[0] as any;
        element.data.props.hasAuthorAnnotations = false;
        expect(describeChart(flatDast, element).spoken).toEqual([]);
    });

    it("that draws nothing says so, and has no drawing to check", () => {
        for (const props of [
            { ...CELLS, chartType: null },
            { ...CELLS, prefigureXML: null },
        ]) {
            const flatDast = dast("chart", props);
            expect(
                chartFailures(flatDast, 0, {
                    kind: "chart",
                    drawn: false,
                    width: "425px",
                    bars: [],
                }),
            ).toEqual(["the chart draws nothing, so no bars"]);
        }
    });

    it("fails a check of what isn't a chart, is hidden or can't be read", () => {
        const check = { kind: "chart", drawn: true };
        expect(chartFailures(dast("p", {}), 0, check)).toEqual([
            "it is drawn as a <p>, expected a chart",
        ]);
        expect(
            chartFailures(dast("chart", { ...CELLS, hidden: true }), 0, check),
        ).toEqual([
            "it is not drawn (it is hidden, or inside something hidden)",
        ]);
        expect(
            chartFailures(
                dast("chart", {
                    prefigureXML: diagram("<circle />"),
                    shortDescription: "S",
                }),
                0,
                check,
            )[0],
        ).toMatch(/^its drawing can't be read: a chart draws a <circle>/);
    });
});

describe("a check of a chart", () => {
    const flatDast = dast("chart", CELLS);
    const got = describeChart(flatDast, flatDast.elements[0] as any);
    const differences = (want: Record<string, unknown>) =>
        chartDifferences({ kind: "chart", ...want }, got);

    it("compares the fields it names, and those of each entry", () => {
        expect(
            differences({
                xNames: ["A", "B"],
                yRange: [0, 4 + 1e-12],
                bars: [{ color: "RED" }, {}, { y: [0, 3] }],
                legend: { entries: [{ label: "first" }] },
                spoken: [
                    { series: "first", marks: ["A: 1", "B: 2"] },
                    { series: "series 2", marks: ["A: 3"] },
                ],
            }),
        ).toEqual([]);
    });

    it("names what differs, and how many are drawn", () => {
        expect(
            differences({
                title: "T",
                xNames: ["A"],
                bars: [{}, { y: [0, 3], color: "blue" }, {}],
                printed: [{ text: "1" }],
                legend: {
                    position: "upperleft",
                    entries: [{ label: "second" }],
                },
            }),
        ).toEqual([
            'title is "", expected "T"',
            'xNames is ["A","B"], expected ["A"]',
            "bars[2].y is [0,2], expected [0,3]",
            'bars[2].color is "red", expected "blue"',
            "printed: 0 drawn ([]), expected 1",
            'legend.position is "outsideright", expected "upperleft"',
            'legend.entries[1].label is "first", expected "second"',
        ]);
        expect(differences({ legend: null })[0]).toMatch(/^legend is \{/);
        expect(
            chartDifferences(
                { legend: { entries: [] } },
                { ...got, legend: null },
            ),
        ).toEqual(['legend is null, expected {"entries":[]}']);
    });

    it("is one that says kind: chart, of its fields, each in its form", () => {
        expect(isChartCheck({ shortDescription: "S" })).toBe(false);
        expect(isChartCheck({ kind: "chart" })).toBe(true);
        expect(
            chartFieldsProblems({
                kind: "chart",
                drawn: true,
                title: "",
                xRange: null,
                xNames: ["1"],
                yNumbers: [1, 2],
                bars: [{ x: [0, 1], color: "red" }],
                lines: [{ through: [[0, 1]] }],
                slices: [{ from: 0, to: 90 }],
                boxes: [{ over: 1, box: null, median: 4, outliers: [9] }],
                printed: [{ text: "4", at: [1, 4], side: "top" }],
                legend: { position: "upperleft", entries: [{ label: "a" }] },
                spoken: ["A: 1", { series: "s", marks: ["A: 1"] }],
            }),
        ).toEqual([]);
        expect(chartFieldsProblems({ legend: null, xLabel: null })).toEqual([]);
        for (const [fields, problem] of [
            [{ bar: [] }, /unknown field "bar" of a chart/],
            [{ bars: { x: 1 } }, /bars is not a list of mappings/],
            [{ bars: [{ value: 4 }] }, /bars\[1\]: unknown field "value"/],
            [{ bars: [{ x: 1 }] }, /bars\[1\]\.x/],
            [{ printed: [{ text: 4 }] }, /printed\[1\]\.text/],
            [{ lines: [{ through: [1, 2] }] }, /lines\[1\]\.through/],
            [{ boxes: [{ over: [1, 2] }] }, /boxes\[1\]\.over/],
            [{ boxes: [{ whiskers: 4 }] }, /boxes\[1\]\.whiskers/],
            [{ yRange: [1] }, /yRange is not two numbers/],
            [{ xNames: [1, 2] }, /xNames is not a list of texts/],
            [{ yNumbers: ["1"] }, /yNumbers is not a list of numbers/],
            [{ title: null }, /title is not a text/],
            [{ legend: "a" }, /legend is not a mapping/],
            [{ legend: { place: "a" } }, /legend: unknown field "place"/],
            [{ legend: { position: 1 } }, /legend\.position/],
            [{ legend: { entries: [{ text: "a" }] } }, /unknown field "text"/],
            [{ spoken: [1] }, /spoken is not a list/],
        ] as [Record<string, unknown>, RegExp][]) {
            const problems = chartFieldsProblems(fields);
            expect(problems).toHaveLength(1);
            expect(problems[0]).toMatch(problem);
        }
    });
});
