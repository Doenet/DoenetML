import React, { useContext, useRef } from "react";
import JXG from "jsxgraph";
import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { BoardContext, POINT_LAYER_OFFSET } from "./graph";
import { DynamicMath } from "./utils/DynamicMath";
import { textRendererStyle } from "@doenet/utils";
import { characterizeOffGraphPoint } from "./utils/offGraphIndicators";
import {
    LabelPosition,
    adjustPointLabelPosition,
    calculatePointLabelAnchor,
    getEffectiveBoundingBox,
    normalizePointSize,
    normalizePointStyle,
} from "./utils/graph";
import { DocContext } from "../DocViewer";
import { useSourceNavigation } from "./utils/useSourceNavigation";
import { JXGBoard, JXGPoint } from "./jsxgraph-distrib/types";
import { ChoiceInputInlineContext } from "./choiceInput";
import { DraggableGraphicalSVs } from "./utils/graphicalSVs";
import { usePointerDragState } from "./utils/pointerDragState";
import { useBoardPointerTracking } from "./utils/useBoardPointerTracking";
import { useRerenderOnBoundingBoxChange } from "./utils/useRerenderOnBoundingBoxChange";
import { pointerEventToUserCoords } from "./utils/pointerToBoardCoords";
import { resolveMarkerColor, resolveLabelTextColor } from "./utils/styleColors";
import {
    removeJXGEventHandlers,
    syncLabelMaskCssStyle,
    syncLabelStrokeColor,
    syncLayer,
    syncWithLabelToggle,
} from "./utils/jsxgraph";
import {
    attachLabelHoverHighlight,
    computeLabelMaskCssStyle,
} from "./utils/labelMaskStyle";
import {
    DragCoordinationState,
    attachLineFamilyDragHandlers,
} from "./utils/lineFamilyDragHandlers";

interface PointSVs extends DraggableGraphicalSVs {
    numericalXs: [number, number];
    open: boolean;
    switchable: boolean;
    hideOffGraphIndicator: boolean;
    showCoordsWhenDragging: boolean;
    latex: string;
    /** Whether a reader can drag it, computed by the core from
     * `draggable`, `fixLocation` and `fixed`. */
    movable: boolean;
    /** Whether it takes a click, a focus or a switch (it isn't `fixed`),
     * computed by the core. */
    interactive: boolean;
}

