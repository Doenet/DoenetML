/**
 * A reference check's `value` (`docs/principles/README.md`, "Cases"),
 * compared in a form both cores share, from the components a reference makes
 * (`./referenceChecks.ts`) and their `value` properties, which each
 * core writes its own way (the JavaScript core a math as a tree, the cells
 * core as text):
 *
 * - a number at full precision (a difference of at most 1e-12, or 1e-12
 *   of its size when that is more than 1), an infinity only as itself;
 * - a math, written as text, compared as math through math-expressions
 *   (a point's coordinates as a tuple, whether a core gives them as a tree
 *   or one entry each, compared entry by entry); a math with a unit
 *   (`$10`, `10%`) matches only a math with the same units, and never a
 *   number, since math-expressions
 *   evaluates `$10` to `10` and `10%` to `0.1`, and has `10%` equal `0.1`;
 *   a math that is a number (an entry of a point's coordinates, `0`,
 *   `3/2`) is equal to one within a number's tolerance too, so a rounding
 *   error a core leaves near `0` matches, as it does in a number;
 * - a boolean, and a text (or a label's), as they are;
 * - a list entry by entry: each component the reference makes, or each
 *   entry of the one value it makes.
 */
import me from "math-expressions";
import type { MadeComponent } from "./referenceChecks";

/** What a reference made, as compared: each component's type and value,
 * as `readReference` reads them, or `showReference` gives them. */
type Made = Pick<MadeComponent, "componentType" | "value">;

/** The operators a math-expressions tree starts with. */
const OPERATORS = new Set(
    "+ - * / ^ tuple vector list matrix apply prime = < > le ge ne and or not union intersect interval set in notin subset angle unit binom ldots".split(
        " ",
    ),
);

/** Whether an array is a math-expressions tree (`["vector", 2, 3]`), not
 * a list of entries (`[2, 3]`, `["x", "y"]`). */
function isTree(value: unknown[]): boolean {
    return typeof value[0] === "string" && OPERATORS.has(value[0]);
}

/** A value as math-expressions reads it: a tree, a number or text. */
function asMath(value: unknown): any | null {
    try {
        if (Array.isArray(value) && value.length > 0 && !isTree(value)) {
            // Coordinates, one per entry (a point's `coords` on the cells
            // core): a tuple of them.
            const entries = value.map((entry) => asMath(entry)?.tree);
            if (entries.some((entry) => entry === undefined)) return null;
            return me.fromAst(["tuple", ...entries]);
        }
        if (typeof value === "number" || Array.isArray(value)) {
            return me.fromAst(value);
        }
        if (typeof value === "string" && value.trim() !== "") {
            return me.fromText(value);
        }
    } catch {
        // Not a math.
    }
    return null;
}

/** The unit symbols math-expressions reads: `$` before its value, `%` and
 * `deg` (`\circ` in LaTeX) after it; `circ` only in a tree built by hand. */
const UNIT_SYMBOLS = new Set(["$", "%", "deg", "circ"]);

/** The units in a math-expressions tree, each once, sorted:
 * `["unit", "$", 10]` has `$` written before its value, `["unit", 10, "%"]`
 * has `%` after it. The value may be a symbol too (`["unit", "$", "x"]`), so
 * the unit is the operand that is a unit symbol, as math-expressions reads
 * it. Each unit is counted once, so `$10 + $5` has the units of `$15`, which
 * math-expressions has equal to it. */
function unitsOf(tree: unknown): string[] {
    if (!Array.isArray(tree)) return [];
    const units = tree.slice(1).flatMap((entry) => unitsOf(entry));
    if (tree[0] === "unit") {
        const unit = tree
            .slice(1)
            .find(
                (entry): entry is string =>
                    typeof entry === "string" && UNIT_SYMBOLS.has(entry),
            );
        if (unit !== undefined) units.push(unit);
    }
    return [...new Set(units)].sort();
}

/** `value` as a number, if it is one: a math with a unit isn't. */
function asNumber(value: unknown): number | null {
    if (typeof value === "number") return value;
    const math = asMath(value);
    if (math && unitsOf(math.tree).length > 0) return null;
    const n = math?.evaluate_to_constant?.();
    return typeof n === "number" ? n : null;
}

/** The operators of a point's coordinates, which math-expressions has
 * equal to each other: `(2, 3)` is a tuple, a point's `coords` on the
 * JavaScript core a vector. */
const COORDINATES = new Set(["tuple", "vector"]);

