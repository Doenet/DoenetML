import { describe, expect, it } from "vitest";
import { FIELD_ADAPTERS } from "../src/prefigure/cells/fields";
import type {
    CellsAdapterContext,
    CellsFlatDastElement,
} from "../src/prefigure/cells";
import { convertGraphicalDescendantToPrefigure } from "../src/prefigure/descendant";
import type { Descendant } from "../src/prefigure/types";

function element(
    name: string,
    props: Record<string, unknown>,
): CellsFlatDastElement {
    return { type: "element", name, children: [], data: { id: 7, props } };
}

const ctx = {} as CellsAdapterContext;

const style = { lineColor: "#648FFF", lineWidth: 2, lineStyle: "solid" };

function convert(descendant: Descendant) {
    const diagnostics: any[] = [];
    const out = convertGraphicalDescendantToPrefigure({
        descendant,
        index: 0,
        usedHandles: new Set(),
        diagnostics,
        graphBounds: [-10, -10, 10, 10],
        graphDimensions: [425, 425],
        darkMode: false,
    });
    return { xml: out?.xml ?? null, diagnostics };
}

const slope = {
    functionType: "formula",
    formula: ["+", "y", ["-", "x"]],
    variables: ["x", "y"],
    numInputs: 2,
    numOutputs: 1,
    domain: null,
    component: 0,
};

describe("the cells view's fields, as the JS core's state values", () => {
    it("a slope field, its offsets renamed and a missing number NaN", () => {
        const d = FIELD_ADAPTERS.slopeField(
            element("slopeField", {
                haveFunction: true,
                fDefinitions: [slope],
                dx: 1,
                dy: 1,
                xoffset: 0,
                yoffset: 0,
                markLength: 1,
                maxMarks: null,
                normalize: false,
                selectedStyle: style,
            }),
            ctx,
        ) as Descendant;
        expect(d.componentType).toBe("slopeField");
        expect(d.stateValues).toEqual({
            hidden: false,
            haveFunction: true,
            fDefinitions: [slope],
            dx: 1,
            dy: 1,
            xOffset: 0,
            yOffset: 0,
            markLength: 1,
            maxMarks: NaN,
            selectedStyle: style,
        });
    });

    it("a slope field converts as the JS core's state values do", () => {
        const sv = {
            haveFunction: true,
            fDefinitions: [slope],
            dx: 2,
            dy: 2,
            xOffset: 0,
            yOffset: 0,
            markLength: 1,
            maxMarks: 400,
            selectedStyle: style,
            hidden: false,
        };
        const fromView = FIELD_ADAPTERS.slopeField(
            element("slopeField", {
                ...sv,
                xoffset: 0,
                yoffset: 0,
                normalize: false,
            }),
            ctx,
        ) as Descendant;
        const js = convert({
            componentType: "slopeField",
            componentIdx: 7,
            stateValues: sv,
        });
        expect(js.xml).toContain("<slope-field");
        expect(convert(fromView)).toEqual(js);
    });

    it("a vector field keeps normalize", () => {
        const d = FIELD_ADAPTERS.vectorField(
            element("vectorField", { haveFunction: false, normalize: true }),
            ctx,
        ) as Descendant;
        expect(d.componentType).toBe("vectorField");
        expect(d.stateValues).toMatchObject({
            haveFunction: false,
            fDefinitions: [],
            normalize: true,
        });
    });

    it("a region between curves converts as the JS core's state values do", () => {
        const fDefinitions = [
            {
                functionType: "formula",
                formula: ["^", "x", 2],
                variables: ["x"],
            },
            {
                functionType: "formula",
                formula: ["+", ["*", 2, "t"], 1],
                variables: ["t"],
            },
        ];
        const props = {
            haveFunctions: true,
            flipFunctions: false,
            boundaryValues: [3, -1],
            fDefinitions,
            selectedStyle: { ...style, fillColor: "#648FFF", fillOpacity: 0.3 },
        };
        const fromView = FIELD_ADAPTERS.regionBetweenCurves(
            element("regionBetweenCurves", {
                ...props,
                numericalOutline: [],
            }),
            ctx,
        ) as Descendant;
        const js = convert({
            componentType: "regionBetweenCurves",
            componentIdx: 7,
            stateValues: { ...props, hidden: false },
        });
        expect(js.xml).toContain('domain="(-1,3)"');
        expect(convert(fromView)).toEqual(js);
    });
});
