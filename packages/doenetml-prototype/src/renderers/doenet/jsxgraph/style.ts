import type * as JSG from "jsxgraph";

/**
 * A graph object's style as a core sends it (#2921, #3292): its
 * `selectedStyle`, the style its `styleNumber` names with its own
 * overrides over it (ADR 0084), and its label's text colors. The renderers
 * draw it as `DoenetViewer`'s do: its stroke's color, width, dash and
 * opacity; its fill's color and opacity when it is filled; a point's
 * marker, its shape, size, color and whether it is filled; each color in
 * the light theme or the dark one.
 *
 * An object a core sends no style for keeps the look it was made with
 * (`look.ts`).
 */
export type SelectedStyle = {
    lineColor?: string;
    lineColorDarkMode?: string;
    lineWidth?: number;
    lineStyle?: string;
    lineOpacity?: number;
    fillColor?: string;
    fillColorDarkMode?: string;
    fillOpacity?: number;
    markerColor?: string;
    markerColorDarkMode?: string;
    markerStyle?: string;
    markerSize?: number;
    markerFilled?: boolean;
    markerOpacity?: number;
    textColor?: string;
    textColorDarkMode?: string;
};

/** What a graph object sends of its style and of what holds it in place. */
export type StyleProps = {
    selectedStyle?: SelectedStyle;
    /** Its label's text colors, when it has a label. */
    labelTextStyle?: { textColor?: string; textColorDarkMode?: string };
    applyStyleToLabel?: boolean;
    /** `fixed` or `fixLocation` holds it: no drag moves it
     * (INHERITANCE-1.1, 1.2). */
    fixed?: boolean;
    fixLocation?: boolean;
    /** Whether a drag may move it at all, as the core decides it. */
    movable?: boolean;
};

/** Whether `fixed` or `fixLocation` holds the object in place: neither it
 * nor any of its parts (an end, a vertex) may be dragged. */
export function isHeld(props: StyleProps): boolean {
    return props.fixed === true || props.fixLocation === true;
}

/** A color for the theme: its dark-mode variant in the dark one, when it
 * has one. */
function themed(
    light: string | undefined,
    dark: string | undefined,
    darkMode: boolean,
): string | undefined {
    return darkMode ? (dark ?? light) : light;
}

/** How a line style is dashed, as `styleToDash`: `dashed` 2, `dotted` 1,
 * any other solid. */
export function dashOf(lineStyle: string | undefined, dashed?: boolean) {
    if (lineStyle === "dashed" || dashed) return 2;
    if (lineStyle === "dotted") return 1;
    return 0;
}

/** The color a stroke is drawn in, `undefined` with no style. */
export function strokeColor(
    style: SelectedStyle | undefined,
    darkMode: boolean,
): string | undefined {
    return themed(style?.lineColor, style?.lineColorDarkMode, darkMode);
}

/** The color a point's marker is drawn in, `undefined` with no style. */
export function markerColor(
    style: SelectedStyle | undefined,
    darkMode: boolean,
): string | undefined {
    return themed(style?.markerColor, style?.markerColorDarkMode, darkMode);
}

/** The JSXGraph attributes of a stroke in `style`; `{}` with no style. A
 * highlighted stroke is drawn at half its opacity, as `DoenetViewer`'s. */
export function strokeAttributes(
    style: SelectedStyle | undefined,
    darkMode: boolean,
    { dashed }: { dashed?: boolean } = {},
): Record<string, unknown> {
    if (!style)
        return dashed === undefined ? {} : { dash: dashOf(undefined, dashed) };
    const out: Record<string, unknown> = {};
    const color = strokeColor(style, darkMode);
    if (color !== undefined) {
        out.strokeColor = color;
        out.highlightStrokeColor = color;
    }
    if (typeof style.lineWidth === "number") {
        out.strokeWidth = style.lineWidth;
        out.highlightStrokeWidth = style.lineWidth;
    }
    if (typeof style.lineOpacity === "number") {
        out.strokeOpacity = style.lineOpacity;
        out.highlightStrokeOpacity = style.lineOpacity * 0.5;
    }
    out.dash = dashOf(style.lineStyle, dashed);
    return out;
}

/** The JSXGraph attributes of a fill in `style`: its color, and its
 * opacity when it is `filled` (an unfilled shape keeps the opacity it was
 * made with). `{}` with no style. */
export function fillAttributes(
    style: SelectedStyle | undefined,
    darkMode: boolean,
    filled: boolean,
): Record<string, unknown> {
    if (!style) return {};
    const out: Record<string, unknown> = {};
    const color = themed(style.fillColor, style.fillColorDarkMode, darkMode);
    if (color !== undefined) {
        out.fillColor = color;
        out.highlightFillColor = color;
    }
    if (filled && typeof style.fillOpacity === "number") {
        out.fillOpacity = style.fillOpacity;
        out.highlightFillOpacity = style.fillOpacity * 0.5;
    }
    return out;
}

/** JSXGraph's face for a marker shape, as `DoenetViewer`'s points take
 * them; a circle for any other. */
const FACES: Record<string, string> = {
    circle: "circle",
    square: "square",
    triangle: "triangleup",
    triangleup: "triangleup",
    triangledown: "triangledown",
    triangleleft: "triangleleft",
    triangleright: "triangleright",
    diamond: "diamond",
    cross: "cross",
    plus: "plus",
};

