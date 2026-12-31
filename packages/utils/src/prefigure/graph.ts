import {
    asFiniteNumber,
    darkModeAxisStrokeAttr,
    escapeXml,
    formatNumber,
    pushWarning,
    warningSubjectForDescendant,
} from "./common";
import { labelMarkup, THEME_AWARE_LABEL_COLOR_ATTR } from "./label";
import { gridElementFromGrid } from "./grid";
import { convertGraphicalDescendantToPrefigure } from "./descendant";
import { convertDoenetMLAnnotationsToPreFigureXml } from "./annotations";
import type {
    AnnotationNode,
    Descendant,
    GraphBounds,
    GraphDependencyValues,
    GraphDimensions,
} from "./types";
import type { DiagnosticRecord } from "../diagnostics/types";
import { codedDiagnostic } from "../diagnostics/coded";

function axisModeFromVisibility({
    displayXAxis,
    displayYAxis,
}: GraphDependencyValues): "all" | "horizontal" | "vertical" | null {
    const showXAxis = Boolean(displayXAxis);
    const showYAxis = Boolean(displayYAxis);

    if (showXAxis && showYAxis) {
        return "all";
    }
    if (showXAxis) {
        return "horizontal";
    }
    if (showYAxis) {
        return "vertical";
    }
    return null;
}

function pushUnsupportedAxisPositionWarnings({
    dependencyValues,
    diagnostics,
}: {
    dependencyValues: GraphDependencyValues;
    diagnostics: DiagnosticRecord[];
}): void {
    if (dependencyValues.xLabelPosition === "left") {
        diagnostics.push(
            codedDiagnostic({
                type: "warning",
                code: "doenet-w0060",
            }),
        );
    }

    if (dependencyValues.yLabelPosition === "bottom") {
        diagnostics.push(
            codedDiagnostic({
                type: "warning",
                code: "doenet-w0061",
            }),
        );
    }
}

function axesElementFromLabels({
    dependencyValues,
    axesMode,
    darkMode,
}: {
    dependencyValues: GraphDependencyValues;
    axesMode: "all" | "horizontal" | "vertical";
    darkMode: boolean;
}): string {
    const axisLabelElements = [];

    const xLabel = labelMarkup({
        label: dependencyValues.xLabel,
        labelHasLatex: dependencyValues.xLabelHasLatex,
    });
    if (xLabel && dependencyValues.displayXAxis) {
        axisLabelElements.push(
            `<xlabel alignment="nw" ${THEME_AWARE_LABEL_COLOR_ATTR}>${xLabel}</xlabel>`,
        );
    }

    const yLabel = labelMarkup({
        label: dependencyValues.yLabel,
        labelHasLatex: dependencyValues.yLabelHasLatex,
    });
    if (yLabel && dependencyValues.displayYAxis) {
        axisLabelElements.push(
            `<ylabel alignment="se" ${THEME_AWARE_LABEL_COLOR_ATTR}>${yLabel}</ylabel>`,
        );
    }

    const strokeAttr = darkModeAxisStrokeAttr(darkMode);

    if (axisLabelElements.length > 0) {
        return `<axes axes="${axesMode}"${strokeAttr}>${axisLabelElements.join("")}</axes>`;
    }
    return `<axes axes="${axesMode}"${strokeAttr} />`;
}

/** The types painted as points, over the lines and shapes of their layer. */
const POINT_TYPES = new Set(["point", "endpoint", "equilibriumPoint"]);

/**
 * What orders the painting of `descendant`, as an interactive graph paints it
 * (`graph.painting-order`; the `*_LAYER_OFFSET`s of the graph's renderer):
 * text over everything, then by `layer`, points over lines and shapes in one,
 * and then as written.
 */
function paintingKey(descendant: Descendant, order: number): number[] {
    return [
        descendant.textType === undefined ? 0 : 1,
        asFiniteNumber(descendant.stateValues?.layer) ?? 0,
        POINT_TYPES.has(descendant.componentType) ? 1 : 0,
        descendant.paintOrder ?? order,
        order,
    ];
}

function compareKeys(a: number[], b: number[]): number {
    const i = a.findIndex((n, k) => n !== b[k]);
    return i < 0 ? 0 : a[i] - b[i];
}

/**
 * Builds the full PreFigure XML document and warning list for a graph.
 *
 * Algorithm outline:
 * 1. Convert unsupported descendants into warnings.
 * 2. Convert supported descendants to element XML in stable order, then put
 *    them in the order they are painted in.
 * 3. Compute bbox/dimensions with defensive defaults.
 * 4. Build the grid from the bbox.
 * 5. Build axis metadata + labels (including unsupported-position warnings).
 * 6. Assemble and return final `<diagram>` XML + warnings.
 *
 * SVG paints in document order, so the grid is emitted ahead of the axes and
 * the converted descendants to keep it behind everything it sits under.
 */
