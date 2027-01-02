import me from "math-expressions";
import { find_effective_domains_piecewise_children } from "../../components/domain";
import {
    domainText,
    emptyGroup,
    escapeXml,
    inMirroredCoordinates,
    pushWarning,
} from "../common";
import {
    astToVariableName,
    formulaHasNoValue,
    parseFormulaDefinition,
    rewriteExpressionVariable,
    type ParsedFormulaDefinition,
} from "../formulaUtils";
import { labelMarkup } from "../label";
import { differsAtWholeNumbers, pythonValues } from "../pythonRaise";
import {
    graphSections,
    parametricSections,
    type SampledFunction,
} from "../sections";
import type {
    ConverterArgs,
    CurveFunctionDefinition,
    PrefigureStateValues,
} from "../types";

/** An interval with explicit open/closed endpoint flags. */
interface IntervalPiece {
    min: number;
    max: number;
    openMin: boolean;
    openMax: boolean;
}

/** A single piece of a piecewise function: the parsed formula and its valid interval. */
interface ParsedFormulaPiece {
    parsed: ParsedFormulaDefinition;
    interval: IntervalPiece;
    /** Its values as PreFigure comes to them; none for the polynomials of an
     * interpolated function or a Bezier curve, which have one everywhere. */
    values?: SampledFunction;
    /** Its definition, beside its values. */
    definition?: CurveFunctionDefinition;
}

/** Result of parsing a function definition into pieces. */
interface ParsedFormulaPiecesResult {
    sourceType: string;
    hasOpenEndpoints: boolean;
    /** Set when there is no piece as each has no value (`formulaHasNoValue`). */
    hasNoValue?: boolean;
    pieces: ParsedFormulaPiece[];
}

interface ParametricCurvePieceDefinition {
    parameterVariable: string;
    xExpression: string;
    yExpression: string;
    domain: string;
}

/**
 * Get the label string (if any) for a curve definition type.
 * Returns a string representation of the functionType field.
 *
 * @param definition - The function definition (may be null)
 * @returns Type label string (e.g., "formula", "piecewise") or "unknown"
 */
function definitionTypeLabel(
    definition: CurveFunctionDefinition | null,
): string {
    if (!definition || definition.functionType === undefined) {
        return "unknown";
    }
    return `${definition.functionType}`;
}

/**
 * Function types whose definitions the converter can process.
 * Used both to gate the top-level unsupported-type warning
 * and to produce a more accurate diagnostic when a supported type
 * encounters a parse failure (e.g. non-finite interpolated points).
 */
const SUPPORTED_CURVE_FUNCTION_TYPES = new Set([
    "formula",
    "interpolated",
    "bezier",
    "piecewise",
]);

/**
 * Generate a unique handle for a curve piece in the PreFigure output.
 *
 * Single-piece curves keep the base handle on the piece itself. When a curve
 * emits multiple pieces, the base handle is reserved for an outer `<group>` so
 * each child piece gets a suffixed handle starting at `_0`.
 *
 * @param baseHandle - The base identifier for the logical curve element
 * @param index - The piece index (0 for first, 1 for second, etc.)
 * @param reserveBaseHandle - Whether the base handle is owned by an outer group
 * @returns The formatted handle string
 */
function makePieceHandle(
    baseHandle: string,
    index: number,
    reserveBaseHandle = false,
): string {
    if (!reserveBaseHandle && index === 0) {
        return baseHandle;
    }

    return `${baseHandle}_${index}`;
}

function wrapCurvePieces({
    handle,
    pieces,
}: {
    handle: string;
    pieces: string[];
}): string | null {
    if (pieces.length === 0) {
        return null;
    }

    if (pieces.length === 1) {
        return pieces[0];
    }

    return `<group at="${escapeXml(handle)}">${pieces.join("")}</group>`;
}

/**
 * Extract a function definition at a given index from the fDefinitions object.
 * Handles both array-based and object-based storage formats for definitions,
 * accommodating the flexible internal representation of curve function data.
 *
 * @param fDefinitions - The function definitions (may be array, object, or single definition)
 * @param index - The index to retrieve
 * @returns The definition at the index, or null if not found or invalid
 */
function curveDefinitionAtIndex(
    fDefinitions: unknown,
    index: number,
): CurveFunctionDefinition | null {
    if (Array.isArray(fDefinitions)) {
        const candidate = fDefinitions[index];
        return candidate && typeof candidate === "object"
            ? (candidate as CurveFunctionDefinition)
            : null;
    }

    if (fDefinitions && typeof fDefinitions === "object") {
        if ("functionType" in (fDefinitions as Record<string, unknown>)) {
            return fDefinitions as CurveFunctionDefinition;
        }

        const byNumericKey = (fDefinitions as Record<string, unknown>)[
            `${index}`
        ];
        if (byNumericKey && typeof byNumericKey === "object") {
            return byNumericKey as CurveFunctionDefinition;
        }
    }

    return null;
}

/**
 * Extract a domain interval from a curve function definition's domain property.
 * Parses various domain formats (tree, array-based endpoints, etc.).
 *
 * Function definitions store domain as an array with one entry per input
 * variable. For the single-input function definitions used here, this helper
 * reads domain[0], i.e. the first input variable's domain interval. That does
 * not mean "first union piece"; unions are not currently supported upstream
 * for function domains and are rejected before reaching this conversion path.
 *
 * @param domain - The domain property from a function definition
 * @returns Parsed interval with open/closed flags, or null if invalid
 */
