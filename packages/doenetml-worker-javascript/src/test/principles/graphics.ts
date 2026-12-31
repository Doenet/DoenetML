/**
 * What a graph draws, as the cases check it (`renders` in
 * `docs/principles/README.md`, "Cases"): one description per drawn
 * component, the same for every core, made from the props a core sends the
 * component's element in its flat DAST (`HeadlessCore.getFlatDast`).
 *
 * A description says what a reader sees, not how a core spells it: a
 * point's coordinates as numbers, its label as typeset, its style as
 * resolved (colors, marker shape and size, whether it is filled), not its
 * `styleNumber`, and whether the reader can drag it. What a core doesn't
 * send is read as its renderer draws it without it: no label (`""`, no
 * math), the default `labelPosition` (which the cells core sends only when
 * it differs), and `movable` from `draggable` (a core that sends no
 * `movable`). A style a core doesn't send is `undefined` in the
 * description, so a check of a style field fails, saying it isn't sent.
 *
 * A point, a vector, a line, a line segment, a ray, a circle, a polygon
 * (with a triangle, a rectangle and a regular polygon, each its own kind),
 * a polyline, a cobweb, an angle, a curve (a function's) and a legend have
 * descriptions so far, and so has a graph itself (`describeGraph`, with its `description`, which `runCase` reads
 * with `./descriptions.ts`, and its `shortDescription` and `decorative`),
 * drawn outside a graph; a graph drawn in a graph
 * is described by its kind. A slope field, a vector field and a pegboard are
 * described by `./fields.ts`. Every other element drawn in a graph is
 * described by its kind alone (`kindOf`).
 */
import me from "math-expressions";
import {
    CHECK_WORK_FIELDS,
    CORRECTNESS_FIELDS,
    cssSize,
    PRESENTATION_FIELDS,
    type CheckWork,
    type CorrectnessDescription,
} from "./correctness";
import { describeShortDescription } from "./descriptions";
import { showsMatch } from "./shows";
import { createFunctionFromDefinition } from "@doenet/utils";
import {
    FIELD_FIELDS,
    describeField,
    marksDifferences,
    type FieldDescription,
    type LatticeDescription,
} from "./fields";
import type {
    HeadlessFlatDast,
    HeadlessFlatDastContent,
    HeadlessFlatDastElement,
    HeadlessFlatDastError,
} from "@doenet/utils";

/** The style of a point as a reader sees it, in the light theme and the
 * dark one. */
export type PointStyle = {
    markerColor?: string;
    markerColorDarkMode?: string;
    markerStyle?: string;
    markerSize?: number;
    /** Whether the marker is drawn filled: not when it is drawn open (an
     * open endpoint, `markerFilled="false"`), nor when its shape has no
     * inside (`cross`, `plus`). */
    filled?: boolean;
    markerOpacity?: number;
    /** The color of its label's text, when it has a label: the marker's
     * color with `applyStyleToLabel`, else its label's style's text
     * color. */
    labelColor?: string;
    labelColorDarkMode?: string;
};

export type PointDescription = {
    kind: "point";
    /** Its coordinates, `null` for one that is not a number (not drawn). */
    coords: (number | null)[];
    /** Its label as typeset, math in `\(…\)`; `""` when it has none. */
    label: string;
    labelHasLatex: boolean;
    labelPosition: string;
    /** Whether a reader can drag it. */
    movable: boolean;
    style: PointStyle;
};

/** The style of a vector as a reader sees it, in the light theme and the
 * dark one: its arrow's stroke and its label's text. */
export type VectorStyle = {
    lineColor?: string;
    lineColorDarkMode?: string;
    lineWidth?: number;
    /** How the stroke is drawn: `solid`, `dashed` or `dotted` (the
     * renderer's `styleToDash`; any other line style is drawn solid). */
    lineStyle?: string;
    lineOpacity?: number;
    /** The color of its label's text, when it has a label: the line's
     * color with `applyStyleToLabel`, else its label's style's text
     * color. */
    labelColor?: string;
    labelColorDarkMode?: string;
};

export type VectorDescription = {
    kind: "vector";
    /** Its tail and its head, numbers, `null` for a coordinate that is not
     * a number. The arrow is drawn only when each has two coordinates,
     * every one a number. */
    tail: (number | null)[];
    head: (number | null)[];
    /** Its label as typeset, math in `\(…\)`; `""` when it has none. */
    label: string;
    labelHasLatex: boolean;
    /** Where the label sits along the arrow, `center` by default. */
    labelPosition: string;
    /** Whether a reader can drag the whole vector, its arrow. */
    movable: boolean;
    /** Whether a reader can drag its head, and its tail, alone: each is
     * drawn with a handle a reader drags. */
    headMovable: boolean;
    tailMovable: boolean;
    style: VectorStyle;
};

/** The style of a line-like object as a reader sees it, in the light theme
 * and the dark one: its stroke, its fill when it is filled, and its label's
 * text. */
export type LineLikeStyle = {
    lineColor?: string;
    lineColorDarkMode?: string;
    lineWidth?: number;
    /** How the stroke is drawn: `solid`, `dashed` or `dotted` (the
     * renderer's `styleToDash`; any other line style is drawn solid). */
    lineStyle?: string;
    lineOpacity?: number;
    /** Its fill, only when it is filled (a circle's or a polygon's). */
    fillColor?: string;
    fillColorDarkMode?: string;
    fillOpacity?: number;
    /** The color of its label's text, when it has a label: the line's
     * color with `applyStyleToLabel`, else its label's style's text
     * color. */
    labelColor?: string;
    labelColorDarkMode?: string;
};

/** What every line-like description has: its label, whether a reader can
 * drag it whole, and its style. */
type LineLikeCommon = {
    /** Its label as typeset, math in `\(…\)`; `""` when it has none. */
    label: string;
    labelHasLatex: boolean;
    /** Whether a reader can drag it whole. */
    movable: boolean;
    style: LineLikeStyle;
};

export type LineDescription = LineLikeCommon & {
    kind: "line";
    /** The two points it is drawn through, as the core sends them. */
    points: (number | null)[][];
    /** Where the label sits along it, `center` by default. */
    labelPosition: string;
};

export type LineSegmentDescription = LineLikeCommon & {
    kind: "lineSegment";
    endpoints: (number | null)[][];
    labelPosition: string;
    /** Whether a reader can drag an endpoint alone (both or neither). */
    endpointsMovable: boolean;
};

export type RayDescription = LineLikeCommon & {
    kind: "ray";
    endpoint: (number | null)[];
    /** A point it passes through, beyond its endpoint. */
    through: (number | null)[];
    labelPosition: string;
};

export type CircleDescription = LineLikeCommon & {
    kind: "circle";
    center: (number | null)[];
    /** Its radius. The JavaScript renderer draws the circle only when its
     * center is two numbers and its radius is more than 0; it is
     * described all the same. */
    radius: number | null;
    filled: boolean;
};

/** An angle's style: its arc's line color and its fill, and its label's text
 * color, when it has a label. Its renderer reads no width, dash or line
 * opacity. */
export type AngleStyle = Pick<
    LineLikeStyle,
    | "lineColor"
    | "lineColorDarkMode"
    | "fillColor"
    | "fillColorDarkMode"
    | "fillOpacity"
    | "labelColor"
    | "labelColorDarkMode"
>;

export type AngleDescription = {
    kind: "angle";
    /** The point its arc is centered at. */
    vertex: (number | null)[];
    /** The directions of its two sides, in degrees counterclockwise from the
     * positive x-axis, from 0 up to 360: its arc is drawn counterclockwise
     * from the first to the second. `null` when it isn't drawn, since a side
     * has no direction. */
    arc: [number, number] | null;
    /** The radius of its arc. */
    radius: number | null;
    /** Whether it is drawn as a right angle, a square in place of the arc. */
    square: boolean;
    label: string;
    labelHasLatex: boolean;
    style: AngleStyle;
};

/** A polygon's description, and a triangle's, a rectangle's and a regular
 * polygon's (each its own kind, drawn by the polygon's renderer). */
export type PolygonDescription = LineLikeCommon & {
    kind: string;
    vertices: (number | null)[][];
    filled: boolean;
    /** Whether a reader can drag each vertex alone, one entry per vertex:
     * whether it is drawn with a handle a reader drags. */
    verticesMovable: boolean[];
};

export type PolylineDescription = LineLikeCommon & {
    kind: "polyline";
    vertices: (number | null)[][];
    verticesMovable: boolean[];
};

/** A `<cobwebPolyline>`'s: the path through its vertices, with the curve of
 * its function and the diagonal, which every cobweb draws. */
export type CobwebDescription = {
    kind: "cobwebPolyline";
    vertices: (number | null)[][];
    label: string;
    labelHasLatex: boolean;
    /** Whether a reader can drag its last vertex, the one drawn with a
     * handle; `false` with no vertex. */
    lastVertexMovable: boolean;
    /** What its last vertex is labeled with, `(x_{0}, x_{1})`; `""` when
     * its handle, which the label is on, isn't drawn. */
    lastVertexLabel: string;
    /** The heights its function's curve is drawn at. */
    passesThrough: CurveHeights;
    /** The path's stroke: its color, width and line style, all that its
     * renderer (`cobwebPolyline.tsx`) reads of its style. */
    style: Pick<LineLikeStyle, "lineColor" | "lineWidth" | "lineStyle">;
};

/** Where a curve is drawn: the `y` it passes through at `x`, `null` where
 * it isn't drawn; `undefined` where what a core sends can't tell. */
export type CurveHeights = (x: number) => number | null | undefined;

/** Where a curve that isn't the graph of a function of `x` is drawn (a
 * spline through points, a parametrized curve, a function's with
 * `flipFunction`): the points along it, in order, with `null` where it is
 * broken. */
export type CurvePath = ([number, number] | null)[];

/** A curve's description: a function's, drawn over its domain, or a
 * `<curve>`'s of any kind. */
