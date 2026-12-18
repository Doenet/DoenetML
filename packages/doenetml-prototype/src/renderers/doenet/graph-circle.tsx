import React from "react";
import { useCoreAction } from "../../utils/use-core-action";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext } from "./graph";
import {
    finite,
    isPoints,
    refresh,
    setCoords,
    setFilled,
    setVisible,
    useGraphObjects,
    xy,
} from "./jsxgraph/use-graph-objects";
import { look } from "./jsxgraph/look";

type CircleData = {
    props: {
        numericalCenter: [number, number];
        numericalRadius: number;
        /** Its inside shaded. */
        filled?: boolean;
    };
};

/** A circle. Dragging it moves its center. */
export const CircleInGraph: BasicComponent<CircleData> = ({ node }) => {
    const board = React.useContext(GraphContext);
    const sendAction = useCoreAction(node);

    useGraphObjects(board, node.data.props, {
        ready: ({ numericalCenter, numericalRadius }) =>
            isPoints([numericalCenter]) && typeof numericalRadius === "number",
        create: (board, _props, resync) => {
            // The center is not drawn; the circle is dragged by its curve.
            const center: JSG.Point = board.create(
                "point",
                [0, 0],
                look.hiddenPoint(),
            );
            // The radius is read from `radius.current`, so a change of radius
            // is drawn with the next redraw like any other change.
            const radius = { current: 1 };
            const circle: JSG.Circle = board.create(
                "circle",
                [center, () => radius.current],
                look.line(),
            );
            circle.on("drag", () => {
                sendAction("moveCircle", { center: xy(center) });
            });
            circle.on("up", resync);
            return { objects: [circle, center], circle, center, radius };
        },
        update: (
            { circle, center, radius },
            { numericalCenter: [cx, cy], numericalRadius: r, filled },
        ) => {
            setFilled(circle, filled === true);
            setVisible(circle, finite(cx, cy, r));
            setCoords(center, cx, cy);
            radius.current = r;
            refresh(circle);
        },
    });
    return null;
};
