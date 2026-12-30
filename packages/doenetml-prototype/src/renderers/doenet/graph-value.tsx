import React from "react";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext, LAYER_OFFSETS } from "./graph";
import {
    finite,
    isPoints,
    setTextCoords,
    sendClicked,
    setVisible,
    useGraphObjects,
} from "./jsxgraph/use-graph-objects";
import { useCoreAction } from "./_core-action";
import { typesetBoardText } from "./jsxgraph/typeset";
import { labelMaskCss } from "./jsxgraph/label";
import { boardLayer } from "./jsxgraph/style";
import type { ResolvedStyleDefinition } from "@doenet/utils";
import { useAppSelector } from "../../state/hooks";
import { darkModeSelector } from "../../state/redux-slices/global";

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
 * mask; and its style's background color, behind it, as DoenetViewer's
 * `text.tsx` draws a text in a graph (#4227; INHERITANCE-1.13). */
function css(props: ValueData["props"], darkMode: boolean): string {
    const style = props.selectedStyle;
    const background = darkMode
        ? style?.backgroundColorDarkMode
        : style?.backgroundColor;
    // Unmasked, its `z-index` is left to its layer (`layerOf`), which
    // JSXGraph puts on its node: the mask CSS's `z-index: auto` would undo it.
    const mask = props.maskLabel
        ? labelMaskCss(props)
        : "background-color: transparent;";
    return (
        `color: ${textColor(props, darkMode)}; ${mask}` +
        (background ? ` background-color: ${background};` : "")
    );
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
        layer?: number;
    };
};

/** The board layer a value is drawn on: its `layer` (default 0), each a
 * step of 10 above a text's offset, so `layer="1"` draws it over a value
 * with none (`graph.painting-order`), as the current core's viewer does. */
function layerOf(props: { layer?: number }): number {
    const layer = Number.isFinite(props.layer) ? props.layer! : 0;
    return boardLayer(10 * layer + LAYER_OFFSETS.text);
}

/** Move an HTML text to `layer`. JSXGraph draws one in a `div` whose
 * `z-index` its layer gives when it is made; its `setAttribute({ layer })`
 * would move that `div` into the SVG's layer group, so the `z-index` is
 * set here as JSXGraph sets it. */
function setHtmlTextLayer(label: JSG.Text, layer: number) {
    (label.visProp as Record<string, unknown>).layer = layer;
    const node = (label as unknown as { rendNode?: HTMLElement }).rendNode;
    if (node?.style) {
        const container = label.board.containerObj as HTMLElement | undefined;
        const z = parseInt(container?.style.zIndex ?? "", 10);
        node.style.zIndex = String((Number.isNaN(z) ? 0 : z) + layer);
    }
}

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

/** The core's click action of each value drawn in a graph that has one
 * (#3346); math has none. */
const CLICKED: Record<string, string> = {
    label: "labelClicked",
    text: "textClicked",
    number: "numberClicked",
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
    // Fixed on the board when a drag could not move it: `draggable="false"`,
    // or its anchor not writable (a `fixed` or `fixLocation` one, which the
    // core sends with no writable anchor). A fixed text takes no press, so
    // a point under it is dragged, as in `DoenetViewer`, where `fixed`
    // makes the text JSXGraph-fixed.
    const held = React.useRef(false);
    // Read where it is drawn: a change of theme draws it again.
    const darkMode = useAppSelector(darkModeSelector);
    const dark = React.useRef(darkMode);
    dark.current = darkMode;
    held.current =
        node.data.props.draggable === false ||
        !anchorIsWritable((node.data as { writable?: unknown }).writable);

    useGraphObjects(board, node.data.props, {
        source: node,
        ready: ({ numericalAnchor }) => isPoints([numericalAnchor]),
        create: (board, props, resync) => {
            const [anchorX, anchorY] =
                POSITIONS[props.positionFromAnchor ?? "center"] ??
                POSITIONS.center;
            const label: JSG.Text = board.create(
                "text",
                [0, 0, content(props)],
                {
                    anchorX,
                    anchorY,
                    fixed: held.current,
                    // Math, or a label's text holding math.
                    useMathJax:
                        props.latex !== undefined || props.hasLatex === true,
                    parse: false,
                    display: "html",
                    layer: layerOf(props),
                    highlight: false,
                    cssStyle: css(props, dark.current),
                    strokeColor: textColor(props, dark.current),
                    highlightStrokeColor: textColor(props, dark.current),
                    highlightCssStyle: css(props, dark.current),
                },
            );
            label.on("drag", () => {
                send(moveActionOf(name), { x: label.X(), y: label.Y() });
            });
            label.on("up", resync);
            if (CLICKED[name]) {
                sendClicked(label, send, CLICKED[name]);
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
                layer: layerOf(props),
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
            const restyled = style !== made.css;
            if (restyled) {
                made.label.setAttribute({
                    strokeColor: textColor(props, dark.current),
                    highlightStrokeColor: textColor(props, dark.current),
                    cssStyle: style,
                    highlightCssStyle: style,
                } as JSG.TextAttributes);
                made.css = style;
            }
            const layer = layerOf(props);
            // A mask that went sets no `z-index` of its own any more.
            if (layer !== made.layer || (restyled && !props.maskLabel)) {
                setHtmlTextLayer(made.label, layer);
                made.layer = layer;
            }
            if (made.label.visProp.fixed !== held.current) {
                made.label.setAttribute({ fixed: held.current });
            }
            setVisible(made.label, finite(x, y));
            setTextCoords(made.label, x, y);
        },
    });
    // Its anchor, as in production: the board draws the rest.
    return <span id={htmlId} />;
};
