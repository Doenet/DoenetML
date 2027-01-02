import type * as JSG from "jsxgraph";
import { asText } from "../_view-values";
import { typesetBoardText } from "./typeset";

/**
 * The label a graph object draws (#3344), as `DoenetViewer`'s objects draw
 * theirs: its text, typeset when it holds LaTeX (`\(...\)`), where its
 * `labelPosition` puts it, in the canvas's text color, or the object's
 * own when it applies its style to its label.
 */
export type GraphLabelProps = {
    /** Its text; none drawn when absent or empty. */
    labelForGraph?: string;
    labelHasLatex?: boolean;
    /** Where it sits; each kind has its default. */
    labelPosition?: string;
    /** Drawn in the object's color rather than the text's. */
    applyStyleToLabel?: boolean;
    /** Given an opaque background, so it stays legible over an axis, a
     * grid line or another object (`maskLabel`, default false). */
    maskLabel?: boolean;
    /** The object's layer, which a masked label's stacking follows. */
    layer?: number;
};

/**
 * A label's CSS: with `maskLabel`, the canvas's color behind it, raised
 * by its layer above the labels and objects beside it, as
 * `computeLabelMaskCssStyle` in DoenetViewer; else no background, and
 * JSXGraph's own layer (`LAYER_OFFSETS.overText`). Each sets every
 * property the other does, as JSXGraph applies a label's CSS
 * over what it had and never takes a property away.
 */
export function labelMaskCss(props: GraphLabelProps): string {
    if (!props.maskLabel) {
        return "background-color: transparent; z-index: 9;";
    }
    const layer = typeof props.layer === "number" ? props.layer : 0;
    return `background-color: var(--canvas); border: none; border-radius: 0; z-index: ${9 + layer};`;
}

/** How a kind of object places its label: a point beside itself, a line
 * (a segment, a ray, a vector) beside itself by JSXGraph's position, a
 * curve (a function's, one through points, an equilibrium curve) by
 * JSXGraph's position too, a shape (a polygon) where JSXGraph puts a
 * shape's label, an outline (a circle, a region, a polyline) there too, but
 * at JSXGraph's default label offset, which those keep, and an angle on the
 * side of its arc that JSXGraph picks by the way the angle opens. */
export type LabelKind =
    "point" | "line" | "curve" | "shape" | "outline" | "angle";

type Placement = {
    position?: string;
    offset: [number, number];
    anchorX: "left" | "right" | "middle" | "auto";
    anchorY: "top" | "bottom" | "middle" | "auto";
};

/** A point's label by its `labelPosition`, as `calculatePointLabelAnchor`. */
const POINT: Record<string, Placement> = {
    upperright: { offset: [5, 5], anchorX: "left", anchorY: "bottom" },
    upperleft: { offset: [-5, 5], anchorX: "right", anchorY: "bottom" },
    lowerright: { offset: [5, -5], anchorX: "left", anchorY: "top" },
    lowerleft: { offset: [-5, -5], anchorX: "right", anchorY: "top" },
    top: { offset: [0, 10], anchorX: "middle", anchorY: "bottom" },
    bottom: { offset: [0, -10], anchorX: "middle", anchorY: "top" },
    left: { offset: [-10, 0], anchorX: "right", anchorY: "middle" },
    right: { offset: [10, 0], anchorX: "left", anchorY: "middle" },
};

/** A line's label by its `labelPosition`, as
 * `getLineFamilyLabelPlacementSpec`; `center` on the line itself. */
const LINE: Record<string, Placement> = {
    upperright: {
        position: "urt",
        offset: [0, 0],
        anchorX: "left",
        anchorY: "bottom",
    },
    upperleft: {
        position: "ulft",
        offset: [0, 0],
        anchorX: "right",
        anchorY: "bottom",
    },
    lowerright: {
        position: "lrt",
        offset: [0, 0],
        anchorX: "left",
        anchorY: "top",
    },
    lowerleft: {
        position: "llft",
        offset: [0, 0],
        anchorX: "right",
        anchorY: "top",
    },
    top: {
        position: "top",
        offset: [0, 0],
        anchorX: "middle",
        anchorY: "bottom",
    },
    bottom: {
        position: "bot",
        offset: [0, 0],
        anchorX: "middle",
        anchorY: "top",
    },
    left: {
        position: "lft",
        offset: [0, 0],
        anchorX: "right",
        anchorY: "middle",
    },
    right: {
        position: "rt",
        offset: [0, 0],
        anchorX: "left",
        anchorY: "middle",
    },
    center: {
        position: "top",
        offset: [0, 0],
        anchorX: "middle",
        anchorY: "middle",
    },
};