function intervalFromCurveDefinitionDomain(
    domain: unknown,
): IntervalPiece | null {
    if (!Array.isArray(domain) || domain.length === 0) {
        return null;
    }

    const firstDomain = domain[0] as any;

    if (firstDomain?.tree !== undefined) {
        const pieces = intervalPiecesFromMathTree(firstDomain.tree);
        return pieces[0] ?? null;
    }

    // Interpolated/re-evaluated function definitions often store domain as raw
    // math-expression trees (e.g. ["interval", ["tuple", ...], ["tuple", ...]]).
    if (
        Array.isArray(firstDomain) &&
        firstDomain.length > 0 &&
        typeof firstDomain[0] === "string"
    ) {
        const pieces = intervalPiecesFromMathTree(firstDomain);
        return pieces[0] ?? null;
    }

    if (
        Array.isArray(firstDomain) &&
        firstDomain.length >= 2 &&
        Array.isArray(firstDomain[0]) &&
        Array.isArray(firstDomain[1])
    ) {
        const endpoints = firstDomain[0];
        const closedFlags = firstDomain[1];

        const min = Number(endpoints[0]);
        const max = Number(endpoints[1]);
        if (
            (!Number.isFinite(min) && min !== -Infinity) ||
            (!Number.isFinite(max) && max !== Infinity)
        ) {
            return null;
        }
        if (min > max) {
            return null;
        }

        return {
            min,
            max,
            openMin: !Boolean(closedFlags[0]),
            openMax: !Boolean(closedFlags[1]),
        };
    }

    return null;
}

/**
 * Parse interpolated cubic spline pieces from a function definition.
 * Decodes the coefficients array (cubic polynomial pieces) and extrapolation,
 * then clips all pieces to specified curve bounds.
 *
 * @param params - Object containing definition, variable name, and bounds
 * @returns Parsed pieces with interpolated cubic expressions, or null if invalid
 */
function parsedInterpolatedDefinitionPieces({
    definition,
    fallbackVariableName,
    curveBounds,
}: {
    definition: CurveFunctionDefinition;
    fallbackVariableName: string;
    curveBounds: { min: number; max: number };
}): ParsedFormulaPiecesResult | null {
    const xs = Array.isArray(definition.xs)
        ? definition.xs.map((x) => Number(x))
        : null;
    const coeffs = Array.isArray(definition.coeffs) ? definition.coeffs : null;

    if (
        !xs ||
        !coeffs ||
        xs.length < 2 ||
        coeffs.length < 1 ||
        coeffs.length !== xs.length - 1 ||
        xs.some((x) => !Number.isFinite(x)) ||
        coeffs.some(
            (c) =>
                !Array.isArray(c) ||
                c.length < 4 ||
                c.slice(0, 4).some((v) => !Number.isFinite(v)),
        )
    ) {
        return null;
    }

    const parsedVariable = Array.isArray(definition.variables)
        ? astToVariableName(definition.variables[0])
        : null;
    const variableName = parsedVariable || fallbackVariableName;

    const domainInterval = intervalFromCurveDefinitionDomain(
        definition.domain,
    ) ?? {
        min: -Infinity,
        max: Infinity,
        openMin: false,
        openMax: false,
    };

    const makeExpression = (coeff: number[], baseX: number): string => {
        const shiftedVar = `(${variableName}-(${baseX}))`;
        return `(${coeff[0]}+(${coeff[1]})*${shiftedVar}+(${coeff[2]})*${shiftedVar}^2+(${coeff[3]})*${shiftedVar}^3)`;
    };

    const rawPieces: ParsedFormulaPiece[] = [];

    // Left extrapolation: x <= xs[0]
    rawPieces.push({
        parsed: {
            variableName,
            expression: makeExpression(coeffs[0], xs[0]),
        },
        interval: {
            min: -Infinity,
            max: xs[0],
            openMin: true,
            openMax: false,
        },
    });

    // Interior interpolation segments.
    for (let i = 0; i < coeffs.length; i += 1) {
        rawPieces.push({
            parsed: {
                variableName,
                expression: makeExpression(coeffs[i], xs[i]),
            },
            interval: {
                min: xs[i],
                max: xs[i + 1],
                openMin: false,
                openMax: false,
            },
        });
    }

    // Right extrapolation: x >= xs[last]
    rawPieces.push({
        parsed: {
            variableName,
            expression: makeExpression(
                coeffs[coeffs.length - 1],
                xs[xs.length - 2],
            ),
        },
        interval: {
            min: xs[xs.length - 1],
            max: Infinity,
            openMin: false,
            openMax: true,
        },
    });

    const pieces: ParsedFormulaPiece[] = [];
    let hasOpenEndpoints = false;

    for (const piece of rawPieces) {
        const withDefinitionDomain = intersectIntervals(
            piece.interval,
            domainInterval,
        );
        if (!withDefinitionDomain) {
            continue;
        }

        const clipped = intersectIntervalWithBounds(
            withDefinitionDomain,
            curveBounds,
        );
        if (!clipped) {
            continue;
        }

        if (clipped.openMin || clipped.openMax) {
            hasOpenEndpoints = true;
        }

        pieces.push({
            parsed: piece.parsed,
            interval: clipped,
        });
    }

    return {
        sourceType: "interpolated",
        hasOpenEndpoints,
        pieces,
    };
}

/**
 * Parse bezier curve definitions into explicit cubic pieces in the curve
 * parameter. This mirrors Doenet's bezier evaluator: each segment is a cubic
 * in local parameter (t-i), with optional quadratic extrapolation on each end.
 */
