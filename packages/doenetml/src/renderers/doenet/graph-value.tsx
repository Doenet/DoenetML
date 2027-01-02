import React from "react";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext, LAYER_OFFSETS } from "./graph";
import {
    finite,
    isPoints,
    setTextCoords,
    sendClicked,
    sendFocused,
    setVisible,
    useGraphObjects,
} from "./jsxgraph/use-graph-objects";
import { onDrag } from "./jsxgraph/drag-object";
import { useCoreAction } from "./_core-action";
import { typesetBoardText } from "./jsxgraph/typeset";
import { labelMaskCss } from "./jsxgraph/label";
import type { ResolvedStyleDefinition } from "@doenet/utils";
import { useAppSelector } from "../../state/hooks";
import { darkModeSelector } from "../../state/redux-slices/global";
import { boardLayer, isHeld } from "./jsxgraph/style";

/** A value's text color: its style's, else the canvas's. JSXGraph writes a
 * text's `strokeColor` over the `color` of its CSS, so it is given both. */
function textColor(props: ValueData["props"], darkMode: boolean): string {
    const style = props.selectedStyle;
    return (
        (darkMode ? style?.textColorDarkMode : style?.textColor) ||
        "var(--canvasText)"
    );
}

/** A value's CSS: its style's text color, else the canvas's; a `<label>`'s
 * mask; its place among the board's texts; and its style's background
 * color, behind it, as DoenetViewer's
 * `text.tsx` draws a text in a graph (#4227; INHERITANCE-1.13). */
function css(props: ValueData["props"], darkMode: boolean): string {
    const style = props.selectedStyle;
    const background = darkMode
        ? style?.backgroundColorDarkMode
        : style?.backgroundColor;
    return (
        `color: ${textColor(props, darkMode)}; ${labelMaskCss(props)} ${stackingCss(props)}` +
        (background ? ` background-color: ${background};` : "")
    );
}

/**
 * Where a value is stacked among the texts at an anchor: one of a larger
 * `layer` over one of a smaller (graph.painting-order). A z-index, as the
 * texts are HTML over the board, and not the text's JSXGraph `layer`,
 * which JSXGraph can't change on an HTML text once it is made. A masked
 * `<label>` is over the other texts of its layer.
 */
function stackingCss({ layer, maskLabel }: ValueData["props"]): string {
    const offset = maskLabel ? LAYER_OFFSETS.overText : LAYER_OFFSETS.text;
    return `z-index: ${boardLayer(10 * (layer ?? 0) + offset)};`;
}

type ValueData = {
    props: {
        /** Where it is drawn. */
        numericalAnchor: [number, number];
        /** Where it sits against its anchor (`upperright`, `center`, ...). */
        positionFromAnchor?: string;
        /** Whether a drag moves it. */
        draggable?: boolean;
        /** Its value, as math notation (a math, an operator, an `<m>`). */
        latex?: string;
        /** How a display is typeset: `numbered` (a `<men>`, numbered by
         * `equationTag`), `align` (an `<mdn>`'s rows, each `\tag`ged or
         * `\notag`ged) or `display` (an `<md>`'s). */
        renderMode?: string;
        equationTag?: string;
        /** Its value, as text (a number, a formatted value). */
        text?: string;
        /** Its style: its text color and background color. */
        selectedStyle?: ResolvedStyleDefinition;
        /** Its value, as text (a `<text>`; a `<label>`, its math as
         * `\\(...\\)`). */
        value?: string;
        /** Whether its text value holds math to typeset (a `<label>`). */
        hasLatex?: boolean;
        /** An opaque background behind it (a `<label>`'s `maskLabel`). */
        maskLabel?: boolean;
        /** One of a larger layer is drawn over one of a smaller. */
        layer?: number;
        /** Held in place, whatever `draggable` says. */
        fixed?: boolean;
        fixLocation?: boolean;
    };
};

/** JSXGraph's `anchorX` and `anchorY` for where a value sits against its
 * anchor, as the current core's renderers place it. */
export const POSITIONS: Record<string, [string, string]> = {
    upperright: ["left", "bottom"],
    upperleft: ["right", "bottom"],
    lowerright: ["left", "top"],
    lowerleft: ["right", "top"],
    top: ["middle", "bottom"],
    bottom: ["middle", "top"],
    left: ["right", "middle"],
    right: ["left", "middle"],
    center: ["middle", "middle"],
};

/** `POSITIONS` of a `positionFromAnchor`: centered on its anchor unless it
 * says otherwise. */
export function positionOf(positionFromAnchor?: string): {
    anchorX: string;
    anchorY: string;
} {
    const [anchorX, anchorY] =
        POSITIONS[positionFromAnchor ?? "center"] ?? POSITIONS.center;
    return { anchorX, anchorY };
}

/** Move a text to the side of its anchor that `positionFromAnchor`, which
 * may change, now says. */
export function setPosition(text: JSG.Text, positionFromAnchor?: string) {
    const { anchorX, anchorY } = positionOf(positionFromAnchor);
    if (
        text.getAttribute("anchorX") !== anchorX ||
        text.getAttribute("anchorY") !== anchorY
    ) {
        text.setAttribute({ anchorX, anchorY } as JSG.TextAttributes);
    }
}

/** The elements whose drag the current core calls `moveText`, and
 * `moveNumber`; a label's is `moveLabel`, and any other value's
 * `moveMath`. */
const TEXT_VALUES = new Set(["text", "intComma", "pluralize", "latex"]);
const NUMBER_VALUES = new Set(["number", "integer"]);

/** The action a drag of `name` sends. */
export function moveActionOf(name: string): string {
    if (name === "label") return "moveLabel";
    if (TEXT_VALUES.has(name)) return "moveText";
    if (NUMBER_VALUES.has(name)) return "moveNumber";
    return "moveMath";
}