/** A curve's label by its `labelPosition`, as DoenetViewer's `curve`
 * renderer places it; `upperRight` its default. */
const CURVE: Record<string, Placement> = {
    upperright: {
        position: "urt",
        offset: [-5, -10],
        anchorX: "right",
        anchorY: "middle",
    },
    upperleft: {
        position: "ulft",
        offset: [5, -10],
        anchorX: "left",
        anchorY: "middle",
    },
    lowerright: {
        position: "lrt",
        offset: [-5, 10],
        anchorX: "right",
        anchorY: "middle",
    },
    lowerleft: {
        position: "llft",
        offset: [5, 10],
        anchorX: "left",
        anchorY: "middle",
    },
    top: {
        position: "top",
        offset: [0, -10],
        anchorX: "left",
        anchorY: "middle",
    },
    bottom: {
        position: "bot",
        offset: [0, 10],
        anchorX: "left",
        anchorY: "middle",
    },
    left: {
        position: "lft",
        offset: [10, 0],
        anchorX: "left",
        anchorY: "middle",
    },
    right: {
        position: "rt",
        offset: [-10, 0],
        anchorX: "right",
        anchorY: "middle",
    },
};

/** Where a label of `kind` sits for `labelPosition`. */
export function labelPlacement(
    kind: LabelKind,
    labelPosition: string | undefined,
): Placement {
    // Any case, as the core reads it (`upperRight`).
    const position = (asText(labelPosition) ?? "").trim().toLowerCase();
    if (kind === "point") {
        return POINT[position] ?? POINT.upperright;
    }
    if (kind === "line") {
        return LINE[position] ?? LINE.upperright;
    }
    if (kind === "curve") {
        return CURVE[position] ?? CURVE.upperright;
    }
    if (kind === "outline") {
        // JSXGraph's label offset, which a circle and a curve keep (and
        // DoenetViewer's circle and region renderers leave as is).
        return { offset: [10, 10], anchorX: "left", anchorY: "middle" };
    }
    if (kind === "angle") {
        // JSXGraph reads which way the angle opens, and turns the label's
        // anchor away from its arc.
        return { offset: [0, 0], anchorX: "auto", anchorY: "auto" };
    }
    // A polygon's label: JSXGraph sets its offset to 0.
    return { offset: [0, 0], anchorX: "left", anchorY: "middle" };
}

/** The JSXGraph attributes of a label: where it sits, how it is typeset,
 * its color. */
export function labelAttributes(
    kind: LabelKind,
    props: GraphLabelProps,
    color: string,
    textColor = "var(--canvasText)",
): Record<string, unknown> {
    const { position, offset, anchorX, anchorY } = labelPlacement(
        kind,
        props.labelPosition,
    );
    return {
        ...(position ? { position } : {}),
        offset,
        anchorX,
        anchorY,
        useMathJax: Boolean(props.labelHasLatex),
        // MathJax typesets into HTML only: the board draws its texts in
        // SVG (`graph.tsx`), where a typeset label has no size and does
        // not show. DoenetViewer's labels are HTML, JSXGraph's default.
        // A masked label is HTML too: an SVG text has no background.
        display: props.labelHasLatex || props.maskLabel ? "html" : "internal",
        cssStyle: labelMaskCss(props),
        highlightCssStyle: labelMaskCss(props),
        parse: false,
        highlight: false,
        strokeColor: props.applyStyleToLabel ? color : textColor,
        highlightStrokeColor: props.applyStyleToLabel ? color : textColor,
        highlightStrokeOpacity: 1,
    };
}

/** How far a text's baseline is above the bottom of its line, for the
 * canvas's font: 3px of its 12px. */
const DESCENT = "-0.25em";

/**
 * Have a board's SVG texts that are anchored at their bottom stand on their
 * anchor by their line's bottom, as an HTML text (`DoenetViewer`'s) does:
 * JSXGraph puts an SVG text's baseline there, 3px lower.
 */