function parsedBezierDefinitionPieces({
    definition,
    fallbackVariableName,
    curveBounds,
}: {
    definition: CurveFunctionDefinition;
    fallbackVariableName: string;
    curveBounds: { min: number; max: number };
}): ParsedFormulaPiecesResult | null {
    const parsedVariable = Array.isArray(definition.variables)
        ? astToVariableName(definition.variables[0])
        : null;
    const variableName = parsedVariable || fallbackVariableName;

    const numThroughPoints = Number(definition.numThroughPoints);
    if (!Number.isInteger(numThroughPoints) || numThroughPoints < 1) {
        return null;
    }

    const segmentCount = numThroughPoints - 1;
    const component = Number.isInteger(definition.component)
        ? Number(definition.component)
        : 0;

    const rawSplineCoeffs = Array.isArray(definition.splineCoeffs)
        ? definition.splineCoeffs
        : null;
    if (!rawSplineCoeffs || rawSplineCoeffs.length !== segmentCount) {
        return null;
    }

    const splineCoeffs = rawSplineCoeffs.map((segment) => {
        if (!Array.isArray(segment) || !Array.isArray(segment[component])) {
            return null;
        }
        const coeffs = segment[component]
            .slice(0, 4)
            .map((v: unknown) => Number(v));
        if (coeffs.length < 4 || coeffs.some((v) => !Number.isFinite(v))) {
            return null;
        }
        return coeffs;
    });

    if (splineCoeffs.some((x) => x === null)) {
        return null;
    }

    const forwardExtrapolation = Boolean(definition.extrapolateForward);
    const backwardExtrapolation = Boolean(definition.extrapolateBackward);

    const getExtrapolationCoeffs = (
        coeffsByComponent: unknown,
    ): number[] | null => {
        if (!Array.isArray(coeffsByComponent)) {
            return null;
        }
        const componentCoeffs = coeffsByComponent[component];
        if (!Array.isArray(componentCoeffs)) {
            return null;
        }
        const coeffs = componentCoeffs
            .slice(0, 3)
            .map((v: unknown) => Number(v));
        if (coeffs.length < 3 || coeffs.some((v) => !Number.isFinite(v))) {
            return null;
        }
        return coeffs;
    };

    const backwardCoeffs = backwardExtrapolation
        ? getExtrapolationCoeffs(definition.extrapolateBackwardCoeffs)
        : null;
    if (backwardExtrapolation && !backwardCoeffs) {
        return null;
    }

    const forwardCoeffs = forwardExtrapolation
        ? getExtrapolationCoeffs(definition.extrapolateForwardCoeffs)
        : null;
    if (forwardExtrapolation && !forwardCoeffs) {
        return null;
    }

    const rawPieces: ParsedFormulaPiece[] = [];

    if (backwardCoeffs) {
        rawPieces.push({
            parsed: {
                variableName,
                expression: `(${backwardCoeffs[0]}+(${backwardCoeffs[1]})*(${variableName})+(${backwardCoeffs[2]})*(${variableName})^2)`,
            },
            interval: {
                min: -Infinity,
                max: 0,
                openMin: true,
                openMax: false,
            },
        });
    }

    for (let i = 0; i < segmentCount; i += 1) {
        const coeffs = splineCoeffs[i] as number[];
        const shiftedVar = `(${variableName}-(${i}))`;
        rawPieces.push({
            parsed: {
                variableName,
                expression: `(${coeffs[0]}+(${coeffs[1]})*${shiftedVar}+(${coeffs[2]})*${shiftedVar}^2+(${coeffs[3]})*${shiftedVar}^3)`,
            },
            interval: {
                min: i,
                max: i + 1,
                openMin: false,
                openMax: false,
            },
        });
    }

    if (forwardCoeffs) {
        const len = segmentCount;
        const shiftedVar = `(${variableName}-(${len}))`;
        rawPieces.push({
            parsed: {
                variableName,
                expression: `(${forwardCoeffs[0]}+(${forwardCoeffs[1]})*${shiftedVar}+(${forwardCoeffs[2]})*${shiftedVar}^2)`,
            },
            interval: {
                min: len,
                max: Infinity,
                openMin: false,
                openMax: true,
            },
        });
    }

    const pieces: ParsedFormulaPiece[] = [];
    let hasOpenEndpoints = false;

    for (const piece of rawPieces) {
        const clipped = intersectIntervalWithBounds(
            piece.interval,
            curveBounds,
        );
        if (!clipped) {
            continue;
        }

        if (clipped.openMin || clipped.openMax) {
            hasOpenEndpoints = true;
        }

        pieces.push({
            parsed: piece.parsed,
            interval: clipped,
        });
    }

    return {
        sourceType: "bezier",
        hasOpenEndpoints,
        pieces,
    };
}

/**
 * Format a domain bound value for PreFigure output.
 * Converts JavaScript infinities to "inf"/"-inf" strings and finite numbers
 * to their string representation. Non-numeric or NaN values return null.
 *
 * @param value - The boundary value to format (number, Infinity, etc.)
 * @returns Formatted string ("inf", "-inf", number string) or null if invalid
 */
function formatDomainBound(value: unknown): string | null {
    if (value === Infinity) {
        return "inf";
    }
    if (value === -Infinity) {
        return "-inf";
    }
    if (!Number.isFinite(value)) {
        return null;
    }
    return `${Number(value)}`;
}

/**
 * Extract and validate a numeric boundary value from curve state.
 * Handles infinity and finite values; returns null for non-numeric inputs.
 * Used to normalize parMin/parMax properties into validated numbers.
 *
 * @param value - The state value (may be unknown type)
 * @returns Numeric bound (including infinities) or null if invalid
 */
function numericBoundFromStateValue(value: unknown): number | null {
    if (value === -Infinity || value === Infinity) {
        return value as number;
    }
    return Number.isFinite(value) ? Number(value) : null;
}

/**
 * Validate and extract numeric curve bounds from Doenet state values.
 * Ensures parMin and parMax are valid numbers (including infinities)
 * and that min ≤ max.
 *
 * @param params - Object with parMin and parMax
 * @returns Object with numeric min/max fields, or null if validation fails
 */
function domainBoundsFromStateValues({
    parMin,
    parMax,
}: {
    parMin: unknown;
    parMax: unknown;
}): { min: number; max: number } | null {
    const min = numericBoundFromStateValue(parMin);
    const max = numericBoundFromStateValue(parMax);

    if (min === null || max === null || min > max) {
        return null;
    }

    return { min, max };
}

