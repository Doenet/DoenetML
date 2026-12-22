import React from "react";
import type * as JSG from "jsxgraph";
import { Action } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { GraphContext, LAYER_OFFSETS } from "./graph";
import { useAppDispatch, useAppSelector } from "../../state/hooks";
import { darkModeSelector } from "../../state/redux-slices/global";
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
import {
    handleAttributes,
    handleColor,
    isHeld,
    setAttributes,
    type StyleProps,
} from "./jsxgraph/style";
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
            /** A curve through points: its handles and controls shown at
             * all times, not only once it is pressed. */
            bezierControlsAlwaysVisible?: boolean;
            /** For each through point, whether its controls are never
             * shown. */
            hiddenControls?: boolean[];
            /** Whether the curve goes on past its first (last) point, so
             * that point's previous (next) control shows. */
            extrapolateBackward?: boolean;
            extrapolateForward?: boolean;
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
 * points.
 *
 * A curve through points is drawn as `DoenetViewer`'s Bézier curve: at
 * rest only the curve shows, its points under the pointer. Pressed, its
 * points show; pressing a point shows its controls too; a press anywhere
 * else on the board hides them again. With `bezierControlsAlwaysVisible`
 * they all show at all times; a point's `hiddenControls` never do; held
 * in place, it has none. */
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
    const darkMode = useAppSelector(darkModeSelector);
    const dark = React.useRef(darkMode);
    dark.current = darkMode;
    // Which of its handles show: its points (once it is pressed), and the
    // points whose controls show. `hit` says a press landed on the curve,
    // so the board's `up` that follows keeps them.
    const shown = React.useRef({
        points: false,
        controls: new Set<number>(),
        hit: false,
    });
    const redraw = React.useRef<() => void>(() => {});
    React.useEffect(() => {
        if (!board) return;
        const up = () => {
            const ui = shown.current;
            if (!ui.hit && (ui.points || ui.controls.size > 0)) {
                ui.points = false;
                ui.controls.clear();
                redraw.current();
            }
            ui.hit = false;
        };
        board.on("up", up);
        return () => {
            board.off("up", up);
        };
    }, [board]);
    const press = (point?: number) => {
        const ui = shown.current;
        ui.hit = true;
        ui.points = true;
        if (point !== undefined) ui.controls.add(point);
        redraw.current();
    };

    useGraphObjects(board, node.data.props, {
        source: node,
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
            redraw.current = resync;
            if (nThrough > 0) curve.on("down", () => press());
            // A click of a curve not fixed switches it, where it is
            // switchable, then sends `curveClicked` (#3346), as
            // DoenetViewer's.
            onClick(curve, () => {
                if (latest.current.fixed) {
                    return;
                }
                const send = (actionName: string) => {
                    const action: Action = {
                        component: node.name,
                        actionName,
                        componentIdx: id,
                        args: {},
                    };
                    dispatch(coreActions.dispatchAction(action));
                };
                if (latest.current.switchable) {
                    send("switchCurve");
                }
                send("curveClicked");
            });
            const handles = Array.from({ length: nThrough }, (_, i) => {
                const handle: JSG.Point = board.create(
                    "point",
                    [0, 0],
                    look.vertex(),
                );
                handle.on("down", () => press(i));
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
                        strokeWidth: 1,
                        layer: LAYER_OFFSETS.controlPoint,
                        visible: false,
                    });
                    const arm: JSG.Segment = board.create(
                        "segment",
                        [handles[i], handle],
                        {
                            ...look.line(),
                            strokeWidth: 1,
                            highlightStrokeWidth: 1,
                            layer: LAYER_OFFSETS.vertex,
                            fixed: true,
                            visible: false,
                        },
                    );
                    handle.on("down", () => press());
                    arm.on("down", () => press());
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
        update: ({ curve, handles, controls }, props) => {
            const {
                numericalVertices,
                numericalThroughPoints,
                numericalControlPoints,
                vectorControlDirections,
                dashed,
            } = props;
            // Held in place, a curve has no handles (DoenetViewer's
            // `fixLocation`).
            const held = isHeld(props) || props.movable === false;
            const always = props.bezierControlsAlwaysVisible === true;
            const ui = shown.current;
            const color = handleColor(dark.current);
            const solid = {
                fillColor: color,
                strokeColor: color,
                highlightFillColor: color,
                highlightStrokeColor: color,
            };
            curve.dataX = numericalVertices.map(([x]) => x);
            curve.dataY = numericalVertices.map(([, y]) => y);
            const dash = dashed ? 2 : 0;
            if (curve.getAttribute("dash") !== dash) {
                curve.setAttribute({ dash });
            }
            refresh(curve);
            handles.forEach((handle, i) => {
                const [x, y] = numericalThroughPoints?.[i] ?? [NaN, NaN];
                setVisible(handle, !held && finite(x, y));
                setAttributes(
                    handle,
                    "handle",
                    always || ui.points
                        ? solid
                        : handleAttributes(dark.current),
                );
                setCoords(handle, x, y);
            });
            const last = handles.length - 1;
            controls.forEach((sides, i) => {
                const direction = vectorControlDirections?.[i] ?? "none";
                sides.forEach(({ handle, arm }, side) => {
                    const directed =
                        direction === "both" ||
                        direction === "symmetric" ||
                        direction === (side === 0 ? "previous" : "next");
                    // An end's outer control shows only where the curve
                    // goes on past it.
                    const inside =
                        side === 0
                            ? i > 0 || props.extrapolateBackward === true
                            : i < last || props.extrapolateForward === true;
                    const shown =
                        directed &&
                        inside &&
                        !held &&
                        props.hiddenControls?.[i] !== true &&
                        (always || ui.controls.has(i));
                    const [x, y] = numericalControlPoints?.[i]?.[side] ?? [
                        NaN,
                        NaN,
                    ];
                    const visible = shown && finite(x, y);
                    setVisible(handle, visible);
                    setVisible(arm, visible);
                    setAttributes(handle, "handle", solid);
                    setAttributes(arm, "handle", {
                        strokeColor: color,
                        highlightStrokeColor: color,
                    });
                    setCoords(handle, x, y);
                });
            });
        },
        // Its handles are drawn by `update`, as it is pressed.
        style: ({ curve, handles, controls }, { dashed }) => ({
            stroke: [curve],
            dashed: dashed === true,
            parts: [...handles, ...controls.flat().map(({ handle }) => handle)],
        }),
        label: { of: (made) => made.curve, kind: "curve", color: LINE_COLOR },
    });
    return null;
}