export type CurveDescription = {
    kind: "curve";
    /** Its label as typeset, math in `\(…\)`; `""` when it has none. */
    label: string;
    labelHasLatex: boolean;
    labelPosition: string;
    style: LineLikeStyle;
    /** The `x` range a function's curve is drawn over, its domain within
     * the graph: `null` for an end at or past the graph's edge, so a
     * curve over the whole line is `[null, null]` whatever the graph's
     * bounds; `null` when it is drawn over no `x` range within the graph
     * (its domain is past the graph's edge, or empty); `undefined` when
     * what a core sends doesn't give it. */
    extent: [number | null, number | null] | null | undefined;
    /** The heights it is drawn at, or the path of one that isn't the graph
     * of a function of `x`, which a check of `passesThrough`, a
     * list of points `[x, y]` (`y` `null` where it isn't drawn), reads. */
    passesThrough: CurveHeights | CurvePath;
    /** The handles on a spline's control points, one entry per point it
     * goes through (`controlHandles`). */
    handles: ReturnType<typeof controlHandles>;
};

/** What is placed in a graph at an anchor: a text, a math, a number, a
 * label, an input, a button or an image. */
export type AnchoredDescription = {
    kind: string;
    /** Where it is anchored, `null` for a coordinate that is not a number,
     * or for an anchor that is not a point. */
    anchor: (number | null)[] | null;
    /** Which side of the anchor it is drawn on, in lowercase (`center` by
     * default). */
    positionFromAnchor: string;
    /** What it shows, as `shows` writes it. */
    text: string;
    /** Whether a reader can drag it. */
    movable: boolean;
};

/** What a graph itself draws: its bounds, axes, grid, border, size, and
 * whether a reader can pan and zoom it. */
export type GraphDescription = {
    kind: "graph";
    /** The visible ranges, `null` for a bound that is not a number. */
    xMin?: number | null;
    xMax?: number | null;
    yMin?: number | null;
    yMax?: number | null;
    /** Whether each axis is drawn, with tick marks, and with its ticks
     * numbered. */
    xAxis?: boolean;
    yAxis?: boolean;
    /** Which part of each axis is drawn, `full`, `positiveOnly` or
     * `negativeOnly`; `undefined` when not sent. Says nothing of an axis
     * that isn't drawn. */
    xAxisPortion?: string;
    yAxisPortion?: string;
    xTicks?: boolean;
    yTicks?: boolean;
    xTickLabels?: boolean;
    yTickLabels?: boolean;
    /** Each axis's label as typeset, math in `\(…\)`; `""` when it has
     * none, or when its axis isn't drawn (the renderers draw the label on
     * the axis). */
    xLabel: string;
    xLabelHasLatex: boolean;
    yLabel: string;
    yLabelHasLatex: boolean;
    /** Where the labels are drawn, in lowercase: `right` or `left`; `top`
     * or `bottom`, aligned `left` or `right`. */
    xLabelPosition: string;
    yLabelPosition: string;
    yLabelAlignment: string;
    /** `none`, `medium`, `dense`, or the spacings `[dx, dy]`. */
    grid?: string | (number | null)[];
    /** What draws it, `doenet` or `prefigure` (what PreFigure draws of it is
     * `./prefigureGraphs.ts`'s). */
    renderer: string;
    border?: boolean;
    /** Whether a reader can pan and zoom it, and whether the zoom buttons
     * are drawn. */
    navigable: boolean;
    navigationBar: boolean;
    /** The CSS width it is drawn at, `425px`. */
    width?: string;
    /** Its width over its height, `null` when not a number. */
    aspectRatio?: number | null;
    displayMode?: string;
    horizontalAlign?: string;
    /** The text of the `<description>` it is drawn with, `""` when it has
     * none (`./descriptions.ts`). */
    description?: string;
    /** What it is named by, the text of its `<shortDescription>`, `""`
     * with none, `undefined` when not sent; and whether it is drawn as
     * decoration, `false` when not sent (`./descriptions.ts`). */
    shortDescription?: string;
    decorative?: boolean;
};

/** The style of a legend entry's swatch, as sent: a line's stroke, a
 * marker's, or a rectangle's stroke and, when it is filled, its fill. */
export type LegendSwatchStyle = {
    lineColor?: string;
    lineColorDarkMode?: string;
    lineWidth?: number;
    lineStyle?: string;
    lineOpacity?: number;
    markerStyle?: string;
    markerColor?: string;
    markerColorDarkMode?: string;
    markerSize?: number;
    filled?: boolean;
    fillColor?: string;
    fillColorDarkMode?: string;
    fillOpacity?: number;
};

export type LegendEntry = {
    /** `line`, `marker` or `rectangle`. */
    swatch?: string;
    label: string;
    labelHasLatex: boolean;
    style: LegendSwatchStyle;
};

/** What a legend draws: one entry per label drawn, in order, in a corner
 * of the graph. */
export type LegendDescription = {
    kind: "legend";
    position: string;
    boxed: boolean;
    entries: LegendEntry[];
};

/** A component drawn in a graph that has no description yet: its kind. */
export type KindOnly = { kind: string };

export type GraphicalDescription =
    | PointDescription
    | VectorDescription
    | LineDescription
    | LineSegmentDescription
    | RayDescription
    | CircleDescription
    | PolygonDescription
    | PolylineDescription
    | CobwebDescription
    | AngleDescription
    | CurveDescription
    | GraphDescription
    | LegendDescription
    | LatticeDescription
    | FieldDescription
    | AnchoredDescription
    | KindOnly;

/** The fields a `renders` check may name for a point, and in its
 * `style`. */
export const POINT_FIELDS = new Set([
    "kind",
    "coords",
    "label",
    "labelHasLatex",
    "labelPosition",
    "movable",
    "style",
]);
export const POINT_STYLE_FIELDS = new Set([
    "markerColor",
    "markerColorDarkMode",
    "markerStyle",
    "markerSize",
    "filled",
    "markerOpacity",
    "labelColor",
    "labelColorDarkMode",
]);

/** The fields a `renders` check may name for a vector, and in its
 * `style`. */
export const VECTOR_FIELDS = new Set([
    "kind",
    "tail",
    "head",
    "label",
    "labelHasLatex",
    "labelPosition",
    "movable",
    "headMovable",
    "tailMovable",
    "style",
]);
export const VECTOR_STYLE_FIELDS = new Set([
    "lineColor",
    "lineColorDarkMode",
    "lineWidth",
    "lineStyle",
    "lineOpacity",
    "labelColor",
    "labelColorDarkMode",
]);

/** The fields of every line-like description, and of its style. */
const LINE_LIKE_FIELDS = ["kind", "label", "labelHasLatex", "movable", "style"];
const LINE_STYLE_FIELDS = [
    "lineColor",
    "lineColorDarkMode",
    "lineWidth",
    "lineStyle",
    "lineOpacity",
    "labelColor",
    "labelColorDarkMode",
];
const FILL_STYLE_FIELDS = ["fillColor", "fillColorDarkMode", "fillOpacity"];

/** The fields a `renders` check may name for a line, a line segment, a
 * ray, a circle, a polygon and a polyline. */
export const LINE_FIELDS = new Set([
    ...LINE_LIKE_FIELDS,
    "points",
    "labelPosition",
]);
export const LINE_SEGMENT_FIELDS = new Set([
    ...LINE_LIKE_FIELDS,
    "endpoints",
    "labelPosition",
    "endpointsMovable",
]);
export const RAY_FIELDS = new Set([
    ...LINE_LIKE_FIELDS,
    "endpoint",
    "through",
    "labelPosition",
]);
export const CIRCLE_FIELDS = new Set([
    ...LINE_LIKE_FIELDS,
    "center",
    "radius",
    "filled",
]);
export const POLYGON_FIELDS = new Set([
    ...LINE_LIKE_FIELDS,
    "vertices",
    "filled",
    "verticesMovable",
]);
export const POLYLINE_FIELDS = new Set([
    ...LINE_LIKE_FIELDS,
    "vertices",
    "verticesMovable",
]);
/** The fields a `renders` check may name for a cobweb. */
export const COBWEB_FIELDS = new Set([
    "kind",
    "vertices",
    "label",
    "labelHasLatex",
    "lastVertexMovable",
    "lastVertexLabel",
    "passesThrough",
    "style",
]);
/** The fields a check may name in a cobweb's `style`. */
export const COBWEB_STYLE_FIELDS = new Set([
    "lineColor",
    "lineWidth",
    "lineStyle",
]);
/** The fields a `renders` check may name for an angle, and in its `style`. */
export const ANGLE_FIELDS = new Set([
    "kind",
    "vertex",
    "arc",
    "radius",
    "square",
    "label",
    "labelHasLatex",
    "style",
]);
export const ANGLE_STYLE_FIELDS = new Set([
    "lineColor",
    "lineColorDarkMode",
    ...FILL_STYLE_FIELDS,
    "labelColor",
    "labelColorDarkMode",
]);
/** Which of the two controls of a point a spline goes through have a handle
 * (`controlHandles`). */
export const CURVE_HANDLES = ["none", "previous", "next", "both"] as const;
/** The fields a `renders` check may name for a curve. Whether a reader can
 * drag a function's curve is stated nowhere, so it has no `movable`. */
export const CURVE_FIELDS = new Set([
    "kind",
    "label",
    "labelHasLatex",
    "labelPosition",
    "style",
    "extent",
    "passesThrough",
    "handles",
]);
/** The fields of a line's, a line segment's, a ray's and a polyline's
 * style; and of a circle's and a polygon's, which have a fill. */
export const LINE_LIKE_STYLE_FIELDS = new Set(LINE_STYLE_FIELDS);
export const FILLED_STYLE_FIELDS = new Set([
    ...LINE_STYLE_FIELDS,
    ...FILL_STYLE_FIELDS,
]);

/** The fields a `renders` check may name for a graph itself. */
export const GRAPH_FIELDS = new Set([
    "kind",
    "xMin",
    "xMax",
    "yMin",
    "yMax",
    "xAxis",
    "yAxis",
    "xAxisPortion",
    "yAxisPortion",
    "xTicks",
    "yTicks",
    "xTickLabels",
    "yTickLabels",
    "xLabel",
    "xLabelHasLatex",
    "yLabel",
    "yLabelHasLatex",
    "xLabelPosition",
    "yLabelPosition",
    "yLabelAlignment",
    "grid",
    "renderer",
    "border",
    "navigable",
    "navigationBar",
    "width",
    "aspectRatio",
    "displayMode",
    "horizontalAlign",
    "description",
    "shortDescription",
    "decorative",
]);

