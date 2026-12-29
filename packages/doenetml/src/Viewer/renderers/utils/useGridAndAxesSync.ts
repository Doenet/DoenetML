import { useEffect, useRef, type RefObject } from "react";
import JXG from "jsxgraph";
import {
    applyAxisTickHeights,
    createXAxis,
    createYAxis,
    type AxisJXG,
} from "./jsxgraph";
import type { JXGBoard } from "../jsxgraph-distrib/types";
import type { GraphSVs } from "../graph";

interface UseGridAndAxesSyncParams {
    enabled: boolean;
    board: JXGBoard | null;
    SVs: GraphSVs;
    xaxisRef: RefObject<AxisJXG | null | undefined>;
    yaxisRef: RefObject<AxisJXG | null | undefined>;
    previousXaxisWithLabelRef: RefObject<boolean>;
    previousYaxisWithLabelRef: RefObject<boolean>;
}

export default function useGridAndAxesSync({
    enabled,
    board,
    SVs,
    xaxisRef,
    yaxisRef,
    previousXaxisWithLabelRef,
    previousYaxisWithLabelRef,
}: UseGridAndAxesSyncParams) {
    const previousXAxisPortionRef = useRef(SVs.xAxisPortion);
    const previousYAxisPortionRef = useRef(SVs.yAxisPortion);

    useEffect(() => {
        if (!enabled || !board) {
            return;
        }

        // Keep JSXGraph grid state aligned with current SVs.
        if (Array.isArray(SVs.grid)) {
            const gridParamsChanged =
                JXG.Options.grid.gridX !== SVs.grid[0] ||
                JXG.Options.grid.gridY !== SVs.grid[1];
            if (gridParamsChanged) {
                JXG.Options.grid.gridX = SVs.grid[0];
                JXG.Options.grid.gridY = SVs.grid[1];
                if (board.grids.length > 0) {
                    board.removeObject(board.grids[0]);
                    board.grids = [];
                }
            }
            if (board.grids.length === 0) {
                board.create("grid", [], {
                    gridX: SVs.grid[0],
                    gridY: SVs.grid[1],
                });
            }
        } else if (board.grids.length > 0) {
            board.removeObject(board.grids[0]);
            board.grids = [];
        }

        // Keep axis tick heights synchronized with current grid mode and tick-visibility SVs.
        applyAxisTickHeights({
            grid: SVs.grid,
            xaxisRef,
            yaxisRef,
            displayXAxisTicks: SVs.displayXAxisTicks,
            displayYAxisTicks: SVs.displayYAxisTicks,
        });

        const displayXAxisChanged = SVs.displayXAxis
            ? !Boolean(xaxisRef.current)
            : Boolean(xaxisRef.current);
        const displayYAxisChanged = SVs.displayYAxis
            ? !Boolean(yaxisRef.current)
            : Boolean(yaxisRef.current);

        if (displayYAxisChanged && !displayXAxisChanged && SVs.displayXAxis) {
            board.removeObject(xaxisRef.current);
            xaxisRef.current = null;
        }

        if (displayXAxisChanged && !displayYAxisChanged && SVs.displayYAxis) {
            board.removeObject(yaxisRef.current);
            yaxisRef.current = null;
        }

        // Which half is drawn is part of how an axis is made, so an axis whose
        // portion changed is removed here and made again below. This comes
        // after whether each axis is shown is compared with what is drawn, so
        // it doesn't count as a change of that.
        if (
            SVs.xAxisPortion !== previousXAxisPortionRef.current &&
            xaxisRef.current
        ) {
            board.removeObject(xaxisRef.current);
            xaxisRef.current = null;
        }
        if (
            SVs.yAxisPortion !== previousYAxisPortionRef.current &&
            yaxisRef.current
        ) {
            board.removeObject(yaxisRef.current);
            yaxisRef.current = null;
        }
        previousXAxisPortionRef.current = SVs.xAxisPortion;
        previousYAxisPortionRef.current = SVs.yAxisPortion;

        // Reconcile x-axis existence and label/tick presentation.
        if (SVs.displayXAxis) {
            if (xaxisRef.current) {
                const xaxisWithLabel = Boolean(SVs.xLabel);

                if (xaxisWithLabel !== previousXaxisWithLabelRef.current) {
                    xaxisRef.current.setAttribute({
                        withlabel: xaxisWithLabel,
                    });
                    previousXaxisWithLabelRef.current = xaxisWithLabel;
                }
                xaxisRef.current.name = SVs.xLabel;
                xaxisRef.current.defaultTicks.setAttribute({
                    drawLabels: SVs.displayXAxisTickLabels,
                });
                // Invariant: JSXgraph keeps `hasLabel` and `label` in lockstep,
                // so the second clause only narrows the type — it never gates
                // out a state that should be reachable.
                if (xaxisRef.current.hasLabel && xaxisRef.current.label) {
                    let position = "rt";
                    let offset = [5, 10];
                    let anchorx = "right";
                    if (SVs.xLabelPosition === "left") {
                        position = "lft";
                        anchorx = "left";
                        offset = [-5, 10];
                    }
                    xaxisRef.current.label.visProp.position = position;
                    xaxisRef.current.label.visProp.anchorx = anchorx;
                    xaxisRef.current.label.visProp.offset = offset;
                    xaxisRef.current.label.needsUpdate = true;
                    xaxisRef.current.label.fullUpdate();
                }
            } else {
                createXAxis({
                    theBoard: board,
                    SVs,
                    xaxisRef,
                    previousXaxisWithLabelRef,
                });
            }
        } else if (xaxisRef.current) {
            board.removeObject(xaxisRef.current);
            xaxisRef.current = null;
        }

        // Reconcile y-axis existence and label/tick presentation.
        if (SVs.displayYAxis) {
            if (yaxisRef.current) {
                const yaxisWithLabel = Boolean(SVs.yLabel);

                if (yaxisWithLabel !== previousYaxisWithLabelRef.current) {
                    yaxisRef.current.setAttribute({
                        withlabel: yaxisWithLabel,
                    });
                    previousYaxisWithLabelRef.current = yaxisWithLabel;
                }
                yaxisRef.current.name = SVs.yLabel;
                yaxisRef.current.defaultTicks.setAttribute({
                    drawLabels: SVs.displayYAxisTickLabels,
                });
                // Invariant: see x-axis above — `hasLabel` ⇒ `label` defined.
                if (yaxisRef.current.hasLabel && yaxisRef.current.label) {
                    // See `createYAxis` for why a negative-only axis differs.
                    const isNegativeOnly = SVs.yAxisPortion === "negativeOnly";
                    const isBottom = SVs.yLabelPosition === "bottom";
                    const position = isBottom === isNegativeOnly ? "rt" : "lft";
                    const offset = isBottom ? [-10, 5] : [-10, -5];
                    let anchorx = "right";
                    if (SVs.yLabelAlignment === "right") {
                        anchorx = "left";
                        offset[0] = 10;
                    }
                    yaxisRef.current.label.visProp.position = position;
                    yaxisRef.current.label.visProp.offset = offset;
                    yaxisRef.current.label.visProp.anchorx = anchorx;
                    yaxisRef.current.label.needsUpdate = true;
                    yaxisRef.current.label.fullUpdate();
                }
            } else {
                createYAxis({
                    theBoard: board,
                    SVs,
                    yaxisRef,
                    previousYaxisWithLabelRef,
                });
            }
        } else if (yaxisRef.current) {
            board.removeObject(yaxisRef.current);
            yaxisRef.current = null;
        }
    });
}