/** A marker's size as `normalizePointSize` draws it: a shape with less
 * ink than a circle is drawn larger, so they look the same size. */
export function markerSize(size: number, face: string): number {
    if (face === "diamond") return size * 1.4;
    if (face === "plus") return size * 1.2;
    if (face === "square") return size * 1.1;
    if (face.startsWith("triangle")) return size * 1.5;
    return size;
}

/** The JSXGraph attributes of a point's marker in `style`: its shape,
 * size, color and opacity, filled unless it is `open` or its style draws
 * it open. `{}` with no style but for an `open` point's hollow fill. */
export function markerAttributes(
    style: SelectedStyle | undefined,
    darkMode: boolean,
    open: boolean | undefined,
): Record<string, unknown> {
    const hollow =
        open === true || (open === undefined && style?.markerFilled === false);
    const out: Record<string, unknown> = {};
    if (style) {
        const face = FACES[style.markerStyle ?? ""] ?? "circle";
        out.face = face;
        if (typeof style.markerSize === "number") {
            out.size = markerSize(style.markerSize, face);
        }
        const color = markerColor(style, darkMode);
        if (color !== undefined) {
            out.strokeColor = color;
            out.highlightStrokeColor = color;
            out.fillColor = color;
            out.highlightFillColor = color;
        }
        if (typeof style.markerOpacity === "number") {
            out.strokeOpacity = style.markerOpacity;
            out.fillOpacity = style.markerOpacity;
            out.highlightStrokeOpacity = style.markerOpacity * 0.5;
            out.highlightFillOpacity = style.markerOpacity * 0.5;
        }
    }
    if (hollow) {
        out.fillColor = "var(--canvas)";
        out.highlightFillColor = "var(--canvas)";
    }
    return out;
}

/** The color a label's text is drawn in: the object's own color (`own`)
 * when it applies its style to its label, else its label's text color, else
 * the canvas's text color. */
export function labelColor(
    props: StyleProps,
    own: string | undefined,
    darkMode: boolean,
): string {
    if (props.applyStyleToLabel && own !== undefined) return own;
    const text = props.labelTextStyle;
    return (
        themed(text?.textColor, text?.textColorDarkMode, darkMode) ??
        "var(--canvasText)"
    );
}

/** What each channel of an object's attributes (its stroke, its fill, its
 * marker) was last set to, so they are set only when they change. */
const lastSet = new WeakMap<object, Map<string, string>>();

/** Set `attributes` on `o` for `channel`, unless they are what that
 * channel last set. */
export function setAttributes(
    o: JSG.GeometryElement,
    channel: string,
    attributes: Record<string, unknown>,
) {
    if (Object.keys(attributes).length === 0) return;
    const key = JSON.stringify(attributes);
    let set = lastSet.get(o);
    if (!set) {
        set = new Map();
        lastSet.set(o, set);
    }
    if (set.get(channel) === key) return;
    set.set(channel, key);
    o.setAttribute(attributes);
}

/** The objects of a graph element its style is drawn on, and how. */
export type StyleTargets = {
    /** Stroked in its line style: a line, a segment, a circle's curve,
     * a shape's sides. */
    stroke?: JSG.GeometryElement[];
    /** Filled in its fill color: a circle, a polygon. */
    fill?: JSG.GeometryElement[];
    /** Whether it is filled now (its fill's opacity is its style's). */
    filled?: boolean;
    /** Drawn dashed whatever its line style (an unstable equilibrium). */
    dashed?: boolean;
    /** Handles a reader drags (a vector's ends, a polygon's vertices),
     * drawn in its line color. */
    handles?: JSG.GeometryElement[];
    /** A point's marker, and whether it is drawn open. */
    marker?: JSG.GeometryElement;
    open?: boolean;
    /** What a drag of the whole object moves: fixed when it is held in
     * place or the core says it is not movable. */
    drag?: JSG.GeometryElement[];
    /** What drags one part alone (an end's handle): fixed when it is held
     * in place. */
    parts?: JSG.GeometryElement[];
};

/** Draw `props`' style on `targets`, and fix what a drag moves when it is
 * held in place. */
export function applyStyle(
    targets: StyleTargets,
    props: StyleProps,
    darkMode: boolean,
) {
    const style = props.selectedStyle;
    const stroke = strokeAttributes(style, darkMode, {
        dashed: targets.dashed,
    });
    for (const o of targets.stroke ?? []) {
        setAttributes(o, "stroke", stroke);
    }
    const fill = fillAttributes(style, darkMode, targets.filled === true);
    for (const o of targets.fill ?? []) {
        setAttributes(o, "fill", fill);
    }
    const color = strokeColor(style, darkMode);
    if (color !== undefined) {
        for (const o of targets.handles ?? []) {
            setAttributes(o, "handle", {
                strokeColor: color,
                fillColor: color,
                highlightStrokeColor: color,
                highlightFillColor: color,
            });
        }
    }
    if (targets.marker) {
        setAttributes(
            targets.marker,
            "marker",
            markerAttributes(style, darkMode, targets.open),
        );
    }
    const held = isHeld(props);
    const fixed = [
        ...(held || props.movable === false ? (targets.drag ?? []) : []),
        ...(held ? (targets.parts ?? []) : []),
    ];
    for (const o of fixed) {
        if (o.getAttribute("fixed") !== true) {
            o.setAttribute({ fixed: true });
        }
    }
}
