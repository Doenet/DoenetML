/**
 * What a `<slopeField>`, a `<vectorField>` and a `<pegboard>` draw in a
 * graph, as the cases check it (`renders` in `docs/principles/README.md`):
 * marks or pegs at the points of a lattice, `dx` by `dy`, through
 * (`xOffset`, `yOffset`). Both cores send the lattice and, for a field, the
 * definitions of its function (`fDefinitions`), which their renderers
 * evaluate at each point of the lattice in view (`slopeField.tsx`,
 * `vectorField.tsx` and `fieldGeometry.ts` on the JavaScript core, the
 * prototype's `graph-field.tsx` on the cells core).
 */
import {
    createFunctionFromDefinition,
    type HeadlessFlatDastElement,
} from "@doenet/utils";

/** The mark a field draws at a point: a slope field's slope there, infinite for
 * an upright mark; a vector field's vector; `null` where it draws none (its
 * function has no value there, or its marks no length); a sentence for a point
 * that isn't on its lattice. */
export type FieldMarks = (
    x: number,
    y: number,
) => number | [number, number] | null | string;

export type LatticeDescription = {
    kind: string;
    /** `null` for one that isn't a number. */
    dx: number | null;
    dy: number | null;
    xOffset: number | null;
    yOffset: number | null;
};
export type FieldDescription = LatticeDescription & {
    /** A mark's length in pixels: a vector field's longest. */
    markLength: number | null;
    /** The most marks it draws. */
    maxMarks: number | null;
    /** A vector field's: whether its vectors are all drawn as long. */
    normalize?: boolean;
    marks: FieldMarks;
};

const LATTICE_FIELDS = ["kind", "dx", "dy", "xOffset", "yOffset"];
/** The fields a `renders` check may name for these. */
export const FIELD_FIELDS = new Set([
    ...LATTICE_FIELDS,
    "markLength",
    "maxMarks",
    "normalize",
    "marks",
]);

function numberOrNull(value: unknown): number | null {
    return typeof value === "number" && Number.isFinite(value) ? value : null;
}

/** One output of a field's function: its value at a point, `null` where it has
 * none, or an infinite one where not `infinite`. Both cores' renderers draw an
 * upright mark at an infinite slope (slopeField.marks) and no arrow at a
 * vector with an infinite part. A function of one input ignores `y`: the
 * second argument of one is another setting, not an input. */
function outputOf(
    definition: any,
    infinite: boolean,
): ((x: number, y: number) => number | null) | null {
    if (typeof definition?.functionType !== "string") return null;
    let f: (...args: number[]) => unknown;
    try {
        f = createFunctionFromDefinition(definition);
    } catch {
        return null;
    }
    return (x, y) => {
        try {
            const value = definition.numInputs > 1 ? f(x, y) : f(x);
            return infinite && Math.abs(value as number) === Infinity
                ? (value as number)
                : numberOrNull(value);
        } catch {
            return null;
        }
    };
}

/** Whether `value` is a whole number of steps of `step` from `offset`. */
function onLattice(value: number, step: number, offset: number): boolean {
    const steps = (value - offset) / step;
    return Math.abs(steps - Math.round(steps)) < 1e-9;
}

/** What `element` draws, `null` for one that is none of these. */
export function describeField(
    element: HeadlessFlatDastElement,
): LatticeDescription | FieldDescription | null {
    const kind = element.name;
    const vector = kind === "vectorField";
    if (kind !== "pegboard" && kind !== "slopeField" && !vector) return null;
    const props = (element.data?.props ?? {}) as Record<string, any>;
    const lattice: LatticeDescription = {
        kind,
        dx: numberOrNull(props.dx),
        dy: numberOrNull(props.dy),
        // The cells core sends a field's as `xoffset` and `yoffset`.
        xOffset: numberOrNull(props.xOffset ?? props.xoffset),
        yOffset: numberOrNull(props.yOffset ?? props.yoffset),
    };
    if (kind === "pegboard") return lattice;
    const outputs: ReturnType<typeof outputOf>[] =
        props.haveFunction === true && Array.isArray(props.fDefinitions)
            ? props.fDefinitions.map((d) => outputOf(d, !vector))
            : [];
    const { dx, dy, xOffset, yOffset } = lattice;
    const markLength = numberOrNull(props.markLength);
    return {
        ...lattice,
        markLength,
        maxMarks: numberOrNull(props.maxMarks),
        ...(vector ? { normalize: props.normalize === true } : {}),
        marks: (x, y) => {
            if (!dx || !dy || xOffset === null || yOffset === null) return null;
            if (!onLattice(x, dx, xOffset) || !onLattice(y, dy, yOffset)) {
                return "it isn't a point of its lattice";
            }
            // Marks of no length, or of one that isn't a number, aren't drawn.
            if (!markLength) return null;
            const values = outputs.map((f) => f?.(x, y) ?? null);
            if (!vector) return values[0] ?? null;
            const [u, v] = values;
            // An arrow of no length isn't drawn.
            if (u == null || v == null || (u === 0 && v === 0)) return null;
            return [u, v];
        },
    };
}

/** What a case writes for a slope field's upright mark, as at an infinite
 * slope of either sign. */
const UPRIGHT = "upright";

/** Whether `want` is a list of marks, each `[x, y, mark]`: a slope,
 * `upright`, a vector `[u, v]`, or `null` for none drawn there. */
export function isMarkList(want: unknown): boolean {
    const numbers = (list: unknown[]) =>
        list.every((n) => typeof n === "number" && Number.isFinite(n));
    return (
        Array.isArray(want) &&
        want.every(
            (m) =>
                Array.isArray(m) &&
                m.length === 3 &&
                numbers(m.slice(0, 2)) &&
                (m[2] === null ||
                    m[2] === UPRIGHT ||
                    numbers([m[2]]) ||
                    (Array.isArray(m[2]) &&
                        m[2].length === 2 &&
                        numbers(m[2]))),
        )
    );
}

/** How the marks drawn differ from `want` (`isMarkList`), each compared to
 * within 1e-9 (1e-9 of its size, for a number larger than 1). */
export function marksDifferences(want: unknown, marks: FieldMarks): string[] {
    if (!isMarkList(want)) return ["marks is not a list of marks [x, y, mark]"];
    const near = (a: number, b: number) =>
        Math.abs(a - b) <= 1e-9 * Math.max(1, Math.abs(a));
    const written = (mark: unknown) =>
        mark === null
            ? "none"
            : mark === UPRIGHT || Math.abs(mark as number) === Infinity
              ? "an upright mark"
              : JSON.stringify(mark);
    const differences: string[] = [];
    for (const [x, y, mark] of want as [
        number,
        number,
        number | typeof UPRIGHT | [number, number] | null,
    ][]) {
        const got = marks(x, y);
        const same =
            typeof mark === "number" && typeof got === "number"
                ? near(mark, got)
                : Array.isArray(mark) && Array.isArray(got)
                  ? near(mark[0], got[0]) && near(mark[1], got[1])
                  : mark === UPRIGHT
                    ? Math.abs(got as number) === Infinity
                    : mark === got;
        if (same) continue;
        differences.push(
            typeof got === "string"
                ? `marks: at (${x}, ${y}): ${got}`
                : `marks: at (${x}, ${y}) it draws ${written(got)}, expected ${written(mark)}`,
        );
    }
    return differences;
}
