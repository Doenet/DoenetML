import type * as JSG from "jsxgraph";
import me from "math-expressions";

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
    /** What an axis's tick labels count in (`xTickScaleFactor`, `pi`):
     * a math tree, or null with none. */
    xTickScaleFactor?: unknown;
    yTickScaleFactor?: unknown;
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
        xTickScaleFactor: props.xTickScaleFactor ?? null,
        yTickScaleFactor: props.yTickScaleFactor ?? null,
    };
}

/** An axis's tick scale, as `DoenetViewer`'s `createXAxis` reads it: the
 * factor's value and how it is written (`pi` labels ticks 1π, 2π…), or
 * null unless it is a positive constant. */
export function tickScale(
    tree: unknown,
): { scale: number; scaleSymbol: string } | null {
    if (tree == null) return null;
    try {
        const factor = me.fromAst(tree as Parameters<typeof me.fromAst>[0]);
        const scale = factor.evaluate_to_constant();
        // A non-real constant is a math.js `Complex`, and no value NaN.
        if (typeof scale === "number" && scale > 0) {
            return { scale, scaleSymbol: factor.toString() };
        }
    } catch {
        // Not a math tree: no scale.
    }
    return null;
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
            ticksDistance: 2,
            digits: 4,
            ...tickScale(
                axis === "x"
                    ? display.xTickScaleFactor
                    : display.yTickScaleFactor,
            ),
            strokeColor: "var(--canvasText)",
            strokeOpacity: 0.5,
            strokeWidth: 1,
            label: {
                offset: axis === "x" ? [-5, -15] : [12, -2],
                layer: 2,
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
    /** What the minor ticks were last set for (`syncMinorTicks`). */
    minorTicksSignature?: unknown[];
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
            // JSXGraph leaves the two hidden points it made the axis with.
            const { point1, point2 } = drawn[axis]!;
            board.removeObject(drawn[axis]!);
            board.removeObject(point1);
            board.removeObject(point2);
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

/**
 * How close a mantissa has to be to a round number to count as that number:
 * JSXGraph builds tick intervals as a power of ten times 1, 2 or 5, so only
 * floating-point noise is absorbed.
 */
const MANTISSA_TOLERANCE = 1e-12;

/** Whether the mantissa of `value` (the `m` of `m * 10**k`, `1 <= m < 10`),
 * divided by `scale`, is one of `targets`. Zero, negative and non-finite
 * values match nothing. */
function scaledMantissaIsOneOf(
    value: number,
    scale: number,
    targets: number[],
): boolean {
    if (!(value > 0) || !Number.isFinite(value)) return false;
    const mantissa = value / (10 ** Math.floor(Math.log10(value)) * scale);
    return targets.some(
        (target) => Math.abs(mantissa - target) < MANTISSA_TOLERANCE,
    );
}

/** How many minor ticks a major interval wants, so they land on readable
 * numbers: a 2·10^k interval in quarters, any other in fifths. */
function preferredMinorTicks(tickInterval: number, scale: number): number {
    return scaledMantissaIsOneOf(tickInterval, scale, [2]) ? 3 : 4;
}

/** Whether minor ticks `step` apart land on readable numbers. */
function isReadableMinorStep(step: number, scale: number): boolean {
    return scaledMantissaIsOneOf(step, scale, [1, 2, 2.5, 5]);
}

/**
 * Give `axis` the number of minor ticks DoenetViewer's `setMinorTicks`
 * gives it: of 4 and 3, the count that agrees with the major interval it
 * makes JSXGraph choose, else the one whose minor ticks read well, on the
 * coarser interval. It depends only on the board's geometry, so a repeated
 * call leaves the ticks where they are.
 */
export function setMinorTicks(axis: JSG.Axis): void {
    const ticks = (axis as any).defaultTicks;
    if (!ticks) return;
    const scale = ticks.visProp.scale;
    const candidates = [4, 3].map((minorTicks) => {
        ticks.visProp.minorticks = minorTicks;
        return {
            minorTicks,
            tickInterval: ticks.getDistanceMajorTicks() as number,
        };
    });
    let chosen = candidates.find(
        (c) => preferredMinorTicks(c.tickInterval, scale) === c.minorTicks,
    );
    if (!chosen) {
        const readable = candidates.filter((c) =>
            isReadableMinorStep(c.tickInterval / (c.minorTicks + 1), scale),
        );
        const pool = readable.length > 0 ? readable : candidates;
        chosen = pool.reduce((best, c) =>
            c.tickInterval > best.tickInterval ? c : best,
        );
    }
    ticks.visProp.minorticks = chosen.minorTicks;
    ticks.fullUpdate();
}

/**
 * Keep both axes' minor ticks matched to the board's scale: set again only
 * when an axis is made anew, or the board's size or region changes.
 */
export function syncMinorTicks(board: JSG.Board, drawn: DrawnAxes): void {
    const signature = [
        drawn.x,
        drawn.y,
        board.canvasWidth,
        board.canvasHeight,
        ...board.getBoundingBox(),
    ];
    const previous = drawn.minorTicksSignature;
    if (
        previous &&
        previous.length === signature.length &&
        previous.every((v, i) => Object.is(v, signature[i]))
    ) {
        return;
    }
    drawn.minorTicksSignature = signature;
    if (drawn.x) setMinorTicks(drawn.x);
    if (drawn.y) setMinorTicks(drawn.y);
}
