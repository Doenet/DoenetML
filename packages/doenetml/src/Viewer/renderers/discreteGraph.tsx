import React, { useContext, useEffect, useRef } from "react";
import JXG from "jsxgraph";
import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { BoardContext, LINE_LAYER_OFFSET, VERTEX_LAYER_OFFSET } from "./graph";
import { DocContext } from "../DocViewer";
import { useSourceNavigation } from "./utils/useSourceNavigation";
import { JXGEvent, JXGLine, JXGPoint } from "./jsxgraph-distrib/types";
import { DraggableGraphicalSVs } from "./utils/graphicalSVs";
import { usePointerDragState } from "./utils/pointerDragState";
import { useBoardPointerTracking } from "./utils/useBoardPointerTracking";
import { pointerEventToUserCoords } from "./utils/pointerToBoardCoords";
import {
    resolveHandleColor,
    resolveLineColor,
    resolveMarkerColor,
} from "./utils/styleColors";
import { styleToDash } from "./utils/styleToDash";
import { useDraggableRefs } from "./utils/useDraggableRefs";
import { useJSXGraphCleanup } from "./utils/useJSXGraphCleanup";
import {
    DragCoordinationState,
    attachLineFamilyDragHandlers,
} from "./utils/lineFamilyDragHandlers";
import {
    removeJXGEventHandlers,
    syncLayer,
    syncLineStrokeStyle,
    syncVisPropValues,
} from "./utils/jsxgraph";
import { buildLineLikeAttributes } from "./utils/buildGraphicalAttributes";
import { normalizePointSize, normalizePointStyle } from "./utils/graph";
import { bestLabelOffsets, bestWeightSpots } from "./utils/discreteGraphLabels";

interface DiscreteGraphSVs extends DraggableGraphicalSVs {
    numVertices: number;
    numericalVertices: [number, number][];
    verticesDraggable: boolean;
    validEdges: [number, number][];
    edgeWeights: (number | null)[];
    vertexLabels: string[];
    directed: boolean;
    editable: boolean;
    showCoordsWhenDragging: boolean;
}

type Coords = [number, number];

/**
 * Draws a `<discreteGraph>`: a dot for each vertex and a segment for each
 * edge. Dragging a vertex moves that vertex; dragging an edge moves the whole
 * graph, as dragging the body of a `<polyline>` does. The worker owns the
 * positions: after each drag the objects go back to where it last put them.
 *
 * When the graph is `editable`, clicking (or pressing Enter on) one vertex
 * and then another adds or removes the edge between them. Clicking an empty
 * spot adds a vertex; Delete removes the selected vertex.
 */
