import type * as JSG from "jsxgraph";

/**
 * What a graph shows of its axes and grid (#3345), as the graph sends it,
 * by the current core's names. Each is drawn as `DoenetViewer`'s
 * `createXAxis`, `createYAxis` and `applyAxisTickHeights` draw it.
 */
export type GraphDisplay = {
    displayXAxis?: boolean;
    displayYAxis?: boolean;
    displayXAxisTicks?: boolean;
    displayYAxisTicks?: boolean;
    displayXAxisTickLabels?: boolean;
    displayYAxisTickLabels?: boolean;
    /** `none`, `medium` (a line at each major tick), `dense` (at each
     * minor tick too), or the two spacings of a grid of its own. */
    grid?: string | [number, number];
};

/** Its settings with the defaults a graph has when they are not sent:
 * both axes, with ticks and tick labels, and no grid. */
export function displayOf(props: GraphDisplay): Required<GraphDisplay> {
    return {
        displayXAxis: props.displayXAxis ?? true,
        displayYAxis: props.displayYAxis ?? true,
        displayXAxisTicks: props.displayXAxisTicks ?? true,
        displayYAxisTicks: props.displayYAxisTicks ?? true,
        displayXAxisTickLabels: props.displayXAxisTickLabels ?? true,
        displayYAxisTickLabels: props.displayYAxisTickLabels ?? true,
        grid: props.grid ?? "none",
    };
}

/** The heights of an axis's major and minor ticks: a grid line across the
 * board (-1) where the grid draws one, else a tick, or none when its ticks
 * are hidden. */
export function tickHeights(
    grid: GraphDisplay["grid"],
    showTicks: boolean,
): { majorHeight: number; minorHeight: number } {
    const minor = showTicks ? 10 : 0;
    if (grid === "dense") {
        return { majorHeight: -1, minorHeight: -1 };
    }
    if (grid === "medium") {
        return { majorHeight: -1, minorHeight: minor };
    }
    return { majorHeight: showTicks ? 12 : 0, minorHeight: minor };
}

/** The attributes JSXGraph makes an axis with. */
export function axisAttributes(
    axis: "x" | "y",
    display: Required<GraphDisplay>,
): Record<string, unknown> {
    const showTicks =
        axis === "x" ? display.displayXAxisTicks : display.displayYAxisTicks;
    const drawLabels =
        axis === "x"
            ? display.displayXAxisTickLabels
            : display.displayYAxisTickLabels;
    // Without the other axis, zero is labelled on this one.
    const drawZero =
        axis === "x" ? !display.displayYAxis : !display.displayXAxis;
    return {
        highlight: false,
        fixed: true,
        strokeColor: "var(--canvasText)",
        ticks: {
            visible: true,
            ...tickHeights(display.grid, showTicks),
            drawLabels,
            drawZero,
            strokeColor: "var(--canvasText)",
            strokeOpacity: 0.5,
            strokeWidth: 1,
            label: {
                offset: axis === "x" ? [-4, -9] : [12, -2],
                strokeColor: "var(--canvasText)",
                highlightStrokeColor: "var(--canvasText)",
                highlightStrokeOpacity: 1,
            },
        },
    };
}

/** What the graph last drew of its axes and grid. */
export type DrawnAxes = {
    x: JSG.Axis | null;
    y: JSG.Axis | null;
    grid: JSG.GeometryElement | null;
    /** The settings each was drawn with, so each changes only when its
     * settings do. */
    xKey: string | null;
    yKey: string | null;
    gridKey: string | null;
};

export function noAxes(): DrawnAxes {
    return {
        x: null,
        y: null,
        grid: null,
        xKey: null,
        yKey: null,
        gridKey: null,
    };
}

/**
 * Bring a board's axes and grid in step with `display`: an axis made,
 * remade with its new settings, or removed; a grid of two spacings made or
 * removed. Returns whether an axis was made or removed, so the graph can
 * draw its labels on the axis it now has.
 */
export function syncAxes(
    board: JSG.Board,
    drawn: DrawnAxes,
    display: Required<GraphDisplay>,
): boolean {
    let changed = false;
    board.suspendUpdate();
    for (const axis of ["x", "y"] as const) {
        const shown =
            axis === "x" ? display.displayXAxis : display.displayYAxis;
        const attributes = axisAttributes(axis, display);
        const key = shown ? JSON.stringify(attributes) : null;
        const keyName = axis === "x" ? "xKey" : "yKey";
        if (drawn[keyName] === key) continue;
        drawn[keyName] = key;
        if (drawn[axis]) {
            board.removeObject(drawn[axis]!);
            drawn[axis] = null;
        }
        if (key !== null) {
            drawn[axis] = board.create(
                "axis",
                axis === "x"
                    ? [
                          [0, 0],
                          [1, 0],
                      ]
                    : [
                          [0, 0],
                          [0, 1],
                      ],
                attributes,
            ) as JSG.Axis;
        }
        changed = true;
    }
    const spacings = Array.isArray(display.grid) ? display.grid : null;
    const gridKey = spacings ? JSON.stringify(spacings) : null;
    if (drawn.gridKey !== gridKey) {
        drawn.gridKey = gridKey;
        if (drawn.grid) {
            // JSXGraph draws a grid as two curves, its major lines and its
            // minor ones.
            const minor = (drawn.grid as any).minorGrid;
            if (minor) board.removeObject(minor);
            board.removeObject(drawn.grid);
            drawn.grid = null;
        }
        if (spacings) {
            drawn.grid = board.create("grid", [], {
                // A copy: JSXGraph writes into the step it is given, and the
                // store's values are frozen.
                majorStep: [...spacings],
                minorElements: 0,
                strokeColor: "var(--canvasText)",
                strokeOpacity: 0.2,
            }) as JSG.GeometryElement;
        }
    }
    board.unsuspendUpdate();
    return changed;
}
