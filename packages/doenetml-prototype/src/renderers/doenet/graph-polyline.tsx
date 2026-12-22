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
    onClick,
    refresh,
    setCoords,
    setVisible,
    useGraphObjects,
    xy,
} from "./jsxgraph/use-graph-objects";
import { look, LINE_COLOR } from "./jsxgraph/look";
import type { GraphLabelProps } from "./jsxgraph/label";
import type { StyleProps } from "./jsxgraph/style";
import { OpenPolygonInGraph } from "./graph-polygon";

type PolylineData = {
    props: GraphLabelProps &
        StyleProps & {
            numericalVertices: [number, number][];
            /** The points a curve is drawn through, each a handle a drag
             * moves (`moveThroughPoint`). */
            numericalThroughPoints?: [number, number][];
            /** Each through point's Bézier control points (ADR 0091), toward
             * the previous point and toward the next. */
            numericalControlPoints?: [[number, number], [number, number]][];
            /** Each through point's control direction: which of its controls
             * show, and move, `none`, `both`, `previous`, `next` or
             * `symmetric`. */
            vectorControlDirections?: string[];
            /** Drawn dashed (an unstable equilibrium curve). */
            dashed?: boolean;
            /** Whether a click switches `dashed` (`switchCurve`). */
            switchable?: boolean;
        };
};

/**
 * A polyline through its vertices. Its vertices are points drawn, and
 * dragged, on their own; the polyline itself is not dragged. A function's
 * curve is drawn the same way, through its samples; a curve through points
 * has a handle at each, which a drag moves, with its Bézier controls
 * where it has them, and an equilibrium curve is
 * dashed while it is unstable, which a click on a switchable one switches.
 */
export const PolylineInGraph: BasicComponent<PolylineData> = ({
    node,
    htmlId,
}) => {
    // A polyline the core sends drag flags for is a shape (ADR 0075),
    // drawn and dragged as an open polygon.
    if ((node.data.props as { draggable?: boolean }).draggable !== undefined) {
        return (
            <OpenPolygonInGraph
                node={node as any}
                ancestors=""
                htmlId={htmlId}
            />
        );
    }
    return (
        <>
            <Curve node={node} />
            {/* Its anchor, as in production: the board draws the rest. */}
            <span id={htmlId} />
        </>
    );
};

/** A curve through its vertices: a function's samples, a curve through
 * points. */
function Curve({
    node,
}: {
    node: React.ComponentProps<BasicComponent<PolylineData>>["node"];
}) {
    const board = React.useContext(GraphContext);
    const dispatch = useAppDispatch();
    const id = node.data.id;
    // Read when the curve is clicked, after the props it was made with.
    const latest = React.useRef(node.data.props);
    latest.current = node.data.props;
    const nThrough = node.data.props.numericalThroughPoints?.length ?? 0;

    useGraphObjects(board, node.data.props, {
        ready: ({ numericalVertices }) => isPoints(numericalVertices),
        // A handle per through point: made anew when their number changes.
        remake: nThrough,
        create: (board, _props, resync) => {
            const curve: JSG.Curve = board.create("curve", [[], []], {
                ...look.line(),
                fixed: true,
                // Not lit on hover, and its ends square, as DoenetViewer's.
                highlight: false,
                lineCap: "butt",
            });
            onClick(curve, () => {
                if (!latest.current.switchable) {
                    return;
                }
                const action: Action = {
                    component: node.name,
                    actionName: "switchCurve",
                    componentIdx: id,
                    args: {},
                };
                dispatch(coreActions.dispatchAction(action));
            });
            const handles = Array.from({ length: nThrough }, (_, i) => {
                const handle: JSG.Point = board.create(
                    "point",
                    [0, 0],
                    look.vertex(),
                );
                handle.on("drag", () => {
                    const action: Action = {
                        component: node.name,
                        actionName: "moveThroughPoint",
                        componentIdx: id,
                        args: { throughPointInd: i, throughPoint: xy(handle) },
                    };
                    dispatch(coreActions.dispatchAction(action));
                });
                handle.on("up", resync);
                return handle;
            });
            // Each through point's two Bézier controls, a handle and the
            // segment joining it to its point, shown as its direction
            // says. A drag writes the control's vector from its point
            // (`moveControlVector`).
            const controls = Array.from({ length: nThrough }, (_, i) =>
                ([0, 1] as const).map((side) => {
                    const handle: JSG.Point = board.create("point", [0, 0], {
                        ...look.vertex(),
                        size: 2,
                    });
                    const arm: JSG.Segment = board.create(
                        "segment",
                        [handles[i], handle],
                        {
                            ...look.line(),
                            strokeWidth: 1,
                            dash: 1,
                            fixed: true,
                        },
                    );
                    handle.on("drag", () => {
                        const [px, py] = xy(handles[i]);
                        const [cx, cy] = xy(handle);
                        const action: Action = {
                            component: node.name,
                            actionName: "moveControlVector",
                            componentIdx: id,
                            args: {
                                controlVectorInds: [i, side],
                                controlVector: [cx - px, cy - py],
                            },
                        };
                        dispatch(coreActions.dispatchAction(action));
                    });
                    handle.on("up", resync);
                    return { handle, arm };
                }),
            );
            return {
                objects: [
                    curve,
                    ...controls
                        .flat()
                        .flatMap(({ arm, handle }) => [arm, handle]),
                    ...handles,
                ],
                curve,
                handles,
                controls,
            };
        },
        update: (
            { curve, handles, controls },
            {
                numericalVertices,
                numericalThroughPoints,
                numericalControlPoints,
                vectorControlDirections,
                dashed,
            },
        ) => {
            curve.dataX = numericalVertices.map(([x]) => x);
            curve.dataY = numericalVertices.map(([, y]) => y);
            const dash = dashed ? 2 : 0;
            if (curve.getAttribute("dash") !== dash) {
                curve.setAttribute({ dash });
            }
            refresh(curve);
            handles.forEach((handle, i) => {
                const [x, y] = numericalThroughPoints?.[i] ?? [NaN, NaN];
                setVisible(handle, finite(x, y));
                setCoords(handle, x, y);
            });
            controls.forEach((sides, i) => {
                const direction = vectorControlDirections?.[i] ?? "none";
                sides.forEach(({ handle, arm }, side) => {
                    const shown =
                        direction === "both" ||
                        direction === "symmetric" ||
                        direction === (side === 0 ? "previous" : "next");
                    const [x, y] = numericalControlPoints?.[i]?.[side] ?? [
                        NaN,
                        NaN,
                    ];
                    const visible = shown && finite(x, y);
                    setVisible(handle, visible);
                    setVisible(arm, visible);
                    setCoords(handle, x, y);
                });
            });
        },
        style: ({ curve, handles, controls }, { dashed }) => ({
            stroke: [curve],
            dashed: dashed === true,
            handles,
            parts: [...handles, ...controls.flat().map(({ handle }) => handle)],
        }),
        label: { of: (made) => made.curve, kind: "shape", color: LINE_COLOR },
    });
    return null;
}
