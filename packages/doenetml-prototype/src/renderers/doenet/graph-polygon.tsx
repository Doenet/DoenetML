import React from "react";
import type * as JSG from "jsxgraph";
import { Action } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { GraphContext } from "./graph";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import {
    isPoints,
    refresh,
    setCoords,
    setFilled,
    setFixed,
    setVisible,
    useGraphObjects,
    xy,
    sendClicked,
} from "./jsxgraph/use-graph-objects";
import { look, LINE_COLOR } from "./jsxgraph/look";
import type { GraphLabelProps } from "./jsxgraph/label";
import { isHeld, type StyleProps } from "./jsxgraph/style";

type PolygonData = {
    props: GraphLabelProps &
        StyleProps & {
            numericalVertices: [number, number][];
            /** Whether a drag may move the whole shape (ADR 0070); true when
             * a core does not say. */
            draggable?: boolean;
            /** Whether a drag may move one vertex; true when a core does not
             * say. */
            verticesDraggable?: boolean;
            /** Its inside shaded. */
            filled?: boolean;
        };
};

/**
 * A polygon. Dragging it moves every vertex; dragging a vertex moves that
 * one, each only where the core's flags allow it. A change in the number
 * of vertices draws it anew.
 */
export const PolygonInGraph: BasicComponent<PolygonData> = ({
    node,
    htmlId,
}) => (
    <>
        <Shape node={node} closed actionName="movePolygon" />
        {/* Its anchor, as in production: the board draws the rest. */}
        <span id={htmlId} />
    </>
);

/**
 * A polyline that is a shape (ADR 0075): a polygon that is not closed,
 * dragged as a polygon is (`movePolyline`).
 */
export const OpenPolygonInGraph: BasicComponent<PolygonData> = ({
    node,
    htmlId,
}) => (
    <>
        <Shape node={node} closed={false} actionName="movePolyline" />
        <span id={htmlId} />
    </>
);

function Shape({
    node,
    closed,
    actionName,
}: {
    node: React.ComponentProps<BasicComponent<PolygonData>>["node"];
    closed: boolean;
    actionName: "movePolygon" | "movePolyline";
}) {
    const board = React.useContext(GraphContext);
    const dispatch = useAppDispatch();
    const id = node.data.id;
    const { numericalVertices } = node.data.props;
    // Read when a side is dragged, after the props the shape was made with.
    const latest = React.useRef(node.data.props);
    latest.current = node.data.props;

    // Sides only where they are drawn: a polygon of no line width has none,
    // as DoenetViewer's (`withLines`), and is made anew when that changes.
    const withLines = !(
        typeof node.data.props.selectedStyle?.lineWidth === "number" &&
        node.data.props.selectedStyle.lineWidth <= 0
    );
    const vertexType = closed ? "polygon" : "polyline";

    useGraphObjects(board, node.data.props, {
        source: node,
        ready: ({ numericalVertices: v }) => isPoints(v) && v.length > 0,
        remake: `${isPoints(numericalVertices) ? numericalVertices.length : 0} ${withLines}`,
        create: (board, { numericalVertices }, resync) => {
            const vertices: JSG.Point[] = numericalVertices.map(() =>
                board.create("point", [0, 0], look.vertex()),
            );
            const polygon: JSG.Polygon = board.create("polygon", vertices, {
                ...(closed ? look.polygon() : look.openPolygon()),
                withLines,
            });
            // An open one has no side from its last vertex to its first.
            if (!closed) {
                const borders = (polygon as any).borders as JSG.Segment[];
                borders[borders.length - 1]?.setAttribute({ visible: false });
            }
            const move = (pointCoords: Record<number, [number, number]>) => {
                const action: Action = {
                    component: node.name,
                    actionName,
                    componentIdx: id,
                    args: { pointCoords },
                };
                dispatch(coreActions.dispatchAction(action));
            };
            polygon.on("drag", () =>
                move(Object.fromEntries(vertices.map((v, i) => [i, xy(v)]))),
            );
            // JSXGraph drags a side by its two vertices alone: a side's drag
            // is the whole shape's, every vertex moved as far as the side.
            const borders = (polygon as any).borders as JSG.Segment[];
            borders.forEach((border, i) =>
                border.on("drag", () => {
                    const from = latest.current.numericalVertices;
                    const [x, y] = xy(vertices[i]);
                    const [dx, dy] = [x - from[i][0], y - from[i][1]];
                    move(
                        Object.fromEntries(
                            from.map(([vx, vy], j) => [j, [vx + dx, vy + dy]]),
                        ),
                    );
                }),
            );
            // A vertex's handlers once it may be dragged, as DoenetViewer
            // attaches them (a vertex not dragged has no hit target): a
            // press focuses the shape, a drag moves the vertex.
            let vertexHandlers = false;
            const attachVertexHandlers = () => {
                if (vertexHandlers) return;
                vertexHandlers = true;
                vertices.forEach((v, i) => {
                    v.on("down", () =>
                        dispatch(
                            coreActions.dispatchAction({
                                component: node.name,
                                actionName: `${vertexType}Focused`,
                                componentIdx: id,
                                args: {},
                            }),
                        ),
                    );
                    v.on("drag", () => move({ [i]: xy(v) }));
                    v.on("up", resync);
                });
            };
            sendClicked(
                polygon,
                dispatch,
                id,
                node.name,
                closed ? "polygonClicked" : "polylineClicked",
            );
            const objects = [polygon, ...vertices];
            for (const border of borders) {
                border.on("up", resync);
            }
            polygon.on("up", resync);
            return { objects, polygon, vertices, attachVertexHandlers };
        },
        update: ({ polygon, vertices, attachVertexHandlers }, props) => {
            const { numericalVertices, verticesDraggable, filled } = props;
            // Held in place (`fixed`, `fixLocation`), neither the shape nor
            // a vertex is dragged.
            const held = isHeld(props);
            const draggable = props.draggable !== false && !held;
            // Not filled, its inside is clear and it is dragged by its
            // sides, as DoenetViewer's.
            if (closed) {
                setFilled(
                    polygon,
                    filled === true,
                    0,
                    typeof props.selectedStyle?.fillOpacity === "number",
                );
                if (
                    polygon.getAttribute("hasInnerPoints") !==
                    (filled === true)
                ) {
                    polygon.setAttribute({ hasInnerPoints: filled === true });
                }
            }
            if (vertices.length !== numericalVertices.length) {
                return; // about to be made anew
            }
            // A vertex that may not be dragged on its own has no handle:
            // fixing it would stop the whole shape's drag as well.
            setFixed(polygon, !draggable);
            for (const border of (polygon as any).borders as JSG.Segment[]) {
                setFixed(border, !draggable);
            }
            const verticesMove = verticesDraggable !== false && !held;
            for (const v of vertices) {
                setVisible(v, verticesMove);
            }
            if (verticesMove) {
                attachVertexHandlers();
            }
            vertices.forEach((v, i) => setCoords(v, ...numericalVertices[i]));
            // JSXGraph's typings leave out a polygon's borders.
            for (const border of (polygon as any).borders as JSG.Segment[]) {
                refresh(border);
            }
            refresh(polygon);
        },
        style: ({ polygon, vertices }, { filled }) => {
            const borders = (polygon as any).borders as JSG.Segment[];
            return {
                stroke: closed ? borders : borders.slice(0, -1),
                fill: closed ? [polygon] : [],
                filled: filled === true,
                handles: vertices,
            };
        },
        label: { of: (made) => made.polygon, kind: "shape", color: LINE_COLOR },
    });
    return null;
}
