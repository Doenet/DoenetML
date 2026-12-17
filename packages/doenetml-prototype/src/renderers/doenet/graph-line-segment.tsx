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

type LineSegmentData = {
    props: {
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
}) => {
    const board = React.useContext(GraphContext);
    const core = useCore();
    const id = node.data.id;

    useGraphObjects(board, node.data.props, {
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
            // Its endpoints, the whole value, as dragged.
            const move = () =>
                core.requestProp(id, "endpoints", [xy(point1), xy(point2)]);
            for (const o of [segment, point1, point2]) o.on("drag", move);
            const objects = [segment, point1, point2];
            for (const o of objects) {
                o.on("up", resync);
            }
            return { objects, segment, point1, point2 };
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
    });
    return null;
};