/** The fields a `renders` check may name for a legend, for each of its
 * `entries`, and in an entry's `style`, by its swatch. */
export const LEGEND_FIELDS = new Set(["kind", "position", "boxed", "entries"]);
export const LEGEND_ENTRY_FIELDS = new Set([
    "swatch",
    "label",
    "labelHasLatex",
    "style",
]);
const SWATCH_LINE_FIELDS = [
    "lineColor",
    "lineColorDarkMode",
    "lineWidth",
    "lineStyle",
    "lineOpacity",
];
export const SWATCH_STYLE_FIELDS: Record<string, Set<string>> = {
    line: new Set(SWATCH_LINE_FIELDS),
    marker: new Set([
        "markerStyle",
        "markerColor",
        "markerColorDarkMode",
        "markerSize",
    ]),
    rectangle: new Set([...SWATCH_LINE_FIELDS, "filled", ...FILL_STYLE_FIELDS]),
};
export const LEGEND_STYLE_FIELDS = new Set(
    Object.values(SWATCH_STYLE_FIELDS).flatMap((fields) => [...fields]),
);

/** The fields of what is placed at an anchor (`AnchoredDescription`). */
const ANCHORED_FIELDS = ["anchor", "positionFromAnchor", "text", "movable"];

/** The fields a `renders` check may name, of any description, and in a
 * `style`: what a check names is compared with the description of what is
 * drawn, which says which of them it has. */
export const RENDERS_FIELDS = new Set([
    ...ANCHORED_FIELDS,
    ...CORRECTNESS_FIELDS,
    ...PRESENTATION_FIELDS,
    ...POINT_FIELDS,
    ...VECTOR_FIELDS,
    ...LINE_FIELDS,
    ...LINE_SEGMENT_FIELDS,
    ...RAY_FIELDS,
    ...CIRCLE_FIELDS,
    ...POLYGON_FIELDS,
    ...POLYLINE_FIELDS,
    ...COBWEB_FIELDS,
    ...ANGLE_FIELDS,
    ...CURVE_FIELDS,
    ...GRAPH_FIELDS,
    ...LEGEND_FIELDS,
    ...FIELD_FIELDS,
]);
export const RENDERS_STYLE_FIELDS = new Set([
    ...POINT_STYLE_FIELDS,
    ...VECTOR_STYLE_FIELDS,
    ...FILLED_STYLE_FIELDS,
]);
export { CHECK_WORK_FIELDS };
/** The fields that are the coordinates of one point, a list of numbers. */
export const COORDINATE_FIELDS = new Set([
    "anchor",
    "coords",
    "tail",
    "head",
    "endpoint",
    "through",
    "center",
    "vertex",
]);
/** The fields that are lists of points, each a list of numbers. */
export const POINT_LIST_FIELDS = new Set(["points", "endpoints", "vertices"]);
/** The fields that are lists of booleans, one per vertex. */
export const BOOLEAN_LIST_FIELDS = new Set(["verticesMovable"]);

type Element = HeadlessFlatDastElement | HeadlessFlatDastError;

function propsOf(element: Element): Record<string, any> {
    return (element.data?.props as Record<string, any> | undefined) ?? {};
}

/** A coordinate as both cores send it, `{ math_object: "1.5" }`, as a
 * number; `null` when it is not one. */
function coordinate(sent: unknown): number | null | undefined {
    if (sent === undefined) return undefined;
    const text =
        typeof sent === "object" && sent !== null && "math_object" in sent
            ? String((sent as any).math_object)
            : String(sent);
    const n = Number(text);
    return Number.isFinite(n) ? n : null;
}

/** What a point's element draws. */
export function describePoint(props: Record<string, any>): PointDescription {
    const coords: (number | null)[] = [];
    for (const name of ["x", "y", "z"]) {
        const c = coordinate(props[name]);
        if (c === undefined) break;
        coords.push(c);
    }
    const label =
        typeof props.labelForGraph === "string"
            ? unescapedLabel(props.labelForGraph)
            : "";
    const selected = props.selectedStyle as Record<string, any> | undefined;
    const style: PointStyle = {};
    if (selected) {
        style.markerColor = selected.markerColor;
        style.markerColorDarkMode = selected.markerColorDarkMode;
        // `triangleup` is the renderer's own name for `triangle`, the same
        // shape (`normalizePointStyle`), so a reader sees one marker.
        style.markerStyle =
            selected.markerStyle === "triangleup"
                ? "triangle"
                : selected.markerStyle;
        style.markerSize = selected.markerSize;
        style.markerOpacity = selected.markerOpacity;
        // As the renderer draws it (`point.tsx`): an `open` of its own
        // (an endpoint's) decides, else `markerFilled`; a cross or a plus
        // has no inside to fill.
        style.filled = !(
            props.open === true ||
            (props.open === undefined && selected.markerFilled === false) ||
            ["cross", "plus"].includes(selected.markerStyle)
        );
        if (label !== "") {
            const textStyle = props.applyStyleToLabel
                ? {
                      textColor: selected.markerColor,
                      textColorDarkMode: selected.markerColorDarkMode,
                  }
                : (props.labelTextStyle as Record<string, any> | undefined);
            style.labelColor = textStyle?.textColor;
            style.labelColorDarkMode = textStyle?.textColorDarkMode;
        }
    }
    return {
        kind: "point",
        coords,
        label,
        labelHasLatex: props.labelHasLatex === true,
        labelPosition: String(
            props.labelPosition ?? "upperright",
        ).toLowerCase(),
        // What the core computed for its renderer; a core that sends no
        // `movable` is read as its renderer reads `draggable`.
        movable:
            typeof props.movable === "boolean"
                ? props.movable
                : props.draggable !== false,
        style,
    };
}

/** One end of a vector as a core sends it in `numericalEndpoints`: a list
 * of numbers, or a number for a vector of one dimension; `NaN` (or
 * anything not a finite number) is `null`. */
function endpoint(sent: unknown): (number | null)[] {
    const list = Array.isArray(sent) ? sent : sent === undefined ? [] : [sent];
    return list.map((c) =>
        typeof c === "number" && Number.isFinite(c) ? c : null,
    );
}

/** A label sent for a graph as it is drawn: the JavaScript core writes a `_`
 * and a `^` outside math as entities, so that the board shows them as written. */
function unescapedLabel(label: string): string {
    return label.replaceAll("&UnderBar;", "_").replaceAll("&Hat;", "^");
}

/** The label of a line-like object's element, and whether it has math. */
function labelOf(props: Record<string, any>): {
    label: string;
    labelHasLatex: boolean;
} {
    return {
        label:
            typeof props.labelForGraph === "string"
                ? unescapedLabel(props.labelForGraph)
                : "",
        labelHasLatex: props.labelHasLatex === true,
    };
}

/** What a vector's element draws, as its renderer (`vector.tsx`) draws it:
 * an arrow from its tail to its head, stroked in its style, its label
 * along it, and a handle at each end a reader can drag alone. The whole
 * arrow is dragged only when `draggable` holds and neither `fixed` nor
 * `fixLocation` does; an end, when its own `headDraggable` or
 * `tailDraggable` holds and neither `fixed` nor `fixLocation` does. A
 * core that sends neither `fixed` nor `fixLocation` is read as holding
 * neither, as its renderer reads it. */
export function describeVector(props: Record<string, any>): VectorDescription {
    const [tail, head] = Array.isArray(props.numericalEndpoints)
        ? props.numericalEndpoints
        : [];
    const { label, labelHasLatex } = labelOf(props);
    const held = props.fixed === true || props.fixLocation === true;
    const style: VectorStyle = lineLikeStyle(props, label, {});
    return {
        kind: "vector",
        tail: endpoint(tail),
        head: endpoint(head),
        label,
        labelHasLatex,
        labelPosition: String(props.labelPosition ?? "center").toLowerCase(),
        movable: props.draggable === true && !held,
        headMovable: props.headDraggable === true && !held,
        tailMovable: props.tailDraggable === true && !held,
        style,
    };
}

/** A line-like object's style as its renderer draws it: its stroke, as
 * `styleToDash` draws it (dashed, dotted, or else solid), its fill only
 * when `filled` holds, and its label's text color when it has a label.
 * `dashed` draws it dashed whatever its style, as the line's and the curve's
 * renderers draw an unstable equilibrium's (`styleToDash`).
 * `{}` from a core that sends no `selectedStyle`. */
function lineLikeStyle(
    props: Record<string, any>,
    label: string,
    { filled = false, dashed = false }: { filled?: boolean; dashed?: boolean },
): LineLikeStyle {
    const selected = props.selectedStyle as Record<string, any> | undefined;
    const style: LineLikeStyle = {};
    if (!selected) return style;
    style.lineColor = selected.lineColor;
    style.lineColorDarkMode = selected.lineColorDarkMode;
    style.lineWidth = selected.lineWidth;
    style.lineStyle = dashed
        ? "dashed"
        : selected.lineStyle === "dashed" || selected.lineStyle === "dotted"
          ? selected.lineStyle
          : selected.lineStyle === undefined
            ? undefined
            : "solid";
    style.lineOpacity = selected.lineOpacity;
    if (filled) {
        style.fillColor = selected.fillColor;
        style.fillColorDarkMode = selected.fillColorDarkMode;
        style.fillOpacity = selected.fillOpacity;
    }
    if (label !== "") {
        const textStyle = props.applyStyleToLabel
            ? {
                  textColor: selected.lineColor,
                  textColorDarkMode: selected.lineColorDarkMode,
              }
            : (props.labelTextStyle as Record<string, any> | undefined);
        style.labelColor = textStyle?.textColor;
        style.labelColorDarkMode = textStyle?.textColorDarkMode;
    }
    return style;
}

/** Whether `fixed` or `fixLocation` holds an object in place; a core that
 * sends neither is read as holding neither, as its renderer reads it. */
function held(props: Record<string, any>): boolean {
    return props.fixed === true || props.fixLocation === true;
}

/** Whether a reader can drag a line-like object whole: what the core
 * computed (`movable`), else not when `draggable` is `false` or it is held.
 * A core that sends no `draggable` is read as the prototype's renderer
 * reads it, draggable (it drags a line, a ray and a circle always). */
