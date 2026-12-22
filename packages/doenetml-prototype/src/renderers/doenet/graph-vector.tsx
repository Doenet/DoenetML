import React from "react";
import type * as JSG from "jsxgraph";
import { Action } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { GraphContext } from "./graph";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import {
    finite,
    isPoints,
    refresh,
    setCoords,
    setFixed,
    setVisible,
    useGraphObjects,
    xy,
    sendClicked,
} from "./jsxgraph/use-graph-objects";
import { look, LINE_COLOR } from "./jsxgraph/look";
import type { GraphLabelProps } from "./jsxgraph/label";
import type { StyleProps } from "./jsxgraph/style";

type VectorData = {
    props: GraphLabelProps &
        StyleProps & {
            /** The vector's tail, then its head. */
            numericalEndpoints: [[number, number], [number, number]];
            headDraggable: boolean;
            tailDraggable: boolean;
            /** Whether a drag may move the whole arrow (ADR 0070); true when
             * a core does not say. */
            draggable?: boolean;
        };
};

/**
 * A vector: an arrow from its tail to its head. Dragging the arrow moves
 * both; dragging an end moves that one, when it may be dragged.
 */
export const VectorInGraph: BasicComponent<VectorData> = ({ node, htmlId }) => {
    const board = React.useContext(GraphContext);
    const dispatch = useAppDispatch();
    const id = node.data.id;

    useGraphObjects(board, node.data.props, {
        source: node,
        ready: ({ numericalEndpoints }) => isPoints(numericalEndpoints, 2),
        create: (board, { headDraggable, tailDraggable }, resync) => {
            const tail: JSG.Point = board.create("point", [0, 0], {
                ...look.vertex(),
                fixed: !tailDraggable,
            });
            const head: JSG.Point = board.create("point", [1, 0], {
                ...look.vertex(),
                fixed: !headDraggable,
            });
            const arrow: JSG.Segment = board.create("segment", [tail, head], {
                ...look.line(),
                // Its head as DoenetViewer's: half JSXGraph's size.
                lastArrow: { type: 1, size: 3, highlightSize: 3 },
            });
            const move = (args: {
                tailcoords?: [number, number];
                headcoords?: [number, number];
            }) => {
                const action: Action = {
                    component: "vector",
                    actionName: "moveVector",
                    componentIdx: id,
                    args,
                };
                dispatch(coreActions.dispatchAction(action));
            };
            arrow.on("drag", () =>
                move({ tailcoords: xy(tail), headcoords: xy(head) }),
            );
            tail.on("drag", () => move({ tailcoords: xy(tail) }));
            head.on("drag", () => move({ headcoords: xy(head) }));
            sendClicked(arrow, dispatch, id, "vector", "vectorClicked");
            const objects = [arrow, tail, head];
            for (const o of objects) {
                o.on("up", resync);
            }
            return { objects, arrow, tail, head };
        },
        update: (
            { arrow, tail, head },
            {
                numericalEndpoints: [[x1, y1], [x2, y2]],
                draggable,
                headDraggable,
                tailDraggable,
            },
        ) => {
            setFixed(arrow, draggable === false);
            setFixed(head, headDraggable === false);
            setFixed(tail, tailDraggable === false);
            const ok = finite(x1, y1, x2, y2);
            for (const o of [arrow, tail, head]) {
                setVisible(o, ok);
            }
            setCoords(tail, x1, y1);
            setCoords(head, x2, y2);
            refresh(arrow);
        },
        style: ({ arrow, tail, head }) => ({
            stroke: [arrow],
            handles: [tail, head],
            drag: [arrow],
            parts: [tail, head],
        }),
        label: { of: (made) => made.arrow, kind: "line", color: LINE_COLOR },
    });
    // Its anchor, as in production: the board draws the rest.
    return <span id={htmlId} />;
};
