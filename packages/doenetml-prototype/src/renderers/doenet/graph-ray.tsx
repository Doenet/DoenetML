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
    setVisible,
    useGraphObjects,
    xy,
} from "./jsxgraph/use-graph-objects";
import { look } from "./jsxgraph/look";

type RayData = {
    props: {
        numericalEndpoint: [number, number];
        /** A point the ray passes through. */
        numericalThroughpoint: [number, number];
    };
};

/** A ray from its endpoint through a point. Dragging it moves both. */
export const RayInGraph: BasicComponent<RayData> = ({ node }) => {
    const board = React.useContext(GraphContext);
    const core = useCore();
    const id = node.data.id;

    useGraphObjects(board, node.data.props, {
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
            ray.on("drag", () => {
                core.request([
                    { component: id, prop: "endpoint", value: xy(ray.point1) },
                    { component: id, prop: "through", value: xy(ray.point2) },
                ]);
            });
            ray.on("up", resync);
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
    });
    return null;
};