export default React.memo(function Point(props: UseDoenetRendererProps) {
    let { componentIdx, id, SVs, actions, sourceOfUpdate, callAction } =
        useDoenetRenderer<PointSVs>(props);

    // @ts-ignore
    Point.ignoreActionsWithoutCore = () => true;

    const board = useContext(BoardContext);
    const choiceInputInlineContext = useContext(ChoiceInputInlineContext);

    let pointJXG = useRef<JXGPoint | null>(null);
    let shadowPointJXG = useRef<JXGPoint | null>(null);

    const dragState = usePointerDragState();
    let previousWithLabel = useRef<boolean | null>(null);
    let previousLabelPosition = useRef<LabelPosition | null>(null);
    let previousUseOpenSymbol = useRef<boolean | null>(null);
    let calculatedX = useRef<number | null>(null);
    let calculatedY = useRef<number | null>(null);

    const dragCoordination: DragCoordinationState<number> = {
        draggedTag: useRef<number | null>(null),
        downOnTag: useRef<number | null>(null),
    };

    let lastPositionFromCore = useRef<[number, number] | null>(null);

    // for each coordinate, will be -1 or 1 if moved off graph in that direction
    let offGraphIndicator = useRef<[number, number]>([0, 0]);

    // for each coordinate, will be -1 or 1 if near edge of graph (or off graph) in that direction
    let nearEdgeOfGraph = useRef<[number, number]>([0, 0]);

    let fixed = useRef(false);
    let fixLocation = useRef(false);
    let switchable = useRef(false);

    // The core computes what can be done with the point (`movable`,
    // `interactive`), so the renderer doesn't combine `draggable`,
    // `fixLocation` and `fixed` itself.
    fixed.current = !SVs.interactive;
    fixLocation.current = !SVs.movable;
    switchable.current = SVs.switchable && SVs.interactive;

    const { darkMode = undefined } = useContext(DocContext);
    const sourceNavigation = useSourceNavigation(id);

    // Components with their own semantic open/closed state (Endpoint.open,
    // EquilibriumPoint.open) take precedence: when SVs.open is defined, it's
    // the authoritative source. We only consult selectedStyle.markerFilled
    // on plain <point> (SVs.open === undefined) so an inherited
    // styleDefinition value can't visually contradict an Endpoint's `open`
    // or an EquilibriumPoint's `stable` — even though those subclasses still
    // resolve selectedStyle.markerFilled via styleDefinition inheritance,
    // the renderer just ignores it. Those same subclasses also drop the
    // per-component `markerFilled` attribute from their schema so authors
    // can't write a confusing-but-inert override on the element itself.
    // Cross and plus have no interior to fill, so they're always treated as
    // open to stay visible.
    const useOpenSymbol =
        SVs.open ||
        (SVs.open === undefined && SVs.selectedStyle.markerFilled === false) ||
        ["cross", "plus"].includes(SVs.selectedStyle.markerStyle);

    const fillOpacity = useOpenSymbol ? 1 : SVs.selectedStyle.markerOpacity;

    useBoardPointerTracking(board, dragState);

    // Where the point is drawn depends on the graph's bounding box: off the
    // graph it becomes an indicator pinned to the edge, and near an edge its
    // label flips inward. Re-render whenever a new bounding box changes that:
    // when the graph's limits change, the graph applies them only after this
    // has rendered for the same update.
    useRerenderOnBoundingBoxChange(board, () => {
        if (!board) {
            return false;
        }
        const placement = placePointOnBoard(
            SVs.numericalXs,
            board,
            SVs.hideOffGraphIndicator,
        );
        return (
            placement.coords.some(
                (v, i) => !Object.is(v, lastPositionFromCore.current?.[i]),
            ) ||
            placement.offGraphIndicator.some(
                (v, i) => v !== offGraphIndicator.current[i],
            ) ||
            placement.nearEdgeOfGraph.some(
                (v, i) => v !== nearEdgeOfGraph.current[i],
            )
        );
    });

    React.useEffect(() => {
        //On unmount
        return () => {
            if (pointJXG.current !== null && shadowPointJXG.current !== null) {
                removeJXGEventHandlers(shadowPointJXG.current);
                board!.removeObject(pointJXG.current);
                board!.removeObject(shadowPointJXG.current);
                pointJXG.current = null;
                shadowPointJXG.current = null;
            }
        };
    }, []);

    function createPointJXG() {
        if (board === null) {
            return null;
        }

        const markerColor = resolveMarkerColor(SVs.selectedStyle, darkMode);
        let fillColor = useOpenSymbol ? "var(--canvas)" : markerColor;
        let strokeColor = useOpenSymbol ? markerColor : "none";

        let withlabel = SVs.labelForGraph !== "";

        let jsxPointAttributes: Record<string, any> = {
            name: SVs.labelForGraph,
            visible: !SVs.hidden,
            withlabel,
            fixed: true,
            layer: 10 * SVs.layer + POINT_LAYER_OFFSET,
            fillColor: fillColor,
            strokeColor,
            strokeOpacity: SVs.selectedStyle.markerOpacity,
            fillOpacity,
            highlightFillColor: "var(--mainGray)",
            highlightStrokeColor: "var(--lightBlue)",
            size: normalizePointSize(
                SVs.selectedStyle.markerSize,
                SVs.selectedStyle.markerStyle,
            ),
            face: normalizePointStyle(
                SVs.selectedStyle.markerStyle,
                offGraphIndicator.current,
            ),
            highlight: !fixLocation.current,
        };

        if (withlabel) {
            let labelPosition = adjustPointLabelPosition(
                SVs.labelPosition,
                nearEdgeOfGraph.current,
            );
            previousLabelPosition.current = labelPosition;

            let { offset, anchorx, anchory } =
                calculatePointLabelAnchor(labelPosition);
            jsxPointAttributes.label = {
                offset,
                anchorx,
                anchory,
                highlight: false,
                ...computeLabelMaskCssStyle({
                    layer: SVs.layer,
                    masked: SVs.maskLabel,
                }),
                highlightStrokeOpacity: 1,
            };

            if (SVs.labelHasLatex) {
                jsxPointAttributes.label.useMathJax = true;
            }

            if (SVs.applyStyleToLabel) {
                jsxPointAttributes.label.strokeColor = markerColor;
            } else {
                jsxPointAttributes.label.strokeColor = resolveLabelTextColor(
                    SVs.labelTextStyle,
                    darkMode,
                );
            }
        } else {
            jsxPointAttributes.label = {
                highlight: false,
                ...computeLabelMaskCssStyle({
                    layer: SVs.layer,
                    masked: SVs.maskLabel,
                }),
                highlightStrokeOpacity: 1,
            };
            if (SVs.labelHasLatex) {
                jsxPointAttributes.label.useMathJax = true;
            }
        }

        if (fixLocation.current) {
            jsxPointAttributes.showInfoBox = false;
        } else {
            jsxPointAttributes.showInfoBox = SVs.showCoordsWhenDragging;
        }

        let coords = [
            lastPositionFromCore.current?.[0] ?? 0,
            lastPositionFromCore.current?.[1] ?? 0,
        ];

        if (!Number.isFinite(coords[0])) {
            coords[0] = 0;
            jsxPointAttributes["visible"] = false;
        }
        if (!Number.isFinite(coords[1])) {
            coords[1] = 0;
            jsxPointAttributes["visible"] = false;
        }

        let shadowPointAttributes = { ...jsxPointAttributes };
        shadowPointAttributes.fixed = fixed.current;
        shadowPointAttributes.showInfoBox = false;
        shadowPointAttributes.withlabel = false;
        shadowPointAttributes.fillOpacity = 0;
        shadowPointAttributes.strokeOpacity = 0;
        shadowPointAttributes.highlightFillOpacity = 0;
        shadowPointAttributes.highlightStrokeOpacity = 0;

        let newShadowPointJXG: JXGPoint = board.create(
            "point",
            coords,
            shadowPointAttributes,
        );
        newShadowPointJXG.isDraggable = !fixLocation.current;

        let newPointJXG: JXGPoint = board.create(
            "point",
            coords,
            jsxPointAttributes,
        );

        attachLabelHoverHighlight({
            hoverTargetJXG: newShadowPointJXG,
            getLabelJXG: () => pointJXG.current?.label,
            ...computeLabelMaskCssStyle({
                layer: SVs.layer,
                masked: SVs.maskLabel,
            }),
            board,
        });

        attachLineFamilyDragHandlers({
            sourceNavigation,
            jxg: newShadowPointJXG,
            tag: 0,
            dragState,
            coordination: dragCoordination,
            componentIdx,
            callAction,
            fixedRef: fixed,
            actions: {
                move: actions.movePoint,
                focus: actions.pointFocused,
                click: actions.pointClicked,
                clickPrelude: actions.switchPoint,
            },
            clickPreludeGate: switchable,
            snapshot: () =>
                [
                    ...(newShadowPointJXG.coords.scrCoords as [
                        number,
                        number,
                        number,
                    ]),
                ] as [number, number, number],
            dispatchTransientBelowThreshold: true,
            buildTransientMoveArgs: (e, snap) => {
                let viaPointer = e.type === "pointermove";

                let [xMin, yMax, xMax, yMin] = board.getBoundingBox();

                let xminAdjusted = xMin;
                let xmaxAdjusted = xMax;
                let yminAdjusted = yMin;
                let ymaxAdjusted = yMax;

                if (xMax < xMin) {
                    [xmaxAdjusted, xminAdjusted] = [xminAdjusted, xmaxAdjusted];
                }
                if (yMax < yMin) {
                    [ymaxAdjusted, yminAdjusted] = [yminAdjusted, ymaxAdjusted];
                }

                let xscale = xmaxAdjusted - xminAdjusted;
                let yscale = ymaxAdjusted - yminAdjusted;

                xmaxAdjusted -= xscale * 0.01;
                xminAdjusted += xscale * 0.01;
                ymaxAdjusted -= yscale * 0.01;
                yminAdjusted += yscale * 0.01;

                if (viaPointer && snap && dragState.pointerAtDown.current) {
                    // Compute from pointer delta rather than .X()/.Y() directly:
                    // .X()/.Y() are affected by setCoordinates calls in update(),
                    // so attractor/constraint dependencies can shift them on
                    // drag and produce a different location on up than during
                    // drag (which uses the mouse location).
                    [calculatedX.current, calculatedY.current] =
                        pointerEventToUserCoords(
                            e,
                            dragState.pointerAtDown.current,
                            snap,
                            board,
                        );
                } else {
                    calculatedX.current = newShadowPointJXG.X();
                    calculatedY.current = newShadowPointJXG.Y();
                }

                calculatedX.current = Math.min(
                    xmaxAdjusted,
                    Math.max(xminAdjusted, calculatedX.current || 0),
                );
                calculatedY.current = Math.min(
                    ymaxAdjusted,
                    Math.max(yminAdjusted, calculatedY.current || 0),
                );

                let shadowX = Math.min(
                    xmaxAdjusted,
                    Math.max(xminAdjusted, newShadowPointJXG.X()),
                );
                let shadowY = Math.min(
                    ymaxAdjusted,
                    Math.max(yminAdjusted, newShadowPointJXG.Y()),
                );
                newShadowPointJXG.coords.setCoordinates(JXG.COORDS_BY_USER, [
                    shadowX,
                    shadowY,
                ]);

                return {
                    x: calculatedX.current,
                    y: calculatedY.current,
                    transient: true,
                    skippable: true,
                };
            },
            buildCommitMoveArgs: () => ({
                x: calculatedX.current,
                y: calculatedY.current,
            }),
            onDragApplied: () => {
                newPointJXG.coords.setCoordinates(
                    JXG.COORDS_BY_USER,
                    lastPositionFromCore.current,
                );
                board.updateInfobox(newPointJXG);
            },
            onDownExtra: () => {
                if (
                    shadowPointJXG.current != null &&
                    pointJXG.current != null
                ) {
                    shadowPointJXG.current.visProp.highlightfillopacity =
                        pointJXG.current.visProp.fillopacity;
                    shadowPointJXG.current.visProp.highlightstrokeopacity =
                        pointJXG.current.visProp.strokeopacity;
                }
                // The label's hover mask style (border + raised z-index) is
                // driven centrally by `attachLabelHoverHighlight` on the shadow
                // point's over/out events, so nothing to do here.
            },
            onUpExtra: () => {
                if (
                    shadowPointJXG.current != null &&
                    pointJXG.current != null
                ) {
                    shadowPointJXG.current.visProp.highlightfillopacity = 0;
                    shadowPointJXG.current.visProp.highlightstrokeopacity = 0;
                }
            },
            onHitExtra: () => {
                board.updateInfobox(pointJXG.current!);
            },
        });

        pointJXG.current = newPointJXG;
        shadowPointJXG.current = newShadowPointJXG;
        previousWithLabel.current = withlabel;
        previousUseOpenSymbol.current = useOpenSymbol;
    }

    if (board) {
        const placement = placePointOnBoard(
            SVs.numericalXs,
            board,
            SVs.hideOffGraphIndicator,
        );
        lastPositionFromCore.current = placement.coords;
        offGraphIndicator.current = placement.offGraphIndicator;
        nearEdgeOfGraph.current = placement.nearEdgeOfGraph;

        if (pointJXG.current === null) {
            createPointJXG();
        } else {
            //if values update
            const markerColor = resolveMarkerColor(SVs.selectedStyle, darkMode);
            let fillColor = useOpenSymbol ? "var(--canvas)" : markerColor;
            let strokeColor = useOpenSymbol ? markerColor : "none";

            if (pointJXG.current.visProp.fillcolor !== fillColor) {
                pointJXG.current.visProp.fillcolor = fillColor;
            }

            //Note label update in jsxGraph maybe slow (so check previous value)

            // Note: for now, putting ?. after numericalXs
            // because found a case involving an intersections
            // where a line was turned into a point
            // and the point renderer was called with the SVs of a line
            // TODO: is this a problem for which we should find a general fix?

            //if coordinates update
            let x = lastPositionFromCore.current?.[0];
            let y = lastPositionFromCore.current?.[1];

            pointJXG.current.coords.setCoordinates(JXG.COORDS_BY_USER, [x, y]);
            if (dragCoordination.draggedTag.current === null) {
                shadowPointJXG.current?.coords.setCoordinates(
                    JXG.COORDS_BY_USER,
                    [x, y],
                );
            }

            let visible = !SVs.hidden;
            if (!shadowPointJXG.current) {
                return;
            }

            if (Number.isFinite(x) && Number.isFinite(y)) {
                let actuallyChangedVisibility =
                    pointJXG.current.visProp["visible"] !== visible;
                pointJXG.current.visProp["visible"] = visible;
                pointJXG.current.visPropCalc["visible"] = visible;
                shadowPointJXG.current.visProp["visible"] = visible;
                shadowPointJXG.current.visPropCalc["visible"] = visible;

                if (actuallyChangedVisibility) {
                    // this function is incredibly slow, so don't run it if not necessary
                    // TODO: figure out how to make label disappear right away so don't need to run this function
                    pointJXG.current.setAttribute({ visible: visible });
                    shadowPointJXG.current.setAttribute({ visible: visible });
                }
            } else {
                pointJXG.current.visProp["visible"] = false;
                pointJXG.current.visPropCalc["visible"] = false;
                shadowPointJXG.current.visProp["visible"] = false;
                shadowPointJXG.current.visPropCalc["visible"] = false;
                // pointJXG.current.setAttribute({visible: false})
            }

            // shadowPoint layer must follow pointJXG when it changes.
            if (syncLayer(pointJXG.current, SVs.layer, POINT_LAYER_OFFSET)) {
                shadowPointJXG.current?.setAttribute({
                    layer: 10 * SVs.layer + POINT_LAYER_OFFSET,
                });
            }

            pointJXG.current.visProp.highlight = !fixLocation.current;
            shadowPointJXG.current.visProp.highlight = !fixLocation.current;
            shadowPointJXG.current.visProp.fixed = fixed.current;
            shadowPointJXG.current.isDraggable = !fixLocation.current;

            if (pointJXG.current.visProp.strokecolor !== strokeColor) {
                pointJXG.current.visProp.strokecolor = strokeColor;
                shadowPointJXG.current.visProp.strokecolor = strokeColor;
                pointJXG.current.visProp.fillColor = fillColor;
                shadowPointJXG.current.visProp.fillColor = fillColor;
            }
            if (
                pointJXG.current.visProp.strokeopacity !==
                SVs.selectedStyle.markerOpacity
            ) {
                pointJXG.current.visProp.strokeopacity =
                    SVs.selectedStyle.markerOpacity;
                // An open symbol has an opaque interior regardless of
                // markerOpacity, so its fill stays fully opaque.
                pointJXG.current.visProp.fillopacity = fillOpacity;
            } else if (useOpenSymbol !== previousUseOpenSymbol.current) {
                // markerOpacity didn't change, but the open/closed state did
                // (e.g. a switchable endpoint toggled). Update the fill
                // opacity to match the new state.
                pointJXG.current.visProp.fillopacity = fillOpacity;
            }
            previousUseOpenSymbol.current = useOpenSymbol;

            let newFace = normalizePointStyle(
                SVs.selectedStyle.markerStyle,
                offGraphIndicator.current,
            );
            if (pointJXG.current.visProp.face !== newFace) {
                pointJXG.current.setAttribute({ face: newFace });
                shadowPointJXG.current.setAttribute({ face: newFace });
            }
            let newSize = normalizePointSize(
                SVs.selectedStyle.markerSize,
                SVs.selectedStyle.markerStyle,
            );
            if (pointJXG.current.visProp.size !== newSize) {
                pointJXG.current.setAttribute({ size: newSize });
                shadowPointJXG.current.setAttribute({ size: newSize });
            }

            if (
                fixLocation.current ||
                offGraphIndicator.current[0] ||
                offGraphIndicator.current[1]
            ) {
                pointJXG.current.visProp.showinfobox = false;
                board.displayInfobox(false);
            } else {
                pointJXG.current.visProp.showinfobox =
                    SVs.showCoordsWhenDragging;
            }

            if (shadowPointJXG.current.highlighted) {
                board.updateInfobox(pointJXG.current);
            }

            pointJXG.current.name = SVs.labelForGraph;

            syncWithLabelToggle(
                pointJXG.current,
                SVs.labelForGraph,
                previousWithLabel,
            );

            if (pointJXG.current.hasLabel && pointJXG.current.label) {
                const label = pointJXG.current.label;
                label.needsUpdate = true;
                syncLabelStrokeColor(
                    label,
                    SVs.applyStyleToLabel,
                    markerColor,
                    resolveLabelTextColor(SVs.labelTextStyle, darkMode),
                );
                // Keep the point's label mask (and its live `highlightcssstyle`,
                // which `attachLabelHoverHighlight` reads on hover) in sync with
                // the current layer, preserving an active hover highlight.
                syncLabelMaskCssStyle(label, SVs.layer, {
                    maskLabel: SVs.maskLabel,
                });

                let labelPosition = adjustPointLabelPosition(
                    SVs.labelPosition,
                    nearEdgeOfGraph.current,
                );

                if (labelPosition !== previousLabelPosition.current) {
                    let { offset, anchorx, anchory } =
                        calculatePointLabelAnchor(labelPosition);
                    label.visProp.anchorx = anchorx;
                    label.visProp.anchory = anchory;
                    label.visProp.offset = offset;
                    previousLabelPosition.current = labelPosition;
                    label.fullUpdate();
                } else {
                    label.update();
                }
            }

            pointJXG.current.needsUpdate = true;
            pointJXG.current.update();
            shadowPointJXG.current.needsUpdate = true;
            shadowPointJXG.current.update();
            board.updateRenderer();
        }

        return null;
    }

    // not in board

    if (SVs.hidden) {
        return null;
    }

    //Render text coordinates when outside of graph

    const mathJaxify = "\\(" + SVs.latex + "\\)";
    const style = !choiceInputInlineContext.inOption
        ? textRendererStyle(
              darkMode ?? "light",
              // In its container's text color, not its own (INHERITANCE-1.5).
              SVs.textStyleWhereDrawn ?? SVs.selectedStyle,
          )
        : undefined;
    return (
        <span style={style} id={id}>
            <DynamicMath latex={mathJaxify} />
        </span>
    );
});

