import type { DiagnosticArgs, DiagnosticCode } from "@doenet/i18n";
import type { DiagnosticRecord, Position } from "../diagnostics/types";

export type Point = [number, number];

export type GraphBounds = [number, number, number, number];

export type GraphDimensions = [number, number];

export interface Bounds {
    xMin: number;
    yMin: number;
    xMax: number;
    yMax: number;
}

export interface Dimensions {
    width: number;
    height: number;
}

/** Arguments to {@link pushWarning}: a code, not a finished sentence. */
export interface PushDiagnosticArgs {
    diagnostics: DiagnosticRecord[];
    code: DiagnosticCode;
    args?: DiagnosticArgs;
    position?: Position;
}

export type UsedHandles = Set<string>;

export interface SelectedStyle {
    lineColor?: string;
    lineColorWord?: string;
    lineWidth?: number;
    fillColor?: string;
    fillColorWord?: string;
    lineOpacity?: number;
    fillOpacity?: number;
    fillPatternOpacity?: number;
    lineStyle?: string;
    fillStyle?: string;
    markerStyle?: string;
    markerSize?: number;
    markerColor?: string;
    markerColorWord?: string;
    markerOpacity?: number;
    [key: string]: unknown;
}

export interface CurveFunctionDefinition {
    functionType?: unknown;
    formula?: unknown;
    variables?: unknown;
    [key: string]: unknown;
}

export interface PrefigureStateValues extends Record<string, unknown> {
    selectedStyle?: SelectedStyle;
    label?: string;
    labelHasLatex?: boolean;
    labelPosition?: string;
    hidden?: boolean;
    open?: boolean;
    filled?: boolean;
    swapPointOrder?: boolean;
    numericalXs?: unknown;
    numericalPoints?: unknown;
    numericalEndpoints?: unknown;
    numericalEndpoint?: unknown;
    numericalThroughpoint?: unknown;
    numericalCenter?: unknown;
    numericalRadius?: unknown;
    numericalVertices?: unknown;
    curveType?: unknown;
    fDefinitions?: unknown;
    parMin?: unknown;
    parMax?: unknown;
    flipFunction?: unknown;
    boundaryValues?: unknown;
    flipFunctions?: unknown;
    haveFunctions?: unknown;
    numericalThroughPoints?: unknown;
    periodic?: unknown;
    extrapolateBackward?: unknown;
    extrapolateForward?: unknown;
    graphBounds?: GraphBounds;
    graphDimensions?: GraphDimensions;
    /** Whether the document is drawn in its dark theme. */
    darkMode?: boolean;
    /**
     * Where each attribute a warning may be about is written, by name; where
     * it isn't, the warning is at the element.
     */
    attributePositions?: Record<string, Position | undefined>;
    /** Whether a field's `lineOpacity` is an author's, not its style's own. */
    lineOpacityWritten?: boolean;
    /** Where what gives a curve its label is written. */
    labelWrittenAt?: Position | null;
    lineLabelLocationOverride?: number;
    lineLabelAlignmentLocationOverride?: number;
    lineLabelAbsoluteEndpointOffset?: boolean;
}

export interface Descendant {
    componentType: string;
    /**
     * For a graph text, the text-like type it is drawn as, which may be one
     * its `componentType` inherits from (see `graphTextType`).
     */
    textType?: string;
    /** For a list entry, the list's `componentIdx` and the entry's index. */
    listIdx?: number;
    listEntryIndex?: number;
    componentName?: string;
    componentIdx?: number;
    position?: Position;
    /**
     * Its place in the order written, for what overlaps
     * (`graph.painting-order`), where that isn't its place among the
     * descendants, which its handle is numbered by.
     */
    paintOrder?: number;
    stateValues?: Record<string, unknown>;
}

export interface AnnotationRefResolution {
    componentIdx?: number;
    unresolvedPath?: unknown;
    listEntry?: { componentIdx: number; listIdx: number; entryIndex: number };
    position?: Position;
}

// Produced by the JS worker-side Annotation component before being consumed by
// the TS prefigure conversion pipeline.
export interface AnnotationNode {
    componentIdx?: number;
    componentName?: string;
    text?: string;
    speech?: string;
    sonify?: boolean;
    circular?: boolean;
    hasRefAttribute?: boolean;
    refResolutions?: AnnotationRefResolution[];
    children?: AnnotationNode[];
}

export interface AnnotationContainerChild extends Descendant {
    stateValues?: {
        annotationSubtrees?: AnnotationNode[];
    };
}

export interface ConverterWarningContext {
    diagnostics: DiagnosticRecord[];
    warningPrefix: string;
    warningPosition?: Position;
}

export interface ConverterArgs extends ConverterWarningContext {
    sv: PrefigureStateValues;
    handle: string;
    styleAttrs: string[];
}

export type Converter = (args: ConverterArgs) => string | null;

export interface GraphDependencyValues extends Record<string, unknown> {
    xMin?: unknown;
    yMin?: unknown;
    xMax?: unknown;
    yMax?: unknown;
    width?: { size?: unknown } | null;
    aspectRatio?: unknown;
    /** `"none"`, `"medium"`, `"dense"`, or `[dx, dy]`. */
    grid?: unknown;
    displayXAxis?: unknown;
    displayYAxis?: unknown;
    /** `"full"`, `"positiveOnly"` or `"negativeOnly"`. */
    xAxisPortion?: unknown;
    yAxisPortion?: unknown;
    xLabel?: unknown;
    xLabelHasLatex?: unknown;
    xLabelPosition?: unknown;
    yLabel?: unknown;
    yLabelHasLatex?: unknown;
    yLabelPosition?: unknown;
    effectiveRenderer?: unknown;
    haveGraphParent?: unknown;
    allGraphicalDescendants?: Descendant[];
    allDescendants?: Descendant[];
    annotationsChildren?: AnnotationContainerChild[];
    curveDescendants?: Descendant[];
    curveDescendantComponentIndices?: number[];
    functionToCurveComponentIdx?: Record<number, number>;
    document?: { stateValues?: { theme?: "dark" | "light" } } | null;
}
