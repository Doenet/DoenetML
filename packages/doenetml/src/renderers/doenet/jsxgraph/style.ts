import { layerChanged } from "./painting-order";
import type * as JSG from "jsxgraph";
import { indicatorFace, isOff, type Sides } from "./off-graph";
import { getOrInjectPattern } from "./fill-pattern";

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
    /** `solid`, or a pattern: `horizontal`, `vertical`, `diagonal`,
     * `backdiagonal`, `dots`, `diamonds`. */
    fillStyle?: string;
    /** The opacity of a pattern's marks. */
    fillPatternOpacity?: number;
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
    /** False when a drag may not move the whole of it (ADR 0070), as some
     * kinds send it in place of `movable`. */
    draggable?: boolean;
    /** The layer it is drawn on (`layer`, default 0): each of its objects
     * is drawn at `10 * layer` above the offset its kind is drawn at, as
     * `DoenetViewer`'s. */
    layer?: number;
    /** False when its coordinates don't show while it is dragged (sent
     * only then; shown by default). */
    showCoordsWhenDragging?: boolean;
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
 * made with). `{}` with no style.
 *
 * A filled shape whose `fillStyle` is a pattern, on `board`, is filled
 * with the pattern, which holds both its background, the canvas at the
 * fill's opacity, and its marks, at `fillPatternOpacity`: the shape itself
 * is drawn opaque, and at half that when highlighted, as `DoenetViewer`'s
 * `getPatternFillAttributes`. */
