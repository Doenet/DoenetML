import { describe, expect, it } from "vitest";
import { chartToPrefigure, graphToPrefigure } from ".";
import type { CellsFlatDastElement, CellsGraphView } from "./view";

const STYLE = {
    lineColor: "#1f5dff",
    lineWidth: 4,
    lineOpacity: 0.7,
    lineStyle: "solid",
    fillColor: "#1f5dff",
    fillOpacity: 0.3,
    fillStyle: "solid",
    markerColor: "#1f5dff",
    markerOpacity: 0.7,
    markerSize: 5,
    markerStyle: "circle",
};

let nextId = 1;

function el(
    name: string,
    props: Record<string, unknown>,
    children: CellsFlatDastElement[] = [],
): CellsFlatDastElement & { all: CellsFlatDastElement[] } {
    const element: CellsFlatDastElement = {
        type: "element",
        name,
        data: { id: nextId++, props },
        children: children.map((c) => ({ id: c.data.id })),
    };
    const all = [
        element,
        ...children.flatMap(
            (c) =>
                (c as unknown as { all?: CellsFlatDastElement[] }).all ?? [c],
        ),
    ];
    return Object.assign(element, { all });
}

const GRAPH_PROPS = {
    xMin: -10,
    xMax: 10,
    yMin: -10,
    yMax: 10,
    width: { size: 425, isAbsolute: true },
    aspectRatio: 1,
    grid: "none",
    displayXAxis: true,
    displayYAxis: true,
};

function viewOf(
    children: CellsFlatDastElement[],
    graphProps: Record<string, unknown> = {},
): CellsGraphView {
    const graph = el("graph", { ...GRAPH_PROPS, ...graphProps }, children);
    return {
        elements: Object.fromEntries(graph.all.map((e) => [e.data.id, e])),
        graphId: graph.data.id,
    };
}

