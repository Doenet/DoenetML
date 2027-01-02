import React from "react";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext } from "./graph";
import {
    isPoints,
    refresh,
    setCoords,
    setFilled,
    setFixed,
    setVisible,
    useGraphObjects,
    sendClicked,
    sendFocused,
} from "./jsxgraph/use-graph-objects";
import { onDrag, type Position } from "./jsxgraph/drag-object";
import { look, LINE_COLOR } from "./jsxgraph/look";
import type { GraphLabelProps } from "./jsxgraph/label";
import { isHeld, showHandlesOver, type StyleProps } from "./jsxgraph/style";
import { useCoreAction } from "./_core-action";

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
            /** The vertices a drag may move on their own, by index: a rigid
             * shape's or a regular polygon's one handle (vertex 0). Every
             * vertex when a core does not say. */
            vertexIndicesDraggable?: number[];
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
}) => <Shape node={node} closed actionName="movePolygon" htmlId={htmlId} />;

/**
 * A polyline that is a shape (ADR 0075): a polygon that is not closed,
 * dragged as a polygon is (`movePolyline`).
 */
export const OpenPolygonInGraph: BasicComponent<PolygonData> = ({
    node,
    htmlId,
}) => (
    <Shape
        node={node}
        closed={false}
        actionName="movePolyline"
        htmlId={htmlId}
    />
);

function Shape({
    node,
    closed,
    actionName,
    htmlId,
}: {
    node: React.ComponentProps<BasicComponent<PolygonData>>["node"];
    closed: boolean;
    actionName: "movePolygon" | "movePolyline";
    htmlId?: string;
}) {
    const board = React.useContext(GraphContext);
    const send = useCoreAction(node.name, node.data.id);
    const id = node.data.id;
    const { numericalVertices } = node.data.props;

    // Sides only where they are drawn: a polygon of no line width has none,
    // as DoenetViewer's (`withLines`), and is made anew when that changes.
    const withLines = !(
        typeof node.data.props.selectedStyle?.lineWidth === "number" &&
        node.data.props.selectedStyle.lineWidth <= 0
    );
    const vertexType = closed ? "polygon" : "polyline";

    const anchor = useGraphObjects(board, node.data.props, {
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
                // Nor is it pressed there: JSXGraph takes a press on any side,
                // drawn or not, as one on the polygon.
                polygon.hasPoint = (x, y) =>
                    borders.slice(0, -1).some((side) => side.hasPoint(x, y));
            }
            const move = (pointCoords: Record<number, [number, number]>) => {
                send(actionName, { pointCoords });
            };
            const moveAll = (at: Position[]) =>
                move(Object.fromEntries(at.map((p, i) => [i, p])));
            onDrag(polygon, vertices, resync, moveAll);
            // JSXGraph drags a side by its two vertices alone: a side's drag
            // is the whole shape's, every vertex moved as far as the side.
            const borders = (polygon as any).borders as JSG.Segment[];
            borders.forEach((border, i) =>
                onDrag(border, vertices, resync, moveAll, i),
            );
            showHandlesOver(polygon, vertices, resync);
            const addClicked = sendClicked(
                [polygon],
                send,
                `${vertexType}Clicked`,
            );
            const addFocused = sendFocused(
                [polygon],
                send,
                `${vertexType}Focused`,
            );
            // A vertex's handlers once it may be dragged, as DoenetViewer
            // attaches them (a vertex not dragged has no hit target).
            let vertexHandlers = false;
            const attachVertexHandlers = () => {
                if (vertexHandlers) return;
                vertexHandlers = true;
                vertices.forEach((v, i) => {
                    onDrag(v, [v], resync, ([p]) => move({ [i]: p }));
                });
                addClicked(vertices);
                addFocused(vertices);
            };
            const labeled = closed ? polygon : labelCurve(board, vertices);
            const objects = [
                polygon,
                ...vertices,
                ...(closed ? [] : [labeled]),
            ];
            return {
                objects,
                polygon,
                vertices,
                labeled,
                attachVertexHandlers,
            };
        },
        update: (
            { polygon, vertices, labeled, attachVertexHandlers },
            props,
        ) => {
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
            // Only the vertices the core lets move have a handle, as
            // DoenetViewer's (#2981): a rigid polygon is turned by its
            // vertex 0 alone.
            const movable = props.vertexIndicesDraggable;
            vertices.forEach((v, i) =>
                setVisible(
                    v,
                    verticesMove &&
                        (!Array.isArray(movable) || movable.includes(i)),
                ),
            );
            if (verticesMove) {
                attachVertexHandlers();
            }
            vertices.forEach((v, i) => setCoords(v, ...numericalVertices[i]));
            // JSXGraph's typings leave out a polygon's borders.
            for (const border of (polygon as any).borders as JSG.Segment[]) {
                refresh(border);
            }
            refresh(polygon);
            if (!closed) refresh(labeled);
        },
        style: ({ polygon, vertices }, { filled }) => {
            const borders = (polygon as any).borders as JSG.Segment[];
            return {
                stroke: closed ? borders : borders.slice(0, -1),
                fill: closed ? [polygon] : [],
                filled: filled === true,
                handles: vertices,
                lit: [polygon],
            };
        },
        label: {
            of: (made) => made.labeled,
            kind: closed ? "shape" : "outline",
            color: LINE_COLOR,
        },
    });
    // Its anchor, as in production: the board draws the rest.
    return <span id={htmlId} ref={anchor} />;
}

/** What carries an open polygon's label: a curve through its vertices, not
 * seen and not pressed, as `DoenetViewer` draws a polyline as a curve and
 * JSXGraph places a curve's label on it. */
function labelCurve(board: JSG.Board, vertices: JSG.Point[]) {
    const curve: JSG.Curve = board.create("curve", [[], []], {
        name: "",
        withLabel: false,
        fixed: true,
        highlight: false,
        strokeOpacity: 0,
    });
    curve.hasPoint = () => false;
    curve.updateDataArray = () => {
        curve.dataX = vertices.map((v) => v.X());
        curve.dataY = vertices.map((v) => v.Y());
    };
    return curve;
}
