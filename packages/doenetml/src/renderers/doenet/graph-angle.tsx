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
} from "./jsxgraph/use-graph-objects";
import { look, LINE_COLOR } from "./jsxgraph/look";
import { clockwise } from "./jsxgraph/angle-direction";
import type { GraphLabelProps } from "./jsxgraph/label";
import type { StyleProps } from "./jsxgraph/style";

type AngleData = {
    props: GraphLabelProps &
        StyleProps & {
            /** A point on the ray it turns from. */
            numericalFirstPoint: [number, number];
            /** Its vertex. */
            numericalVertex: [number, number];
            /** A point on the ray it turns to, which says which way it
             * turns: the core sends its measure, not a direction. */
            numericalThirdPoint?: [number, number];
            /** Its measure. */
            radians: number;
            /** The arc's radius. */
            radius: number;
            /** Whether a right angle shows as a square, not an arc (ADR
             * 0107); a square when not sent. */
            emphasizeRightAngle?: boolean;
        };
};

/**
 * An angle: an arc at its vertex, from the ray through its first point,
 * turning by its measure toward its third point (`angle.reflex`): the
 * arc drawn is the one measured, whichever way round that is. It follows what it is measured
 * from, and is not dragged itself.
 */
export const AngleInGraph: BasicComponent<AngleData> = ({ node, htmlId }) => {
    const board = React.useContext(GraphContext);

    const anchor = useGraphObjects(board, node.data.props, {
        source: node,
        ready: ({ numericalFirstPoint, numericalVertex, radians }) =>
            isPoints([numericalFirstPoint, numericalVertex]) &&
            typeof radians === "number",
        create: (board, _props, _resync) => {
            const [first, vertex, last] = [0, 1, 2].map((): JSG.Point =>
                board.create("point", [0, 0], look.hiddenPoint()),
            );
            // The radius is read from `radius.current`, so a change is drawn
            // with the next redraw like any other change.
            const radius = { current: 1 };
            const emphasize = { current: true };
            const angle: JSG.Angle = board.create(
                "angle",
                [first, vertex, last],
                {
                    ...look.angle(),
                    radius: () => radius.current,
                    orthoType: () => (emphasize.current ? "square" : "sector"),
                },
            );
            return {
                objects: [angle, last, vertex, first],
                angle,
                first,
                vertex,
                last,
                radius,
                emphasize,
            };
        },
        update: (
            { angle, first, vertex, last, radius, emphasize },
            {
                numericalFirstPoint: [x1, y1],
                numericalVertex: [vx, vy],
                numericalThirdPoint,
                radians,
                radius: r,
                emphasizeRightAngle,
            },
        ) => {
            // JSXGraph draws an angle counterclockwise from its first ray.
            // One measured clockwise is drawn from its third ray instead.
            const [sx, sy] = clockwise(
                [x1, y1],
                [vx, vy],
                numericalThirdPoint,
                radians,
            )
                ? numericalThirdPoint!
                : [x1, y1];
            // The ray it turns to: the ray it starts from turned by the
            // measure.
            const [dx, dy] = [sx - vx, sy - vy];
            const [c, s] = [Math.cos(radians), Math.sin(radians)];
            setCoords(first, sx, sy);
            setCoords(vertex, vx, vy);
            setCoords(last, vx + c * dx - s * dy, vy + s * dx + c * dy);
            radius.current = r;
            emphasize.current = emphasizeRightAngle !== false;
            setVisible(
                angle,
                finite(x1, y1, vx, vy, radians) && (dx !== 0 || dy !== 0),
            );
            refresh(angle);
        },
        style: ({ angle }) => ({
            strokeColorOnly: [angle],
            fill: [angle],
            filled: true,
        }),
        label: { of: (made) => made.angle, kind: "angle", color: LINE_COLOR },
    });
    // Its anchor, as in production: the board draws the rest.
    return <span id={htmlId} ref={anchor} />;
};
