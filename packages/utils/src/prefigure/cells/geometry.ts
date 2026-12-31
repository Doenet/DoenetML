/**
 * Adapters for a graph's geometry (point, line, lineSegment, ray, vector,
 * circle, the polygon family, angle) and its text-like children, from the
 * cells view's props to the state values the JS core gives the converters
 * (`stateVariable.ts` there names them). Stream PF1.
 */
import me from "math-expressions";
import type { Descendant, PrefigureStateValues } from "../types";
import type { CellsAdapter, CellsAdapterTable } from "./adapters";
import type { CellsFlatDastElement } from "./view";
import { GRAPH_TEXT_TYPES } from "./jsTypes";
import { graphTextMarkup } from "../components/text";

/** A number prop of the view: JSON has no NaN, so null reads as NaN. */
export function viewNumber(value: unknown): number {
    if (typeof value === "number") return value;
    if (value === null || value === undefined) return NaN;
    // A `Math` prop: `{ math_object: <ast> }`, a number's ast a number.
    let ast = (value as { math_object?: unknown })?.math_object;
    if (typeof ast === "number") return ast;
    // Serialized: a number as JavaScript writes it, else the AST as JSON.
    if (typeof ast === "string") {
        const n = Number(ast);
        if (!Number.isNaN(n) || ast === "NaN") return n;
        try {
            ast = JSON.parse(ast);
        } catch {
            return NaN;
        }
        if (typeof ast === "number") return ast;
    }
    if (ast !== undefined) {
        try {
            const v = me.fromAst(ast as never).evaluate_to_constant();
            return typeof v === "number" ? v : NaN;
        } catch {
            return NaN;
        }
    }
    return NaN;
}

/** A point prop of the view (`[x, y]`, null entries NaN). */
function viewPoint(value: unknown): number[] | undefined {
    return Array.isArray(value) ? value.map(viewNumber) : undefined;
}

function viewPoints(value: unknown): number[][] | undefined {
    return Array.isArray(value)
        ? value.map((p) => viewPoint(p) ?? [NaN, NaN])
        : undefined;
}

/** What every graphical object sends of its label and style. */
function labelAndStyle(el: CellsFlatDastElement): PrefigureStateValues {
    const p = el.data.props;
    const sv: PrefigureStateValues = {};
    if (p.selectedStyle !== undefined) {
        sv.selectedStyle =
            p.selectedStyle as PrefigureStateValues["selectedStyle"];
    }
    sv.label = typeof p.labelForGraph === "string" ? p.labelForGraph : "";
    sv.labelHasLatex = p.labelHasLatex === true;
    if (p.labelPosition !== undefined)
        sv.labelPosition = p.labelPosition as string;
    return sv;
}

/** The descendant an element is converted as. */
function descendant(
    el: CellsFlatDastElement,
    componentType: string,
    stateValues: PrefigureStateValues,
): Descendant {
    return {
        componentType,
        componentIdx: el.data.id,
        stateValues,
    };
}

const point: CellsAdapter = (el) => {
    const p = el.data.props;
    // An endpoint and an equilibrium point are named `point`, their own
    // type beside it.
    const componentType =
        typeof p.componentType === "string" ? p.componentType : el.name;
    return descendant(el, componentType, {
        ...labelAndStyle(el),
        // Sent where written; the JS core's default is the upper right.
        labelPosition:
            typeof p.labelPosition === "string"
                ? p.labelPosition
                : "upperright",
        numericalXs: [viewNumber(p.x), viewNumber(p.y)],
        ...(typeof p.open === "boolean" ? { open: p.open } : {}),
    });
};

const line: CellsAdapter = (el) =>
    // A best-fit line is named `line`, its own type beside it. The JS core
    // collects it with the lines, so it takes a handle's index, and then
    // does not draw it (`doenet-w0084`): sent as its own type, the
    // converter does the same.
    typeof el.data.props.componentType === "string" &&
    el.data.props.componentType !== "line"
        ? descendant(el, el.data.props.componentType, {})
        : descendant(el, "line", {
              ...labelAndStyle(el),
              numericalPoints: viewPoints(el.data.props.numericalPoints),
          });

