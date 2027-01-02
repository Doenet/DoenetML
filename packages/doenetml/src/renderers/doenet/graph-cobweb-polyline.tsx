import React from "react";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext, LAYER_OFFSETS } from "./graph";
import {
    finite,
    isPoints,
    refresh,
    setCoords,
    setVisible,
    useGraphObjects,
} from "./jsxgraph/use-graph-objects";
import { onDrag } from "./jsxgraph/drag-object";
import { look } from "./jsxgraph/look";
import type { StyleProps } from "./jsxgraph/style";
import type { GraphLabelProps } from "./jsxgraph/label";
import { useCoreAction } from "./_core-action";
import { asArray } from "./_view-values";

type CobwebData = {
    props: StyleProps &
        GraphLabelProps & {
            /** Its shown vertices: the initial point, then alternately on the
             * function's graph and on the diagonal, where the student put
             * them. */
            numericalVertices: [number, number][];
            /** Whether a drag may move a vertex. */
            draggable: boolean;
            /** Its function's curve, through its samples; empty without a
             * function. */
            numericalCurve: [number, number][];
            /** Each vertex's label (`(x_0, x_1)`). */
            vertexLabels: string[];
        };
};

/**
 * A cobweb diagram (`<cobwebPolyline>`), as the current viewer draws it:
 * its function's graph, the diagonal `y = x`, and the polyline through
 * its vertices. Only the last vertex shows, labeled, and only while a drag
 * may move it; dragged, it asks the core for where it was dropped, and
 * the core puts it where it belongs when it is near enough. Its `<label>`
 * is the polyline's. A change in
 * the number of vertices draws it anew.
 */
export const CobwebPolylineInGraph: BasicComponent<CobwebData> = ({
    node,
    htmlId,
}) => {
    const board = React.useContext(GraphContext);
    const send = useCoreAction(node.name, node.data.id);
    const id = node.data.id;
    const { numericalVertices } = node.data.props;

    const anchor = useGraphObjects(board, node.data.props, {
        source: node,
        ready: ({ numericalVertices, numericalCurve }) =>
            isPoints(numericalVertices) && isPoints(numericalCurve),
        remake: isPoints(numericalVertices) ? numericalVertices.length : 0,
        create: (board, { numericalVertices }, resync) => {
            // The function's graph and the diagonal, in the current
            // viewer's colors for them.
            const curve: JSG.Curve = board.create("curve", [[], []], {
                ...look.line(),
                strokeColor: "green",
                highlightStrokeColor: "green",
                strokeWidth: 3,
                highlightStrokeWidth: 3,
                fixed: true,
                highlight: false,
            });
            const diagonal: JSG.Line = board.create(
                "line",
                [
                    [0, 0],
                    [1, 1],
                ],
                {
                    ...look.line(),
                    strokeColor: "gray",
                    highlightStrokeColor: "gray",
                    fixed: true,
                    highlight: false,
                },
            );
            const polyline: JSG.Curve = board.create("curve", [[], []], {
                ...look.line(),
                fixed: true,
            });
            const vertices = numericalVertices.map((_, i) => {
                const vertex: JSG.Point = board.create("point", [0, 0], {
                    ...look.vertex(),
                    layer: LAYER_OFFSETS.vertex,
                    withLabel: true,
                    showInfobox: true,
                    // Its label is HTML (`(x<sub>9</sub>, x<sub>10</sub>)`),
                    // drawn as HTML, as `DoenetViewer`'s is: the board's
                    // texts are SVG, which would show the tags.
                    label: { display: "html", highlight: false },
                });
                onDrag(vertex, [vertex], resync, ([p]) => {
                    send("movePolyline", { pointCoords: { [i]: p } });
                });
                return vertex;
            });
            return {
                objects: [curve, diagonal, polyline, ...vertices],
                curve,
                polyline,
                vertices,
            };
        },
        update: (
            { curve, polyline, vertices },
            { numericalVertices, numericalCurve, draggable, vertexLabels },
        ) => {
            curve.dataX = numericalCurve.map(([x]) => x);
            curve.dataY = numericalCurve.map(([, y]) => y);
            refresh(curve);
            polyline.dataX = numericalVertices.map(([x]) => x);
            polyline.dataY = numericalVertices.map(([, y]) => y);
            refresh(polyline);
            if (vertices.length !== numericalVertices.length) {
                return; // about to be made anew
            }
            vertices.forEach((vertex, i) => {
                const [x, y] = numericalVertices[i];
                const last = i === vertices.length - 1;
                setVisible(vertex, last && draggable === true && finite(x, y));
                const name = asArray<string>(vertexLabels)[i] ?? "";
                if (vertex.name !== name) {
                    vertex.setAttribute({ name });
                }
                setCoords(vertex, x, y);
            });
        },
        // Its `<label>` is on its polyline, where JSXGraph puts a curve's.
        label: {
            of: ({ polyline }) => polyline,
            kind: "outline",
            color: "var(--canvasText)",
        },
        // Its polyline and its vertex in its style (#2922); its function's
        // graph and the diagonal keep their own colors, as the current
        // viewer draws them.
        style: ({ polyline, vertices }) => ({
            stroke: [polyline],
            markers: vertices,
        }),
    });
    // Its anchor, as in production: the board draws the rest.
    return <span id={htmlId} ref={anchor} />;
};