/** Whether two math-expressions trees are equal as math. Coordinates are
 * compared entry by entry: math-expressions' `equals` has a tuple with a
 * decimal entry unequal to the same tuple (`(2, 1.5)` read from text
 * against `["vector", 2, 1.5]`, or `(2, 3/2)` against `(2, 1.5)`), though
 * it has each entry equal. Each side is made from its tree alone
 * (`fromAst`), so how it was read doesn't count. */
function sameMath(want: unknown, got: unknown): boolean {
    if (
        Array.isArray(want) &&
        Array.isArray(got) &&
        COORDINATES.has(want[0]) &&
        COORDINATES.has(got[0])
    ) {
        return (
            want.length === got.length &&
            want.slice(1).every((entry, i) => sameMath(entry, got[i + 1]))
        );
    }
    if (closeNumbers(want, got)) return true;
    try {
        return me.fromAst(got).equals(me.fromAst(want));
    } catch {
        return false;
    }
}

/** A math-expressions tree's value, when it is a finite number with no
 * unit (`3/2`, `pi`), else `null`. */
function finiteNumber(tree: unknown): number | null {
    if (unitsOf(tree).length > 0) return null;
    try {
        const n = me.fromAst(tree).evaluate_to_constant();
        return typeof n === "number" && Number.isFinite(n) ? n : null;
    } catch {
        return null;
    }
}

/** Whether two trees are numbers within the tolerance a number gets (a
 * difference of at most 1e-12, or 1e-12 of its size when that is more
 * than 1). math-expressions' `equals` has its own, which is relative: it
 * has `1.2e-16` equal to `0` but not `1e-15`, so a coordinate a core leaves
 * a rounding error off `0` (a point turned about a center, `100 cos(π/2)`)
 * would fail as math where it passes as a number. */
function closeNumbers(want: unknown, got: unknown): boolean {
    const w = finiteNumber(want);
    const g = finiteNumber(got);
    return (
        w !== null &&
        g !== null &&
        Math.abs(g - w) <= 1e-12 * Math.max(1, Math.abs(w))
    );
}

/** Whether one value the reference made is `expected`. */
function sameValue(
    expected: unknown,
    actual: unknown,
    componentType: string,
): boolean {
    if (actual === undefined || actual === null) return false;
    if (typeof expected === "boolean") return actual === expected;
    if (typeof expected === "number") {
        const n = asNumber(actual);
        // An infinity is only itself: the tolerance of one is infinite.
        if (!Number.isFinite(expected)) return n === expected;
        return (
            n !== null &&
            (n === expected ||
                Math.abs(n - expected) <=
                    1e-12 * Math.max(1, Math.abs(expected)))
        );
    }
    if (typeof expected === "string") {
        if (
            componentType === "text" ||
            componentType === "label" ||
            typeof actual === "boolean"
        ) {
            return String(actual) === expected;
        }
        const want = asMath(expected);
        const got = asMath(actual);
        return (
            want !== null &&
            got !== null &&
            unitsOf(want.tree).join(" ") === unitsOf(got.tree).join(" ") &&
            sameMath(want.tree, got.tree)
        );
    }
    return false;
}

/** A value as text for a failure: JSON, but with `NaN` and the infinities
 * written as themselves, not as JSON's `null`. */
export function describeValue(value: unknown): string {
    return JSON.stringify(value, (_key, v) =>
        typeof v === "number" && !Number.isFinite(v) ? String(v) : v,
    );
}

/** What the reference made, as text for a failure. */
export function describeMade(made: Made[]): string {
    return describeValue(
        made.map((m) =>
            m.value === undefined
                ? `<${m.componentType}> with no value`
                : m.value,
        ),
    );
}

/** Whether the components a reference made have the value `expected`. */
export function valueMatches(expected: unknown, made: Made[]): boolean {
    if (Array.isArray(expected)) {
        // A list: entry by entry, over the components made, or over the
        // entries of the one value made.
        const entries: { value: unknown; componentType: string }[] =
            made.length === 1 &&
            /(^l|L)ist$/.test(made[0].componentType) &&
            Array.isArray(made[0].value)
                ? (made[0].value as unknown[]).map((value) => ({
                      value,
                      componentType: "math",
                  }))
                : made;
        return (
            entries.length === expected.length &&
            expected.every((e, i) =>
                sameValue(e, entries[i].value, entries[i].componentType),
            )
        );
    }
    return (
        made.length === 1 &&
        sameValue(expected, made[0].value, made[0].componentType)
    );
}
