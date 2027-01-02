/**
 * Geometry for `<slopeField>` and `<vectorField>`, ported from the current
 * viewer's `fieldGeometry.ts`: a whole lattice of marks drawn as one
 * JSXGraph curve, the marks kept apart by `NaN` pen-ups, so the board holds
 * one SVG path however many marks there are. Pure: no JSXGraph, no React.
 */
import me from "math-expressions";
import { createFunctionFromDefinition } from "@doenet/utils";

/** A function definition as the cells bridge sends a field's (ADR 0092):
 * its formula and variables as math-expressions trees, and the output it
 * is. */
export type FieldDefinition = {
    functionType: string;
    formula: unknown;
    variables: unknown[];
    numInputs: number;
    numOutputs: number;
    /** For a function of one input: `["interval", ["tuple", lo, hi],
     * ["tuple", loClosed, hiClosed]]`. */
    domain: unknown[] | null;
    component: number;
};

const VECTOR_OPERATORS = ["vector", "altvector", "tuple"];

/** A function of one input that is no formula: its pieces, or the spline
 * through its points, as the view sends them. */
export type EvaluatedDefinition =
    | {
          functionType: "piecewise";
          fDefinitionsOfChildren: unknown[];
          /** Each piece's ends, and whether it holds them. */
          numericalDomainsOfChildren: [[number, number], [boolean, boolean]][];
      }
    | {
          functionType: "interpolated";
          xs: number[];
          coeffs: number[][];
          domain: unknown[] | null;
      };

/** Definition `def` as `f(x, y)`, `NaN` where it has no value. A function
 * of one input ignores `y`, as a field of `f(x)` means. */
export function fieldFunction(
    def: FieldDefinition | EvaluatedDefinition | undefined,
): (x: number, y: number) => number {
    if (isEvaluated(def)) {
        return evaluatedFunction(def);
    }
    if (!def || def.functionType !== "formula") {
        return () => NaN;
    }
    let formula: any;
    let evaluate: (args: Record<string, number>) => number;
    let names: string[];
    try {
        formula = me.fromAst(def.formula as any);
        const tree = formula.tree;
        if (Array.isArray(tree) && VECTOR_OPERATORS.includes(tree[0])) {
            formula = formula.get_component(def.component);
        } else if (def.component !== 0) {
            return () => NaN;
        }
        evaluate = formula.subscripts_to_strings().f();
        names = def.variables.map((v) =>
            String(me.fromAst(v as any).subscripts_to_strings().tree),
        );
    } catch {
        return () => NaN;
    }
    const inDomain = domainTest(def);
    const call = (args: Record<string, number>) => {
        try {
            const value = Number(evaluate(args));
            // An infinite slope is a value (an upright mark); only a
            // computation with no value (`0/0`) is none.
            return Number.isNaN(value) ? NaN : value;
        } catch {
            return NaN;
        }
    };
    if (def.numInputs <= 1) {
        const name = names[0];
        return (x) => (inDomain(x) ? call({ [name]: x }) : NaN);
    }
    return (x, y) => call({ [names[0]]: x, [names[1]]: y });
}

function isEvaluated(
    def: FieldDefinition | EvaluatedDefinition | undefined,
): def is EvaluatedDefinition {
    return (
        def?.functionType === "piecewise" ||
        def?.functionType === "interpolated"
    );
}

/** A piecewise or an interpolated function (#5467). */
function evaluatedFunction(def: EvaluatedDefinition): (x: number) => number {
    try {
        const f = createFunctionFromDefinition(def);
        return (x) => {
            try {
                return Number(f(x));
            } catch {
                return NaN;
            }
        };
    } catch {
        return () => NaN;
    }
}

/** Whether `x` lies in a one-input definition's domain. */
function domainTest(def: FieldDefinition): (x: number) => boolean {
    const interval = def.domain?.[0] as
        | ["interval", ["tuple", number, number], ["tuple", boolean, boolean]]
        | undefined;
    if (!Array.isArray(interval)) {
        return () => true;
    }
    const [, [, lo, hi], [, loClosed, hiClosed]] = interval;
    return (x) =>
        !(
            x < lo ||
            x > hi ||
            (x === lo && !loClosed) ||
            (x === hi && !hiClosed)
        );
}

export type FieldBounds = {
    xMin: number;
    xMax: number;
    yMin: number;
    yMax: number;
};

/** The lattice: its spacing and where it is anchored. */
export type FieldGrid = {
    dx: number;
    dy: number;
    xoffset: number;
    yoffset: number;
};

/** Pixels per unit along each axis. */
export type FieldScale = { unitX: number; unitY: number };

export type FieldSampling = {
    bounds: FieldBounds;
    grid: FieldGrid;
    scale: FieldScale;
    /** A mark's length in pixels. */
    markLength: number;
    maxMarks: number;
};

export type FieldData = { dataX: number[]; dataY: number[] };

/** The lattice indices whose points lie inside `bounds`. */
function latticeRange(bounds: FieldBounds, grid: FieldGrid) {
    const xA = (bounds.xMin - grid.xoffset) / grid.dx;
    const xB = (bounds.xMax - grid.xoffset) / grid.dx;
    const yA = (bounds.yMin - grid.yoffset) / grid.dy;
    const yB = (bounds.yMax - grid.yoffset) / grid.dy;
    return {
        minX: Math.ceil(Math.min(xA, xB)),
        maxX: Math.floor(Math.max(xA, xB)),
        minY: Math.ceil(Math.min(yA, yB)),
        maxY: Math.floor(Math.max(yA, yB)),
    };
}