/**
 * Parse interval definitions from a math-expressions tree structure.
 * Supports interval notation (e.g., [-2, 2)), single-point sets, and unions
 * of intervals. Returns an array of normalized interval pieces.
 *
 * @param tree - The math-expressions tree (operator + operands array)
 * @returns Array of parsed interval pieces (empty if tree is invalid/empty)
 */
function intervalPiecesFromMathTree(tree: unknown): IntervalPiece[] {
    if (!Array.isArray(tree) || tree.length === 0) {
        return [];
    }

    const operator = tree[0];
    if (operator === "interval") {
        const endpoints = tree[1];
        const closedFlags = tree[2];
        if (
            !Array.isArray(endpoints) ||
            !Array.isArray(closedFlags) ||
            endpoints.length < 3 ||
            closedFlags.length < 3
        ) {
            return [];
        }

        const min = Number(endpoints[1]);
        const max = Number(endpoints[2]);
        const minClosed = Boolean(closedFlags[1]);
        const maxClosed = Boolean(closedFlags[2]);

        if (
            (!Number.isFinite(min) && min !== -Infinity) ||
            (!Number.isFinite(max) && max !== Infinity)
        ) {
            return [];
        }

        if (min > max || (min === max && (!minClosed || !maxClosed))) {
            return [];
        }

        return [
            {
                min,
                max,
                openMin: !minClosed,
                openMax: !maxClosed,
            },
        ];
    }

    if (operator === "set") {
        if (tree.length < 2) {
            return [];
        }
        const value = Number(tree[1]);
        if (!Number.isFinite(value)) {
            return [];
        }

        return [
            {
                min: value,
                max: value,
                openMin: false,
                openMax: false,
            },
        ];
    }

    if (operator === "union") {
        return tree
            .slice(1)
            .flatMap((piece) => intervalPiecesFromMathTree(piece));
    }

    return [];
}

/**
 * `bounds` cut to the domain written on the function `definition`: null for a
 * curve with none of it. A domain that isn't one interval of numbers leaves
 * them as they are.
 */
function boundsWithinDomain(
    bounds: { min: number; max: number },
    definition: CurveFunctionDefinition | null,
): { min: number; max: number } | null {
    const written = Array.isArray(definition?.domain)
        ? definition.domain[0]
        : null;
    const interval = (written?.tree ?? written) as unknown;
    if (!Array.isArray(interval) || interval[0] !== "interval") {
        return bounds;
    }
    const ends = interval[1] as unknown[];
    const [low, high] = [1, 2].map((i) => {
        const end = ends?.[i];
        if (typeof end === "number") return end;
        try {
            return Number(me.fromAst(end as never).evaluate_to_constant());
        } catch {
            return NaN;
        }
    });
    const min = Number.isNaN(low) ? bounds.min : Math.max(bounds.min, low);
    const max = Number.isNaN(high) ? bounds.max : Math.min(bounds.max, high);
    return min <= max ? { min, max } : null;
}

/**
 * Determine which interval's open/closed endpoint flags should be used for
 * the result of an interval intersection operation.
 *
 * When two intervals are intersected, each resulting endpoint inherits its
 * open/closed flag from whichever interval contributes that boundary to the
 * intersection. If both intervals share the same endpoint value, the result is
 * open at that endpoint if either interval is open there.
 *
 * @param interval1 - First interval with endpoint flags
 * @param interval2 - Second interval with endpoint flags
 * @returns Object with computed openMin and openMax flags
 */
function computeOpenEndpoints(
    interval1: { min: number; max: number; openMin: boolean; openMax: boolean },
    interval2: { min: number; max: number; openMin: boolean; openMax: boolean },
): { openMin: boolean; openMax: boolean } {
    let openMin: boolean;
    if (interval1.min > interval2.min) {
        openMin = interval1.openMin;
    } else if (interval1.min < interval2.min) {
        openMin = interval2.openMin;
    } else {
        openMin = interval1.openMin || interval2.openMin;
    }

    let openMax: boolean;
    if (interval1.max < interval2.max) {
        openMax = interval1.openMax;
    } else if (interval1.max > interval2.max) {
        openMax = interval2.openMax;
    } else {
        openMax = interval1.openMax || interval2.openMax;
    }

    return { openMin, openMax };
}

/**
 * Clip an interval to fit within specified bounds.
 * Preserves open/closed endpoint semantics: endpoints moving due to bounds
 * become closed; others retain their original openness.
 *
 * @param interval - The interval to clip
 * @param bounds - The bounding box (closed on both sides)
 * @returns Clipped interval, or null if the result is empty
 */
function intersectIntervalWithBounds(
    interval: IntervalPiece,
    bounds: { min: number; max: number },
): IntervalPiece | null {
    const min = Math.max(interval.min, bounds.min);
    const max = Math.min(interval.max, bounds.max);

    if (min > max) {
        return null;
    }

    let openMin = interval.openMin;
    if (min === bounds.min && interval.min < bounds.min) {
        openMin = false;
    }

    let openMax = interval.openMax;
    if (max === bounds.max && interval.max > bounds.max) {
        openMax = false;
    }

    if (min === max && (openMin || openMax)) {
        return null;
    }

    return {
        min,
        max,
        openMin,
        openMax,
    };
}

/**
 * Convert an interval piece to a PreFigure domain string format.
 * Output format: "(min,max)" with "inf" and "-inf" for infinities.
 *
 * @param interval - The interval to format
 * @returns PreFigure domain string (e.g., "(-2,3)" or "(-inf,inf)")
 */
function domainFromIntervalPiece(interval: IntervalPiece): string {
    const min = formatDomainBound(interval.min) ?? "-inf";
    const max = formatDomainBound(interval.max) ?? "inf";
    return `(${min},${max})`;
}