export default React.memo(function DiscreteGraph(
    props: UseDoenetRendererProps,
) {
    let { componentIdx, id, SVs, actions, sourceOfUpdate, callAction } =
        useDoenetRenderer<DiscreteGraphSVs>(props);

    // @ts-ignore
    DiscreteGraph.ignoreActionsWithoutCore = () => true;

    const board = useContext(BoardContext);

    const verticesJXG = useRef<JXGPoint[] | null>(null);
    const edgesJXG = useRef<JXGLine[]>([]);
    const weightsJXG = useRef<any[]>([]);
    // The vertex a student picked as the first end of an edge to toggle.
    const selectedVertex = useRef<number | null>(null);
    // The vertex count and edges the JSXGraph objects were built for.
    const builtFor = useRef("");
    const pointCoords = useRef<Record<number, Coords> | null>(null);
    const dragState = usePointerDragState();

    // Tag layout: -1 = an edge (moves the whole graph); 0..N-1 = a vertex.
    const dragCoordination: DragCoordinationState<number> = {
        draggedTag: useRef<number | null>(null),
        downOnTag: useRef<number | null>(null),
    };

    const {
        lastPositionFromCore: lastPositionsFromCore,
        fixed,
        fixLocation,
    } = useDraggableRefs<Coords[]>(SVs, SVs.numericalVertices);
    const verticesFixed = useRef(false);
    verticesFixed.current =
        !SVs.verticesDraggable || SVs.fixed || SVs.fixLocation;
    const edgesRef = useRef(SVs.validEdges);
    edgesRef.current = SVs.validEdges;
    const directedRef = useRef(SVs.directed);
    directedRef.current = SVs.directed;
    const editableRef = useRef(false);
    editableRef.current = SVs.editable && !SVs.fixed;

    const { darkMode } = useContext(DocContext) || {};
    const sourceNavigation = useSourceNavigation(id);

    useBoardPointerTracking(board, dragState);

    useJSXGraphCleanup({
        objectRef: verticesJXG,
        destroy: () => deleteGraphJXG(),
    });

    const lineColor = resolveLineColor(SVs.selectedStyle, darkMode);
    const structure = JSON.stringify([
        SVs.numVertices,
        SVs.validEdges,
        SVs.edgeWeights,
        SVs.vertexLabels,
        SVs.directed,
        // the weight boxes are drawn in the edges' style
        lineColor,
        SVs.selectedStyle.lineWidth,
        SVs.selectedStyle.lineStyle,
    ]);
    const verticesValid =
        SVs.numericalVertices.length === SVs.numVertices &&
        SVs.numericalVertices.every(
            (v) => v.length === 2 && v.every(Number.isFinite),
        );

    function vertexAttributes() {
        const color = resolveMarkerColor(SVs.selectedStyle, darkMode);
        return {
            fixed: verticesFixed.current,
            highlight: !verticesFixed.current,
            visible: !SVs.hidden,
            layer: 10 * SVs.layer + VERTEX_LAYER_OFFSET,
            fillColor: color,
            fillOpacity: SVs.selectedStyle.markerOpacity,
            highlightFillColor: color,
            strokeColor: "none",
            highlightStrokeColor: "none",
            size: normalizePointSize(
                SVs.selectedStyle.markerSize,
                SVs.selectedStyle.markerStyle,
            ),
            face: normalizePointStyle(SVs.selectedStyle.markerStyle, [0, 0]),
            showInfoBox: SVs.showCoordsWhenDragging,
        };
    }

    /**
     * Put each edge's ends on the vertices where the worker last put them.
     * An arrow stops short of its vertex so the arrowhead isn't hidden under
     * the dot.
     */
    function placeEdges() {
        const positions = lastPositionsFromCore.current;
        const gap = vertexAttributes().size + 3; // pixels
        edgesRef.current.forEach(([a, b], j) => {
            const edge = edgesJXG.current[j];
            if (!edge || !board) {
                return;
            }
            const from = positions[a - 1];
            let to = positions[b - 1];
            if (directedRef.current) {
                // ponytail: the gap is set when the graph is drawn, so it
                // drifts if the board is zoomed; recompute on board zoom if
                // that matters.
                const dx = to[0] - from[0];
                const dy = to[1] - from[1];
                const pixels = Math.hypot(dx * board.unitX, dy * board.unitY);
                if (pixels > gap) {
                    const f = gap / pixels;
                    to = [to[0] - dx * f, to[1] - dy * f];
                }
            }
            edge.point1.coords.setCoordinates(JXG.COORDS_BY_USER, [...from]);
            edge.point2.coords.setCoordinates(JXG.COORDS_BY_USER, [...to]);
        });
        placeLabels();
    }

    /**
     * Put each vertex label on the side of its vertex that is clearest of
     * edges, other vertices and the labels already placed.
     */
    function placeLabels() {
        const vertices = verticesJXG.current;
        if (!board || !vertices) {
            return;
        }
        const o = board.origin.scrCoords;
        const toScreen = ([x, y]: Coords): Coords => [
            o[1] + x * board.unitX,
            o[2] - y * board.unitY,
        ];
        const screenVertices = lastPositionsFromCore.current.map(toScreen);
        const vertexRadius = vertexAttributes().size;
        const { lines, obstacles } = boardObstacles();
        const labels = vertices.map((v) => String(v.visProp.name ?? ""));
        const offsets = bestLabelOffsets({
            vertices: screenVertices,
            edges: edgesRef.current.map(([a, b]) => [a - 1, b - 1]),
            labels,
            vertexRadius,
            lines,
            obstacles,
        });

        // then slide each weight along its edge, clear of the labels too
        const labelSpots = offsets.flatMap(([dx, dy], i) =>
            labels[i]
                ? [
                      {
                          center: [
                              screenVertices[i][0] + dx,
                              screenVertices[i][1] - dy,
                          ] as Coords,
                          radius: Math.max(3.5 * labels[i].length + 3, 9),
                      },
                  ]
                : [],
        );
        const spots = bestWeightSpots({
            vertices: screenVertices,
            edges: edgesJXG.current.map(
                (e) =>
                    [
                        toScreen([e.point1.X(), e.point1.Y()]),
                        toScreen([e.point2.X(), e.point2.Y()]),
                    ] as [Coords, Coords],
            ),
            weights: weightsJXG.current.map((w) => ({
                edge: w.edgeIndex,
                text: String(w.weightText ?? ""),
            })),
            vertexRadius,
            lines,
            obstacles: [...obstacles, ...labelSpots],
        });
        weightsJXG.current.forEach((w, k) => {
            w.spot.along = spots[k];
        });
        vertices.forEach((vertex, i) => {
            const label = vertex.label as any;
            const [dx, dy] = offsets[i];
            if (
                label &&
                (label.visProp.offset?.[0] !== dx ||
                    label.visProp.offset?.[1] !== dy)
            ) {
                label.setAttribute({ offset: [dx, dy] });
            }
        });
    }

    /** Show which vertex, if any, is picked as the first end of an edge. */
    function showSelection() {
        for (const [i, vertex] of (verticesJXG.current ?? []).entries()) {
            const selected = i === selectedVertex.current;
            vertex.setAttribute({
                strokeColor: selected ? resolveHandleColor(darkMode) : "none",
                strokeWidth: selected ? 3 : 0,
            });
        }
    }

    /**
     * The axes, and the text on the board that isn't this graph's own (tick
     * numbers, other labels), in screen pixels, for the vertex labels to
     * stay clear of.
     */
    function boardObstacles() {
        const b = board as any;
        const own = new Set<unknown>([
            ...weightsJXG.current,
            ...(verticesJXG.current ?? []).map((v) => v.label),
        ]);
        const lines: [Coords, Coords][] = [];
        const texts: any[] = [];
        for (const obj of b.objectsList) {
            if (!obj.visPropCalc?.visible) {
                continue;
            }
            if (obj.elType === "axis") {
                const [, x1, y1] = obj.point1.coords.scrCoords;
                const [, x2, y2] = obj.point2.coords.scrCoords;
                const len = Math.hypot(x2 - x1, y2 - y1) || 1;
                const ux = ((x2 - x1) / len) * 1e4;
                const uy = ((y2 - y1) / len) * 1e4;
                lines.push([
                    [x1 - ux, y1 - uy],
                    [x1 + ux, y1 + uy],
                ]);
            } else if (obj.elType === "ticks") {
                texts.push(...(obj.labels ?? []));
            } else if (obj.elType === "text") {
                texts.push(obj);
            }
        }
        const container = b.containerObj?.getBoundingClientRect();
        const obstacles: { center: Coords; radius: number }[] = [];
        for (const text of texts) {
            const node = text?.rendNode as HTMLElement | undefined;
            if (
                !container ||
                !node ||
                own.has(text) ||
                !text.visPropCalc?.visible
            ) {
                continue;
            }
            const r = node.getBoundingClientRect();
            if (r.width === 0 && r.height === 0) {
                continue;
            }
            obstacles.push({
                center: [
                    r.left + r.width / 2 - container.left,
                    r.top + r.height / 2 - container.top,
                ],
                radius: Math.max(r.width, r.height) / 2,
            });
        }
        return { lines, obstacles };
    }

    /** A student pressed Delete: remove the selected vertex. */
    function deleteSelectedVertex() {
        const i = selectedVertex.current;
        if (!editableRef.current || i === null) {
            return false;
        }
        selectedVertex.current = null;
        callAction({ action: actions.deleteVertex, args: { vertex: i + 1 } });
        return true;
    }

    // Clicking an empty spot on the board adds a vertex there, or, if a
    // vertex is selected, just clears the selection.
    useEffect(() => {
        if (!board) {
            return;
        }
        const b = board as any;
        let downAt: [number, number] | null = null;
        const hitsSomething = (e: PointerEvent) =>
            b
                .getAllObjectsUnderMouse(e)
                .some(
                    (obj: any) =>
                        !["axis", "ticks", "grid"].includes(obj.elType),
                );
        function onDown(e: PointerEvent) {
            downAt =
                editableRef.current && !hitsSomething(e)
                    ? [e.clientX, e.clientY]
                    : null;
        }
        function onUp(e: PointerEvent) {
            const start = downAt;
            downAt = null;
            if (
                !start ||
                !editableRef.current ||
                Math.hypot(e.clientX - start[0], e.clientY - start[1]) > 4
            ) {
                return;
            }
            if (selectedVertex.current !== null) {
                selectedVertex.current = null;
                showSelection();
                return;
            }
            const [x, y] = b.getUsrCoordsOfMouse(e);
            callAction({ action: actions.addVertex, args: { x, y } });
        }
        // Delete removes the selected vertex; Escape clears the selection.
        function onKey(e: KeyboardEvent) {
            const target = e.target as HTMLElement | null;
            if (
                selectedVertex.current === null ||
                target?.closest("input, textarea, [contenteditable]")
            ) {
                return;
            }
            if (e.key === "Delete" || e.key === "Backspace") {
                if (deleteSelectedVertex()) {
                    e.preventDefault();
                }
            } else if (e.key === "Escape") {
                selectedVertex.current = null;
                showSelection();
            }
        }
        b.on("down", onDown);
        b.on("up", onUp);
        document.addEventListener("keydown", onKey);
        return () => {
            b.off("down", onDown);
            b.off("up", onUp);
            document.removeEventListener("keydown", onKey);
        };
    }, [board]);

    /** A student clicked (or pressed Enter on) vertex `i` of an editable graph. */
    function vertexPicked(i: number) {
        if (!editableRef.current) {
            return;
        }
        const first = selectedVertex.current;
        if (first === null) {
            selectedVertex.current = i;
        } else {
            selectedVertex.current = null;
            if (first !== i) {
                callAction({
                    action: actions.toggleEdge,
                    args: { from: first + 1, to: i + 1 },
                });
            }
        }
        showSelection();
    }

    function createGraphJXG() {
        if (!board || !verticesValid) {
            return;
        }
        const vertexAttrs = vertexAttributes();
        verticesJXG.current = SVs.numericalVertices.map((coords, i) => {
            const vertex: JXGPoint = board.create("point", [...coords], {
                ...vertexAttrs,
                name: SVs.vertexLabels[i] ?? "",
                withlabel: Boolean(SVs.vertexLabels[i]),
                label: {
                    strokeColor: "var(--canvasText)",
                    highlightStrokeColor: "var(--canvasText)",
                    anchorX: "middle",
                    anchorY: "middle",
                    offset: [0, 12],
                    highlight: false,
                },
            });
            attachVertexDragHandlers(vertex, i);
            vertex.on("keydown", (e: JXGEvent) => {
                if (e.key === "Enter") {
                    vertexPicked(i);
                } else if (e.key === "Delete" || e.key === "Backspace") {
                    selectedVertex.current = i;
                    deleteSelectedVertex();
                }
            });
            return vertex;
        });

        const edgeAttrs = {
            ...buildLineLikeAttributes({
                SVs,
                layerOffset: LINE_LAYER_OFFSET,
                fixed: fixed.current,
                fixLocation: fixLocation.current,
                darkMode,
            }),
            // ponytail: no label is drawn; put it on one edge or the centroid
            // when authors need graph labels.
            withlabel: false,
            lineCap: "butt",
            lastArrow: SVs.directed ? { type: 2, size: 5 } : false,
        };
        edgesJXG.current = SVs.validEdges.map(([a, b]) => {
            const edge = board.create(
                "segment",
                [
                    [...SVs.numericalVertices[a - 1]],
                    [...SVs.numericalVertices[b - 1]],
                ],
                edgeAttrs,
            );
            edge.isDraggable = !fixLocation.current;
            attachEdgeDragHandlers(edge, a - 1);
            return edge;
        });
        placeEdges();

        // a thin box in the edges' color and dash, so weights stand out
        // from the grid without hiding much of the edge
        const borderStyle =
            SVs.selectedStyle.lineStyle === "dashed" ||
            SVs.selectedStyle.lineStyle === "dotted"
                ? SVs.selectedStyle.lineStyle
                : "solid";
        const weightBoxStyle = `background-color: var(--canvas); padding: 0 2px; line-height: 1.1; border-radius: 3px; border: 1px ${borderStyle} ${lineColor};`;
        weightsJXG.current = [];
        SVs.edgeWeights.forEach((weight, j) => {
            if (weight === null) {
                return;
            }
            const edge = edgesJXG.current[j];
            // how far along the edge it sits, set by placeLabels; kept
            // outside the text because JSXGraph calls these while creating it
            const spot = { along: 0.5 };
            const text = board.create(
                "text",
                [
                    () =>
                        edge.point1.X() +
                        spot.along * (edge.point2.X() - edge.point1.X()),
                    () =>
                        edge.point1.Y() +
                        spot.along * (edge.point2.Y() - edge.point1.Y()),
                    String(weight),
                ],
                {
                    anchorX: "middle",
                    anchorY: "middle",
                    fixed: true,
                    highlight: false,
                    layer: 10 * SVs.layer + VERTEX_LAYER_OFFSET,
                    strokeColor: "var(--canvasText)",
                    cssStyle: weightBoxStyle,
                },
            );
            text.spot = spot;
            text.edgeIndex = j;
            text.weightText = String(weight);
            weightsJXG.current.push(text);
        });
        placeLabels();
        selectedVertex.current = null;
        builtFor.current = structure;
    }

    function deleteGraphJXG() {
        for (const obj of [
            ...weightsJXG.current,
            ...edgesJXG.current,
            ...(verticesJXG.current ?? []),
        ]) {
            removeJXGEventHandlers(obj);
            board?.removeObject(obj);
        }
        edgesJXG.current = [];
        weightsJXG.current = [];
        verticesJXG.current = null;
        builtFor.current = "";
    }

    const moveActions = {
        move: actions.moveDiscreteGraph,
        focus: actions.discreteGraphFocused,
        click: actions.discreteGraphClicked,
    };

    function attachEdgeDragHandlers(edge: JXGLine, firstVertex: number) {
        attachLineFamilyDragHandlers({
            sourceNavigation,
            jxg: edge,
            tag: -1,
            dragState,
            coordination: dragCoordination,
            componentIdx,
            callAction,
            fixedRef: fixed,
            participatesInDownTag: false,
            suppressClickWhenDownOnOtherTag: true,
            suppressFocusOnDownWhenDownOnOtherTag: true,
            actions: moveActions,
            snapshot: () =>
                verticesJXG.current?.map(
                    (v) => [...v.coords.scrCoords] as [number, number, number],
                ) ?? null,
            buildTransientMoveArgs: (e, snap) => {
                if (!board) {
                    return null;
                }
                const positions = lastPositionsFromCore.current;
                let next: Coords[];
                if (
                    e.type === "pointermove" &&
                    dragState.pointerAtDown.current &&
                    snap
                ) {
                    // from the pointer delta, so slow drags don't snap back
                    next = snap.map((s) =>
                        pointerEventToUserCoords(
                            e,
                            dragState.pointerAtDown.current!,
                            s,
                            board,
                        ),
                    );
                } else {
                    // keyboard: the edge moved from where the worker put it
                    const dx = edge.point1.X() - positions[firstVertex][0];
                    const dy = edge.point1.Y() - positions[firstVertex][1];
                    next = positions.map(([x, y]) => [x + dx, y + dy]);
                }
                pointCoords.current = { ...next };
                return {
                    pointCoords: pointCoords.current,
                    transient: true,
                    skippable: true,
                };
            },
            buildCommitMoveArgs: () =>
                pointCoords.current
                    ? { pointCoords: pointCoords.current }
                    : null,
            onDragApplied: () => {
                if (dragCoordination.draggedTag.current === -1) {
                    placeEdges();
                }
            },
        });
    }

    function attachVertexDragHandlers(vertex: JXGPoint, i: number) {
        attachLineFamilyDragHandlers({
            sourceNavigation,
            jxg: vertex,
            tag: i,
            dragState,
            coordination: dragCoordination,
            componentIdx,
            callAction,
            fixedRef: fixed,
            shouldDispatchFocusOnDown: () => !verticesFixed.current,
            actions: moveActions,
            // a click, not the end of a drag, picks the vertex
            onUpExtra: () => {
                if (!dragState.pointerMovedSinceDown.current) {
                    vertexPicked(i);
                }
            },
            snapshot: () => null,
            buildTransientMoveArgs: () => {
                pointCoords.current = { [i]: [vertex.X(), vertex.Y()] };
                return {
                    pointCoords: pointCoords.current,
                    transient: true,
                    skippable: true,
                    sourceDetails: { vertex: i },
                };
            },
            buildCommitMoveArgs: (_, variant) => {
                if (!pointCoords.current) {
                    return null;
                }
                return variant === "up"
                    ? {
                          pointCoords: pointCoords.current,
                          sourceDetails: { vertex: i },
                      }
                    : {
                          pointCoords: pointCoords.current,
                          sourceInformation: { vertex: i },
                      };
            },
            onDragApplied: () => {
                if (dragCoordination.draggedTag.current !== i || !board) {
                    return;
                }
                vertex.coords.setCoordinates(JXG.COORDS_BY_USER, [
                    ...lastPositionsFromCore.current[i],
                ]);
                board.updateInfobox(vertex);
            },
        });
    }

    if (board) {
        if (
            verticesJXG.current &&
            (builtFor.current !== structure || !verticesValid)
        ) {
            deleteGraphJXG();
        }
        if (!verticesJXG.current) {
            createGraphJXG();
        } else {
            const visible = !SVs.hidden;
            const vertexAttrs = vertexAttributes();
            for (const [i, vertex] of verticesJXG.current.entries()) {
                vertex.coords.setCoordinates(JXG.COORDS_BY_USER, [
                    ...SVs.numericalVertices[i],
                ]);
                syncVisPropValues(vertex, {
                    fixed: vertexAttrs.fixed,
                    highlight: vertexAttrs.highlight,
                    fillcolor: vertexAttrs.fillColor,
                    highlightfillcolor: vertexAttrs.fillColor,
                    fillopacity: vertexAttrs.fillOpacity,
                    size: vertexAttrs.size,
                    face: vertexAttrs.face,
                    showinfobox: vertexAttrs.showInfoBox,
                    visible,
                });
                vertex.visPropCalc.visible = visible;
                syncLayer(vertex, SVs.layer, VERTEX_LAYER_OFFSET);
                vertex.needsUpdate = true;
                vertex.update();
            }

            placeEdges();
            for (const edge of edgesJXG.current) {
                syncLineStrokeStyle(edge, {
                    lineColor,
                    lineWidth: SVs.selectedStyle.lineWidth,
                    lineOpacity: SVs.selectedStyle.lineOpacity,
                    dash: styleToDash(SVs.selectedStyle.lineStyle),
                });
                syncVisPropValues(edge, {
                    fixed: fixed.current,
                    highlight: !fixLocation.current,
                    visible,
                });
                edge.visPropCalc.visible = visible;
                syncLayer(edge, SVs.layer, LINE_LAYER_OFFSET);
                edge.isDraggable = !fixLocation.current;
                edge.needsUpdate = true;
                edge.update();
            }

            const sourceInfo = sourceOfUpdate.sourceInformation?.[componentIdx];
            const vertexUpdated =
                typeof sourceInfo === "object" && sourceInfo
                    ? (sourceInfo as any).vertex
                    : undefined;
            if (Number.isFinite(vertexUpdated)) {
                board.updateInfobox(verticesJXG.current[vertexUpdated]);
            }

            board.updateRenderer();
        }
    }

    if (SVs.hidden) {
        return null;
    }

    return <span id={id} />;
});