export function standTextsOnTheirBottom(board: JSG.Board) {
    const renderer = board.renderer as unknown as {
        updateInternalText?: (text: SvgText) => void;
    };
    const draw = renderer.updateInternalText;
    if (!draw) return;
    renderer.updateInternalText = function (text) {
        draw.call(this, text);
        if (
            text.getAnchorY() === "bottom" &&
            text.rendNode.getAttribute("dy") !== DESCENT
        ) {
            text.rendNode.setAttribute("dy", DESCENT);
        }
    };
}
type SvgText = { rendNode: SVGElement; getAnchorY(): string };

/** What a label was last drawn as, so it changes only when its props do. */
export type DrawnLabel = { key: string | null };

/** A label as it is drawn: none, or its text, settings and colors. */
function labelKey(
    props: GraphLabelProps,
    color: string,
    textColor: string,
): string | null {
    const text = asText(props.labelForGraph) ?? "";
    if (text === "") return null;
    return JSON.stringify([
        text,
        Boolean(props.labelHasLatex),
        props.labelPosition ?? null,
        Boolean(props.applyStyleToLabel),
        labelMaskCss(props),
        color,
        textColor,
    ]);
}

/**
 * Bring `element`'s label in step with `props`: made, shown, its text and
 * its settings changed, or hidden when it has none. `drawn` is what it was
 * last drawn as, kept by the renderer. It is drawn in `color`, the
 * object's, when it applies its style to its label, else in `textColor`.
 */
export function syncLabel(
    element: JSG.GeometryElement,
    drawn: DrawnLabel,
    kind: LabelKind,
    props: GraphLabelProps,
    color: string,
    textColor = "var(--canvasText)",
) {
    const key = labelKey(props, color, textColor);
    if (key === drawn.key) {
        if (kind === "line" && key !== null) {
            keepLineLabelInGraph(element, props);
        }
        return;
    }
    drawn.key = key;
    if (key === null) {
        if (element.hasLabel) {
            element.setAttribute({ withLabel: false });
        }
        return;
    }
    // Its settings before its text, so a LaTeX label is typeset as set:
    // given to the label JSXGraph makes, and to the one it already has.
    const attributes = labelAttributes(kind, props, color, textColor);
    const { display, ...settings } = attributes;
    // JSXGraph draws a text in HTML or in SVG as it was made, and fails
    // when told to change: a label that changes between them is made anew.
    const made = element.label as
        (JSG.Text & { visProp: Record<string, unknown> }) | null | undefined;
    if (made && made.visProp.display !== display) {
        element.board.removeObject(made);
        (element as unknown as { label: null }).label = null;
    }
    // Its settings before it is made, so it is made as they say.
    element.setAttribute({
        label: attributes,
    } as JSG.GeometryElementAttributes);
    element.setAttribute({ withLabel: true });
    element.label?.setAttribute(settings);
    element.setName(asText(props.labelForGraph) ?? "");
    if (element.label) {
        element.label.needsUpdate = true;
        element.label.update();
        if (props.labelHasLatex) {
            typesetBoardText(element.label);
        }
    }
    if (kind === "line") {
        keepLineLabelInGraph(element, props);
        // Again once it is measured as drawn: after the first paint, once
        // its fonts load, and a little later (a typeset label grows), as
        // DoenetViewer's `stabilizeInitialLineFamilyLabelPlacement`.
        const again = () => {
            if (drawn.key === key && element.board) {
                keepLineLabelInGraph(element, props);
            }
        };
        if (typeof requestAnimationFrame === "function") {
            requestAnimationFrame(again);
        }
        if (typeof document !== "undefined") {
            document.fonts?.ready.then(again);
        }
        setTimeout(again, 120);
    }
}

/**
 * Keep a line's label inside the graph, as DoenetViewer's
 * `adjustLineFamilyLabelAnchorXToStayInGraph`: a label that would run
 * past the board's right edge is anchored at its right instead, one that
 * would run past its left edge at its left.
 */