/**
 * The domains to give PreFigure a function's graph on: all of the piece's
 * interval, or the parts where it has a value, where PreFigure would lose the
 * rest of the graph from one with none on.
 */
function graphDomains(
    { values, interval }: ParsedFormulaPiece,
    { graphBounds }: PrefigureStateValues,
): string[] {
    if (!graphBounds) {
        return [domainFromIntervalPiece(interval)];
    }
    // With no end, it goes to the graph's.
    const [xFrom, , xTo] = graphBounds;
    const inGraph = {
        ...interval,
        min: interval.min === -Infinity ? Math.min(xFrom, xTo) : interval.min,
        max: interval.max === Infinity ? Math.max(xFrom, xTo) : interval.max,
    };
    const sections = values ? graphSections(values, inGraph) : null;
    // PreFigure takes `-inf` for the graph's first bound, the larger of the
    // two on a reversed axis (`graph.crossed-bounds`).
    const whole = xFrom > xTo ? inGraph : interval;
    return (
        sections?.map((section) => domainText(section, false)) ?? [
            domainFromIntervalPiece(whole),
        ]
    );
}

/**
 * The domains to give PreFigure a curve of two functions on: all of
 * `interval`, or where it would stop at a value they don't have or never
 * finish (#5673, #5678), the parts it can draw. Null where some of the curve
 * that is in the graph can't be drawn.
 */
function parametricDomains(
    [x, y]: Pick<ParsedFormulaPiece, "values" | "definition">[],
    { min, max }: IntervalPiece,
    { graphBounds, graphDimensions }: PrefigureStateValues,
): string[] | null {
    const cut =
        x.values && y.values && graphBounds && graphDimensions
            ? parametricSections(
                  [x.values, y.values],
                  { min, max },
                  { bounds: graphBounds, dimensions: graphDimensions },
              )
            : null;
    if (cut && !cut.isWhole) {
        return null;
    }
    const asFloats = [x, y].some(
        ({ definition }) =>
            definition && differsAtWholeNumbers(definition, [min, max]),
    );
    return (cut?.sections ?? [{ min, max }]).map((section) =>
        domainText(section, asFloats),
    );
}

/**
 * Find the intersection of two intervals, preserving open/closed semantics.
 * When both intervals share an endpoint, that endpoint inherits both openness
 * flags (open if either is open). Otherwise, the endpoint's openness comes
 * from whichever interval contributed that boundary.
 *
 * @param interval1 - First interval
 * @param interval2 - Second interval
 * @returns The intersection interval, or null if empty or invalid
 */
function intersectIntervals(
    interval1: IntervalPiece,
    interval2: IntervalPiece,
): IntervalPiece | null {
    const min = Math.max(interval1.min, interval2.min);
    const max = Math.min(interval1.max, interval2.max);

    if (min > max) {
        return null;
    }

    const { openMin, openMax } = computeOpenEndpoints(interval1, interval2);

    if (min === max && (openMin || openMax)) {
        return null;
    }

    return {
        min,
        max,
        openMin,
        openMax,
    };
}

/**
 * Recursively parse formula pieces from a function definition.
 * Handles formulas, interpolated functions, and piecewise definitions.
 * For piecewise definitions, recursively processes children and intersects
 * their intervals with effective domains computed from the parent.
 *
 * @param params - Object containing:
 *   - definition: The function definition to parse
 *   - fallbackVariableName: Default variable name ("x", "t", etc.)
 *   - curveBounds: Valid parameter bounds for clipping results
 *   - diagnostics: Warning collector
 *   - warningPrefix: Prefix for diagnostic messages
 *   - warningPosition: Source position for diagnostics
 *   - pieceRole: Role descriptor for nested errors (e.g., "x component")
 * @returns Parsed pieces with open endpoint tracking, or null if definition is invalid
 */