/** The smallest stride keeping at most `maxMarks` of an `nx` by `ny`
 * lattice: zoomed out, the field coarsens rather than vanishing. */
function strideFor(nx: number, ny: number, maxMarks: number): number {
    const cap = maxMarks >= 1 ? maxMarks : 1;
    if (nx * ny <= cap) {
        return 1;
    }
    const fits = (s: number) => Math.ceil(nx / s) * Math.ceil(ny / s) <= cap;
    let lo = 1;
    let hi = Math.max(nx, ny);
    while (lo < hi) {
        const mid = Math.floor((lo + hi) / 2);
        if (fits(mid)) {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    return lo;
}

/** Visit each lattice point inside `bounds`, thinned to `maxMarks`; the
 * lines kept are those whose index is a multiple of the stride, so a
 * coarsened field stays put as the graph pans. */
function forEachLatticePoint(
    { bounds, grid, maxMarks }: FieldSampling,
    visit: (x: number, y: number) => void,
) {
    if (
        !(Number.isFinite(grid.dx) && grid.dx !== 0) ||
        !(Number.isFinite(grid.dy) && grid.dy !== 0)
    ) {
        return;
    }
    const { minX, maxX, minY, maxY } = latticeRange(bounds, grid);
    if (![minX, maxX, minY, maxY].every(Number.isFinite)) {
        return;
    }
    const stride = strideFor(maxX - minX + 1, maxY - minY + 1, maxMarks);
    const firstX = Math.ceil(minX / stride) * stride;
    const firstY = Math.ceil(minY / stride) * stride;
    for (let i = firstX; i <= maxX; i += stride) {
        const x = i * grid.dx + grid.xoffset;
        for (let j = firstY; j <= maxY; j += stride) {
            visit(x, j * grid.dy + grid.yoffset);
        }
    }
}

/** Direction `(ux, uy)` scaled to span `pixels` on screen, in user units:
 * a mark keeps its on-screen length and angle whatever the axes' scales. */
function scaled(ux: number, uy: number, scale: FieldScale, pixels: number) {
    const length = Math.hypot(ux * scale.unitX, uy * scale.unitY);
    if (!Number.isFinite(length) || length === 0) {
        return null;
    }
    const t = pixels / length;
    return { dx: ux * t, dy: uy * t };
}

/** Tick marks for y' = f(x, y), each centered on its lattice point. */
export function slopeFieldData(
    f: (x: number, y: number) => number,
    sampling: FieldSampling,
): FieldData {
    const dataX: number[] = [];
    const dataY: number[] = [];
    forEachLatticePoint(sampling, (x, y) => {
        const slope = f(x, y);
        if (Number.isNaN(slope)) {
            // No value here (outside the domain, `0/0`): no mark.
            return;
        }
        // Where the slope is `∞` or `-∞` the mark is upright, as a line of
        // that slope is (`slopeField.marks`, decided on #3250, Dec 30).
        const d = Number.isFinite(slope)
            ? scaled(1, slope, sampling.scale, sampling.markLength)
            : scaled(0, 1, sampling.scale, sampling.markLength);
        if (d === null) {
            return;
        }
        dataX.push(x - d.dx / 2, x + d.dx / 2, NaN);
        dataY.push(y - d.dy / 2, y + d.dy / 2, NaN);
    });
    return { dataX, dataY };
}

/** Arrows for the field (u, v), each from its lattice point: the longest
 * on screen `markLength` pixels long, or every one when `normalize`. */
export function vectorFieldData(
    u: (x: number, y: number) => number,
    v: (x: number, y: number) => number,
    normalize: boolean,
    sampling: FieldSampling,
): FieldData {
    const { scale, markLength } = sampling;
    const samples: {
        x: number;
        y: number;
        ux: number;
        uy: number;
        mag: number;
    }[] = [];
    let maxMag = 0;
    forEachLatticePoint(sampling, (x, y) => {
        const ux = u(x, y);
        const uy = v(x, y);
        if (!Number.isFinite(ux) || !Number.isFinite(uy)) {
            return;
        }
        const mag = Math.hypot(ux * scale.unitX, uy * scale.unitY);
        if (mag === 0) {
            return;
        }
        maxMag = Math.max(maxMag, mag);
        samples.push({ x, y, ux, uy, mag });
    });
    const dataX: number[] = [];
    const dataY: number[] = [];
    const barbAngle = 0.44;
    for (const { x, y, ux, uy, mag } of samples) {
        const pixels = normalize ? markLength : (markLength * mag) / maxMag;
        const d = scaled(ux, uy, scale, pixels);
        if (d === null) {
            continue;
        }
        const hx = x + d.dx;
        const hy = y + d.dy;
        dataX.push(x, hx, NaN);
        dataY.push(y, hy, NaN);
        // The head's two barbs, turned from the shaft in pixel space.
        const bx = (-ux * scale.unitX) / mag;
        const by = (-uy * scale.unitY) / mag;
        const barb = pixels * 0.3;
        for (const sign of [1, -1]) {
            const c = Math.cos(sign * barbAngle);
            const s = Math.sin(sign * barbAngle);
            dataX.push(hx, hx + ((bx * c - by * s) * barb) / scale.unitX, NaN);
            dataY.push(hy, hy + ((bx * s + by * c) * barb) / scale.unitY, NaN);
        }
    }
    return { dataX, dataY };
}
