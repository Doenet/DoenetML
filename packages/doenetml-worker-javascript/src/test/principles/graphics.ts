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
 * Only a point has a description so far. Every other element drawn in a
 * graph is described by its kind alone (`kindOf`).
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

/** A component drawn in a graph that has no description yet: its kind. */
export type KindOnly = { kind: string };

export type GraphicalDescription = PointDescription | KindOnly;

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
                `it is drawn as a ${got.kind}, which has no description yet: no ${field} to check`,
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