function parsedFormulaPiecesFromDefinition({
    definition,
    fallbackVariableName,
    curveBounds,
    diagnostics,
    warningPrefix,
    warningPosition,
    pieceRole,
}: {
    definition: CurveFunctionDefinition | null;
    fallbackVariableName: string;
    curveBounds: { min: number; max: number };
    diagnostics: ConverterArgs["diagnostics"];
    warningPrefix: string;
    warningPosition?: ConverterArgs["warningPosition"];
    pieceRole: string;
}): ParsedFormulaPiecesResult | null {
    if (!definition) {
        return null;
    }

    if (definition.functionType === "formula") {
        const parsed = parseFormulaDefinition(
            definition,
            fallbackVariableName,
            {
                diagnostics,
                subject: warningPrefix,
                position: warningPosition,
            },
        );
        if (!parsed) {
            return null;
        }

        return {
            sourceType: "formula",
            hasOpenEndpoints: false,
            pieces: [
                {
                    parsed,
                    values: pythonValues(definition, fallbackVariableName),
                    definition,
                    interval: {
                        min: curveBounds.min,
                        max: curveBounds.max,
                        openMin: false,
                        openMax: false,
                    },
                },
            ],
        };
    }

    if (definition.functionType === "interpolated") {
        return parsedInterpolatedDefinitionPieces({
            definition,
            fallbackVariableName,
            curveBounds,
        });
    }

    if (definition.functionType === "bezier") {
        return parsedBezierDefinitionPieces({
            definition,
            fallbackVariableName,
            curveBounds,
        });
    }

    if (definition.functionType !== "piecewise") {
        return null;
    }

    const childDefinitions = Array.isArray(definition.fDefinitionsOfChildren)
        ? definition.fDefinitionsOfChildren
        : null;
    const numericalDomainsOfChildren = Array.isArray(
        definition.numericalDomainsOfChildren,
    )
        ? definition.numericalDomainsOfChildren
        : null;

    if (!childDefinitions || !numericalDomainsOfChildren) {
        return null;
    }

    const effectiveDomains = find_effective_domains_piecewise_children({
        domain: definition.domain,
        numericalDomainsOfChildren,
    });

    const pieces: ParsedFormulaPiece[] = [];
    let hasOpenEndpoints = false;
    let hasNoValue = false;

    for (let i = 0; i < childDefinitions.length; i += 1) {
        const childDefinition = childDefinitions[i] as CurveFunctionDefinition;
        // A piece with no value is drawn by no graph (#5700).
        if (formulaHasNoValue(childDefinition, fallbackVariableName)) {
            hasNoValue = true;
            continue;
        }
        const childPiecesResult = parsedFormulaPiecesFromDefinition({
            definition: childDefinition,
            fallbackVariableName,
            curveBounds,
            diagnostics,
            warningPrefix,
            warningPosition,
            pieceRole: `${pieceRole} piecewise child`,
        });

        if (!childPiecesResult) {
            const typeLabel = definitionTypeLabel(childDefinition);
            const message = SUPPORTED_CURVE_FUNCTION_TYPES.has(typeLabel)
                ? `${warningPrefix}: ${pieceRole} piecewise child ${i + 1} failed to build curve pieces (type '${typeLabel}'); child skipped.`
                : `${warningPrefix}: ${pieceRole} piecewise child ${i + 1} has unsupported function definition type '${typeLabel}'; child skipped.`;
            // Not coded yet, and deliberately built here rather than through
            // `pushWarning`, so the burn-down still counts it. `pieceRole` is
            // an English fragment composed recursively — each level of
            // piecewise nesting appends "piecewise child" to the level above —
            // so coding this message means first turning that fragment into
            // structured data (a base role plus a nesting depth). That is a
            // change to how curve conversion tracks its recursion, not to the
            // message, so it is left for its own change (#1518).
            diagnostics.push({
                type: "warning",
                message,
                position: warningPosition,
            });
            continue;
        }

        if (childPiecesResult.pieces.length === 0) {
            // Same recursively-composed `pieceRole` as above; see the note
            // there for why this one is not coded yet either.
            diagnostics.push({
                type: "warning",
                message: `${warningPrefix}: ${pieceRole} piecewise child ${i + 1} has no pieces overlapping the active domain/bounds; child skipped.`,
                position: warningPosition,
            });
            continue;
        }

        if (childPiecesResult.hasOpenEndpoints) {
            hasOpenEndpoints = true;
        }

        const domainTree =
            effectiveDomains?.[i]?.toMathExpression?.()?.tree ?? null;

        for (const interval of intervalPiecesFromMathTree(domainTree)) {
            const effectiveInterval = intersectIntervalWithBounds(
                interval,
                curveBounds,
            );
            if (!effectiveInterval) {
                continue;
            }

            if (effectiveInterval.openMin || effectiveInterval.openMax) {
                hasOpenEndpoints = true;
            }

            for (const childPiece of childPiecesResult.pieces) {
                const overlap = intersectIntervals(
                    childPiece.interval,
                    effectiveInterval,
                );
                if (!overlap) {
                    continue;
                }
                if (overlap.openMin || overlap.openMax) {
                    hasOpenEndpoints = true;
                }
                pieces.push({
                    ...childPiece,
                    interval: overlap,
                });
            }
        }
    }

    return {
        sourceType: "piecewise",
        hasOpenEndpoints,
        hasNoValue: hasNoValue && pieces.length === 0,
        pieces,
    };
}

/**
 * Emit a diagnostic warning that curve labels are not supported in PreFigure.
 * Only warns if the curve actually has a label defined.
 *
 * @param params - Object containing label/labelHasLatex, diagnostics, and position
 */
function warnCurveLabelOmitted({
    label,
    labelHasLatex,
    diagnostics,
    warningPrefix,
    warningPosition,
}: {
    label: unknown;
    labelHasLatex: unknown;
    diagnostics: ConverterArgs["diagnostics"];
    warningPrefix: string;
    warningPosition?: ConverterArgs["warningPosition"];
}): void {
    if (
        labelMarkup({
            label,
            labelHasLatex,
        })
    ) {
        pushWarning({
            diagnostics,
            code: "doenet-w0086",
            args: { subject: warningPrefix },
            position: warningPosition,
        });
    }
}

/**
 * Validate that a parsed formula pieces result has content.
 * Emits a warning diagnostic if the result is missing or empty.
 * Used to consolidate validation logic across multiple converter functions.
 *
 * @param result - The pieces result to validate
 * @param diagnostics - Diagnostic collector for warning messages
 * @param warningPrefix - Prefix for warning messages (e.g., curve handle)
 * @param warningPosition - Source position for LSP diagnostics
 * @param definitionTypeLabel - Label for the definition type in error messages
 * @returns True if result is valid and non-empty; false otherwise
 */
function validatePiecesResult(
    result: ParsedFormulaPiecesResult | null,
    diagnostics: ConverterArgs["diagnostics"],
    warningPrefix: string,
    warningPosition: ConverterArgs["warningPosition"],
    definitionTypeLabel: string,
): boolean {
    const hasUnsupportedType = definitionTypeLabel
        .split(",")
        .map((x) => x.trim())
        .some((x) => !SUPPORTED_CURVE_FUNCTION_TYPES.has(x));

    if (!result || result.pieces.length === 0) {
        if (hasUnsupportedType) {
            pushWarning({
                diagnostics,
                code: "doenet-w0087",
                args: {
                    subject: warningPrefix,
                    definitionType: definitionTypeLabel,
                },
                position: warningPosition,
            });
        }
        return false;
    }
    return true;
}