export function fillAttributes(
    style: SelectedStyle | undefined,
    darkMode: boolean,
    filled: boolean,
    board?: JSG.Board,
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
        const fillStyle = style.fillStyle ?? "solid";
        if (board && color !== undefined && fillStyle !== "solid") {
            const pattern = getOrInjectPattern({
                defsEl: ((board.renderer as any)?.defs ??
                    null) as SVGDefsElement | null,
                boardId: board.container,
                fillStyle,
                fillColor: color,
                fillOpacity: style.fillOpacity,
                canvasColor: darkMode ? "#121212" : "white",
                fillPatternOpacity: style.fillPatternOpacity ?? 1,
            });
            if (pattern !== color) {
                out.fillColor = pattern;
                out.highlightFillColor = pattern;
                out.fillOpacity = 1;
                out.highlightFillOpacity = 0.5;
            }
        }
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

/** The JSXGraph attributes of a point's marker in `style`, as
 * `DoenetViewer`'s point draws it: its shape, size, color and opacity. A
 * filled marker is its color with no stroke; an open one (`open`, or its
 * style draws it open, or a cross or a plus, which have no inside) is its
 * color's outline around the board's background. Off the board (`sides`)
 * it is a triangle pointing to the edge it went off. `{}` with no style
 * but for an `open` point's hollow fill and an off-board point's face. */
export function markerAttributes(
    style: SelectedStyle | undefined,
    darkMode: boolean,
    open: boolean | undefined,
    sides: Sides = [0, 0],
): Record<string, unknown> {
    const shape = style?.markerStyle ?? "";
    const hollow =
        open === true ||
        (open === undefined && style?.markerFilled === false) ||
        (style !== undefined && (shape === "cross" || shape === "plus"));
    const out: Record<string, unknown> = {};
    if (style) {
        const face = FACES[shape] ?? "circle";
        out.face = indicatorFace(face, sides);
        if (typeof style.markerSize === "number") {
            out.size = markerSize(style.markerSize, face);
        }
        const color = markerColor(style, darkMode);
        if (color !== undefined) {
            out.strokeColor = hollow ? color : "none";
            out.fillColor = color;
        }
        out.highlightStrokeColor = "var(--lightBlue)";
        out.highlightFillColor = "var(--mainGray)";
        if (typeof style.markerOpacity === "number") {
            out.strokeOpacity = style.markerOpacity;
            // An open marker's inside is opaque whatever its opacity.
            out.fillOpacity = hollow ? 1 : style.markerOpacity;
        }
        out.highlightStrokeOpacity = 1;
        out.highlightFillOpacity = 1;
    } else if (isOff(sides)) {
        out.face = indicatorFace("circle", sides);
    } else {
        out.face = "circle";
    }
    if (hollow) {
        out.fillColor = "var(--canvas)";
        if (!style) out.highlightFillColor = "var(--canvas)";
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

/** The color a drag handle shows in under the pointer, as
 * `resolveHandleColor`. */
export function handleColor(darkMode: boolean): string {
    return darkMode ? "#b0b0b0" : "#404040";
}

/** A drag handle's attributes: clear, but shown in the handle color under
 * the pointer. */
export function handleAttributes(darkMode: boolean): Record<string, unknown> {
    return {
        fillColor: "none",
        strokeColor: "none",
        highlightStrokeColor: "none",
        highlightFillColor: handleColor(darkMode),
        highlight: true,
    };
}

/** The handles that show though the pointer isn't on them. */
const shownHandles = new WeakSet<JSG.GeometryElement>();

/** Show `handles` while the pointer is on `o`, or the keyboard's focus, so
 * a student sees what of it can be dragged, as `DoenetViewer` shows a
 * shape's vertices. `redraw` draws the element in its style again. */
export function showHandlesOver(
    o: JSG.GeometryElement,
    handles: JSG.GeometryElement[],
    redraw: () => void,
) {
    const show = () => {
        handles.forEach((h) => shownHandles.add(h));
        redraw();
    };
    const hide = () => {
        handles.forEach((h) => shownHandles.delete(h));
        redraw();
    };
    o.on("over", show);
    o.on("out", hide);
    o.on("hit", show);
    o.on("keyfocusout", hide);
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
    /** Stroked in its line color alone, keeping their own width, dash
     * and opacity: an angle's arc, as `DoenetViewer`'s. */
    strokeColorOnly?: JSG.GeometryElement[];
    /** Filled in its fill color: a circle, a polygon. */
    fill?: JSG.GeometryElement[];
    /** Whether it is filled now (its fill's opacity is its style's). */
    filled?: boolean;
    /** Drawn dashed whatever its line style (an unstable equilibrium). */
    dashed?: boolean;
    /** Handles a reader drags (a vector's ends, a polygon's vertices):
     * not drawn but under the pointer, where they show in the handle
     * color, as `DoenetViewer`'s `buildDragHandleAttributes`. */
    handles?: JSG.GeometryElement[];
    /** Points drawn as markers in its marker style (a cobweb's vertex),
     * filled and outlined in its marker color. */
    markers?: JSG.GeometryElement[];
    /** A point's marker, whether it is drawn open, and the edges of the
     * board it is off, where it is. */
    marker?: JSG.GeometryElement;
    open?: boolean;
    offSides?: Sides;
    /** What a drag of the whole object moves: fixed when it is held in
     * place or the core says it is not movable. */
    drag?: JSG.GeometryElement[];
    /** What is lit under the pointer to show that a drag moves the whole
     * object, when that is not `drag` (a polygon, whose own `update` says
     * what of it is fixed). */
    lit?: JSG.GeometryElement[];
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
    for (const o of targets.fill ?? []) {
        setAttributes(
            o,
            "fill",
            fillAttributes(style, darkMode, targets.filled === true, o.board),
        );
    }
    const lineColor = strokeColor(style, darkMode);
    if (lineColor !== undefined) {
        for (const o of targets.strokeColorOnly ?? []) {
            setAttributes(o, "stroke", {
                strokeColor: lineColor,
                highlightStrokeColor: lineColor,
            });
        }
    }
    for (const o of targets.handles ?? []) {
        setAttributes(o, "handle", {
            ...handleAttributes(darkMode),
            ...(shownHandles.has(o) && { fillColor: handleColor(darkMode) }),
        });
    }
    if (targets.markers?.length) {
        const marker = markerAttributes(style, darkMode, false);
        if (marker.fillColor !== undefined) {
            marker.strokeColor = marker.fillColor;
        }
        for (const o of targets.markers) {
            setAttributes(o, "marker", marker);
        }
    }
    if (targets.marker) {
        setAttributes(
            targets.marker,
            "marker",
            markerAttributes(style, darkMode, targets.open, targets.offSides),
        );
    }
    if (typeof props.layer === "number") {
        setLayers(targets, props.layer);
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
    // A point's coordinates show while it is dragged, as DoenetViewer's
    // `showInfoBox: SVs.showCoordsWhenDragging`: on a point, and on a
    // shape's handles and parts (its vertices, an end, a curve's points
    // and controls), unless written false; never
    // on one that can't be dragged, nor on a point drawn at the board's
    // edge for being off it.
    const coords = props.showCoordsWhenDragging !== false;
    for (const o of new Set([
        ...(targets.handles ?? []),
        ...(targets.parts ?? []),
    ])) {
        setInfobox(o, coords && o.getAttribute("fixed") !== true);
    }
    if (targets.marker) {
        setInfobox(
            targets.marker,
            coords &&
                targets.marker.getAttribute("fixed") !== true &&
                !(targets.offSides?.[0] || targets.offSides?.[1]),
        );
    }
    // What a drag cannot move is not lit under the pointer, as
    // DoenetViewer's `highlight: !fixLocation`, which `draggable="false"`
    // sets too; lit again once it can be (#5925).
    const still = held || props.movable === false || props.draggable === false;
    for (const o of targets.lit ?? targets.drag ?? []) {
        if (still && o.getAttribute("highlight") === true) {
            unlit.add(o);
            o.setAttribute({ highlight: false });
        } else if (!still && unlit.has(o)) {
            unlit.delete(o);
            o.setAttribute({ highlight: true });
        }
    }
}

/** Show `o`'s coordinates while it is dragged, or don't. */
function setInfobox(o: JSG.GeometryElement, show: boolean) {
    if (o.getAttribute("showInfobox") !== show) {
        // A point's attribute, which the element types don't list.
        o.setAttribute({ showInfobox: show } as JSG.GeometryElementAttributes);
    }
}

/** The objects `applyStyle` stopped lighting because they could not be
 * moved. */
const unlit = new WeakSet<object>();

/** `layer` as one JSXGraph can draw on: an author's layer can be
 * negative or no number (`layer="-1"`), and JSXGraph's `setLayer`, which
 * clamps a layer above its last itself, throws on one below 0 or one that
 * is no number. */
export function boardLayer(layer: number): number {
    if (Number.isNaN(layer)) return 0;
    return Math.max(layer, 0);
}

/** Draw every object of `targets` on `layer`, each keeping the offset its
 * kind is drawn at (`LAYER_OFFSETS`, under 10). */
function setLayers(targets: StyleTargets, layer: number) {
    const objects = new Set<JSG.GeometryElement>([
        ...(targets.stroke ?? []),
        ...(targets.strokeColorOnly ?? []),
        ...(targets.fill ?? []),
        ...(targets.handles ?? []),
        ...(targets.markers ?? []),
        ...(targets.drag ?? []),
        ...(targets.parts ?? []),
        ...(targets.marker ? [targets.marker] : []),
    ]);
    for (const o of objects) {
        const current = o.getAttribute("layer");
        if (typeof current !== "number") continue;
        const wanted = boardLayer(10 * layer + (((current % 10) + 10) % 10));
        if (current !== wanted) {
            o.setAttribute({ layer: wanted });
            layerChanged(o.board);
        }
    }
}