const lineSegment: CellsAdapter = (el) =>
    descendant(el, "lineSegment", {
        ...labelAndStyle(el),
        numericalEndpoints: viewPoints(el.data.props.numericalEndpoints),
    });

const ray: CellsAdapter = (el) =>
    descendant(el, "ray", {
        ...labelAndStyle(el),
        numericalEndpoint: viewPoint(el.data.props.numericalEndpoint),
        numericalThroughpoint: viewPoint(el.data.props.numericalThroughpoint),
    });

const vector: CellsAdapter = (el) =>
    descendant(el, "vector", {
        ...labelAndStyle(el),
        numericalEndpoints: viewPoints(el.data.props.numericalEndpoints),
    });

const circle: CellsAdapter = (el) =>
    descendant(el, "circle", {
        ...labelAndStyle(el),
        numericalCenter: viewPoint(el.data.props.numericalCenter),
        numericalRadius: viewNumber(el.data.props.numericalRadius),
        filled: el.data.props.filled === true,
    });

/** The types drawn in a graph as a polyline through their samples. */
export const FUNCTION_TYPES = new Set([
    "function",
    "derivative",
    "clampFunction",
    "wrapFunctionPeriodic",
    "piecewiseFunction",
]);

/**
 * A piece's condition as its domain's ends: `["lts", ["tuple", lo, x, hi],
 * ["tuple", strictLo, strictHi]]` for two ends, or one comparison of the
 * variable with a number (`["<", "x", 3]`, `["ge", "x", 3]`, either way
 * round) for one, the other infinite. Null for any other form.
 */
function conditionBounds(condition: unknown): {
    lo: unknown;
    hi: unknown;
    strictLo: boolean;
    strictHi: boolean;
} | null {
    if (!Array.isArray(condition)) return null;
    if (condition[0] === "lts") {
        if (
            !Array.isArray(condition[1]) ||
            condition[1].length !== 4 ||
            !Array.isArray(condition[2])
        ) {
            return null;
        }
        return {
            lo: condition[1][1],
            hi: condition[1][3],
            strictLo: condition[2][1] === true,
            strictHi: condition[2][2] === true,
        };
    }
    // A point: the cells core writes a piece's condition as what of its
    // domain no earlier piece takes, which can be one number.
    if (condition[0] === "=" && condition.length === 3) {
        const value =
            typeof condition[1] === "string" ? condition[2] : condition[1];
        return { lo: value, hi: value, strictLo: false, strictHi: false };
    }
    // Several parts: their hull, of which earlier pieces take the rest
    // again, as the JS core finds each piece's effective domain.
    if (condition[0] === "or") {
        const parts = condition.slice(1).map(conditionBounds);
        if (parts.length === 0 || parts.some((p) => p === null)) return null;
        const value = (t: unknown) =>
            typeof t === "number"
                ? t
                : Number(me.fromAst(t as never).evaluate_to_constant());
        let hull = parts[0]!;
        for (const p of parts.slice(1) as NonNullable<(typeof parts)[0]>[]) {
            const [lo, hullLo] = [value(p.lo), value(hull.lo)];
            const [hi, hullHi] = [value(p.hi), value(hull.hi)];
            hull = {
                lo: lo < hullLo ? p.lo : hull.lo,
                strictLo:
                    lo < hullLo
                        ? p.strictLo
                        : lo === hullLo
                          ? hull.strictLo && p.strictLo
                          : hull.strictLo,
                hi: hi > hullHi ? p.hi : hull.hi,
                strictHi:
                    hi > hullHi
                        ? p.strictHi
                        : hi === hullHi
                          ? hull.strictHi && p.strictHi
                          : hull.strictHi,
            };
        }
        return hull;
    }
    const ops: Record<string, { below: boolean; strict: boolean }> = {
        "<": { below: true, strict: true },
        le: { below: true, strict: false },
        ">": { below: false, strict: true },
        ge: { below: false, strict: false },
    };
    const op = ops[condition[0] as string];
    if (!op || condition.length !== 3) return null;
    const [, left, right] = condition;
    // `x < a` bounds it above; `a < x` below.
    const variableLeft = typeof left === "string";
    const value = variableLeft ? right : left;
    const above = variableLeft === op.below;
    // The definition stays in memory: an infinite end is the number.
    const infinity = (sign: number) => (sign < 0 ? -Infinity : Infinity);
    return above
        ? { lo: infinity(-1), hi: value, strictLo: true, strictHi: op.strict }
        : { lo: value, hi: infinity(1), strictLo: op.strict, strictHi: true };
}

