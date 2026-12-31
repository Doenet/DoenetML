import me from "math-expressions";
import { describe, expect, it } from "vitest";
import { convertCurveToPrefigure } from "./components/curve";
import { convertRegionBetweenCurvesToPrefigure } from "./components/regionBetweenCurves";
import type { ConverterArgs, PrefigureStateValues } from "./types";

const formula = (text: string) => ({
    functionType: "formula",
    formula: me.fromText(text).tree,
    variables: ["x"],
});

function converted(
    convert: (args: ConverterArgs) => string | null,
    sv: PrefigureStateValues,
) {
    return convert({
        sv: {
            graphBounds: [-10, -10, 10, 10],
            graphDimensions: [425, 425],
            ...sv,
        },
        handle: "h",
        styleAttrs: [],
        diagnostics: [],
        warningPrefix: "it",
    });
}

/** The domains of the parts of an object, and what it is one or several of. */
function domainsOf(xml: string | null) {
    return {
        isGroup: xml?.includes('<group at="h">') ?? null,
        domains: [...(xml ?? "").matchAll(/domain="\((.*?),(.*?)\)"/g)].map(
            ([, min, max]) => [min, max],
        ),
    };
}

const region = (
    first: string,
    second: string,
    boundaryValues: [number, number],
) =>
    domainsOf(
        converted(convertRegionBetweenCurvesToPrefigure, {
            haveFunctions: true,
            boundaryValues,
            fDefinitions: [formula(first), formula(second)],
        }),
    );

const curveXml = (
    fx: string,
    fy: string,
    [parMin, parMax]: [number, number] = [-10, 10],
) =>
    converted(convertCurveToPrefigure, {
        curveType: "parameterization",
        fDefinitions: [formula(fx), formula(fy)],
        parMin,
        parMax,
    });
const curve = (...args: Parameters<typeof curveXml>) =>
    domainsOf(curveXml(...args));

// PreFigure stops at a region or a curve of two functions where one has no
// value, and draws nothing after it (#5673).
describe("a region between two functions", () => {
    it("is as written where both have a value", () => {
        expect(region("x^2", "x", [-1, 2])).toEqual({
            isGroup: false,
            domains: [["-1", "2"]],
        });
    });

    it("is cut to where both have a value", () => {
        expect(region("sqrt(x)", "x", [-1, 1])).toEqual({
            isGroup: false,
            domains: [["0", "1"]],
        });
        expect(region("sqrt(x^2-9)", "-1", [-8, 8])).toEqual({
            isGroup: true,
            domains: [
                ["-8", "-3"],
                ["3", "8"],
            ],
        });
        expect(region("sqrt(x)", "x", [-3, -1])).toEqual({
            isGroup: false,
            domains: [],
        });
        expect(region("sqrt(x)", "x", [-1, -1]).domains).toEqual([]);
    });

    it("ends where PreFigure's added-up steps still have a value", () => {
        const { domains } = region("sqrt(1-x^2)", "0", [-1, 1]);
        const [min, max] = domains[0].map(Number);
        expect(max).toBeCloseTo(1, 6);
        let x = min;
        for (let i = 0; i < 100; i++) x += (max - min) / 100;
        expect(1 - x * x).toBeGreaterThanOrEqual(0);
    });

    it("has its ends as floats where whole numbers have other powers", () => {
        // NumPy raises for a whole number to a negative whole power.
        expect(region("2^x", "x", [-1, 1]).domains).toEqual([["-1.0", "1.0"]]);
    });
});

describe("a curve of two functions", () => {
    it("is as written where both have a value", () => {
        expect(curve("x^2", "x")).toEqual({
            isGroup: false,
            domains: [["-10", "10"]],
        });
    });

    it("is cut to where both have a value", () => {
        expect(curve("sqrt(x)", "x")).toEqual({
            isGroup: false,
            domains: [["0", "10"]],
        });
    });

    it("is drawn on each side of a pole", () => {
        // PreFigure halves its steps across one without end (#5678).
        const { isGroup, domains } = curve("1/x", "x");
        expect(isGroup).toBe(true);
        expect(domains).toHaveLength(2);
        const [[left, before], [after, right]] = domains.map((d) =>
            d.map(Number),
        );
        expect([left, right]).toEqual([-10, 10]);
        // Out of the graph at both ends beside the pole.
        expect(1 / before).toBeLessThan(-10);
        expect(1 / after).toBeGreaterThan(10);
        expect(curve("x", "tan(x)").domains).toHaveLength(7);
    });

    it("is cut to near the graph where it goes on far out of it", () => {
        const [[min, max]] = curve("x^3", "x^2", [-100, 100]).domains;
        expect(Number(min) ** 3).toBeLessThan(-10);
        expect(Number(max) ** 3).toBeGreaterThan(10);
        expect(Number(max)).toBeLessThan(10);
    });

    it("isn't given to PreFigure where it would take too long to draw", () => {
        expect(curveXml("10sin(100000x)", "x")).toBeNull();
    });
});

// PreFigure goes past a value that raises, but one that is NaN, which numpy
// gives for a power of a negative number and for 0/0, loses the graph from
// there on.
describe("a function's graph", () => {
    const graph = (text: string, parMin = -10, parMax = 10) =>
        domainsOf(
            converted(convertCurveToPrefigure, {
                curveType: "function",
                fDefinitions: [formula(text)],
                parMin,
                parMax,
            }),
        );

    it("is as written where PreFigure draws it whole", () => {
        for (const text of ["x^2", "sqrt(x)", "ln(x)", "1/x"]) {
            expect(graph(text)).toEqual({
                isGroup: false,
                domains: [["-10", "10"]],
            });
        }
        expect(graph("x^2", -Infinity, Infinity).domains).toEqual([
            ["-inf", "inf"],
        ]);
    });

    it("is cut to where a power of a negative number has no value", () => {
        expect(graph("x^0.5").domains).toEqual([["0", "10"]]);
        expect(graph("x^(1/2)", -Infinity, Infinity).domains).toEqual([
            ["0", "10"],
        ]);
        expect(graph("(9-x^2)^0.5").domains).toEqual([["-3", "3"]]);
        expect(graph("(-1-x^2)^0.5").domains).toEqual([]);
    });

    it("goes on past a point where it is 0/0", () => {
        const { isGroup, domains } = graph("sin(x)/x");
        expect(isGroup).toBe(true);
        const [[left, before], [after, right]] = domains.map((d) =>
            d.map(Number),
        );
        expect([left, right]).toEqual([-10, 10]);
        expect(before).toBeCloseTo(0, 3);
        expect(after).toBeCloseTo(0, 3);
        expect(before).toBeLessThan(after);
    });
});