function keepLineLabelInGraph(
    element: JSG.GeometryElement,
    props: GraphLabelProps,
) {
    const label = element.label as
        | (JSG.Text & {
              size?: [number, number];
              visProp: Record<string, unknown>;
              fullUpdate?: () => void;
          })
        | undefined;
    const anchor = (
        element as unknown as { getLabelAnchor?: () => JSG.Coords }
    ).getLabelAnchor?.();
    if (!label || !anchor || !label.size) return;
    const { anchorX, offset } = labelPlacement("line", props.labelPosition);
    const width = Number(label.size[0]);
    const x = Number(anchor.scrCoords[1]) + offset[0];
    const margin = 6;
    const maxX = Number(element.board.canvasWidth) - margin;
    if (!Number.isFinite(width) || !Number.isFinite(x) || maxX <= margin) {
        return;
    }
    const [left, right] =
        anchorX === "left"
            ? [x, x + width]
            : anchorX === "right"
              ? [x - width, x]
              : [x - width / 2, x + width / 2];
    const fitted =
        right > maxX && anchorX !== "right"
            ? "right"
            : left < margin && anchorX !== "left"
              ? "left"
              : anchorX;
    if (label.visProp.anchorx !== fitted) {
        label.visProp.anchorx = fitted;
        label.needsUpdate = true;
        label.fullUpdate?.();
    }
}

/** What a graph sends of an axis's label: its text, whether it holds
 * LaTeX, and where it sits. */
export type AxisLabel = {
    text: string;
    hasLatex: boolean;
    /** The x-axis's: `right` (default) or `left`; the y-axis's: `top`
     * (default) or `bottom`. */
    position?: string;
    /** The y-axis's: `left` (default) or `right` of the axis. */
    alignment?: string;
};

/** Where an axis's label sits, as `DoenetViewer`'s `createXAxis` and
 * `createYAxis` put it: at the axis's end, beside it. */
export function axisLabelAttributes(
    axis: "x" | "y",
    { position, alignment, hasLatex }: AxisLabel,
): Record<string, unknown> {
    let placement: {
        position: string;
        offset: [number, number];
        anchorX: string;
    };
    if (axis === "x") {
        placement =
            position === "left"
                ? { position: "lft", offset: [-5, 10], anchorX: "left" }
                : { position: "rt", offset: [5, 10], anchorX: "right" };
    } else {
        const bottom = position === "bottom";
        const right = alignment === "right";
        placement = {
            position: bottom ? "lft" : "rt",
            offset: [right ? 10 : -10, bottom ? 5 : -5],
            anchorX: right ? "left" : "right",
        };
    }
    return {
        ...placement,
        // The board draws its texts in SVG, where MathJax's HTML takes no
        // room and isn't drawn: a label with math is drawn in HTML, as the
        // graph's other labels with math are.
        display: hasLatex ? "html" : "internal",
        useMathJax: hasLatex,
        parse: false,
        strokeColor: "var(--canvasText)",
        highlight: false,
    };
}

/** Bring an axis's label in step with what the graph sends: made, its
 * text and place changed, or hidden when it has none. */
export function syncAxisLabel(
    axisElement: JSG.GeometryElement,
    drawn: DrawnLabel,
    axis: "x" | "y",
    label: AxisLabel | null,
) {
    const key =
        label && label.text !== ""
            ? JSON.stringify([
                  label.text,
                  label.hasLatex,
                  label.position ?? null,
                  label.alignment ?? null,
              ])
            : null;
    if (key === drawn.key) {
        return;
    }
    drawn.key = key;
    if (key === null) {
        if (axisElement.hasLabel) {
            axisElement.setAttribute({ withLabel: false });
        }
        return;
    }
    const attributes = axisLabelAttributes(axis, label!);
    const { display, ...settings } = attributes;
    // JSXGraph draws a text in HTML or in SVG as it was made, and fails
    // when told to change: a label that changes between them is made anew.
    const made = axisElement.label as
        (JSG.Text & { visProp: Record<string, unknown> }) | null | undefined;
    if (made && made.visProp.display !== display) {
        axisElement.board.removeObject(made);
        (axisElement as unknown as { label: null }).label = null;
    }
    // Its settings before it is made, so it is made as they say.
    axisElement.setAttribute({
        label: attributes,
    } as JSG.GeometryElementAttributes);
    axisElement.setAttribute({ withLabel: true });
    axisElement.label?.setAttribute(settings);
    axisElement.setName(label!.text);
    if (axisElement.label) {
        axisElement.label.needsUpdate = true;
        axisElement.label.update();
        if (attributes.useMathJax) {
            typesetBoardText(axisElement.label);
        }
    }
}
