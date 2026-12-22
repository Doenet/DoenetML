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
    setFilled,
    setVisible,
    useGraphObjects,
    xy,
    sendClicked,
} from "./jsxgraph/use-graph-objects";
import { look, LINE_COLOR } from "./jsxgraph/look";
import type { GraphLabelProps } from "./jsxgraph/label";
import type { StyleProps } from "./jsxgraph/style";
import {
    placeCircleIndicator,
    type Sides,
    useRedrawOnBoxChange,
} from "./jsxgraph/off-graph";

type CircleData = {
    props: GraphLabelProps &
        StyleProps & {
            numericalCenter: [number, number];
            numericalRadius: number;
            /** Its inside shaded. */
            filled?: boolean;
            /** Wholly off the board, not marked at its edge. */
            hideOffGraphIndicator?: boolean;
        };
};

/** A circle. Dragging it moves its center. Wholly off the board, it is
 * marked at the board's edge nearest it by a triangle pointing its way,
 * which a drag moves the circle by (#2921), as in `DoenetViewer`. */
export const CircleInGraph: BasicComponent<CircleData> = ({ node, htmlId }) => {
    const board = React.useContext(GraphContext);
    const dispatch = useAppDispatch();
    const id = node.data.id;
    const latest = React.useRef(node.data.props);
    latest.current = node.data.props;
    // Whether the marker was last drawn.
    const marked = React.useRef(false);
    useRedrawOnBoxChange(board, (board) => {
        const { numericalCenter, numericalRadius, hideOffGraphIndicator } =
            latest.current;
        const at = hideOffGraphIndicator
            ? null
            : placeCircleIndicator(numericalCenter, numericalRadius, board);
        return at !== null || marked.current;
    });

    useGraphObjects(board, node.data.props, {
        source: node,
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
                const action: Action = {
                    component: "circle",
                    actionName: "moveCircle",
                    componentIdx: id,
                    args: { center: xy(center) },
                };
                dispatch(coreActions.dispatchAction(action));
            });
            circle.on("up", resync);
            sendClicked(circle, dispatch, id, "circle", "circleClicked");
            // The marker off the board: a drag moves the circle with it.
            const indicator: JSG.Point = board.create("point", [0, 0], {
                ...look.point(),
                visible: false,
                showInfobox: false,
            });
            const offset = { current: [0, 0] as [number, number] };
            indicator.on("down", () => {
                const [ix, iy] = xy(indicator);
                const [cx, cy] = xy(center);
                offset.current = [cx - ix, cy - iy];
            });
            indicator.on("drag", () => {
                const [ix, iy] = xy(indicator);
                const action: Action = {
                    component: "circle",
                    actionName: "moveCircle",
                    componentIdx: id,
                    args: {
                        center: [
                            ix + offset.current[0],
                            iy + offset.current[1],
                        ],
                    },
                };
                dispatch(coreActions.dispatchAction(action));
            });
            indicator.on("up", resync);
            return {
                objects: [indicator, circle, center],
                circle,
                center,
                radius,
                indicator,
                sides: [0, 0] as Sides,
            };
        },
        update: (made, props) => {
            const { circle, center, radius, indicator } = made;
            const {
                numericalCenter: [cx, cy],
                numericalRadius: r,
                filled,
                selectedStyle,
            } = props;
            setFilled(
                circle,
                filled === true,
                0,
                typeof selectedStyle?.fillOpacity === "number",
            );
            setVisible(circle, finite(cx, cy, r));
            setCoords(center, cx, cy);
            radius.current = r;
            refresh(circle);
            const at = props.hideOffGraphIndicator
                ? null
                : placeCircleIndicator([cx, cy], r, indicator.board);
            setVisible(indicator, at !== null);
            if (at) setCoords(indicator, at.x, at.y);
            made.sides = at?.sides ?? [0, 0];
            marked.current = at !== null;
        },
        style: ({ circle, indicator, sides }, { filled }) => ({
            stroke: [circle],
            fill: [circle],
            filled: filled === true,
            drag: [circle, indicator],
            // Its marker is filled, whatever the circle's marker style says.
            marker: indicator,
            open: false,
            offSides: sides,
        }),
        label: {
            of: (made) => made.circle,
            kind: "outline",
            color: LINE_COLOR,
        },
    });
    // Its anchor, as in production: the board draws the rest.
    return <span id={htmlId} />;
};