function movableWhole(props: Record<string, any>): boolean {
    if (typeof props.movable === "boolean") return props.movable;
    return props.draggable !== false && !held(props);
}

/** A list of points as a core sends it (`numericalVertices`), each a list
 * of numbers, `null` for a coordinate that is not a number. */
function pointList(sent: unknown): (number | null)[][] {
    return Array.isArray(sent) ? sent.map((p) => endpoint(p)) : [];
}

/** A number as a core sends it, `null` when it is not a finite number. */
function numberOrNull(sent: unknown): number | null {
    return typeof sent === "number" && Number.isFinite(sent) ? sent : null;
}

/** Which vertices a reader can drag alone, as the renderers draw their
 * handles: none when `verticesDraggable` is `false` or the object is held;
 * else those in `vertexIndicesDraggable`, where a core sends it (the
 * JavaScript core's regular polygon offers one), every vertex where it
 * doesn't. */
function verticesMovable(props: Record<string, any>, count: number): boolean[] {
    const any = props.verticesDraggable !== false && !held(props);
    const indices = Array.isArray(props.vertexIndicesDraggable)
        ? new Set(props.vertexIndicesDraggable as number[])
        : undefined;
    return Array.from(
        { length: count },
        (_, i) => any && (indices === undefined || indices.has(i)),
    );
}

/** What a line's element draws (`line.tsx`): a line through its two
 * points, stroked in its style, its label along
 * it, dragged whole; it has no handles. */
export function describeLine(props: Record<string, any>): LineDescription {
    const { label, labelHasLatex } = labelOf(props);
    return {
        kind: "line",
        points: pointList(props.numericalPoints),
        label,
        labelHasLatex,
        labelPosition: String(props.labelPosition ?? "center").toLowerCase(),
        movable: movableWhole(props),
        style: lineLikeStyle(props, label, { dashed: props.dashed === true }),
    };
}

/** What a line segment's element draws (`lineSegment.tsx`): a segment
 * between its endpoints, its label along it, dragged whole, and a handle at
 * each end a reader drags alone, unless `endpointsDraggable` is `false` or
 * it is held. */
export function describeLineSegment(
    props: Record<string, any>,
): LineSegmentDescription {
    const { label, labelHasLatex } = labelOf(props);
    return {
        kind: "lineSegment",
        endpoints: pointList(props.numericalEndpoints),
        label,
        labelHasLatex,
        labelPosition: String(props.labelPosition ?? "center").toLowerCase(),
        movable: movableWhole(props),
        endpointsMovable: props.endpointsDraggable !== false && !held(props),
        style: lineLikeStyle(props, label, {}),
    };
}

/** What a ray's element draws (`ray.tsx`): a ray from its endpoint through
 * its through point, its label along it, dragged whole; no handles. */
export function describeRay(props: Record<string, any>): RayDescription {
    const { label, labelHasLatex } = labelOf(props);
    return {
        kind: "ray",
        endpoint: endpoint(props.numericalEndpoint),
        through: endpoint(props.numericalThroughpoint),
        label,
        labelHasLatex,
        labelPosition: String(props.labelPosition ?? "center").toLowerCase(),
        movable: movableWhole(props),
        style: lineLikeStyle(props, label, {}),
    };
}

/** What a circle's element draws (`circle.tsx`): a circle about its center
 * with its radius, filled when `filled` holds, its label beside it (its
 * renderer reads no `labelPosition`), dragged whole; no handles. */
export function describeCircle(props: Record<string, any>): CircleDescription {
    const { label, labelHasLatex } = labelOf(props);
    const filled = props.filled === true;
    return {
        kind: "circle",
        center: endpoint(props.numericalCenter),
        radius: numberOrNull(props.numericalRadius),
        filled,
        label,
        labelHasLatex,
        movable: movableWhole(props),
        style: lineLikeStyle(props, label, { filled }),
    };
}

/** What a polygon's element draws (`polygon.tsx`), and a triangle's, a
 * rectangle's and a regular polygon's: a closed shape through its
 * vertices, filled when `filled` holds, its label beside it (no
 * `labelPosition`), dragged whole, and a handle at each vertex a reader
 * drags alone (`verticesMovable`). */
export function describePolygon(
    kind: string,
    props: Record<string, any>,
): PolygonDescription {
    const { label, labelHasLatex } = labelOf(props);
    const filled = props.filled === true;
    const vertices = pointList(props.numericalVertices);
    return {
        kind,
        vertices,
        filled,
        label,
        labelHasLatex,
        movable: movableWhole(props),
        verticesMovable: verticesMovable(props, vertices.length),
        style: lineLikeStyle(props, label, { filled }),
    };
}

/** What a polyline's element draws (`polyline.tsx`): an open path through
 * its vertices, its label beside it (no `labelPosition`), dragged whole,
 * and a handle at each vertex a reader drags alone. */
export function describePolyline(
    props: Record<string, any>,
): PolylineDescription {
    const { label, labelHasLatex } = labelOf(props);
    const vertices = pointList(props.numericalVertices);
    return {
        kind: "polyline",
        vertices,
        label,
        labelHasLatex,
        movable: movableWhole(props),
        verticesMovable: verticesMovable(props, vertices.length),
        style: lineLikeStyle(props, label, {}),
    };
}

/** The direction from `vertex` to `side`, in degrees counterclockwise from
 * the positive x-axis, `null` when either has a coordinate that isn't a
 * number, or they are the same point. */
function directionTo(
    vertex: (number | null)[],
    side: (number | null)[],
): number | null {
    const [vx, vy] = vertex;
    const [x, y] = side;
    if (vx == null || vy == null || x == null || y == null) return null;
    if (x === vx && y === vy) return null;
    return (Math.atan2(y - vy, x - vx) * 180) / Math.PI;
}

/** A direction in degrees from 0 up to 360; one within a rounding error of a
 * full turn is 0. */
function fullTurn(degrees: number): number {
    const turned = ((degrees % 360) + 360) % 360;
    return 360 - turned < 1e-9 ? 0 : turned;
}

/** How near a right angle JSXGraph draws the square, in degrees: its default
 * `orthoSensitivity`, 1, and its rounding, `Mat.eps`, so 89 and 91 degrees
 * have the square too. */
const ORTHO_SENSITIVITY = 1 + 1e-6;

/** What an angle's element draws: an arc at its vertex, counterclockwise
 * from one side to the other, filled, with its label beside it; a square in
 * place of the arc for a right angle, with `emphasizeRightAngle`. The
 * JavaScript core sends three points, the sides' and the vertex between
 * them, and whether its renderer (`angle.tsx`) swaps the sides
 * (`swapPointOrder`); the cells core the first side's point, the vertex and
 * the measure its renderer (`graph-angle.tsx`) turns the first side by.
 *
 * With its first side's point at the vertex, neither renderer draws an arc.
 * With its second side's there, JSXGraph draws one, to direction 0
 * (`Math.atan2(0, 0)`), so the JavaScript core's is described so. */
export function describeAngle(props: Record<string, any>): AngleDescription {
    const { label, labelHasLatex } = labelOf(props);
    let vertex: (number | null)[];
    let from: number | null;
    let to: number | null;
    if (Array.isArray(props.numericalPoints)) {
        const points = pointList(props.numericalPoints);
        vertex = points[1] ?? [];
        from = directionTo(vertex, points[0] ?? []);
        to = directionTo(vertex, points[2] ?? []);
        let second = points[2] ?? [];
        if (props.swapPointOrder === true) {
            [from, to] = [to, from];
            second = points[0] ?? [];
        }
        const atVertex =
            second.length === 2 &&
            second.every((c, i) => c !== null && c === vertex[i]);
        if (from !== null && atVertex) to = 0;
    } else {
        vertex = endpoint(props.numericalVertex);
        from = directionTo(vertex, endpoint(props.numericalFirstPoint));
        const radians = numberOrNull(props.radians);
        to =
            from === null || radians === null
                ? null
                : from + (radians * 180) / Math.PI;
    }
    const arc: [number, number] | null =
        from === null || to === null ? null : [fullTurn(from), fullTurn(to)];
    const style: AngleStyle = {};
    for (const [key, value] of Object.entries(
        lineLikeStyle(props, label, { filled: true }),
    )) {
        if (ANGLE_STYLE_FIELDS.has(key)) {
            style[key as keyof AngleStyle] = value as any;
        }
    }
    return {
        kind: "angle",
        vertex,
        arc,
        radius: numberOrNull(props.numericalRadius ?? props.radius),
        square:
            props.emphasizeRightAngle !== false &&
            arc !== null &&
            Math.abs(fullTurn(arc[1] - arc[0]) - 90) < ORTHO_SENSITIVITY,
        label,
        labelHasLatex,
        style,
    };
}

/** The bounds of the graph a curve is drawn in, its `xMin` and `xMax`, as
 * the graph's element is sent (the cells core's) or the curve's own
 * `graphXmin` and `graphXmax` (the JavaScript core's). */
export type GraphXBounds = { xMin?: unknown; xMax?: unknown };

/** An end of a curve's `x` range: `null` at or past the graph's bound on
 * that side (`side` -1 the left, 1 the right), where it runs off the graph;
 * `undefined` when not a number. */
function curveEnd(
    end: unknown,
    bound: unknown,
    side: -1 | 1,
): number | null | undefined {
    if (typeof end !== "number" || Number.isNaN(end)) return undefined;
    if (!Number.isFinite(end)) return null;
    if (typeof bound === "number" && Number.isFinite(bound)) {
        if (side * (end - bound) >= -1e-9 * Math.max(1, Math.abs(bound))) {
            return null;
        }
    }
    return end;
}

/** Whether a curve drawn from `lo` to `hi` is drawn over no `x` range
 * within a graph from `xMin` to `xMax`: `lo` at or past `hi`, or the whole
 * range at or past one edge. Its domain within the graph is then empty
 * (an empty domain, or one past an edge of the graph), which the
 * JavaScript core sends as `parMin` past `parMax`, and the cells core as
 * samples from its first `x` back to its last. */
