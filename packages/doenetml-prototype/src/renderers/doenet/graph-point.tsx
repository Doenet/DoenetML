import React from "react";
import type * as JSG from "jsxgraph";
import { Action, PointPropsInGraph } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { GraphContext } from "./graph";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import { numberFromSerializedAst } from "../../utils/math/math-expression-utils";
import {
    finite,
    onClick,
    setCoords,
    setFixed,
    useGraphObjects,
    sendClicked,
} from "./jsxgraph/use-graph-objects";
import { look, POINT_COLOR } from "./jsxgraph/look";
import type { GraphLabelProps } from "./jsxgraph/label";
import type { StyleProps } from "./jsxgraph/style";
import {
    clampToBoard,
    isOff,
    placeOnBoard,
    type Sides,
    useRedrawOnBoxChange,
} from "./jsxgraph/off-graph";

type PointData = {
    props: GraphLabelProps &
        StyleProps &
        PointPropsInGraph & {
            /** Drawn hollow (an open endpoint, an unstable equilibrium). */
            open?: boolean;
            /** Whether a click switches `open` (`switchPoint`). */
            switchable?: boolean;
            /** False when a drag may not move it (ADR 0070). */
            draggable?: boolean;
            /** Off the board, drawn nowhere rather than at its edge. */
            hideOffGraphIndicator?: boolean;
        };
};

/** A point. Dragging it moves it, kept just inside the board; clicking a
 * `switchable` one switches whether it is `open`, which is drawn hollow.
 * Off the board it is drawn at the edge as a triangle pointing the way it
 * went (#2921), as in `DoenetViewer`. */
export const PointInGraph: BasicComponent<PointData> = ({ node }) => {
    const board = React.useContext(GraphContext);
    const dispatch = useAppDispatch();
    const id = node.data.id;
    // Read when the point is clicked, after the props it was made with.
    const latest = React.useRef(node.data.props);
    latest.current = node.data.props;
    // The edges of the board the point was last drawn off.
    const drawnSides = React.useRef<Sides>([0, 0]);
    // Drawn again when a pan or zoom moves the board's edges past it.
    useRedrawOnBoxChange(board, (board) => {
        const { sides } = place(latest.current, board);
        return isOff(sides) || isOff(drawnSides.current);
    });

    useGraphObjects(board, node.data.props, {
        source: node,
        ready: ({ x, y }) => x != null && y != null,
        create: (board, _props, resync) => {
            const point: JSG.Point = board.create(
                "point",
                [0, 0],
                look.point(),
            );
            point.on("drag", () => {
                const [x, y] = clampToBoard(point.X(), point.Y(), board);
                if (x !== point.X() || y !== point.Y()) setCoords(point, x, y);
                const action: Action = {
                    component: "point",
                    actionName: "move",
                    componentIdx: id,
                    args: { x, y },
                };
                dispatch(coreActions.dispatchAction(action));
            });
            point.on("up", resync);
            onClick(point, () => {
                if (!latest.current.switchable) {
                    return;
                }
                const action: Action = {
                    component: "point",
                    actionName: "switchPoint",
                    componentIdx: id,
                    args: {},
                };
                dispatch(coreActions.dispatchAction(action));
            });
            sendClicked(point, dispatch, id, "point", "pointClicked");
            return {
                objects: [point],
                point,
                wasOffGraph: false,
                sides: [0, 0] as Sides,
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
            // A point a core sends a style for is drawn open or filled by
            // its style (`style` below).
            const open = props.open === true && !props.selectedStyle;
            if (open !== made.open) {
                point.setAttribute(open ? look.hollow() : made.filled);
                made.open = open;
            }
            const placed = place(props, point.board);
            const { x, y } = placed;
            made.sides = placed.sides;
            drawnSides.current = placed.sides;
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
        style: ({ point, sides }, props) => ({
            marker: point,
            open: props.selectedStyle ? props.open : undefined,
            offSides: sides,
            drag: [point],
        }),
        label: { of: (made) => made.point, kind: "point", color: POINT_COLOR },
    });
    return null;
};

/** The point's coordinates, as numbers (NaN where one is not). */
function coordsOf(props: PointData["props"]): [number, number] {
    return [
        numberFromSerializedAst(props.x.math_object),
        numberFromSerializedAst(props.y.math_object),
    ];
}

/** Where the point is drawn: at its coordinates, or, off the board, at its
 * edge unless `hideOffGraphIndicator`. */
function place(props: PointData["props"], board: JSG.Board) {
    const [x, y] = coordsOf(props);
    if (props.hideOffGraphIndicator) {
        return { x, y, sides: [0, 0] as Sides };
    }
    return placeOnBoard(x, y, board);
}