describe("graphToPrefigure on the cells view", () => {
    it("assembles the diagram from the graph's bounds, size and axes", () => {
        const { xml, warnings } = graphToPrefigure(
            viewOf([], { xLabel: "x", xLabelHasLatex: false }),
        );
        expect(xml).toBe(
            '<diagram dimensions="(425,425)"><coordinates bbox="(-10,-10,10,10)"><axes axes="all"><xlabel alignment="nw" color="currentColor">x</xlabel></axes></coordinates><annotations></annotations></diagram>',
        );
        expect(warnings).toEqual([]);
    });

    it("draws a point from its serialized coordinates, its label at the upper right by default", () => {
        const { xml } = graphToPrefigure(
            viewOf([
                el("point", {
                    x: { math_object: "1" },
                    y: { math_object: "2" },
                    selectedStyle: STYLE,
                    labelForGraph: "P",
                    labelHasLatex: false,
                }),
            ]),
        );
        expect(xml).toContain('<point at="point_0" p="(1,2)"');
        expect(xml).toContain('alignment="ne">P</point>');
    });

    it("names an endpoint by its own type", () => {
        const { xml } = graphToPrefigure(
            viewOf([
                el("point", {
                    componentType: "endpoint",
                    open: true,
                    x: { math_object: "1" },
                    y: { math_object: "2" },
                    selectedStyle: STYLE,
                }),
            ]),
        );
        expect(xml).toContain('<point at="endpoint_0" p="(1,2)"');
        expect(xml).not.toContain("fill=");
    });

    it("draws a function by its formula, on the graph's range widened by a tenth", () => {
        const { xml } = graphToPrefigure(
            viewOf([
                el("polyline", {
                    componentType: "function",
                    numericalVertices: [],
                    selectedStyle: STYLE,
                    fDefinitions: [
                        {
                            functionType: "formula",
                            formula: ["^", "x", 2],
                            variables: ["x"],
                            domain: null,
                        },
                    ],
                }),
            ]),
        );
        expect(xml).toContain(
            '<graph at="curve_0" function="curve_0_f(x)=x^2" domain="(-12,12)"',
        );
    });

    it("draws a curve of a function on the range the view sends, else its domain cut to the widened range", () => {
        const curve = (bounds: Record<string, unknown>) =>
            el("polyline", {
                componentType: "curve",
                curveType: "function",
                numericalVertices: [],
                selectedStyle: STYLE,
                flipFunction: false,
                ...bounds,
                fDefinitions: [
                    {
                        functionType: "formula",
                        formula: ["^", "x", 2],
                        variables: ["x"],
                        domain: [
                            [
                                "interval",
                                ["tuple", -1, 50],
                                ["tuple", false, false],
                            ],
                        ],
                    },
                ],
            });
        // As the view sends it: the JS core's `parMin` and `parMax`.
        expect(
            graphToPrefigure(viewOf([curve({ parMin: -1, parMax: 12 })])).xml,
        ).toContain('domain="(-1,12)"');
        // A written range wins over the domain (CORE-REQUESTS row 189).
        expect(
            graphToPrefigure(viewOf([curve({ parMin: -1, parMax: 1 })])).xml,
        ).toContain('domain="(-1,1)"');
        // None sent: the domain cut to the graph's range widened by a tenth.
        expect(graphToPrefigure(viewOf([curve({})])).xml).toContain(
            'domain="(-1,12)"',
        );
    });

    // PreFigure leaves out grid lines and functions' graphs on an axis that
    // goes down (#5649).
    it("draws a function and a grid between reversed bounds", () => {
        const drawing = (graph: Record<string, unknown>) => {
            const f = el("polyline", {
                componentType: "curve",
                curveType: "function",
                numericalVertices: [],
                selectedStyle: STYLE,
                fDefinitions: [
                    {
                        functionType: "formula",
                        formula: ["^", "x", 2],
                        variables: ["x"],
                        domain: [
                            [
                                "interval",
                                ["tuple", -1, 50],
                                ["tuple", false, false],
                            ],
                        ],
                    },
                ],
            });
            return graphToPrefigure(viewOf([f], graph)).xml;
        };
        const across = drawing({ xMin: 8, xMax: -2, grid: [3, 5] });
        expect(across).toContain(
            '<coordinates bbox="(-8,-10,2,10)"><grid spacings="((-6,3,0),(-10,5,10))" /></coordinates>',
        );
        expect(across).toMatch(/<graph [^>]*=x\^2" domain="\(-1,9\)"/);
        const up = drawing({ yMin: 10, yMax: -4, grid: "medium" });
        expect(up).toContain(
            '<coordinates bbox="(-10,-10,10,4)"><grid /></coordinates>',
        );
        expect(up).toMatch(
            /<coordinates bbox="\(-10,-10,10,4\)"><graph [^>]*=-\(x\^2\)" domain="\(-1,12\)"[^>]*><\/coordinates>/,
        );
    });

    it("draws a text whose anchor is two numbers, or none sent (#5644)", () => {
        const anchorsDrawn = (numericalAnchor?: unknown) =>
            graphToPrefigure(
                viewOf([el("text", { value: "T", numericalAnchor })]),
            ).xml.match(/ anchor="[^"]*"/g);
        expect(anchorsDrawn([1, 2])).toEqual([' anchor="(1,2)"']);
        expect(anchorsDrawn()).toEqual([' anchor="(0,0)"']);
        expect(anchorsDrawn([null, 2])).toBeNull();
        expect(anchorsDrawn([null, null])).toBeNull();
    });

    it("draws the words of a lorem", () => {
        const { xml, warnings } = graphToPrefigure(
            viewOf([
                el("lorem", { fixed: false }, [
                    el("text", { value: "dolor", numericalAnchor: [0, 0] }),
                    el("text", { value: "sit", numericalAnchor: [0, 0] }),
                ]),
            ]),
        );
        expect(xml.match(/dolor|sit/g)).toEqual(["dolor", "sit"]);
        expect(warnings).toEqual([]);
    });

    it("draws a boolean as its word, and an operator's math", () => {
        const { xml, warnings } = graphToPrefigure(
            viewOf([
                el("boolean", { value: true }),
                el("isBetween", { value: false }),
                el("substitute", { latex: "y+1", numericalAnchor: [1, 2] }),
                el("indexOf", { latex: "2", numericalAnchor: [3, 4] }),
            ]),
        );
        expect(
            [...xml.matchAll(/ anchor="([^"]*)"[^>]*>(.*?)<\/label>/g)].map(
                ([, at, drawn]) => [at, drawn],
            ),
        ).toEqual([
            ["(0,0)", "true"],
            ["(0,0)", "false"],
            ["(1,2)", "<m>y+1</m>"],
            ["(3,4)", "<m>2</m>"],
        ]);
        expect(warnings).toEqual([]);
    });

    /** The axes of a graph, and the numbers on each. */
    const axesOf = (graph: Record<string, unknown>) => {
        const { xml } = graphToPrefigure(viewOf([], graph));
        const numbers = (axis: string) =>
            [
                ...xml.matchAll(
                    new RegExp(
                        `axis="${axis}" location="([^"]*)"[^>]*><m>\\\\text\\{([^}]*)\\}</m>`,
                        "g",
                    ),
                ),
            ].map(([, at, text]) => [at, text]);
        return {
            axes: xml.match(
                /<coordinates [^>]* destination[^>]*><axes [^>]*>|<axes [^>]*>/g,
            ),
            across: numbers("horizontal"),
            up: numbers("vertical"),
        };
    };

    it("draws half of an axis, with its numbers", () => {
        const box = (ends: string) => `bbox="${ends}" destination="${ends}"`;
        expect(
            axesOf({
                xAxisPortion: "positiveOnly",
                yAxisPortion: "negativeOnly",
                xMax: 16000,
            }),
        ).toEqual({
            axes: [
                `<coordinates ${box("(0,-10,16000,10)")}><axes axes="horizontal" decorations="no" />`,
                `<coordinates ${box("(-10,-10,16000,0)")}><axes axes="vertical" decorations="no" />`,
            ],
            across: [
                ["5000", "5,000"],
                ["10000", "10,000"],
                ["15000", "15,000"],
            ],
            up: [["-5", "-5"]],
        });
        // The other axis off, 0 is on it; the half out of the graph isn't
        // drawn; a half that is all of the axis in the graph is drawn whole.
        expect(
            axesOf({ xAxisPortion: "negativeOnly", displayYAxis: false })
                .across,
        ).toEqual([
            ["-5", "-5"],
            ["0", "0"],
        ]);
        expect(
            axesOf({
                xMin: 2,
                xAxisPortion: "negativeOnly",
                yMin: 0,
                yAxisPortion: "positiveOnly",
            }),
        ).toEqual({ axes: ['<axes axes="vertical" />'], across: [], up: [] });
    });

    it("numbers a reversed axis, as PreFigure doesn't (#5649)", () => {
        expect(axesOf({ xMin: 8, xMax: -6 })).toEqual({
            axes: ['<axes axes="all" />'],
            across: [
                ["-5", "-5"],
                ["5", "5"],
            ],
            up: [],
        });
        // Bounds too large and close for a step between them to be a number.
        expect(
            axesOf({ xMin: 1.0000000000000002e300, xMax: 1e300 }).across.length,
        ).toBeLessThan(21);
    });

    it("draws a spline from its through points and control points", () => {
        const { xml } = graphToPrefigure(
            viewOf([
                el("polyline", {
                    componentType: "curve",
                    curveType: "bezier",
                    parMin: 0,
                    parMax: 1,
                    selectedStyle: STYLE,
                    numericalThroughPoints: [
                        [0, 0],
                        [3, 0],
                    ],
                    numericalControlPoints: [
                        [
                            [-1, 0],
                            [1, 1],
                        ],
                        [
                            [2, 1],
                            [4, -1],
                        ],
                    ],
                }),
            ]),
        );
        expect(xml).toContain("<parametric-curve");
    });

    it("draws a spline on past the ends its range is past", () => {
        // `y = x - x^2/3` between its points, a parabola it stays on.
        const { xml } = graphToPrefigure(
            viewOf([
                el("polyline", {
                    componentType: "curve",
                    curveType: "bezier",
                    parMin: -1,
                    parMax: 2,
                    selectedStyle: STYLE,
                    numericalThroughPoints: [
                        [0, 0],
                        [3, 0],
                    ],
                    numericalControlPoints: [
                        [
                            [-1, -1],
                            [1, 1],
                        ],
                        [
                            [2, 1],
                            [4, -1],
                        ],
                    ],
                }),
            ]),
        );
        // Each end's `x = x0 + speed s` and `y = y0 + slope s + bend s^2`,
        // for `s` past the end.
        const quadratic =
            /=\(\(([^+]+)\+\(([^)]+)\)\*\S+?\+\(0\)\*\S+?\^2\),\(([^+]+)\+\(([^)]+)\)\*\S+?\+\(([^)]+)\)\*\S+?\^2\)\)" domain="([^"]+)"/g;
        const ends = [...xml.matchAll(quadratic)].map((m) => ({
            coeffs: m.slice(1, 6).map(Number),
            domain: m[6],
        }));
        expect(ends.map((e) => e.domain)).toEqual(["(-1,0)", "(1,2)"]);
        for (const [{ coeffs }, past] of [
            [ends[0], -1],
            [ends[1], 1],
        ] as const) {
            const [x0, speed, y0, slope, bend] = coeffs;
            const x = x0 + speed * past;
            const y = y0 + slope * past + bend;
            expect(y).toBeCloseTo(x - x ** 2 / 3);
            // Out of the graph, 20 tall, by the end of its range.
            expect(Math.abs(y - y0)).toBeGreaterThan(20);
        }
    });

    it("reports a graphical type it does not draw, and leaves out what is not graphical", () => {
        const { warnings } = graphToPrefigure(
            viewOf([el("parabola", {}), el("textInput", {})]),
        );
        expect(
            warnings.map((w) => [
                (w as { code?: string }).code,
                (w as { args?: unknown }).args,
            ]),
        ).toEqual([["doenet-w0084", { subject: "<parabola>" }]]);
    });

    it("draws an integer as the number it inherits from", () => {
        const { xml } = graphToPrefigure(
            viewOf([
                el("integer", {
                    numericalAnchor: [5, 5],
                    positionFromAnchor: "center",
                    text: "4",
                }),
            ]),
        );
        expect(xml).toContain(
            '<label at="integer_0" anchor="(5,5)" alignment="c" color="currentColor">4</label>',
        );
    });

    it("leaves out an empty text silently", () => {
        const { xml, warnings } = graphToPrefigure(
            viewOf([
                el("text", {
                    numericalAnchor: [
                        { math_object: "1" },
                        { math_object: "1" },
                    ],
                    positionFromAnchor: "center",
                    selectedStyle: STYLE,
                    value: "",
                }),
            ]),
        );
        expect(xml).not.toContain("<label");
        expect(warnings).toEqual([]);
    });

    it("swaps an angle's points when its measure is the reflex side", () => {
        const angle = (radians: number) =>
            graphToPrefigure(
                viewOf([
                    el("angle", {
                        numericalFirstPoint: [1, 0],
                        numericalVertex: [0, 0],
                        numericalThirdPoint: [0, 1],
                        radians,
                        radius: 1,
                        selectedStyle: STYLE,
                    }),
                ]),
            ).xml;
        expect(angle(Math.PI / 2)).toContain('points="((1,0),(0,0),(0,1))"');
        expect(angle((3 * Math.PI) / 2)).toContain(
            'points="((0,1),(0,0),(1,0))"',
        );
    });

    it("draws a piecewise function piece by piece", () => {
        const { xml, warnings } = graphToPrefigure(
            viewOf([
                el("polyline", {
                    componentType: "piecewiseFunction",
                    numericalVertices: [],
                    selectedStyle: STYLE,
                    fDefinitions: [
                        {
                            functionType: "formula",
                            variables: ["x"],
                            domain: null,
                            formula: [
                                "piecewise",
                                [
                                    "tuple",
                                    ["^", "x", 3],
                                    [
                                        "lts",
                                        ["tuple", -2, "x", 2],
                                        ["tuple", true, true],
                                    ],
                                ],
                                ["tuple", ["^", "x", 2], ["ge", "x", 5]],
                                ["tuple", 0, true],
                            ],
                        },
                    ],
                }),
            ]),
        );
        expect(warnings).toEqual([]);
        expect(xml).toContain('function="curve_0_0_f(x)=x^3" domain="(-2,2)"');
        expect(xml).toContain('function="curve_0_1_f(x)=x^2" domain="(5,12)"');
        expect(xml).toContain('function="curve_0_3_f(x)=0" domain="(-12,-2)"');
    });

    it("draws a case on a union of domains as pieces, or as one piece when earlier pieces take its gaps", () => {
        const open = (lo: number, hi: number) => [
            "lts",
            ["tuple", lo, "x", hi],
            ["tuple", true, true],
        ];
        const drawn = (pieces: unknown[]) =>
            graphToPrefigure(
                viewOf([
                    el("polyline", {
                        componentType: "piecewiseFunction",
                        numericalVertices: [],
                        selectedStyle: STYLE,
                        fDefinitions: [
                            {
                                functionType: "formula",
                                variables: ["x"],
                                domain: null,
                                formula: ["piecewise", ...pieces],
                            },
                        ],
                    }),
                ]),
            ).xml;
        // Two pieces of one formula, on (-8,-6) and (-6,-4): a piece each.
        const split = drawn([
            ["tuple", "x", ["or", open(-8, -6), open(-6, -4)]],
        ]);
        expect(split).toContain('function="curve_0_0_f(x)=x" domain="(-8,-6)"');
        expect(split).toContain('function="curve_0_1_f(x)=x" domain="(-6,-4)"');
        // What of (-5,5) the piece on (-5,-2) leaves: the one piece.
        const hull = drawn([
            ["tuple", -2, open(-5, -2)],
            ["tuple", 1, ["or", open(-5, -2.5), open(-2, 5)]],
        ]);
        expect(hull).toContain('function="curve_0_1_f(x)=1" domain="(-2,5)"');
        expect(hull).not.toContain('domain="(-5,-2.5)"');
    });

    it("draws nothing for a graph inside a graph", () => {
        const inner = el("graph", GRAPH_PROPS);
        const view = viewOf([inner]);
        expect(graphToPrefigure({ ...view, graphId: inner.data.id })).toEqual({
            xml: null,
            warnings: [],
            hasAuthorAnnotations: false,
        });
    });

    it("says whether the author wrote annotations, even empty ones", () => {
        expect(graphToPrefigure(viewOf([])).hasAuthorAnnotations).toBe(false);
        expect(
            graphToPrefigure(viewOf([el("annotations", {})]))
                .hasAuthorAnnotations,
        ).toBe(true);
        // As the view sends them now: an `annotations` prop, no child.
        expect(
            graphToPrefigure(viewOf([], { annotations: [] }))
                .hasAuthorAnnotations,
        ).toBe(true);
    });

    it("draws the annotations the view sends", () => {
        const view = viewOf([]);
        const graph = view.elements[view.graphId];
        graph.data.props.annotations = [
            {
                text: "the whole figure",
                speech: "",
                sonify: false,
                circular: false,
                hasRefAttribute: true,
                refResolutions: [
                    { componentIdx: view.graphId, unresolvedPath: null },
                ],
                children: [],
            },
        ];
        const { xml, warnings, hasAuthorAnnotations } = graphToPrefigure(view);
        expect(hasAuthorAnnotations).toBe(true);
        expect(xml).toContain(
            '<annotations><annotation ref="figure" text="the whole figure"></annotation></annotations>',
        );
        expect(warnings).toEqual([]);
    });

    it("sends a chart to the chart converter", () => {
        const chart = el("chart", {});
        const view = {
            elements: { [chart.data.id]: chart },
            graphId: chart.data.id,
        };
        expect(graphToPrefigure(view)).toEqual(
            chartToPrefigure(view, chart.data.id),
        );
    });
});