export function createPrefigureXML({
    dependencyValues,
    descendants,
    unsupported,
    annotations,
    graphComponentIdx,
    functionToCurveComponentIdx,
    darkMode = false,
}: {
    dependencyValues: GraphDependencyValues;
    descendants: Descendant[];
    unsupported: Descendant[];
    annotations: AnnotationNode[] | null;
    graphComponentIdx: number;
    functionToCurveComponentIdx?: Record<number, number>;
    darkMode?: boolean;
}): { xml: string; diagnostics: DiagnosticRecord[] } {
    const diagnostics: DiagnosticRecord[] = [];
    const usedHandles = new Set<string>();
    const handleByComponentIdx = new Map<number, string>();
    const elements: { key: number[]; xml: string }[] = [];

    const rawXMin = asFiniteNumber(dependencyValues.xMin);
    const rawYMin = asFiniteNumber(dependencyValues.yMin);
    const rawXMax = asFiniteNumber(dependencyValues.xMax);
    const rawYMax = asFiniteNumber(dependencyValues.yMax);

    if ([rawXMin, rawYMin, rawXMax, rawYMax].some((x) => x === null)) {
        diagnostics.push(
            codedDiagnostic({
                type: "warning",
                code: "doenet-w0062",
            }),
        );
    }

    const graphBounds: GraphBounds =
        rawXMin === null ||
        rawYMin === null ||
        rawXMax === null ||
        rawYMax === null
            ? [-10, -10, 10, 10]
            : [rawXMin, rawYMin, rawXMax, rawYMax];

    let dimensionWidth = asFiniteNumber(dependencyValues.width?.size);
    if (dimensionWidth === null || dimensionWidth <= 0) {
        diagnostics.push(
            codedDiagnostic({
                type: "warning",
                code: "doenet-w0063",
            }),
        );
        dimensionWidth = 425;
    }

    let diagramAspectRatio = asFiniteNumber(dependencyValues.aspectRatio);
    if (diagramAspectRatio === null || diagramAspectRatio <= 0) {
        diagnostics.push(
            codedDiagnostic({
                type: "warning",
                code: "doenet-w0064",
            }),
        );
        diagramAspectRatio = 1;
    }

    const dimensionHeight = dimensionWidth / diagramAspectRatio;
    const graphDimensions: GraphDimensions = [dimensionWidth, dimensionHeight];

    for (const descendant of unsupported ?? []) {
        pushWarning({
            diagnostics,
            code: "doenet-w0084",
            args: { subject: warningSubjectForDescendant(descendant) },
            position: descendant?.position,
        });
    }

    for (const [index, descendant] of descendants.entries()) {
        const converted = convertGraphicalDescendantToPrefigure({
            descendant,
            index,
            usedHandles,
            diagnostics,
            graphBounds,
            graphDimensions,
            darkMode,
        });
        if (converted) {
            elements.push({
                key: paintingKey(descendant, index),
                xml: converted.xml,
            });

            if (Number.isFinite(descendant.componentIdx)) {
                handleByComponentIdx.set(
                    descendant.componentIdx as number,
                    converted.handle,
                );
            }
        }
    }

    elements.sort((a, b) => compareKeys(a.key, b.key));

    const graphDescendantComponentIndices = new Set(
        (dependencyValues.allDescendants ?? [])
            .map((x) => x.componentIdx)
            .filter((x): x is number => Number.isFinite(x)),
    );

    const xMin = formatNumber(graphBounds[0]);
    const yMin = formatNumber(graphBounds[1]);
    const xMax = formatNumber(graphBounds[2]);
    const yMax = formatNumber(graphBounds[3]);
    const bbox = `(${xMin},${yMin},${xMax},${yMax})`;

    const widthText = formatNumber(dimensionWidth) ?? "425";
    const heightText = formatNumber(dimensionHeight) ?? "425";
    const dimensions = `(${widthText},${heightText})`;

    const gridElement = gridElementFromGrid({
        grid: dependencyValues.grid,
        graphBounds,
        darkMode,
        diagnostics,
    });

    let axesElement = "";
    const axesMode = axisModeFromVisibility(dependencyValues);

    if (axesMode) {
        pushUnsupportedAxisPositionWarnings({ dependencyValues, diagnostics });
        axesElement = axesElementFromLabels({
            dependencyValues,
            axesMode,
            darkMode,
        });
    }

    const annotationsElement = convertDoenetMLAnnotationsToPreFigureXml({
        annotations,
        diagnostics,
        handleByComponentIdx,
        graphComponentIdx,
        graphDescendantComponentIndices,
        functionToCurveComponentIdx,
    });

    const xml = `<diagram dimensions="${escapeXml(dimensions)}"><coordinates bbox="${escapeXml(bbox)}">${gridElement}${axesElement}${elements.map(({ xml }) => xml).join("")}</coordinates>${annotationsElement}</diagram>`;

    return { xml, diagnostics };
}