/**
 * Whether each gap between an `or` condition's parts is in the domain of an
 * earlier piece: then the parts are what of one domain the earlier pieces
 * leave, not pieces of their own.
 */
function gapsTakenEarlier(
    parts: unknown[],
    earlier: [unknown, unknown][],
    constant: (tree: unknown) => number,
): boolean {
    const numeric = (condition: unknown) => {
        const b = conditionBounds(condition);
        return b === null ? null : { lo: constant(b.lo), hi: constant(b.hi) };
    };
    const ranges = parts.map(numeric);
    if (ranges.some((r) => r === null || Number.isNaN(r.lo + r.hi))) {
        return true;
    }
    const sorted = (ranges as { lo: number; hi: number }[]).sort(
        (a, b) => a.lo - b.lo,
    );
    const taken = earlier
        .map(([, condition]) =>
            condition === true
                ? { lo: -Infinity, hi: Infinity }
                : numeric(condition),
        )
        .filter((r): r is { lo: number; hi: number } => r !== null);
    for (let i = 0; i + 1 < sorted.length; i++) {
        const [gapLo, gapHi] = [sorted[i].hi, sorted[i + 1].lo];
        if (!taken.some((r) => r.lo <= gapLo && r.hi >= gapHi)) return false;
    }
    return true;
}

/**
 * A formula definition whose formula is a piecewise function's cases
 * (`["piecewise", ["tuple", expr, condition], ...]`, as the cells core
 * writes a `<piecewiseFunction>`), made the JS core's `piecewise`
 * definition: each piece's formula, its numerical domain, and the whole
 * one's domain. A condition is `["lts", ["tuple", lo, x, hi], ["tuple",
 * strictLo, strictHi]]`, or `true` for a piece on every number. Any other
 * definition, or a condition of another form, is left as it is.
 */
function piecewiseDefinition(definition: unknown): unknown {
    const d = definition as {
        functionType?: unknown;
        formula?: unknown;
        variables?: unknown;
        domain?: unknown;
    };
    if (
        d?.functionType !== "formula" ||
        !Array.isArray(d.formula) ||
        d.formula[0] !== "piecewise"
    ) {
        return definition;
    }
    const constant = (tree: unknown) => {
        if (typeof tree === "number") return tree;
        try {
            return Number(me.fromAst(tree as never).evaluate_to_constant());
        } catch {
            return NaN;
        }
    };
    const children: unknown[] = [];
    const domains: unknown[] = [];
    const pieces: [unknown, unknown][] = [];
    for (const piece of d.formula.slice(1)) {
        if (
            !Array.isArray(piece) ||
            piece[0] !== "tuple" ||
            piece.length !== 3
        ) {
            return definition;
        }
        const [, formula, condition] = piece;
        // The cells core writes as one case on the union of their domains
        // both what of one piece's domain no earlier piece takes and pieces
        // of one formula. The first is the piece as the JS core has it (the
        // hull, `conditionBounds`); the second a piece each.
        if (
            Array.isArray(condition) &&
            condition[0] === "or" &&
            !gapsTakenEarlier(condition.slice(1), pieces, constant)
        ) {
            for (const part of condition.slice(1)) pieces.push([formula, part]);
        } else {
            pieces.push([formula, condition]);
        }
    }
    for (const [formula, condition] of pieces) {
        if (condition === true) {
            children.push({
                functionType: "formula",
                formula,
                variables: d.variables,
                domain: null,
            });
            domains.push([
                [-Infinity, Infinity],
                [false, false],
            ]);
            continue;
        }
        const bounds = conditionBounds(condition);
        if (bounds === null) return definition;
        const { lo, hi, strictLo, strictHi } = bounds;
        const min = constant(lo);
        const max = constant(hi);
        if (Number.isNaN(min) || Number.isNaN(max)) return definition;
        children.push({
            functionType: "formula",
            formula,
            variables: d.variables,
            domain: [
                [
                    "interval",
                    ["tuple", lo, hi],
                    ["tuple", strictLo !== true, strictHi !== true],
                ],
            ],
        });
        domains.push([
            [min, max],
            [strictLo !== true, strictHi !== true],
        ]);
    }
    return {
        functionType: "piecewise",
        fDefinitionsOfChildren: children,
        numericalDomainsOfChildren: domains,
        // As math expressions, which the JS core gives here.
        domain: Array.isArray(d.domain)
            ? d.domain.map((tree) => me.fromAst(tree))
            : null,
        component: 0,
    };
}

