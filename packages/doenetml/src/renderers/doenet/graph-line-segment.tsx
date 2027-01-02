import React from "react";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext } from "./graph";
import {
    finite,
    isPoints,
    refresh,
    setCoords,
    setFixed,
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

type LineSegmentData = {
    props: GraphLabelProps &
        StyleProps & {
            /** The segment's two endpoints. */
            numericalEndpoints: [[number, number], [number, number]];
            /** Whether a drag may move the whole segment (ADR 0070); true
             * when a core does not say. */
            draggable?: boolean;
            /** Whether a drag may move one endpoint; true when a core does
             * not say. */
            endpointsDraggable?: boolean;
        };
};

/**
 * A line segment. Dragging the segment moves both endpoints; dragging an
 * endpoint moves that one, each only where the core's flags allow it.
 */
export const LineSegmentInGraph: BasicComponent<LineSegmentData> = ({
    node,
    htmlId,
}) => {
    const board = React.useContext(GraphContext);
    const send = useCoreAction("lineSegment", node.data.id);
    const id = node.data.id;

    const anchor = useGraphObjects(board, node.data.props, {
        source: node,
        ready: ({ numericalEndpoints }) => isPoints(numericalEndpoints, 2),
        create: (board, _props, resync) => {
            const point1: JSG.Point = board.create(
                "point",
                [0, 0],
                look.vertex(),
            );
            const point2: JSG.Point = board.create(
                "point",
                [1, 0],
                look.vertex(),
            );
            const segment: JSG.Segment = board.create(
                "segment",
                [point1, point2],
                look.line(),
            );
            const move = (args: {
                point1coords?: [number, number];
                point2coords?: [number, number];
            }) => {
                send("moveLineSegment", args);
            };
            onDrag(segment, [point1, point2], resync, ([p1, p2]) =>
                move({ point1coords: p1, point2coords: p2 }),
            );
            onDrag(point1, [point1], resync, ([p]) =>
                move({ point1coords: p }),
            );
            onDrag(point2, [point2], resync, ([p]) =>
                move({ point2coords: p }),
            );
            sendClicked([segment, point1, point2], send, "lineSegmentClicked");
            sendFocused([segment, point1, point2], send, "lineSegmentFocused");
            return {
                objects: [segment, point1, point2],
                segment,
                point1,
                point2,
            };
        },
        update: (
            { segment, point1, point2 },
            {
                numericalEndpoints: [[x1, y1], [x2, y2]],
                draggable,
                endpointsDraggable,
            },
        ) => {
            setFixed(segment, draggable === false);
            setFixed(point1, endpointsDraggable === false);
            setFixed(point2, endpointsDraggable === false);
            const ok = finite(x1, y1, x2, y2);
            for (const o of [segment, point1, point2]) {
                setVisible(o, ok);
            }
            setCoords(point1, x1, y1);
            setCoords(point2, x2, y2);
            refresh(segment);
        },
        style: ({ segment, point1, point2 }) => ({
            stroke: [segment],
            handles: [point1, point2],
            drag: [segment],
            parts: [point1, point2],
        }),
        label: { of: (made) => made.segment, kind: "line", color: LINE_COLOR },
    });
    // Its anchor, as in production: the board draws the rest.
    return <span id={htmlId} ref={anchor} />;
};