/**
 * Generate a PreFigure XML element for a curve piece.
 * Unifies emission of both <graph> (Cartesian) and <parametric-curve> elements
 * by abstracting the tag type and function definition format.
 *
 * @param params - Object containing:
 *   - handle: Unique identifier for this curve piece
 *   - styleAttrs: Array of style attribute strings (stroke, thickness, etc.)
 *   - parsed: Variable name and expression definition
 *   - domain: Optional domain string; included whenever non-null
 *   - isParametric: True for parametric curves, false for Cartesian functions
 * @returns Complete XML element string (self-closing)
 */
function emitCurveElement({
    handle,
    styleAttrs,
    parsed,
    domain,
    isParametric,
}: {
    handle: string;
    styleAttrs: string[];
    parsed: ParsedFormulaDefinition;
    domain: string | null;
    isParametric: boolean;
}): string {
    const tagName = isParametric ? "parametric-curve" : "graph";
    const prefix = isParametric ? "r" : "f";
    const functionDefinition = isParametric
        ? `${handle}_${prefix}(${parsed.variableName})=(${parsed.expression},${parsed.variableName})`
        : `${handle}_${prefix}(${parsed.variableName})=${parsed.expression}`;

    const attrs = [
        `at="${escapeXml(handle)}"`,
        `function="${escapeXml(functionDefinition)}"`,
        ...(domain ? [`domain="${escapeXml(domain)}"`] : []),
        ...styleAttrs,
    ];

    return `<${tagName} ${attrs.join(" ")} />`;
}

/**
 * Convert a Doenet function curve to PreFigure <graph> or <parametric-curve>.
 * Handles formula, interpolated, and piecewise function definitions.
 * Optionally flips the function (swaps x and y) for inverted rendering.
 *
 * @param args - Standard converter arguments
 * @returns PreFigure XML element(s) or null if conversion fails
 */
function convertFunctionCurve({
    sv,
    handle,
    styleAttrs,
    diagnostics,
    warningPrefix,
    warningPosition,
}: ConverterArgs): string | null {
    const definition = curveDefinitionAtIndex(sv.fDefinitions, 0);

    const parameterBounds = domainBoundsFromStateValues({
        parMin: sv.parMin,
        parMax: sv.parMax,
    });
    if (!parameterBounds) {
        return null;
    }
    // A written range past the function's domain stops at its ends
    // (`curve.function-domain`).
    const curveBounds = boundsWithinDomain(parameterBounds, definition);
    if (!curveBounds || formulaHasNoValue(definition, "x")) {
        return emptyGroup(handle);
    }

    const result = parsedFormulaPiecesFromDefinition({
        definition,
        fallbackVariableName: "x",
        curveBounds,
        diagnostics,
        warningPrefix,
        warningPosition,
        pieceRole: "function",
    });
    if (result?.hasNoValue) {
        return emptyGroup(handle);
    }

    if (
        !validatePiecesResult(
            result,
            diagnostics,
            warningPrefix,
            warningPosition,
            definitionTypeLabel(definition),
        )
    ) {
        return null;
    }

    // After validation check, result is guaranteed to be non-null
    const validResult = result as ParsedFormulaPiecesResult;

    const isParametric = Boolean(sv.flipFunction);
    // PreFigure draws nothing of a graph up an axis from a larger number to a
    // smaller one: it is given the function's negative on the axis turned over.
    const bounds = sv.graphBounds;
    const isTurnedOver =
        !isParametric && bounds !== undefined && bounds[1] > bounds[3];
    const drawn: { parsed: ParsedFormulaDefinition; domain: string }[] = [];
    for (const piece of validResult.pieces) {
        const { parsed, interval } = piece;
        const domains = isParametric
            ? parametricDomains([piece, { values: (t) => t }], interval, sv)
            : graphDomains(piece, sv);
        if (!domains) {
            return null;
        }
        drawn.push(...domains.map((domain) => ({ parsed, domain })));
    }
    if (drawn.length === 0) {
        return emptyGroup(handle);
    }

    const reserveBaseHandle = drawn.length > 1;
    const pieces = drawn.map(({ parsed, domain }, i) =>
        emitCurveElement({
            handle: makePieceHandle(handle, i, reserveBaseHandle),
            styleAttrs,
            parsed: isTurnedOver
                ? { ...parsed, expression: `-(${parsed.expression})` }
                : parsed,
            domain,
            isParametric,
        }),
    );

    const xml = wrapCurvePieces({ handle, pieces });
    return xml !== null && isTurnedOver
        ? inMirroredCoordinates(xml, bounds, { y: true })
        : xml;
}

/**
 * Convert a Doenet parameterized (2D parametric) curve to PreFigure.
 * Processes two function definitions (x and y) as separate dimensions.
 * Generates one <parametric-curve> element for each distinct piece region
 * where both x and y have valid definitions.
 *
 * @param args - Standard converter arguments
 * @returns PreFigure XML element(s) or null if conversion fails
 */