/** A view's formula definitions, a piecewise one made the JS core's. */
function viewDefinitions(fDefinitions: unknown): unknown[] {
    return Array.isArray(fDefinitions)
        ? fDefinitions.map(piecewiseDefinition)
        : [];
}

/**
 * A function graph's parameter range as `Curve.js` gives it when no
 * `parMin` or `parMax` is written: the formula's domain (`fDefinitions`)
 * cut to the graph's x-range (its y-range when flipped) widened by a tenth
 * on each side.
 */
function functionBounds(
    fDefinitions: unknown,
    graph: CellsFlatDastElement,
    flip: boolean,
): { parMin: number; parMax: number } {
    const g = graph.data.props;
    const ends = [
        viewNumber(flip ? g.yMin : g.xMin),
        viewNumber(flip ? g.yMax : g.xMax),
    ];
    // An axis may go down (`graph.crossed-bounds`).
    const [min, max] = [Math.min(...ends), Math.max(...ends)];
    const domain = (
        (fDefinitions as { domain?: unknown }[] | undefined)?.[0]?.domain as
            unknown[] | null | undefined
    )?.[0] as [string, [string, unknown, unknown]] | undefined;
    let parMin = viewNumber(domain?.[1]?.[1]);
    let parMax = viewNumber(domain?.[1]?.[2]);
    if (Number.isFinite(min) && Number.isFinite(max)) {
        const lo = min + 0.1 * (min - max);
        const hi = max + 0.1 * (max - min);
        parMin = Number.isNaN(parMin) ? lo : Math.max(parMin, lo);
        parMax = Number.isNaN(parMax) ? hi : Math.min(parMax, hi);
    }
    return {
        parMin: Number.isNaN(parMin) ? -Infinity : parMin,
        parMax: Number.isNaN(parMax) ? Infinity : parMax,
    };
}

/**
 * A function, drawn by the JS core as the curve it adapts to: its formula
 * (`fDefinitions`) on its domain cut to the graph's x-range widened by a
 * tenth on each side (`Curve.js`'s `parMin` and `parMax`).
 */
const functionCurve: CellsAdapter = (el, { graph }) => {
    const p = el.data.props;
    const { parMin, parMax } = functionBounds(p.fDefinitions, graph, false);
    // The view sends none for a function with no formula yet; the JS core
    // gives a blank one, which has no value to draw.
    const sent = viewDefinitions(p.fDefinitions);
    const fDefinitions =
        sent.length > 0
            ? sent
            : [
                  {
                      functionType: "formula",
                      formula: "\uff3f",
                      variables: ["x"],
                  },
              ];
    return descendant(el, "curve", {
        ...labelAndStyle(el),
        curveType: "function",
        fDefinitions,
        parMin,
        parMax,
        flipFunction: false,
    });
};

