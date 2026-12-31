import {
    createStableHandle,
    pushWarning,
    warningSubjectForDescendant,
} from "./common";
import { styleAttributes, resolveSelectedStyleForTheme } from "./style";
import { convertPointToPrefigure } from "./components/point";
import {
    convertLineToPrefigure,
    convertLineSegmentToPrefigure,
    convertRayToPrefigure,
} from "./components/line";
import { convertVectorToPrefigure } from "./components/vector";
import { convertCircleToPrefigure } from "./components/circle";
import {
    convertPolylineToPrefigure,
    convertPolygonToPrefigure,
} from "./components/polygon";
import { convertAngleToPrefigure } from "./components/angle";
import { convertCurveToPrefigure } from "./components/curve";
import { convertRegionBetweenCurvesToPrefigure } from "./components/regionBetweenCurves";
import {
    convertSlopeFieldToPrefigure,
    convertVectorFieldToPrefigure,
} from "./components/field";
import {
    GRAPH_TEXT_CONTENT_VARIABLES,
    graphTextConverter,
} from "./components/text";
import type {
    Converter,
    Descendant,
    GraphBounds,
    GraphDimensions,
    PrefigureStateValues,
} from "./types";
import type { DiagnosticRecord } from "../diagnostics/types";

const FILLED_COMPONENT_TYPES = new Set([
    "circle",
    "polygon",
    "triangle",
    "rectangle",
]);

const NO_FILL_COMPONENT_TYPES = new Set([
    "polyline",
    "angle",
    "curve",
    "slopeField",
    "vectorField",
]);

function styleIncludesFill(
    componentType: string,
    sv: PrefigureStateValues,
): boolean {
    if (FILLED_COMPONENT_TYPES.has(componentType)) {
        return Boolean(sv.filled);
    }

    return !NO_FILL_COMPONENT_TYPES.has(componentType);
}

const convertByComponentType: Record<string, Converter> = {
    point: convertPointToPrefigure,
    line: convertLineToPrefigure,
    lineSegment: convertLineSegmentToPrefigure,
    ray: convertRayToPrefigure,
    vector: convertVectorToPrefigure,
    circle: convertCircleToPrefigure,
    polyline: convertPolylineToPrefigure,
    polygon: convertPolygonToPrefigure,
    angle: convertAngleToPrefigure,
    curve: convertCurveToPrefigure,
    regionBetweenCurves: convertRegionBetweenCurvesToPrefigure,
    slopeField: convertSlopeFieldToPrefigure,
    vectorField: convertVectorFieldToPrefigure,
    endpoint: convertPointToPrefigure,
    equilibriumPoint: convertPointToPrefigure,
    triangle: convertPolygonToPrefigure,
    rectangle: convertPolygonToPrefigure,
    ...Object.fromEntries(
        Object.keys(GRAPH_TEXT_CONTENT_VARIABLES).map((componentType) => [
            componentType,
            graphTextConverter(componentType),
        ]),
    ),
};

interface ConvertGraphicalDescendantArgs {
    descendant: Descendant;
    index: number;
    usedHandles: Set<string>;
    diagnostics: DiagnosticRecord[];
    graphBounds: GraphBounds;
    graphDimensions: GraphDimensions;
    darkMode: boolean;
}

/**
 * Converts a single graphical descendant into a PreFigure element string.
 *
 * This dispatcher centralizes three concerns:
 * - style extraction shared by most components,
 * - routing to component-specific converter functions through one shared
 *   converter signature, even when a specific converter ignores `styleAttrs`,
 * - consistent warning behavior for unsupported/invalid descendants.
 */
export function convertGraphicalDescendantToPrefigure({
    descendant,
    index,
    usedHandles,
    diagnostics,
    graphBounds,
    graphDimensions,
    darkMode,
}: ConvertGraphicalDescendantArgs): { xml: string; handle: string } | null {
    const sv: PrefigureStateValues = {
        ...(descendant?.stateValues ?? {}),
        graphBounds,
        graphDimensions,
        darkMode,
    };

    // Swap in dark-mode colors once, here, so every downstream converter and the
    // shared styleAttributes call below emit theme-appropriate colors.
    sv.selectedStyle = resolveSelectedStyleForTheme(sv.selectedStyle, darkMode);

    if (sv.hidden) {
        return null;
    }

    const warningPrefix = warningSubjectForDescendant(descendant);
    const warningPosition = descendant?.position;
    const handle = createStableHandle(descendant, index, usedHandles);
    const styleAttrs = styleAttributes({
        selectedStyle: sv.selectedStyle,
        diagnostics,
        warningPrefix,
        warningPosition,
        includeFill: styleIncludesFill(descendant.componentType, sv),
    });

    const converter =
        convertByComponentType[descendant.textType ?? descendant.componentType];
    if (!converter) {
        pushWarning({
            diagnostics,
            code: "doenet-w0084",
            args: { subject: warningPrefix },
            position: warningPosition,
        });
        return null;
    }

    const diagnosticsCountBeforeConvert = diagnostics.length;
    const body = converter({
        sv,
        handle,
        styleAttrs,
        diagnostics,
        warningPrefix,
        warningPosition,
    });

    if (!body) {
        // If conversion failed and the failed converter call did not emit any
        // diagnostics, add one generic fallback warning.
        if (diagnostics.length === diagnosticsCountBeforeConvert) {
            pushWarning({
                diagnostics,
                code: "doenet-w0085",
                args: { subject: warningPrefix },
                position: warningPosition,
            });
        }
        return null;
    }

    return {
        xml: body,
        handle,
    };
}