function convertParametricCurve({
    sv,
    handle,
    styleAttrs,
    diagnostics,
    warningPrefix,
    warningPosition,
}: ConverterArgs): string | null {
    const xDefinition = curveDefinitionAtIndex(sv.fDefinitions, 0);
    const yDefinition = curveDefinitionAtIndex(sv.fDefinitions, 1);

    const curveBounds = domainBoundsFromStateValues({
        parMin: sv.parMin,
        parMax: sv.parMax,
    });
    if (!curveBounds) {
        return null;
    }
    if (
        [xDefinition, yDefinition].some((definition) =>
            formulaHasNoValue(definition, "t"),
        )
    ) {
        return emptyGroup(handle);
    }

    const xPiecesResult = parsedFormulaPiecesFromDefinition({
        definition: xDefinition,
        fallbackVariableName: "t",
        curveBounds,
        diagnostics,
        warningPrefix,
        warningPosition,
        pieceRole: "x",
    });
    const yPiecesResult = parsedFormulaPiecesFromDefinition({
        definition: yDefinition,
        fallbackVariableName:
            xPiecesResult?.pieces?.[0]?.parsed.variableName ?? "t",
        curveBounds,
        diagnostics,
        warningPrefix,
        warningPosition,
        pieceRole: "y",
    });
    if (xPiecesResult?.hasNoValue || yPiecesResult?.hasNoValue) {
        return emptyGroup(handle);
    }

    if (
        !validatePiecesResult(
            xPiecesResult,
            diagnostics,
            warningPrefix,
            warningPosition,
            `${definitionTypeLabel(xDefinition)}, ${definitionTypeLabel(yDefinition)}`,
        ) ||
        !validatePiecesResult(
            yPiecesResult,
            diagnostics,
            warningPrefix,
            warningPosition,
            `${definitionTypeLabel(xDefinition)}, ${definitionTypeLabel(yDefinition)}`,
        )
    ) {
        return null;
    }

    // After validation checks, results are guaranteed to be non-null
    const validXPiecesResult = xPiecesResult as ParsedFormulaPiecesResult;
    const validYPiecesResult = yPiecesResult as ParsedFormulaPiecesResult;

    const comparePiecesByIntervalStart = (
        a: ParsedFormulaPiece,
        b: ParsedFormulaPiece,
    ) => {
        if (a.interval.min !== b.interval.min) {
            return a.interval.min - b.interval.min;
        }
        return a.interval.max - b.interval.max;
    };

    const xPieces = [...validXPiecesResult.pieces].sort(
        comparePiecesByIntervalStart,
    );
    const yPieces = [...validYPiecesResult.pieces].sort(
        comparePiecesByIntervalStart,
    );

    const pieceDefinitions: ParametricCurvePieceDefinition[] = [];
    let xIndex = 0;
    let yIndex = 0;
    let overlaps = false;

    // Sweep both sorted piece lists to emit only overlapping interval pairs.
    while (xIndex < xPieces.length && yIndex < yPieces.length) {
        const xPiece = xPieces[xIndex];
        const yPiece = yPieces[yIndex];

        const overlap = intersectIntervals(xPiece.interval, yPiece.interval);
        if (overlap && overlap.min !== overlap.max) {
            const parameterVariable = xPiece.parsed.variableName;
            const xExpression = rewriteExpressionVariable({
                expression: xPiece.parsed.expression,
                fromVariable: xPiece.parsed.variableName,
                toVariable: parameterVariable,
            });
            const yExpression = rewriteExpressionVariable({
                expression: yPiece.parsed.expression,
                fromVariable: yPiece.parsed.variableName,
                toVariable: parameterVariable,
            });
            const domains = parametricDomains([xPiece, yPiece], overlap, sv);
            if (!domains) {
                return null;
            }
            overlaps = true;
            pieceDefinitions.push(
                ...domains.map((domain) => ({
                    parameterVariable,
                    xExpression,
                    yExpression,
                    domain,
                })),
            );
        }

        if (xPiece.interval.max < yPiece.interval.max) {
            xIndex += 1;
        } else if (xPiece.interval.max > yPiece.interval.max) {
            yIndex += 1;
        } else {
            xIndex += 1;
            yIndex += 1;
        }
    }

    if (pieceDefinitions.length === 0) {
        // With no value anywhere in the graph, there is nothing to draw.
        return overlaps ? emptyGroup(handle) : null;
    }

    const reserveBaseHandle = pieceDefinitions.length > 1;
    const pieces = pieceDefinitions.map(
        ({ parameterVariable, xExpression, yExpression, domain }, index) => {
            const pieceHandle = makePieceHandle(
                handle,
                index,
                reserveBaseHandle,
            );
            const functionDefinition = `${pieceHandle}_r(${parameterVariable})=(${xExpression},${yExpression})`;
            const attrs = [
                `at="${escapeXml(pieceHandle)}"`,
                `function="${escapeXml(functionDefinition)}"`,
                `domain="${escapeXml(domain)}"`,
                ...styleAttrs,
            ];

            return `<parametric-curve ${attrs.join(" ")} />`;
        },
    );

    return wrapCurvePieces({
        handle,
        pieces,
    });
}

/**
 * Convert a Doenet Bezier curve using the same explicit parametric function
 * definitions used by the Doenet renderer. This yields cubic piece geometry
 * parity with Doenet rather than relying on a renderer-side spline fit.
 *
 * @param args - Standard converter arguments
 * @returns PreFigure <parametric-curve> element(s) or null if conversion fails
 */
function convertBezierCurve(args: ConverterArgs): string | null {
    return convertParametricCurve(args);
}

/**
 * Converts Doenet curve descendants into native PreFigure curve-family tags.
 *
 * Routes curve conversion based on curve type:
 * - "function" → <graph> or <parametric-curve> (if flipped)
 * - "parameterization" → <parametric-curve> (2D parametric)
 * - "bezier" → <parametric-curve> piece(s) from explicit cubic definitions
 *
 * Also handles warnings for unsupported labels and diagnostics for incomplete
 * geometry (non-finite domains, invalid data).
 *
 * @param args - Converter arguments containing state values, diagnostics, etc.
 * @returns PreFigure XML element(s) or null if the curve cannot be converted
 */
export function convertCurveToPrefigure(args: ConverterArgs): string | null {
    const { sv } = args;

    warnCurveLabelOmitted({
        label: sv.label,
        labelHasLatex: sv.labelHasLatex,
        diagnostics: args.diagnostics,
        warningPrefix: args.warningPrefix,
        warningPosition: sv.labelWrittenAt ?? args.warningPosition,
    });

    if (sv.curveType === "function") {
        return convertFunctionCurve(args);
    }

    if (sv.curveType === "parameterization") {
        return convertParametricCurve(args);
    }

    if (sv.curveType === "bezier") {
        return convertBezierCurve(args);
    }

    return null;
}