function drawnNowhere(
    lo: unknown,
    hi: unknown,
    xMin: unknown,
    xMax: unknown,
): boolean {
    if (typeof lo !== "number" || typeof hi !== "number") return false;
    if (lo >= hi) return true;
    if (typeof xMax === "number" && lo >= xMax) return true;
    if (typeof xMin === "number" && hi <= xMin) return true;
    return false;
}

/** The kinds of function that the JavaScript core sends the definition of
 * for a function's curve: one with a formula, one whose formula evaluates a
 * function with a domain, one interpolated through points, a
 * `<piecewiseFunction>`, an `<odeSystem>`'s numerical solution, and one made from another (a `<clampFunction>`, a
 * `<wrapFunctionPeriodic>`, the `<derivative>` of one with no formula). */
const FUNCTION_DEFINITIONS = new Set([
    "formula",
    "reevaluatedFormula",
    "interpolated",
    "piecewise",
    "ODESolution",
    "functionOperator",
]);

/** The heights of a function's curve as the JavaScript core sends it
 * (`curveType` `function`, one entry in `fDefinitions`), over `parMin` to
 * `parMax`: the values of the function its renderer makes from the
 * definition (`createFunctionFromDefinition`), none outside its domain or
 * at an end the domain leaves out. `undefined` for a curve drawn any other
 * way. */
function heightsFromDefinition(props: Record<string, any>): CurveHeights {
    const definition = Array.isArray(props.fDefinitions)
        ? props.fDefinitions[0]
        : undefined;
    if (
        props.curveType !== "function" ||
        props.fDefinitions?.length !== 1 ||
        !FUNCTION_DEFINITIONS.has(definition?.functionType) ||
        props.flipFunction === true
    ) {
        return () => undefined;
    }
    let heightAt: (x: number) => unknown;
    try {
        heightAt = createFunctionFromDefinition(definition);
    } catch {
        return () => undefined;
    }
    const min = typeof props.parMin === "number" ? props.parMin : -Infinity;
    const max = typeof props.parMax === "number" ? props.parMax : Infinity;
    return (x: number) => {
        if (x < min || x > max) return null;
        let y: unknown;
        try {
            y = heightAt(x);
        } catch {
            return null;
        }
        return typeof y === "number" && Number.isFinite(y) ? y : null;
    };
}

/** The heights of a curve sent as points along it (the cells core's
 * `numericalVertices`, a function sampled over its domain): read between
 * two points on a line through them; `null` before the first point and
 * after the last, and next to one that isn't a number. */
function heightsFromSamples(samples: (number | null)[][]): CurveHeights {
    const points = samples.filter(
        (p) => p.length >= 2 && typeof p[0] === "number",
    ) as [number, number | null][];
    return (x: number) => {
        for (let i = 0; i < points.length; i++) {
            const [x0, y0] = points[i];
            if (x0 === x) return y0;
            const next = points[i + 1];
            if (!next) break;
            const [x1, y1] = next;
            if ((x0 < x && x < x1) || (x1 < x && x < x0)) {
                if (y0 === null || y1 === null) return null;
                return y0 + ((y1 - y0) * (x - x0)) / (x1 - x0);
            }
        }
        return null;
    };
}

/** How many points along a path the JavaScript core sends by its
 * definition are read (`pathFromDefinitions`). */
const PATH_POINTS = 5000;

/** The path of a spline, a parametrized curve or a function's flipped
 * curve as the JavaScript core sends it: the points its renderer
 * (`curve.tsx`) draws through, for its parameter from `parMin` to `parMax`:
 * the values of both functions made from `fDefinitions` (a parametrized
 * curve's, and a spline's with its extrapolations), or, with
 * `flipFunction`, the function's value and the parameter. `undefined` for a
 * curve drawn any other way. */
function pathFromDefinitions(
    props: Record<string, any>,
): CurvePath | undefined {
    const { fDefinitions, parMin, parMax, curveType } = props;
    if (!Array.isArray(fDefinitions)) return undefined;
    const flipped = curveType === "function" && props.flipFunction === true;
    if (
        !flipped &&
        !(
            (curveType === "bezier" || curveType === "parameterization") &&
            fDefinitions.length === 2
        )
    ) {
        return undefined;
    }
    if (!Number.isFinite(parMin) || !Number.isFinite(parMax)) return undefined;
    let xAt: (t: number) => unknown;
    let yAt: (t: number) => unknown;
    try {
        xAt = createFunctionFromDefinition(fDefinitions[0]);
        yAt = flipped
            ? (t) => t
            : createFunctionFromDefinition(fDefinitions[1]);
    } catch {
        return undefined;
    }
    if (parMin > parMax) return [];
    return pathFromSamples(
        Array.from({ length: PATH_POINTS + 1 }, (_, i) => {
            const t = parMin + ((parMax - parMin) * i) / PATH_POINTS;
            try {
                return [xAt(t), yAt(t)] as (number | null)[];
            } catch {
                return [null, null];
            }
        }),
    );
}

/** The path through `samples`, points along a curve in order, broken at one
 * with a coordinate that isn't a number. */
function pathFromSamples(samples: (number | null)[][]): CurvePath {
    return samples.map((p) =>
        Number.isFinite(p[0]) && Number.isFinite(p[1])
            ? [p[0] as number, p[1] as number]
            : null,
    );
}

/** Whether a curve sent as points along it (the cells core's) is the graph
 * of a function of `x`, as its `curveType` and `flipFunction` say. */
function isFunctionOfX(props: Record<string, any>): boolean {
    return (
        (props.curveType ?? "function") === "function" &&
        props.flipFunction !== true
    );
}

/** The handles a spline's renderer (`curve.tsx`) draws on its control
 * points, for a reader to drag, one entry per point the spline goes
 * through: `previous` or `next`, the side whose control has one, `both`
 * or `none`. A control has one where its point's direction gives it
 * (`vectorControlDirections`), but not before the first point or after the
 * last, unless the spline is extrapolated there (`parMin` below 0, `parMax`
 * past its last point), nor when it is hidden (`hiddenControls`), nor at
 * all on a curve a reader can't drag (`movableWhole`). `undefined` for a
 * curve that is no spline. */
export function controlHandles(
    props: Record<string, any>,
): (typeof CURVE_HANDLES)[number][] | undefined {
    const directions = props.vectorControlDirections;
    if (props.curveType !== "bezier" || !Array.isArray(directions)) {
        return undefined;
    }
    const last = directions.length - 1;
    const movable = movableWhole(props);
    return directions.map((direction, i) => {
        if (!movable || props.hiddenControls?.[i]) return "none";
        const given = (side: string) =>
            ["symmetric", "both", side].includes(direction);
        const previous = given("previous") && (i > 0 || props.parMin < 0);
        const next = given("next") && (i < last || props.parMax > last);
        return previous ? (next ? "both" : "previous") : next ? "next" : "none";
    });
}

/** What a curve's element draws: a function's curve, as each core sends
 * it. The JavaScript core sends a `curve` with the function's definition
 * (`fDefinitions`) and the `x` range it is drawn over (`parMin`,
 * `parMax`, past the graph's bounds `graphXmin`, `graphXmax` where it has
 * no domain); the cells core sends a `polyline` of 200 points along it
 * (#3292), over its domain within the graph's bounds, `graph`. A curve
 * that isn't the graph of a function of `x` is read as a path
 * (`CurvePath`). Its label and its style are read as a line's. */
export function describeCurve(
    props: Record<string, any>,
    graph: GraphXBounds = {},
): CurveDescription {
    const { label, labelHasLatex } = labelOf(props);
    let extent: [number | null, number | null] | null | undefined;
    let passesThrough: CurveHeights | CurvePath;
    if (Array.isArray(props.numericalVertices)) {
        const samples = pointList(props.numericalVertices).filter(
            (p) => typeof p[0] === "number",
        );
        const xs = samples.map((p) => p[0] as number);
        const left = curveEnd(
            xs.length ? Math.min(...xs) : undefined,
            graph.xMin,
            -1,
        );
        const right = curveEnd(
            xs.length ? Math.max(...xs) : undefined,
            graph.xMax,
            1,
        );
        extent =
            !isFunctionOfX(props) || left === undefined || right === undefined
                ? undefined
                : drawnNowhere(xs[0], xs[xs.length - 1], graph.xMin, graph.xMax)
                  ? null
                  : [left, right];
        passesThrough = isFunctionOfX(props)
            ? heightsFromSamples(samples)
            : pathFromSamples(pointList(props.numericalVertices));
    } else {
        const xMin = props.graphXmin ?? graph.xMin;
        const xMax = props.graphXmax ?? graph.xMax;
        const left = curveEnd(props.parMin, xMin, -1);
        const right = curveEnd(props.parMax, xMax, 1);
        extent =
            props.curveType !== "function" ||
            props.flipFunction === true ||
            left === undefined ||
            right === undefined
                ? undefined
                : drawnNowhere(props.parMin, props.parMax, xMin, xMax)
                  ? null
                  : [left, right];
        passesThrough =
            pathFromDefinitions(props) ?? heightsFromDefinition(props);
    }
    return {
        kind: "curve",
        label,
        labelHasLatex,
        labelPosition: String(
            props.labelPosition ?? "upperright",
        ).toLowerCase(),
        style: lineLikeStyle(props, label, { dashed: props.dashed === true }),
        extent,
        passesThrough,
        handles: controlHandles(props),
    };
}

/** The label a cobweb's renderer gives its vertex `i`, from 0, in its
 * variable: `(x_0,0)`, `(x_{0}, x_{1})`, `(x_{1}, x_{1})`. */
function cobwebVertexLabel(i: number, variable: string): string {
    if (i === 0) return `(${variable}_0,0)`;
    const before = Math.floor(i / 2);
    const after = Math.ceil(i / 2);
    return `(${variable}_{${before}}, ${variable}_{${after}})`;
}

/** What a `<cobwebPolyline>`'s element draws (`cobwebPolyline.tsx`): the path
 * through its vertices, the curve of its function, the diagonal, and a
 * handle on its last vertex, labeled with the iterates it stands for, while
 * the cobweb can be dragged. The JavaScript core sends its function's
 * definition (`fDefinition`) and its variable, from which its renderer
 * writes the labels; the cells core points along the function's curve
 * (`numericalCurve`) and the labels (`vertexLabels`). */