/** A bound the view sends as text when it is infinite. */
function viewBound(value: unknown): number {
    if (value === "Infinity") return Infinity;
    if (value === "-Infinity") return -Infinity;
    return viewNumber(value);
}

/** A cubic `x1 + t1 s + c s^2 + d s^3` from `x1` to `x2` with slopes `t1`, `t2` (`Curve.js`'s `initCubicPoly`). */
function initCubicPoly(x1: number, x2: number, t1: number, t2: number) {
    return [x1, t1, -3 * x1 + 3 * x2 - 2 * t1 - t2, 2 * x1 - 2 * x2 + t1 + t2];
}

/**
 * How a spline runs on past an end, as `Curve.js` makes it
 * (`extrapolateBackwardCoeffs`, `extrapolateForwardCoeffs`): per coordinate,
 * a quadratic in the parameter past the end. It is a line, or a parabola
 * along an axis with the end's curvature, fast enough to cross a graph of
 * `size` within `span`, as many parameters as the spline has. `segment` is
 * the spline's first cubic, or its last one where `forward`. Undefined where
 * the spline has no direction at its end.
 */
function bezierExtrapolation(
    segment: number[][],
    forward: boolean,
    span: number,
    size: number[],
): number[][] | undefined {
    const [[x, xSpeed, xBend], [y, ySpeed, yBend]] = segment.map(
        ([a, b, c, d]) =>
            forward
                ? [a + b + c + d, b + 2 * c + 3 * d, 2 * c + 6 * d]
                : [a, b, 2 * c],
    );
    const curvature =
        (ySpeed * xBend - xSpeed * yBend) / (xSpeed ** 2 + ySpeed ** 2) ** 2;

    let coeffs: number[][];
    if ([curvature, xSpeed, ySpeed].some((v) => Math.abs(v) < 1e-12)) {
        const scale = Math.max(
            1,
            Math.min(
                size[0] / span / Math.abs(xSpeed),
                size[1] / span / Math.abs(ySpeed),
            ),
        );
        coeffs = [
            [x, xSpeed * scale, 0],
            [y, ySpeed * scale, 0],
        ];
    } else {
        // Along the axis it keeps its speed on (`along`), and the one it
        // bends on (`bend`).
        const bends = [ySpeed * curvature, -xSpeed * curvature];
        const vertical = forward
            ? bends[0] * xSpeed < 0
            : bends[0] * xSpeed > 0;
        const [along, bend] = vertical ? [0, 1] : [1, 0];
        const ratio = bends[along] / bends[bend];
        const factor = bends[bend] * (1 + ratio ** 2) ** 2;
        const a = Math.abs((factor / 2) * span ** 2);
        const b = Math.abs(ratio * span);
        const fastEnough = Math.min(
            size[along] / span,
            (b + Math.sqrt(b ** 2 + 4 * a * size[bend])) / (2 * a),
        );
        const written = vertical ? xSpeed : ySpeed;
        const speed =
            Math.sign(written) * Math.max(Math.abs(written), fastEnough);
        coeffs = [[], []];
        coeffs[along] = [[x, y][along], speed, 0];
        coeffs[bend] = [
            [x, y][bend],
            -speed * ratio,
            (factor * speed ** 2) / 2,
        ];
    }
    return coeffs.flat().every(Number.isFinite) ? coeffs : undefined;
}

/**
 * A spline's two `bezier` definitions, one per coordinate, as `Curve.js`
 * makes them: each segment's cubic from its through points and the control
 * vectors between them (a control point less its through point), and how it
 * runs on past the ends it is extrapolated at. The view says only by the
 * parameter's range which those are.
 */
