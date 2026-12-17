import React from "react";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext, LAYER_OFFSETS } from "./graph";
import { useCore } from "./_core";
import {
    finite,
    isPoints,
    setTextCoords,
    setVisible,
    useGraphObjects,
} from "./jsxgraph/use-graph-objects";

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
        /** Its value, as text (a `<text>`; a `<label>`, its math as
         * `\\(...\\)`). */
        value?: string;
        /** Whether its text value holds math to typeset (a `<label>`). */
        hasLatex?: boolean;
    };
};

/** JSXGraph's `anchorX` and `anchorY` for where a value sits against its
 * anchor, as the current core's renderers place it. */
const POSITIONS: Record<string, [string, string]> = {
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
 * A value placed in a graph (a math, a number, a text, an operator): drawn
 * as a label at its anchor, which a drag moves. Drawn only when the core
 * sends its anchor (`numericalAnchor`).
 */
export const ValueInGraph: BasicComponent<ValueData> = ({ node }) => {
    const board = React.useContext(GraphContext);
    const core = useCore();
    const id = node.data.id;

    useGraphObjects(board, node.data.props, {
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
                    fixed: props.draggable === false,
                    // Math, or a label's text holding math.
                    useMathJax:
                        props.latex !== undefined || props.hasLatex === true,
                    parse: false,
                    display: "html",
                    layer: LAYER_OFFSETS.text,
                    highlight: false,
                    cssStyle: "color: var(--canvasText)",
                },
            );
            label.on("drag", () => {
                core.requestProp(id, "anchor", [label.X(), label.Y()]);
            });
            label.on("up", resync);
            return { objects: [label], label, shown: content(props) };
        },
        update: (made, props) => {
            const [x, y] = props.numericalAnchor;
            const shown = content(props);
            if (shown !== made.shown) {
                made.label.setText(shown);
                made.shown = shown;
            }
            setVisible(made.label, finite(x, y));
            setTextCoords(made.label, x, y);
        },
    });
    return null;
};
