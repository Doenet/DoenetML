import React from "react";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext } from "./graph";
import {
    finite,
    isPoints,
    onClick,
    refresh,
    setCoords,
    setVisible,
    useGraphObjects,
    sendClicked,
    sendFocused,
} from "./jsxgraph/use-graph-objects";
import { onDrag } from "./jsxgraph/drag-object";
import { look, LINE_COLOR } from "./jsxgraph/look";
import type { GraphLabelProps } from "./jsxgraph/label";
import type { StyleProps } from "./jsxgraph/style";
import { useCoreAction } from "./_core-action";

type LineData = {
    props: GraphLabelProps &
        StyleProps & {
            /** Two points the line passes through. */
            numericalPoints: [[number, number], [number, number]];
            /** Drawn dashed (an unstable equilibrium line). */
            dashed?: boolean;
            /** Whether a click switches `dashed` (`switchLine`). */
            switchable?: boolean;
        };
};

/** A line. Dragging it moves both of its points; clicking a `switchable`
 * one switches whether it is `dashed`. */
export const LineInGraph: BasicComponent<LineData> = ({ node, htmlId }) => {
    const board = React.useContext(GraphContext);
    const send = useCoreAction("line", node.data.id);
    const id = node.data.id;
    // Read when the line is clicked, after the props it was made with.
    const latest = React.useRef(node.data.props);
    latest.current = node.data.props;

    const anchor = useGraphObjects(board, node.data.props, {
        source: node,
        ready: ({ numericalPoints }) => isPoints(numericalPoints, 2),
        create: (board, _props, resync) => {
            const line: JSG.Line = board.create(
                "line",
                [
                    [0, 0],
                    [1, 0],
                ],
                look.line(),
            );
            onDrag(line, [line.point1, line.point2], resync, ([p1, p2]) => {
                send("moveLine", { point1coords: p1, point2coords: p2 });
            });
            onClick(line, () => {
                if (!latest.current.switchable) {
                    return;
                }
                send("switchLine");
            });
            sendClicked([line], send, "lineClicked");
            sendFocused([line], send, "lineFocused");
            return { objects: [line], line };
        },
        update: (
            { line },
            { numericalPoints: [[x1, y1], [x2, y2]], dashed },
        ) => {
            setVisible(line, finite(x1, y1, x2, y2));
            const dash = dashed ? 2 : 0;
            if (line.getAttribute("dash") !== dash) {
                line.setAttribute({ dash });
            }
            setCoords(line.point1, x1, y1);
            setCoords(line.point2, x2, y2);
            refresh(line);
        },
        style: ({ line }, { dashed }) => ({
            stroke: [line],
            dashed: dashed === true,
            drag: [line],
        }),
        label: { of: (made) => made.line, kind: "line", color: LINE_COLOR },
    });
    // Its anchor, as in production: the board draws the rest.
    return <span id={htmlId} ref={anchor} />;
};
