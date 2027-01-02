import React from "react";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext } from "./graph";
import {
    finite,
    isPoints,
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

type RayData = {
    props: GraphLabelProps &
        StyleProps & {
            numericalEndpoint: [number, number];
            /** A point the ray passes through. */
            numericalThroughpoint: [number, number];
        };
};

/** A ray from its endpoint through a point. Dragging it moves both. */
export const RayInGraph: BasicComponent<RayData> = ({ node, htmlId }) => {
    const board = React.useContext(GraphContext);
    const send = useCoreAction("ray", node.data.id);
    const id = node.data.id;

    const anchor = useGraphObjects(board, node.data.props, {
        source: node,
        ready: ({ numericalEndpoint, numericalThroughpoint }) =>
            isPoints([numericalEndpoint, numericalThroughpoint]),
        create: (board, _props, resync) => {
            const ray: JSG.Line = board.create(
                "line",
                [
                    [0, 0],
                    [1, 0],
                ],
                { ...look.line(), straightFirst: false, straightLast: true },
            );
            onDrag(ray, [ray.point1, ray.point2], resync, ([p1, p2]) => {
                send("moveRay", { endpointcoords: p1, throughcoords: p2 });
            });
            sendClicked([ray], send, "rayClicked");
            sendFocused([ray], send, "rayFocused");
            return { objects: [ray], ray };
        },
        update: (
            { ray },
            { numericalEndpoint: [x1, y1], numericalThroughpoint: [x2, y2] },
        ) => {
            setVisible(ray, finite(x1, y1, x2, y2));
            setCoords(ray.point1, x1, y1);
            setCoords(ray.point2, x2, y2);
            refresh(ray);
        },
        style: ({ ray }) => ({ stroke: [ray], drag: [ray] }),
        label: { of: (made) => made.ray, kind: "line", color: LINE_COLOR },
    });
    // Its anchor, as in production: the board draws the rest.
    return <span id={htmlId} ref={anchor} />;
};
