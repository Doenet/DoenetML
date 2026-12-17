import React from "react";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext } from "./graph";
import { useCore } from "./_core";
import {
    finite,
    isPoints,
    refresh,
    setCoords,
    setFixed,
    setVisible,
    useGraphObjects,
    xy,
} from "./jsxgraph/use-graph-objects";
import { look } from "./jsxgraph/look";

type VectorData = {
    props: {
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
export const VectorInGraph: BasicComponent<VectorData> = ({ node }) => {
    const board = React.useContext(GraphContext);
    const core = useCore();
    const id = node.data.id;

    useGraphObjects(board, node.data.props, {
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
                lastArrow: true,
            });
            const move = (ends: ("tail" | "head")[]) =>
                core.request(
                    ends.map((prop) => ({
                        component: id,
                        prop,
                        value: xy(prop === "tail" ? tail : head),
                    })),
                );
            arrow.on("drag", () => move(["tail", "head"]));
            tail.on("drag", () => move(["tail"]));
            head.on("drag", () => move(["head"]));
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
    });
    return null;
};
