import React from "react";
import { useCoreAction } from "../../utils/use-core-action";
import type * as JSG from "jsxgraph";
import { PointPropsInGraph } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { GraphContext } from "./graph";
import { numberFromSerializedAst } from "../../utils/math/math-expression-utils";
import {
    finite,
    onClick,
    setCoords,
    setFixed,
    useGraphObjects,
} from "./jsxgraph/use-graph-objects";
import { look } from "./jsxgraph/look";

type PointData = {
    props: PointPropsInGraph & {
        /** Drawn hollow (an open endpoint, an unstable equilibrium). */
        open?: boolean;
        /** Whether a click switches `open` (`switchPoint`). */
        switchable?: boolean;
        /** False when a drag may not move it (ADR 0070). */
        draggable?: boolean;
    };
};

/** A point. Dragging it moves it; clicking a `switchable` one switches
 * whether it is `open`, which is drawn hollow. */
export const PointInGraph: BasicComponent<PointData> = ({ node }) => {
    const board = React.useContext(GraphContext);
    const sendAction = useCoreAction(node);

    useGraphObjects(board, node.data.props, {
        ready: ({ x, y }) => x != null && y != null,
        create: (board, _props, resync, latest) => {
            const point: JSG.Point = board.create(
                "point",
                [0, 0],
                look.point(),
            );
            point.on("drag", () => {
                sendAction("move", { x: point.X(), y: point.Y() });
            });
            point.on("up", resync);
            onClick(point, () => {
                if (!latest().switchable) {
                    return;
                }
                sendAction("switchPoint");
            });
            return {
                objects: [point],
                point,
                wasOffGraph: false,
                open: false,
                filled: {
                    fillColor: point.getAttribute("fillColor"),
                    highlightFillColor:
                        point.getAttribute("highlightFillColor"),
                },
            };
        },
        update: (made, props) => {
            const { point } = made;
            setFixed(point, props.draggable === false);
            const open = props.open === true;
            if (open !== made.open) {
                point.setAttribute(open ? look.hollow() : made.filled);
                made.open = open;
            }
            const x = numberFromSerializedAst(props.x.math_object);
            const y = numberFromSerializedAst(props.y.math_object);
            if (point.hasLabel) {
                // Move the label with the point
                point.label!.needsUpdate = true;
                point.label!.update();
            }
            setCoords(point, x, y);
            // A point back from non-numeric coordinates reappears only with
            // a full update.
            if (made.wasOffGraph) {
                (point as any).fullUpdate();
            }
            made.wasOffGraph = !finite(x, y);
        },
    });
    return null;
};
