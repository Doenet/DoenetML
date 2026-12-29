/**
 * Adapters for slopeField, vectorField and regionBetweenCurves. Stream PF2.
 *
 * Each turns the props the cells core's view sends for the element into the
 * state values the JS core hands `components/field.ts` and
 * `components/regionBetweenCurves.ts` (`stateVariable.ts`'s
 * `slopeFieldDescendants`, `vectorFieldDescendants` and
 * `regionBetweenCurvesDescendants`), under the JS core's names. The graph's
 * bounds and dimensions are added by `descendant.ts`, as in the JS core.
 */
import type { Descendant } from "../types";
import type { CellsAdapter, CellsAdapterTable } from "./adapters";
import type { CellsFlatDastElement } from "./view";

/**
 * A number the view sent: the view writes a value that is no number as
 * `null`, where the JS core's state value is `NaN`.
 */
function viewNumber(value: unknown): number {
    return typeof value === "number" ? value : NaN;
}

function descendantOf(
    el: CellsFlatDastElement,
    componentType: string,
    stateValues: Record<string, unknown>,
): Descendant {
    return {
        componentType,
        componentIdx: el.data.id,
        stateValues: { hidden: false, ...stateValues },
    };
}

/** A slope field's or a vector field's, which read the same props. */
function fieldAdapter(componentType: string): CellsAdapter {
    return (el) => {
        const p = el.data.props;
        return descendantOf(el, componentType, {
            haveFunction: Boolean(p.haveFunction),
            fDefinitions: Array.isArray(p.fDefinitions) ? p.fDefinitions : [],
            dx: viewNumber(p.dx),
            dy: viewNumber(p.dy),
            xOffset: viewNumber(p.xoffset),
            yOffset: viewNumber(p.yoffset),
            markLength: viewNumber(p.markLength),
            maxMarks: viewNumber(p.maxMarks),
            ...(componentType === "vectorField"
                ? { normalize: Boolean(p.normalize) }
                : {}),
            selectedStyle: p.selectedStyle ?? {},
        });
    };
}

const regionBetweenCurves: CellsAdapter = (el) => {
    const p = el.data.props;
    const boundaryValues = Array.isArray(p.boundaryValues)
        ? p.boundaryValues.map(viewNumber)
        : [];
    return descendantOf(el, "regionBetweenCurves", {
        haveFunctions: Boolean(p.haveFunctions),
        flipFunctions: Boolean(p.flipFunctions),
        boundaryValues,
        fDefinitions: Array.isArray(p.fDefinitions) ? p.fDefinitions : [],
        selectedStyle: p.selectedStyle ?? {},
    });
};

export const FIELD_ADAPTERS: CellsAdapterTable = {
    slopeField: fieldAdapter("slopeField"),
    vectorField: fieldAdapter("vectorField"),
    regionBetweenCurves,
};