/** The values drawn in a graph whose core has a click and a focus action,
 * `<name>Clicked` and `<name>Focused` (#3346, #5903). */
const CLICKABLE: Record<string, string> = {
    label: "label",
    math: "math",
    text: "text",
    number: "number",
};

/** What a value shows: its LaTeX, typeset, or its text. */
function content({
    latex,
    text,
    value,
    renderMode,
    equationTag,
}: ValueData["props"]): string {
    if (latex !== undefined) {
        return `\\(${inlineLatex(latex, renderMode, equationTag)}\\)`;
    }
    return String(text ?? value ?? "");
}

/**
 * A display's LaTeX as inline math, which is how a graph typesets a label:
 * a row's `\notag` dropped and its `\tag{n}` (or a numbered equation's
 * tag) shown after it as `(n)`, since inline math takes no tags, and
 * several rows stacked.
 */
export function inlineLatex(
    latex: string,
    renderMode?: string,
    equationTag?: string,
): string {
    if (renderMode === "numbered") {
        return equationTag ? `${latex} \\qquad (${equationTag})` : latex;
    }
    if (renderMode !== "display" && renderMode !== "align") {
        return latex;
    }
    const rows = latex.split("\\\\").map((row) => {
        const tagged = row.match(/^\\tag\{([^}]*)\}\s*/);
        if (tagged) {
            return `${row.slice(tagged[0].length)} \\qquad (${tagged[1]})`;
        }
        return row.replace(/^\\notag\s*/, "");
    });
    return rows.length > 1
        ? `\\begin{aligned}${rows.join("\\\\")}\\end{aligned}`
        : rows[0];
}

/**
 * Whether the core lets a drag move an anchor: its view lists what it may
 * write, `{ prop: "anchor" }` among them. A view that lists nothing about
 * what it may write (none sent) is taken as writable.
 */
export function anchorIsWritable(writable: unknown): boolean {
    if (!Array.isArray(writable)) return true;
    return writable.some(
        (w) => (w as { prop?: unknown } | null)?.prop === "anchor",
    );
}

/**
 * A value placed in a graph (a math, a number, a text, an operator): drawn
 * as a label at its anchor, which a drag moves. Drawn only when the core
 * sends its anchor (`numericalAnchor`).
 */
export const ValueInGraph: BasicComponent<ValueData> = ({ node, htmlId }) => {
    const board = React.useContext(GraphContext);
    const send = useCoreAction(node.name, node.data.id);
    const id = node.data.id;
    const name = node.name;
    // Fixed on the board when a drag could not move it: `fixed`,
    // `fixLocation`, `draggable="false"`, or its anchor not writable. A
    // fixed text takes no press, so a point under it is dragged, as in
    // `DoenetViewer`, where `fixed` makes the text JSXGraph-fixed.
    const held = React.useRef(false);
    // Read where it is drawn: a change of theme draws it again.
    const darkMode = useAppSelector(darkModeSelector);
    const dark = React.useRef(darkMode);
    dark.current = darkMode;
    held.current =
        isHeld(node.data.props) ||
        node.data.props.draggable === false ||
        !anchorIsWritable((node.data as { writable?: unknown }).writable);

    const anchor = useGraphObjects(board, node.data.props, {
        source: node,
        ready: ({ numericalAnchor }) => isPoints([numericalAnchor]),
        create: (board, props, resync) => {
            const label: JSG.Text = board.create(
                "text",
                [0, 0, content(props)],
                {
                    ...positionOf(props.positionFromAnchor),
                    fixed: held.current,
                    // Math, or a label's text holding math.
                    useMathJax:
                        props.latex !== undefined || props.hasLatex === true,
                    parse: false,
                    display: "html",
                    layer: LAYER_OFFSETS.text,
                    highlight: false,
                    cssStyle: css(props, dark.current),
                    strokeColor: textColor(props, dark.current),
                    highlightStrokeColor: textColor(props, dark.current),
                    highlightCssStyle: css(props, dark.current),
                },
            );
            onDrag(label, [label], resync, ([[x, y]]) => {
                send(moveActionOf(name), { x, y });
            });
            if (CLICKABLE[name]) {
                sendClicked([label], send, `${CLICKABLE[name]}Clicked`);
                sendFocused([label], send, `${CLICKABLE[name]}Focused`);
            }
            const hasMath =
                props.latex !== undefined || props.hasLatex === true;
            if (hasMath) {
                typesetBoardText(label);
            }
            return {
                objects: [label],
                label,
                shown: content(props),
                hasMath,
                css: css(props, dark.current),
            };
        },
        update: (made, props) => {
            const [x, y] = props.numericalAnchor;
            const shown = content(props);
            if (shown !== made.shown) {
                made.label.setText(shown);
                made.shown = shown;
                if (made.hasMath) {
                    typesetBoardText(made.label);
                }
            }
            const style = css(props, dark.current);
            if (style !== made.css) {
                made.label.setAttribute({
                    strokeColor: textColor(props, dark.current),
                    highlightStrokeColor: textColor(props, dark.current),
                    cssStyle: style,
                    highlightCssStyle: style,
                } as JSG.TextAttributes);
                made.css = style;
            }
            if (made.label.visProp.fixed !== held.current) {
                made.label.setAttribute({ fixed: held.current });
            }
            setPosition(made.label, props.positionFromAnchor);
            setVisible(made.label, finite(x, y));
            setTextCoords(made.label, x, y);
        },
    });
    // Its anchor, as in production: the board draws the rest.
    return <span id={htmlId} ref={anchor} />;
};
