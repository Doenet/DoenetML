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
 * A point and a vector have descriptions so far. Every other element drawn
 * in a graph is described by its kind alone (`kindOf`).
 */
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

/** A component drawn in a graph that has no description yet: its kind. */
export type KindOnly = { kind: string };

export type GraphicalDescription =
    PointDescription | VectorDescription | KindOnly;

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

/** The fields a `renders` check may name, of any description, and in a
 * `style`: what a check names is compared with the description of what is
 * drawn, which says which of them it has. */
export const RENDERS_FIELDS = new Set([...POINT_FIELDS, ...VECTOR_FIELDS]);
export const RENDERS_STYLE_FIELDS = new Set([
    ...POINT_STYLE_FIELDS,
    ...VECTOR_STYLE_FIELDS,
]);
/** The fields that are lists of coordinates. */
export const COORDINATE_FIELDS = new Set(["coords", "tail", "head"]);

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
    const selected = props.selectedStyle as Record<string, any> | undefined;
    const style: VectorStyle = {};
    if (selected) {
        style.lineColor = selected.lineColor;
        style.lineColorDarkMode = selected.lineColorDarkMode;
        style.lineWidth = selected.lineWidth;
        // As `styleToDash` draws it: dashed, dotted, or else solid.
        style.lineStyle =
            selected.lineStyle === "dashed" || selected.lineStyle === "dotted"
                ? selected.lineStyle
                : selected.lineStyle === undefined
                  ? undefined
                  : "solid";
        style.lineOpacity = selected.lineOpacity;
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
    }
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
    return KIND_OF_ELEMENT[element.name] ?? element.name;
}

/** What the element `element` draws in a graph. */
export function describe(
    element: HeadlessFlatDastElement,
): GraphicalDescription {
    const kind = kindOf(element);
    if (kind === "point") return describePoint(propsOf(element));
    if (kind === "vector") return describeVector(propsOf(element));
    return { kind };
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

/** The element drawn in a graph for the component `componentIdx`, found
 * from the root through what is drawn; `null` if none is. */
export function elementInGraph(
    flatDast: HeadlessFlatDast,
    componentIdx: number,
): HeadlessFlatDastElement | null {
    function search(
        children: HeadlessFlatDastContent[],
    ): HeadlessFlatDastElement | null {
        for (const child of children) {
            if (typeof child === "string") continue;
            const element = flatDast.elements[child.id] as Element | undefined;
            if (!element || propsOf(element).hidden === true) continue;
            if (element.type === "element" && element.name === "graph") {
                for (const el of drawnInGraph(flatDast, element)) {
                    if (el.data?.id === componentIdx) return el;
                }
            }
            const inside = search(element.children ?? []);
            if (inside) return inside;
        }
        return null;
    }
    return search(flatDast.children);
}

/** The kinds that have a description, with the fields of their style. */
const DESCRIBED: Record<string, { style: Set<string> } | undefined> = {
    point: { style: POINT_STYLE_FIELDS },
    vector: { style: VECTOR_STYLE_FIELDS },
};

/** How a value of a description is written in a message. */
function written(value: unknown): string {
    return value === undefined ? "not sent" : JSON.stringify(value);
}

function sameValue(field: string, want: unknown, got: unknown): boolean {
    if (typeof want === "number" && typeof got === "number") {
        return Math.abs(want - got) <= 1e-9 * Math.max(1, Math.abs(want));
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

/**
 * How `got` differs from `want` in the fields `want` names, each as a
 * sentence (`style.markerColor is "#1f5dff", expected "#D4042D"`); none
 * when every field named matches. Fields `want` leaves out aren't compared.
 * A color is compared without case, a number to within 1e-9 (1e-9 of its
 * size, for a number larger than 1).
 */
export function rendersDifferences(
    want: Record<string, unknown>,
    got: GraphicalDescription,
): string[] {
    const differences: string[] = [];
    const gotFields = got as Record<string, unknown>;
    for (const [field, value] of Object.entries(want)) {
        if (field === "kind") {
            if (value !== got.kind) {
                differences.push(
                    `it is drawn as a ${got.kind}, expected a ${String(value)}`,
                );
            }
            continue;
        }
        if (!(field in gotFields)) {
            differences.push(
                DESCRIBED[got.kind]
                    ? `it is drawn as a ${got.kind}, which has no ${field}`
                    : `it is drawn as a ${got.kind}, which has no description yet: no ${field} to check`,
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
                        `it is drawn as a ${got.kind}, whose style has no ${key}`,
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