function bezierDefinitions(
    throughPoints: unknown,
    controlPoints: unknown,
    { parMin, parMax }: { parMin: number; parMax: number },
    graph: CellsFlatDastElement,
) {
    const points = viewPoints(throughPoints) ?? [];
    const controls = Array.isArray(controlPoints) ? controlPoints : [];
    const vector = (i: number, side: 0 | 1): number[] => {
        const c = viewPoint((controls[i] as unknown[] | undefined)?.[side]);
        const pt = points[i];
        return c && pt ? [c[0] - pt[0], c[1] - pt[1]] : [NaN, NaN];
    };
    const splineCoeffs = points.slice(0, -1).map((p1, i) => {
        const p2 = points[i + 1];
        const cv1 = vector(i, 1);
        const cv2 = vector(i + 1, 0);
        return [0, 1].map((dim) =>
            initCubicPoly(p1[dim], p2[dim], 3 * cv1[dim], -3 * cv2[dim]),
        );
    });
    const span = points.length - 1;
    const g = graph.data.props;
    const size = [
        Math.abs(viewNumber(g.xMax) - viewNumber(g.xMin)),
        Math.abs(viewNumber(g.yMax) - viewNumber(g.yMin)),
    ];
    const backward =
        span > 0 && parMin < 0
            ? bezierExtrapolation(splineCoeffs[0], false, span, size)
            : undefined;
    const forward =
        span > 0 && parMax > span
            ? bezierExtrapolation(splineCoeffs[span - 1], true, span, size)
            : undefined;
    const definition = {
        functionType: "bezier",
        numThroughPoints: points.length,
        numericalThroughPoints: points,
        splineCoeffs,
        extrapolateForward: forward !== undefined,
        extrapolateForwardCoeffs: forward,
        extrapolateBackward: backward !== undefined,
        extrapolateBackwardCoeffs: backward,
    };
    return [
        { ...definition, component: 0 },
        { ...definition, component: 1 },
    ];
}

/** The types drawn in a graph as a polyline that send their curve. */
const CURVE_TYPES = new Set(["curve", "equilibriumCurve"]);

/**
 * A `<curve>`: its type, its parameter's range, and its formulas
 * (`fDefinitions`), as the JS core's curve gives them.
 */
const planeCurve: CellsAdapter = (el, { graph }) => {
    const p = el.data.props;
    const flipFunction = p.flipFunction === true;
    // The view sends a function curve's range as the JS core's `Curve.js`
    // gives it (CORE-REQUESTS row 189): a written `parMin` or `parMax`,
    // else its domain cut to the graph's range widened by a tenth. Only
    // where it sends none is that range made here.
    const sent = { parMin: viewBound(p.parMin), parMax: viewBound(p.parMax) };
    const bounds =
        p.curveType === "function" &&
        (Number.isNaN(sent.parMin) || Number.isNaN(sent.parMax))
            ? functionBounds(p.fDefinitions, graph, flipFunction)
            : sent;
    const fDefinitions =
        p.curveType === "bezier"
            ? bezierDefinitions(
                  p.numericalThroughPoints,
                  p.numericalControlPoints,
                  sent,
                  graph,
              )
            : viewDefinitions(p.fDefinitions);
    return descendant(el, p.componentType as string, {
        ...labelAndStyle(el),
        curveType: p.curveType,
        fDefinitions,
        ...bounds,
        flipFunction,
        numericalThroughPoints: viewPoints(p.numericalThroughPoints),
    });
};

/** A polygon, polyline, triangle, rectangle or regular polygon. */
const polygonFamily: CellsAdapter = (el, ctx) => {
    // A function or a curve is drawn in a graph as a polyline through its
    // samples, its own type sent beside it.
    const componentType = el.data.props.componentType;
    if (
        typeof componentType === "string" &&
        FUNCTION_TYPES.has(componentType)
    ) {
        return functionCurve(el, ctx);
    }
    if (typeof componentType === "string" && CURVE_TYPES.has(componentType)) {
        return planeCurve(el, ctx);
    }
    if (el.data.props.verticesDraggable === undefined) return undefined;
    return descendant(el, el.name, {
        ...labelAndStyle(el),
        numericalVertices: viewPoints(el.data.props.numericalVertices),
        filled: el.data.props.filled === true,
    });
};