export function describeCobweb(props: Record<string, any>): CobwebDescription {
    const { label, labelHasLatex } = labelOf(props);
    const vertices = pointList(props.numericalVertices);
    const last = vertices.length - 1;
    const lastVertexMovable =
        last >= 0 && props.draggable !== false && !held(props);
    const labels: unknown[] = Array.isArray(props.vertexLabels)
        ? props.vertexLabels
        : [];
    const { lineColor, lineWidth, lineStyle } = lineLikeStyle(props, label, {});
    return {
        kind: "cobwebPolyline",
        vertices,
        label,
        labelHasLatex,
        lastVertexMovable,
        lastVertexLabel:
            last < 0 || props.draggable === false
                ? ""
                : String(
                      labels[last] ??
                          cobwebVertexLabel(last, mathText(props.variable)),
                  ),
        passesThrough: Array.isArray(props.numericalCurve)
            ? heightsFromSamples(pointList(props.numericalCurve))
            : heightsFromDefinition({
                  curveType: "function",
                  fDefinitions: props.fDefinition ? [props.fDefinition] : [],
              }),
        style: { lineColor, lineWidth, lineStyle },
    };
}

/** A math as a core sends it, as the text its renderer writes
 * (`toString`): `{ math_object: "x" }`, or its tree (`x_1` for
 * `["_", "x", 1]`, `θ` for `theta`). */
function mathText(sent: unknown): string {
    if (typeof sent === "object" && sent !== null && "math_object" in sent) {
        return String((sent as any).math_object);
    }
    return sent === undefined || sent === null
        ? ""
        : me.fromAst(sent as any).toString();
}

/** A boolean as sent, `undefined` when a core doesn't send one. */
function booleanSent(sent: unknown): boolean | undefined {
    return typeof sent === "boolean" ? sent : undefined;
}

/** The part of an axis drawn, as sent, `undefined` when a core doesn't send
 * one. */
function portionSent(sent: unknown): string | undefined {
    return typeof sent === "string" ? sent : undefined;
}

/** A bound as sent: `null` when it is not a number, `undefined` when it
 * isn't sent. */
function boundSent(sent: unknown): number | null | undefined {
    return sent === undefined ? undefined : numberOrNull(sent);
}

/** A text as sent, in lowercase; `fallback` when it isn't sent. */
function lowercase<T extends string | undefined>(
    sent: unknown,
    fallback: T,
): string | T {
    return typeof sent === "string" ? sent.toLowerCase() : fallback;
}

/** What a graph's element draws, as the renderers draw it
 * (`JSXGraphRenderer.tsx` on the JavaScript core, the prototype's
 * `graph.tsx` on the cells core). An axis's label is drawn on its axis, so
 * it is `""` where the axis isn't drawn; a label a core doesn't send is
 * `""`, and a placement it doesn't send is the default its renderer draws
 * (`right`, `top`, `left`), as a point's `labelPosition` is. A reader can
 * pan and zoom unless `fixAxes` holds (a core sends it with `fixed` too),
 * and the zoom buttons are drawn when `showNavigation` holds (by default)
 * and `fixAxes` doesn't, neither in a graph PreFigure draws. A setting a core doesn't send (a bound, an axis,
 * the grid, the width) is `undefined`, so a check of it fails, saying it
 * isn't sent. */
export function describeGraph(
    props: Record<string, any>,
    /** The text of its `<description>` (`./descriptions.ts`'s
     * `descriptionOf`), which the caller reads from its element. */
    description = "",
): GraphDescription {
    const xAxis = booleanSent(props.displayXAxis);
    const yAxis = booleanSent(props.displayYAxis);
    const axisLabel = (drawn: boolean | undefined, text: unknown) =>
        drawn === true && typeof text === "string" ? text : "";
    const xLabel = axisLabel(xAxis, props.xLabel);
    const yLabel = axisLabel(yAxis, props.yLabel);
    const renderer = props.renderer === "prefigure" ? "prefigure" : "doenet";
    // PreFigure draws a picture, with no zoom buttons, which nothing pans.
    const navigable = props.fixAxes !== true && renderer === "doenet";
    const grid = Array.isArray(props.grid)
        ? props.grid.map(numberOrNull)
        : lowercase(props.grid, undefined);
    return {
        kind: "graph",
        xMin: boundSent(props.xMin),
        xMax: boundSent(props.xMax),
        yMin: boundSent(props.yMin),
        yMax: boundSent(props.yMax),
        xAxis,
        yAxis,
        xAxisPortion: portionSent(props.xAxisPortion),
        yAxisPortion: portionSent(props.yAxisPortion),
        xTicks: booleanSent(props.displayXAxisTicks),
        yTicks: booleanSent(props.displayYAxisTicks),
        xTickLabels: booleanSent(props.displayXAxisTickLabels),
        yTickLabels: booleanSent(props.displayYAxisTickLabels),
        xLabel,
        xLabelHasLatex: xLabel !== "" && props.xLabelHasLatex === true,
        yLabel,
        yLabelHasLatex: yLabel !== "" && props.yLabelHasLatex === true,
        xLabelPosition: lowercase(props.xLabelPosition, "right"),
        yLabelPosition: lowercase(props.yLabelPosition, "top"),
        yLabelAlignment: lowercase(props.yLabelAlignment, "left"),
        grid,
        renderer,
        border: booleanSent(props.showBorder),
        navigable,
        navigationBar: props.showNavigation !== false && navigable,
        width: cssSize(props.width),
        aspectRatio: boundSent(props.aspectRatio),
        displayMode: lowercase(props.displayMode, undefined),
        horizontalAlign: lowercase(props.horizontalAlign, undefined),
        description,
        ...describeShortDescription("graph", props),
    };
}

/** One entry of a legend, from an element of its `legendElements`: its
 * swatch, its label, and its swatch's style as sent (a line style as
 * `styleToDash` draws it, `triangleup` as `triangle`, a rectangle's fill
 * only when it is filled). A style not sent is `undefined`. */
function legendEntry(sent: Record<string, any>): LegendEntry {
    const swatch =
        typeof sent.swatchType === "string" ? sent.swatchType : undefined;
    const style: LegendSwatchStyle = {};
    if (swatch === "line" || swatch === "rectangle") {
        style.lineColor = sent.lineColor;
        style.lineColorDarkMode = sent.lineColorDarkMode;
        style.lineWidth = sent.lineWidth;
        style.lineStyle =
            sent.lineStyle === "dashed" || sent.lineStyle === "dotted"
                ? sent.lineStyle
                : sent.lineStyle === undefined
                  ? undefined
                  : "solid";
        style.lineOpacity = sent.lineOpacity;
    }
    if (swatch === "rectangle") {
        style.filled = booleanSent(sent.filled);
        if (style.filled) {
            style.fillColor = sent.fillColor;
            style.fillColorDarkMode = sent.fillColorDarkMode;
            style.fillOpacity = sent.fillOpacity;
        }
    }
    if (swatch === "marker") {
        style.markerStyle =
            sent.markerStyle === "triangleup" ? "triangle" : sent.markerStyle;
        style.markerColor = sent.markerColor;
        style.markerColorDarkMode = sent.markerColorDarkMode;
        style.markerSize = sent.markerSize;
    }
    return {
        swatch,
        label: typeof sent.label?.value === "string" ? sent.label.value : "",
        labelHasLatex: sent.label?.hasLatex === true,
        style,
    };
}

/** What a legend's element draws: its corner (`upperright` when a core
 * doesn't send one, as its renderer draws it), whether it is boxed (not,
 * when not sent), and one entry per element of `legendElements`, in order.
 * The legend's own `label` (the JavaScript core's last label) isn't read. */
export function describeLegend(props: Record<string, any>): LegendDescription {
    const sent = Array.isArray(props.legendElements)
        ? props.legendElements
        : [];
    return {
        kind: "legend",
        position: lowercase(props.position, "upperright"),
        boxed: props.boxed === true,
        entries: sent.map((e: unknown) =>
            legendEntry(
                typeof e === "object" && e !== null
                    ? (e as Record<string, any>)
                    : {},
            ),
        ),
    };
}

/** Elements a core names after what they are written as but draws as
 * another kind, by their kind: the JavaScript core's `<endpoint>` and
 * `<equilibriumPoint>`, drawn by the point's renderer, which the cells core
 * sends as points, and its `<bestFitLine>`, drawn by the line's renderer,
 * which the cells core sends as a line; its `<parabola>`, drawn by the
 * curve's renderer, which the cells core sends as a curve; and an
 * `<equilibriumLine>` and an `<equilibriumCurve>`, which both cores name for their tags and which the
 * line's and the curve's renderers draw. */
const KIND_OF_ELEMENT: Record<string, string> = {
    endpoint: "point",
    equilibriumPoint: "point",
    bestFitLine: "line",
    equilibriumLine: "line",
    equilibriumCurve: "curve",
    parabola: "curve",
};

/** The kind of what `element` draws, the same on every core: its element's
 * name, but for one a core names otherwise (`KIND_OF_ELEMENT`). */
export function kindOf(element: HeadlessFlatDastElement): string {
    // The cells core sends a `<curve>` and a `<function>` as a `polyline`
    // of points along it, with no `draggable`, which its renderer draws as
    // a curve; a `<polyline>` it sends with `draggable`. The JavaScript
    // core sends both as a `curve`.
    if (element.name === "polyline" && !("draggable" in propsOf(element))) {
        return "curve";
    }
    return KIND_OF_ELEMENT[element.name] ?? element.name;
}

/** The kinds drawn by the polygon's renderer, each its own kind. */
const POLYGON_KINDS = new Set([
    "polygon",
    "triangle",
    "rectangle",
    "regularPolygon",
]);

/** What the element `element` draws in a graph. A graph drawn in a graph
 * is drawn in its parent's board, with its parent's bounds: it is described
 * by its kind (what is drawn in it is described by name). */
