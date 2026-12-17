import React from "react";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext, LAYER_OFFSETS } from "./graph";
import { useCore } from "./_core";
import {
    finite,
    isPoints,
    refresh,
    setCoords,
    setVisible,
    useGraphObjects,
    xy,
} from "./jsxgraph/use-graph-objects";
import { look } from "./jsxgraph/look";

type CobwebData = {
    props: {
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
 * the core puts it where it belongs when it is near enough. A change in
 * the number of vertices draws it anew.
 */
export const CobwebPolylineInGraph: BasicComponent<CobwebData> = ({ node }) => {
    const board = React.useContext(GraphContext);
    const core = useCore();
    // Read when a vertex is dragged, after the props it was made with.
    const latest = React.useRef(node.data.props);
    latest.current = node.data.props;
    const id = node.data.id;
    const { numericalVertices } = node.data.props;

    useGraphObjects(board, node.data.props, {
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
                });
                vertex.on("drag", () => {
                    // Its vertices, the whole value, this one moved; the
                    // core holds each to the cobweb.
                    core.requestProp(
                        id,
                        "vertices",
                        latest.current.numericalVertices.map((p, j) =>
                            j === i ? xy(vertex) : p,
                        ),
                    );
                });
                vertex.on("up", resync);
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
                setVisible(vertex, last && draggable && finite(x, y));
                const name = vertexLabels[i] ?? "";
                if (vertex.name !== name) {
                    vertex.setAttribute({ name });
                }
                setCoords(vertex, x, y);
            });
        },
    });
    return null;
};