/**
 * Whether the JS core swaps an angle's points (`swapPointOrder`): when
 * `chooseReflexAngle` makes its measure the other side of the vertex, the
 * full turn less the angle counterclockwise from its first ray to its
 * second.
 */
function anglePointsSwapped(
    points: (number[] | null | undefined)[],
    radians: number,
): boolean {
    const [a, v, b] = points;
    if (!a || !v || !b || !Number.isFinite(radians)) return false;
    let ccw =
        Math.atan2(b[1] - v[1], b[0] - v[0]) -
        Math.atan2(a[1] - v[1], a[0] - v[0]);
    if (ccw < 0) ccw += 2 * Math.PI;
    const near = (x: number, y: number) => Math.abs(x - y) < 1e-9;
    return !near(ccw, radians) && near(2 * Math.PI - ccw, radians);
}

const angle: CellsAdapter = (el) => {
    const p = el.data.props;
    const third = viewPoint(p.numericalThirdPoint);
    const points = [
        viewPoint(p.numericalFirstPoint),
        viewPoint(p.numericalVertex),
        third,
    ];
    return descendant(el, "angle", {
        swapPointOrder: anglePointsSwapped(points, viewNumber(p.radians)),
        ...labelAndStyle(el),
        numericalPoints: third ? points : undefined,
        numericalRadius: viewNumber(p.radius),
    });
};

/** A text-like child, drawn as a `<label>` at its anchor. */
function graphText(textType: string): CellsAdapter {
    return (el) => {
        const p = el.data.props;
        // An entry a list makes has no anchor in the view yet, neither
        // coordinate a number (#5799): it is drawn at the origin, where one
        // that writes none is. So is an anchor written with neither.
        const written = viewPoint(p.numericalAnchor);
        const anchor =
            written === undefined || written.every(Number.isNaN)
                ? [0, 0]
                : written;
        const sv: PrefigureStateValues = {
            anchor: me.fromAst(["tuple", ...anchor]),
            positionFromAnchor: p.positionFromAnchor,
            selectedStyle:
                p.selectedStyle as PrefigureStateValues["selectedStyle"],
        };
        if (textType === "text" || textType === "number") {
            // A boolean is its word, `true` or `false` (boolean.text).
            sv.text =
                typeof p.value === "boolean"
                    ? String(p.value)
                    : (p.value ?? p.text);
        } else if (textType === "label") {
            sv.value = p.value;
            sv.hasLatex = p.hasLatex;
        } else {
            sv.latex = p.latex;
        }
        // One with nothing to draw (an empty text, an empty `<m>`) is left
        // out silently, as the JS core collects graph texts.
        if (graphTextMarkup(textType, sv) === null) return null;
        return { ...descendant(el, el.name, sv), textType };
    };
}

/**
 * The values the cells core sends by the name of their tag and the JS core as
 * a `<number>`, a `<math>` or, for a boolean, a text, with the text type each
 * is drawn as.
 */
const CELLS_GRAPH_TEXT_TYPES: Record<string, string> = {
    and: "text",
    boolean: "text",
    iff: "text",
    implies: "text",
    indexOf: "math",
    isBetween: "text",
    isBlank: "text",
    isInteger: "text",
    isNumber: "text",
    not: "text",
    or: "text",
    searchSorted: "math",
    substitute: "math",
    xor: "text",
};

export const GEOMETRY_ADAPTERS: CellsAdapterTable = {
    point,
    endpoint: point,
    equilibriumPoint: point,
    line,
    lineSegment,
    ray,
    vector,
    circle,
    polygon: polygonFamily,
    polyline: polygonFamily,
    triangle: polygonFamily,
    rectangle: polygonFamily,
    regularPolygon: polygonFamily,
    angle,
    // Each drawn as the text type it is or inherits from (`graphTextType`).
    ...Object.fromEntries(
        Object.entries({
            ...GRAPH_TEXT_TYPES,
            ...CELLS_GRAPH_TEXT_TYPES,
        }).map(([name, textType]) => [name, graphText(textType)]),
    ),
};