export function describe(
    element: HeadlessFlatDastElement,
    /** What `element` shows, as `shows` writes it (`./shows.ts`), for one
     * placed at an anchor. */
    textOf: () => string = () => "",
    /** The graph it is drawn in, whose bounds a curve's `extent` reads. */
    graph?: HeadlessFlatDastElement,
): GraphicalDescription {
    const kind = kindOf(element);
    if (kind === "point") return describePoint(propsOf(element));
    if (kind === "vector") return describeVector(propsOf(element));
    if (kind === "line") return describeLine(propsOf(element));
    if (kind === "lineSegment") return describeLineSegment(propsOf(element));
    if (kind === "ray") return describeRay(propsOf(element));
    if (kind === "circle") return describeCircle(propsOf(element));
    if (POLYGON_KINDS.has(kind)) return describePolygon(kind, propsOf(element));
    if (kind === "polyline") return describePolyline(propsOf(element));
    if (kind === "cobwebPolyline") return describeCobweb(propsOf(element));
    if (kind === "angle") return describeAngle(propsOf(element));
    if (kind === "legend") return describeLegend(propsOf(element));
    if (kind === "curve") {
        return describeCurve(propsOf(element), graph ? propsOf(graph) : {});
    }
    const field = describeField(element);
    if (field) return field;
    const anchored = describeAnchored(kind, propsOf(element), textOf);
    if (anchored) return anchored;
    return { kind };
}

/** What is placed in a graph at an anchor (a text, a math, a number, a
 * label, an input, a button, an image), read from the anchor its core sends:
 * the JavaScript core's `anchor`, a tree, and the cells core's
 * `numericalAnchor`. `null` for an element sent none. */
export function describeAnchored(
    kind: string,
    props: Record<string, any>,
    textOf: () => string,
): AnchoredDescription | null {
    const sent = props.numericalAnchor ?? props.anchor;
    if (sent === undefined) return null;
    const anchor = Array.isArray(props.numericalAnchor)
        ? props.numericalAnchor
        : Array.isArray(sent) && ["vector", "tuple"].includes(sent[0])
          ? sent.slice(1).map(numberOf)
          : null;
    return {
        kind,
        anchor:
            anchor?.map((c: unknown) =>
                typeof c === "number" && Number.isFinite(c) ? c : null,
            ) ?? null,
        positionFromAnchor: String(
            props.positionFromAnchor ?? "center",
        ).toLowerCase(),
        text: textOf(),
        // As the renderers draw it (`text.tsx`): held by `fixed`,
        // `fixLocation` or `draggable`.
        movable:
            props.draggable !== false &&
            props.fixed !== true &&
            props.fixLocation !== true,
    };
}

/** A coordinate sent as a math's tree, as its number. */
function numberOf(tree: unknown): number | null {
    if (typeof tree === "number") return tree;
    const n = me.fromAst(tree as any).evaluate_to_constant();
    return typeof n === "number" && Number.isFinite(n) ? n : null;
}

/** Elements in a graph that draw only their children: the JavaScript core's
 * list of a composite's items, an item of it that is more than one element
 * (an iteration of a repeat), and its `<stickyGroup>`, for which the cells
 * core sends what is in it alone. */
const DRAWS_ITS_CHILDREN = new Set(["asList", "_fragment", "stickyGroup"]);

function isError(element: Element): boolean {
    return (
        element.type === "error" ||
        (element.type === "element" && element.name === "_error")
    );
}

/** The elements a graph draws, in document order: its children, and the
 * children of what draws only its children, leaving out what is hidden and
 * the error boxes, which `shows` gives after the graph. */
export function drawnInGraph(
    flatDast: HeadlessFlatDast,
    graph: Element,
): HeadlessFlatDastElement[] {
    const drawn: HeadlessFlatDastElement[] = [];
    function visit(children: HeadlessFlatDastContent[]) {
        for (const child of children) {
            if (typeof child === "string") continue;
            const element = flatDast.elements[child.id] as Element | undefined;
            if (!element || propsOf(element).hidden === true) continue;
            if (isError(element)) continue;
            const el = element as HeadlessFlatDastElement;
            if (DRAWS_ITS_CHILDREN.has(el.name)) visit(el.children ?? []);
            else drawn.push(el);
        }
    }
    visit(graph.children ?? []);
    return drawn;
}

/** The element drawn in a graph for the component `componentIdx`, with
 * the graph it is drawn in, found from the root through what is drawn;
 * `null` if none is. */
export function placeInGraph(
    flatDast: HeadlessFlatDast,
    componentIdx: number,
): { element: HeadlessFlatDastElement; graph: HeadlessFlatDastElement } | null {
    return findInGraphs(flatDast, (el) => el.data?.id === componentIdx);
}

/** The first element drawn in a graph that `test` accepts, with its graph. */
function findInGraphs(
    flatDast: HeadlessFlatDast,
    test: (element: HeadlessFlatDastElement) => boolean,
): { element: HeadlessFlatDastElement; graph: HeadlessFlatDastElement } | null {
    const all = allInGraphs(flatDast, test, true);
    return all[0] ?? null;
}

/** Every element drawn in a graph that `test` accepts, with its graph, in
 * document order (the first alone, with `first`). */
function allInGraphs(
    flatDast: HeadlessFlatDast,
    test: (element: HeadlessFlatDastElement) => boolean,
    first = false,
): { element: HeadlessFlatDastElement; graph: HeadlessFlatDastElement }[] {
    const found: {
        element: HeadlessFlatDastElement;
        graph: HeadlessFlatDastElement;
    }[] = [];
    function search(children: HeadlessFlatDastContent[]): boolean {
        for (const child of children) {
            if (typeof child === "string") continue;
            const element = flatDast.elements[child.id] as Element | undefined;
            if (!element || propsOf(element).hidden === true) continue;
            if (element.type === "element" && element.name === "graph") {
                for (const el of drawnInGraph(flatDast, element)) {
                    if (test(el)) {
                        found.push({ element: el, graph: element });
                        if (first) return true;
                    }
                }
            }
            if (search(element.children ?? [])) return true;
        }
        return false;
    }
    search(flatDast.children);
    return found;
}

/** The element drawn in a graph for the component `componentIdx`, found
 * from the root through what is drawn; `null` if none is. */
export function elementInGraph(
    flatDast: HeadlessFlatDast,
    componentIdx: number,
): HeadlessFlatDastElement | null {
    return placeInGraph(flatDast, componentIdx)?.element ?? null;
}

/** The elements drawn in a graph that the JavaScript core adapted from the
 * component `componentIdx`, with their graphs, in document order: it draws
 * a `<function>` in a graph through a `curve` of its own, whose id isn't
 * the function's, and its flat DAST records the function's id as the
 * curve's `adapted_from`. A component drawn as itself, as the cells core
 * draws a function, is found by `placeInGraph` instead. */
export function adaptedInGraphs(
    flatDast: HeadlessFlatDast,
    componentIdx: number,
): { element: HeadlessFlatDastElement; graph: HeadlessFlatDastElement }[] {
    return allInGraphs(
        flatDast,
        (el) =>
            (el.data as { adapted_from?: number } | undefined)?.adapted_from ===
            componentIdx,
    );
}

/** The kinds that have a description, with the fields of their style. */
const DESCRIBED: Record<string, { style: Set<string> } | undefined> = {
    point: { style: POINT_STYLE_FIELDS },
    vector: { style: VECTOR_STYLE_FIELDS },
    line: { style: LINE_LIKE_STYLE_FIELDS },
    lineSegment: { style: LINE_LIKE_STYLE_FIELDS },
    ray: { style: LINE_LIKE_STYLE_FIELDS },
    polyline: { style: LINE_LIKE_STYLE_FIELDS },
    cobwebPolyline: { style: COBWEB_STYLE_FIELDS },
    curve: { style: LINE_LIKE_STYLE_FIELDS },
    circle: { style: FILLED_STYLE_FIELDS },
    polygon: { style: FILLED_STYLE_FIELDS },
    triangle: { style: FILLED_STYLE_FIELDS },
    rectangle: { style: FILLED_STYLE_FIELDS },
    regularPolygon: { style: FILLED_STYLE_FIELDS },
    angle: { style: ANGLE_STYLE_FIELDS },
    graph: { style: new Set() },
    legend: { style: new Set() },
    pegboard: { style: new Set() },
    slopeField: { style: new Set() },
    vectorField: { style: new Set() },
};

/** How a check-work button differs from `want`: `null` for none drawn, or
 * the fields of its description named. */
function checkWorkDifferences(want: unknown, got: CheckWork | null): string[] {
    if (want === null) {
        return got === null
            ? []
            : [`it draws a check-work button (${got.state}), expected none`];
    }
    if (got === null) return ["it draws no check-work button"];
    const differences: string[] = [];
    for (const [key, v] of Object.entries(want as Record<string, unknown>)) {
        const g = (got as Record<string, unknown>)[key];
        if (!sameValue(key, v, g)) {
            differences.push(
                key === "percent" && g === undefined
                    ? `checkWork.percent: it shows no percent (${got.state}), expected ${written(v)}`
                    : `checkWork.${key} is ${written(g)}, expected ${written(v)}`,
            );
        }
    }
    return differences;
}

/** How a legend's entries differ from `want`, a list of entries each with
 * the fields a case names: how many are drawn (one per label drawn), then
 * each entry, in order, by those fields. */
function entriesDifferences(want: unknown, got: LegendEntry[]): string[] {
    if (!Array.isArray(want)) return ["entries is not a list"];
    const labels = got.map((e) => e.label);
    if (want.length !== got.length) {
        return [
            `entries has ${got.length} ${got.length === 1 ? "entry" : "entries"} (${written(labels)}), expected ${want.length}`,
        ];
    }
    const differences: string[] = [];
    for (const [i, w] of want.entries()) {
        const entry = got[i] as Record<string, unknown>;
        const at = `entry ${i + 1}`;
        for (const [key, v] of Object.entries(
            (w ?? {}) as Record<string, unknown>,
        )) {
            if (key !== "style") {
                if (!sameValue(key, v, entry[key])) {
                    differences.push(
                        `${at}: ${key} is ${written(entry[key])}, expected ${written(v)}`,
                    );
                }
                continue;
            }
            const style = got[i].style as Record<string, unknown>;
            for (const [k, sv] of Object.entries(
                (v ?? {}) as Record<string, unknown>,
            )) {
                const swatch = got[i].swatch;
                if (swatch && !SWATCH_STYLE_FIELDS[swatch]?.has(k)) {
                    differences.push(
                        `${at}: its swatch is ${aKind(swatch)}, whose style has no ${k}`,
                    );
                } else if (
                    FILL_STYLE_FIELDS.includes(k) &&
                    style.filled === false
                ) {
                    differences.push(
                        `${at}: its swatch is not filled: no style.${k}, expected ${written(sv)}`,
                    );
                } else if (!sameValue(k, sv, style[k])) {
                    differences.push(
                        `${at}: style.${k} is ${written(style[k])}, expected ${written(sv)}`,
                    );
                }
            }
        }
    }
    return differences;
}