/**
 * Where to draw a point with coordinates `numericalXs` on `board`.
 *
 * Off the graph (unless `hideOffGraphIndicator`), the point is drawn at the
 * edge, and `offGraphIndicator` gives, for each coordinate, the side it went
 * off, else 0. `nearEdgeOfGraph` gives, for each coordinate, the side of the
 * graph the drawn point is near, else 0, which is used to keep its label on
 * the graph. Both give sides as drawn: -1 for left or bottom and 1 for right
 * or top, even when an axis is flipped.
 */
function placePointOnBoard(
    numericalXs: [number, number],
    board: JXGBoard,
    hideOffGraphIndicator: boolean,
) {
    let coords = [...numericalXs] as [number, number];
    let offGraphIndicator: [number, number] = [0, 0];

    if (!hideOffGraphIndicator) {
        let { needIndicator, indicatorCoords, indicatorSides } =
            characterizeOffGraphPoint(coords, board);

        if (needIndicator) {
            coords = indicatorCoords;
            offGraphIndicator = indicatorSides;
        }
    }

    // determine if near edge of graph
    // which will be used to alter label position so that it is visible
    let nearEdgeOfGraph: [number, number] = [0, 0];

    let { flippedX, flippedY, xMin, xMax, yMin, yMax } =
        getEffectiveBoundingBox(board);

    let xscale = xMax - xMin;
    let yscale = yMax - yMin;

    // TODO: use a measure of label width rather than 0.05 for x
    let xminAdjusted = xMin + xscale * 0.05;
    let xmaxAdjusted = xMax - xscale * 0.05;
    let yminAdjusted = yMin + yscale * 0.05;
    let ymaxAdjusted = yMax - yscale * 0.05;

    if (Number.isFinite(coords[0]) && Number.isFinite(coords[1])) {
        if (coords[0] < xminAdjusted) {
            nearEdgeOfGraph[0] = flippedX ? 1 : -1;
        } else if (coords[0] > xmaxAdjusted) {
            nearEdgeOfGraph[0] = flippedX ? -1 : 1;
        }

        if (coords[1] < yminAdjusted) {
            nearEdgeOfGraph[1] = flippedY ? 1 : -1;
        } else if (coords[1] > ymaxAdjusted) {
            nearEdgeOfGraph[1] = flippedY ? -1 : 1;
        }
    }

    return { coords, offGraphIndicator, nearEdgeOfGraph };
}
