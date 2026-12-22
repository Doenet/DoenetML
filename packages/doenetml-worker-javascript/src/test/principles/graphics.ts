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
 * a polyline, a curve (a function's) and a legend have descriptions so
 * far, and so has a graph
 * itself (`describeGraph`, with its `description`, which `runCase` reads
 * with `./descriptions.ts`), drawn outside a graph; a graph drawn in a graph
 * is described by its kind. Every other element drawn in a graph is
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
import me from "math-expressions";
import { showsMatch } from "./shows";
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

/** Where a curve is drawn: the `y` it passes through at `x`, `null` where
 * it isn't drawn; `undefined` where what a core sends can't tell. */
export type CurveHeights = (x: number) => number | null | undefined;

/** A curve's description: a function's, drawn over its domain. */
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
    /** The heights it is drawn at, which a check of `passesThrough`, a
     * list of points `[x, y]` (`y` `null` where it isn't drawn), reads. */
    passesThrough: CurveHeights;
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
    | CurveDescription
    | GraphDescription
    | LegendDescription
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
    "border",
    "navigable",
    "navigationBar",
    "width",
    "aspectRatio",
    "displayMode",
    "horizontalAlign",
    "description",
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
    ...CURVE_FIELDS,
    ...GRAPH_FIELDS,
    ...LEGEND_FIELDS,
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
        typeof props.labelForGraph === "string" ? props.labelForGraph : "";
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

/** The label of a line-like object's element, and whether it has math. */
function labelOf(props: Record<string, any>): {
    label: string;
    labelHasLatex: boolean;
} {
    return {
        label:
            typeof props.labelForGraph === "string" ? props.labelForGraph : "",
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
 * `{}` from a core that sends no `selectedStyle`. */
function lineLikeStyle(
    props: Record<string, any>,
    label: string,
    { filled = false }: { filled?: boolean },
): LineLikeStyle {
    const selected = props.selectedStyle as Record<string, any> | undefined;
    const style: LineLikeStyle = {};
    if (!selected) return style;
    style.lineColor = selected.lineColor;
    style.lineColorDarkMode = selected.lineColorDarkMode;
    style.lineWidth = selected.lineWidth;
    style.lineStyle =
        selected.lineStyle === "dashed" || selected.lineStyle === "dotted"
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
        style: lineLikeStyle(props, label, {}),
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

/** The heights of a function's curve as the JavaScript core sends it
 * (`curveType` `function`, one formula in `fDefinitions`): its formula
 * evaluated at `x`, over `parMin` to `parMax`, its domain. `undefined` for a
 * curve drawn any other way. */
function heightsFromFormula(props: Record<string, any>): CurveHeights {
    const definition = Array.isArray(props.fDefinitions)
        ? props.fDefinitions[0]
        : undefined;
    if (
        props.curveType !== "function" ||
        props.fDefinitions?.length !== 1 ||
        definition?.functionType !== "formula" ||
        props.flipFunction === true
    ) {
        return () => undefined;
    }
    const variable = definition.variables?.[0] ?? "x";
    let expression: any;
    try {
        expression = me.fromAst(definition.formula);
    } catch {
        return () => undefined;
    }
    const min = typeof props.parMin === "number" ? props.parMin : -Infinity;
    const max = typeof props.parMax === "number" ? props.parMax : Infinity;
    return (x: number) => {
        if (x < min || x > max) return null;
        let y: unknown;
        try {
            y = expression
                .substitute({ [variable]: me.fromAst(x) })
                .evaluate_to_constant();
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

/** What a curve's element draws: a function's curve, as each core sends
 * it. The JavaScript core sends a `curve` with the function's formula
 * (`fDefinitions`) and the `x` range it is drawn over (`parMin`,
 * `parMax`, past the graph's bounds `graphXmin`, `graphXmax` where it has
 * no domain); the cells core sends a `polyline` of 200 points along it
 * (#3292), over its domain within the graph's bounds, `graph`. Its label
 * and its style are read as a line's. */
export function describeCurve(
    props: Record<string, any>,
    graph: GraphXBounds = {},
): CurveDescription {
    const { label, labelHasLatex } = labelOf(props);
    let extent: [number | null, number | null] | null | undefined;
    let passesThrough: CurveHeights;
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
            left === undefined || right === undefined
                ? undefined
                : drawnNowhere(xs[0], xs[xs.length - 1], graph.xMin, graph.xMax)
                  ? null
                  : [left, right];
        passesThrough = heightsFromSamples(samples);
    } else {
        const xMin = props.graphXmin ?? graph.xMin;
        const xMax = props.graphXmax ?? graph.xMax;
        const left = curveEnd(props.parMin, xMin, -1);
        const right = curveEnd(props.parMax, xMax, 1);
        extent =
            props.curveType !== "function" ||
            left === undefined ||
            right === undefined
                ? undefined
                : drawnNowhere(props.parMin, props.parMax, xMin, xMax)
                  ? null
                  : [left, right];
        passesThrough = heightsFromFormula(props);
    }
    return {
        kind: "curve",
        label,
        labelHasLatex,
        labelPosition: String(
            props.labelPosition ?? "upperright",
        ).toLowerCase(),
        style: lineLikeStyle(props, label, {}),
        extent,
        passesThrough,
    };
}

/** A boolean as sent, `undefined` when a core doesn't send one. */
function booleanSent(sent: unknown): boolean | undefined {
    return typeof sent === "boolean" ? sent : undefined;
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
 * and `fixAxes` doesn't. A setting a core doesn't send (a bound, an axis,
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
    const fixAxes = props.fixAxes === true;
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
        border: booleanSent(props.showBorder),
        navigable: !fixAxes,
        navigationBar: props.showNavigation !== false && !fixAxes,
        width: cssSize(props.width),
        aspectRatio: boundSent(props.aspectRatio),
        displayMode: lowercase(props.displayMode, undefined),
        horizontalAlign: lowercase(props.horizontalAlign, undefined),
        description,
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
 * sends as points. */
const KIND_OF_ELEMENT: Record<string, string> = {
    endpoint: "point",
    equilibriumPoint: "point",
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
    /** The graph it is drawn in, whose bounds a curve's `extent` reads. */
    graph?: HeadlessFlatDastElement,
    /** What `element` shows, as `shows` writes it (`./shows.ts`), for one
     * placed at an anchor. */
    textOf: () => string = () => "",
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
    if (kind === "legend") return describeLegend(propsOf(element));
    if (kind === "curve") {
        return describeCurve(propsOf(element), graph ? propsOf(graph) : {});
    }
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
 * list of a composite's items. */
const DRAWS_ITS_CHILDREN = new Set(["asList"]);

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

/** What the runner knows of the function a curve is looked for: the name
 * the case calls it by (the last name in its path), and, for a reference
 * written in a graph (`$f`), whether it names the function itself. */
export type FunctionAsked = {
    name?: string;
    namesIt?: (path: string) => Promise<boolean>;
};

/** The curve a graph draws for a `<function>` that has no element of its
 * own: the JavaScript core draws a function in a graph through a `curve`
 * of its own (an adapter), whose id isn't the function's, and its flat DAST
 * doesn't say which function a curve is drawn for. The graph's
 * `graphicalDescendants` say where the DoenetML (`source`) writes each
 * curve's function: its tag, or a reference (`$f`) that draws a function
 * again. Among the curves that draw the function's `formula` (as the core
 * reads it, `readProperties`):
 * - when a tag in the DoenetML has the function's name, a curve written as
 *   a tag without that name (another name, or none) is another function's;
 * - a curve written as a reference that names the function (`namesIt`) is
 *   a copy's, drawn again, not the function's own;
 * - of those left, the ones with the function's `label`, and of those, the
 *   one written as a tag with the function's name.
 * `"several"` when more than one curve is left, which can't be told apart;
 * `null` when none is. */
export async function curveDrawnForFunction(
    flatDast: HeadlessFlatDast,
    formula: unknown,
    label?: unknown,
    source?: string,
    asked: FunctionAsked = {},
): Promise<
    | { element: HeadlessFlatDastElement; graph: HeadlessFlatDastElement }
    | "several"
    | null
> {
    if (formula === undefined) return null;
    const wanted = JSON.stringify(formula);
    const found = allInGraphs(flatDast, (el) => {
        if (el.name !== "curve") return false;
        const props = propsOf(el);
        return (
            props.curveType === "function" &&
            Array.isArray(props.fDefinitions) &&
            props.fDefinitions.length === 1 &&
            JSON.stringify(props.fDefinitions[0]?.formula) === wanted
        );
    });
    const name = asked.name;
    const nameIsWritten =
        source !== undefined &&
        name !== undefined &&
        tagsIn(source).some((tag) => nameOfTag(tag) === name);
    const candidates: typeof found = [];
    for (const place of found) {
        const written =
            source === undefined
                ? undefined
                : writtenFor(place.element, place.graph, source);
        if (written?.startsWith("<")) {
            if (nameIsWritten && nameOfTag(written) !== name) continue;
        } else if (written?.startsWith("$") && asked.namesIt) {
            const path = written.slice(1).replace(/^\((.*)\)$/, "$1");
            if (await asked.namesIt(path)) continue;
        }
        candidates.push(place);
    }
    const labeled =
        candidates.length > 1 && typeof label === "string"
            ? candidates.filter(
                  ({ element }) => propsOf(element).labelForGraph === label,
              )
            : candidates;
    if (candidates.length > 1 && labeled.length === 0) return "several";
    const named =
        labeled.length > 1 && source !== undefined && name !== undefined
            ? labeled.filter(({ element, graph }) => {
                  const written = writtenFor(element, graph, source);
                  return (
                      written?.startsWith("<") === true &&
                      nameOfTag(written) === name
                  );
              })
            : [];
    const left = named.length === 1 ? named : labeled;
    if (left.length > 1) return "several";
    return left[0] ?? null;
}

/** Each opening tag written in `source`, from its `<` to its `>`. */
function tagsIn(source: string): string[] {
    return source.match(OPENING_TAG_GLOBAL) ?? [];
}

/** The `name` attribute of the tag `source` starts with; `undefined` when
 * it starts with none, or has no name. */
function nameOfTag(source: string): string | undefined {
    const tag = source.match(OPENING_TAG)?.[0];
    if (tag === undefined) return undefined;
    const attribute = tag.match(/\sname\s*=\s*(?:"([^"]*)"|'([^']*)')/i);
    return attribute ? (attribute[1] ?? attribute[2]) : undefined;
}

const OPENING_TAG_SOURCE =
    "<[A-Za-z_][\\w.-]*(?:\\s+[^\\s=/>]+(?:\\s*=\\s*(?:\"[^\"]*\"|'[^']*'|[^\\s>]+))?)*\\s*/?>";
const OPENING_TAG = new RegExp(`^${OPENING_TAG_SOURCE}`);
const OPENING_TAG_GLOBAL = new RegExp(OPENING_TAG_SOURCE, "g");

/** What is written in `source` for the element `element` drawn in
 * `graph`, from the position the graph's `graphicalDescendants` (the
 * JavaScript core's) gives it; `undefined` when it gives none. */
function writtenFor(
    element: HeadlessFlatDastElement,
    graph: HeadlessFlatDastElement,
    source: string,
): string | undefined {
    const descendants = propsOf(graph).graphicalDescendants;
    if (!Array.isArray(descendants)) return undefined;
    const entry = descendants.find(
        (d: any) => d?.componentIdx === element.data?.id,
    );
    const start = entry?.position?.start?.offset;
    const end = entry?.position?.end?.offset;
    if (typeof start !== "number" || typeof end !== "number") return undefined;
    return source.slice(start, end).trimStart();
}

/** The kinds that have a description, with the fields of their style. */
const DESCRIBED: Record<string, { style: Set<string> } | undefined> = {
    point: { style: POINT_STYLE_FIELDS },
    vector: { style: VECTOR_STYLE_FIELDS },
    line: { style: LINE_LIKE_STYLE_FIELDS },
    lineSegment: { style: LINE_LIKE_STYLE_FIELDS },
    ray: { style: LINE_LIKE_STYLE_FIELDS },
    polyline: { style: LINE_LIKE_STYLE_FIELDS },
    curve: { style: LINE_LIKE_STYLE_FIELDS },
    circle: { style: FILLED_STYLE_FIELDS },
    polygon: { style: FILLED_STYLE_FIELDS },
    triangle: { style: FILLED_STYLE_FIELDS },
    rectangle: { style: FILLED_STYLE_FIELDS },
    regularPolygon: { style: FILLED_STYLE_FIELDS },
    graph: { style: new Set() },
    legend: { style: new Set() },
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
function passesThroughDifferences(
    want: unknown,
    heights: CurveHeights,
): string[] {
    if (!Array.isArray(want)) return ["passesThrough is not a list"];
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
        if (field === "passesThrough" && got.kind === "curve") {
            differences.push(
                ...passesThroughDifferences(
                    value,
                    (got as CurveDescription).passesThrough,
                ),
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