/** How a curve's heights differ from `want`, a list of points `[x, y]`:
 * at each `x`, the height it is drawn at, to within 1e-2 (1e-2 of its
 * size, for a height larger than 1: the cells core sends points along the
 * curve, read between them on a line), or not drawn there, for `y`
 * `null`. */
export function passesThroughDifferences(
    want: unknown,
    heights: CurveHeights | CurvePath,
): string[] {
    if (!Array.isArray(want)) return ["passesThrough is not a list"];
    if (Array.isArray(heights)) return pathDifferences(want, heights);
    const differences: string[] = [];
    for (const point of want) {
        if (!Array.isArray(point) || typeof point[0] !== "number") continue;
        const [x, y] = point as [number, number | null];
        const got = heights(x);
        if (got === undefined) {
            differences.push(
                `passesThrough: its height at x = ${x} can't be read from what is sent`,
            );
        } else if (y === null || got === null) {
            if (y !== got) {
                differences.push(
                    got === null
                        ? `passesThrough: it isn't drawn at x = ${x}, expected ${y}`
                        : `passesThrough: it is drawn at (${x}, ${round(got)}), expected none at x = ${x}`,
                );
            }
        } else if (Math.abs(got - y) > 1e-2 * Math.max(1, Math.abs(y))) {
            differences.push(
                `passesThrough: it is drawn at (${x}, ${round(got)}), expected (${x}, ${y})`,
            );
        }
    }
    return differences;
}

/** How a path differs from `want`, a list of points `[x, y]`: whether it
 * comes within the same tolerance of each point, measured in any direction
 * (1e-2 of the point's larger coordinate, when that is larger than 1), or,
 * for `y` `null`, whether it is nowhere at `x`. */
function pathDifferences(want: unknown[], path: CurvePath): string[] {
    const differences: string[] = [];
    // A path of one point, or a point between two breaks, draws nothing.
    const segments = path.flatMap((end, i) => {
        const start = i > 0 ? path[i - 1] : null;
        return start && end ? [[start, end] as const] : [];
    });
    for (const point of want) {
        if (!Array.isArray(point) || typeof point[0] !== "number") continue;
        const [x, y] = point as [number, number | null];
        if (y === null) {
            const crossed = segments.find(
                ([[x0], [x1]]) => (x0 - x) * (x1 - x) <= 0,
            );
            if (crossed) {
                const [[x0, y0], [x1, y1]] = crossed;
                const at =
                    x0 === x1 ? y0 : y0 + ((y1 - y0) * (x - x0)) / (x1 - x0);
                differences.push(
                    `passesThrough: it is drawn at (${x}, ${round(at)}), expected none at x = ${x}`,
                );
            }
            continue;
        }
        let nearest: [number, number] | undefined;
        let distance = Infinity;
        for (const [[x0, y0], [x1, y1]] of segments) {
            const [dx, dy] = [x1 - x0, y1 - y0];
            const squared = dx * dx + dy * dy;
            const along =
                squared === 0
                    ? 0
                    : Math.min(
                          1,
                          Math.max(
                              0,
                              ((x - x0) * dx + (y - y0) * dy) / squared,
                          ),
                      );
            const at: [number, number] = [x0 + along * dx, y0 + along * dy];
            const away = Math.hypot(at[0] - x, at[1] - y);
            if (away < distance) {
                distance = away;
                nearest = at;
            }
        }
        if (nearest === undefined) {
            differences.push(
                `passesThrough: nothing of it is drawn, expected (${x}, ${y})`,
            );
        } else if (distance > 1e-2 * Math.max(1, Math.abs(x), Math.abs(y))) {
            differences.push(
                `passesThrough: it isn't drawn at (${x}, ${y}), only as near as (${round(nearest[0])}, ${round(nearest[1])})`,
            );
        }
    }
    return differences;
}

/** A height in a message, to six significant digits. */
function round(n: number): number {
    return Number(n.toPrecision(6));
}

/** A kind with its article: `a circle`, `an angle`. */
export function aKind(kind: string): string {
    return `${/^[aeiou]/i.test(kind) ? "an" : "a"} ${kind}`;
}

/** How a value of a description is written in a message. */
function written(value: unknown): string {
    return value === undefined ? "not sent" : JSON.stringify(value);
}

function sameValue(field: string, want: unknown, got: unknown): boolean {
    if (typeof want === "number" && typeof got === "number") {
        return Math.abs(want - got) <= 1e-9 * Math.max(1, Math.abs(want));
    }
    // What something at an anchor shows, compared as `shows` is.
    if (
        field === "text" &&
        typeof want === "string" &&
        typeof got === "string"
    ) {
        return showsMatch(want, got, new Map());
    }
    if (
        typeof want === "string" &&
        typeof got === "string" &&
        /Color/.test(field)
    ) {
        return want.toLowerCase() === got.toLowerCase();
    }
    if (Array.isArray(want) && Array.isArray(got)) {
        return (
            want.length === got.length &&
            want.every((w, i) => sameValue(field, w, got[i]))
        );
    }
    return want === got;
}

/** What to say of a `field` a check names that `got`, what is drawn,
 * doesn't have. `showsCorrectness`: `got` is described by
 * `./correctness.ts`. */
function noField(
    field: string,
    got: GraphicalDescription | CorrectnessDescription,
    showsCorrectness: boolean,
): string {
    const fields = got as Record<string, unknown>;
    if (got.kind === "graph" && Object.keys(fields).length === 1) {
        return `it is drawn as a graph inside a graph, which is described by its kind alone: no ${field} to check`;
    }
    if (showsCorrectness && /^titleColor/.test(field)) {
        return `its title isn't drawn in a colored bar (it is neither boxed nor collapsible): no ${field}`;
    }
    if (field === "height" && fields.expanded === false) {
        return `it isn't expanded: a one-line input is drawn a line tall, with no height`;
    }
    // How an input, or the one input in an answer, is labeled.
    if (showsCorrectness && got.kind === "answer") {
        if (/^(label|inline)/.test(field) && !("label" in fields)) {
            return `it has no one input drawn in it (none, or several): no ${field}`;
        }
        if (field === "inline") {
            return `its input isn't a choice input: no inline`;
        }
    }
    if (showsCorrectness && field === "labelPosition") {
        if (fields.inline === false) {
            return `it is drawn as a list of buttons, with its label above them: no labelPosition`;
        }
        if (got.kind === "answer" || got.kind === "booleanInput") {
            return `it is drawn as a toggle button, with its label in it: no labelPosition`;
        }
    }
    return DESCRIBED[got.kind] || showsCorrectness || "anchor" in fields
        ? `it is drawn as ${aKind(got.kind)}, which has no ${field}`
        : `it is drawn as ${aKind(got.kind)}, which has no description yet: no ${field} to check`;
}

/**
 * How `got` differs from `want` in the fields `want` names, each as a
 * sentence (`style.markerColor is "#1f5dff", expected "#D4042D"`); none
 * when every field named matches. Fields `want` leaves out aren't compared.
 * A color is compared without case, a number to within 1e-9 (1e-9 of its
 * size, for a number larger than 1).
 */
export function rendersDifferences(
    want: Record<string, unknown>,
    got: GraphicalDescription | CorrectnessDescription,
): string[] {
    const differences: string[] = [];
    const gotFields = got as Record<string, unknown>;
    // A description of how correctness is shown (`./correctness.ts`).
    const showsCorrectness = "checkWork" in got || "correctness" in got;
    for (const [field, value] of Object.entries(want)) {
        if (field === "kind") {
            if (value !== got.kind) {
                differences.push(
                    `it is drawn as ${aKind(got.kind)}, expected ${aKind(String(value))}`,
                );
            }
            continue;
        }
        if (!(field in gotFields)) {
            differences.push(noField(field, got, showsCorrectness));
            continue;
        }
        if (field === "checkWork") {
            differences.push(
                ...checkWorkDifferences(
                    value,
                    gotFields.checkWork as CheckWork | null,
                ),
            );
            continue;
        }
        if (
            field === "passesThrough" &&
            (got.kind === "curve" || got.kind === "cobwebPolyline")
        ) {
            differences.push(
                ...passesThroughDifferences(
                    value,
                    (got as CurveDescription | CobwebDescription).passesThrough,
                ),
            );
            continue;
        }
        if (field === "marks" && typeof gotFields.marks === "function") {
            differences.push(
                ...marksDifferences(value, (got as FieldDescription).marks),
            );
            continue;
        }
        if (field === "entries" && got.kind === "legend") {
            differences.push(
                ...entriesDifferences(
                    value,
                    (got as LegendDescription).entries,
                ),
            );
            continue;
        }
        if (
            field === "style" &&
            typeof value === "object" &&
            value !== null &&
            !Array.isArray(value)
        ) {
            const style = (gotFields.style ?? {}) as Record<string, unknown>;
            for (const [key, v] of Object.entries(value)) {
                if (!DESCRIBED[got.kind]?.style.has(key)) {
                    differences.push(
                        `it is drawn as ${aKind(got.kind)}, whose style has no ${key}`,
                    );
                    continue;
                }
                if (
                    FILL_STYLE_FIELDS.includes(key) &&
                    gotFields.filled === false
                ) {
                    differences.push(
                        `it is not filled: no style.${key}, expected ${written(v)}`,
                    );
                    continue;
                }
                if (!sameValue(key, v, style[key])) {
                    differences.push(
                        `style.${key} is ${written(style[key])}, expected ${written(v)}`,
                    );
                }
            }
            continue;
        }
        if (!sameValue(field, value, gotFields[field])) {
            differences.push(
                `${field} is ${written(gotFields[field])}, expected ${written(value)}`,
            );
        }
    }
    return differences;
}
