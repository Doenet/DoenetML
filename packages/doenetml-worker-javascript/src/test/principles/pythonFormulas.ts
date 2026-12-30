/**
 * What a formula in a PreFigure diagram is at a point, so that a check can say
 * where a curve goes (`./prefigureGraphs.ts`) and not how its formula is
 * written. PreFigure reads a formula as Python, with `^` for `**` and the names
 * of Python's `math`: `sin(pi*x)`, `copysign(1, x)`, `(3*t,t^2)`.
 */
import me from "math-expressions";

/** Thrown for a function with no value at a number, where Python's raises an
 * error: `sqrt(-1)`, `ln(0)`, `exp(1000)`. */
export class NoValue extends Error {}
/** That error where a function divides by 0, such as `csc(0)`: PreFigure draws
 * an upright mark for it in a slope field. */
export class DividesByZero extends NoValue {}

/** A number, or a pair of them. A power that has no real value, such as
 * `(-8)^(1/3)`, is a complex number in Python: `NaN` here. */
export type FormulaValue = number | number[];
/** A function the diagram defines, for the formulas after it to call. */
export type DefinedFunction = (...values: FormulaValue[]) => FormulaValue;
type Names = Record<string, FormulaValue>;
type Formula = (names: Names) => FormulaValue;

const number = (value: FormulaValue): number => {
    if (typeof value !== "number") throw Error("a pair where a number goes");
    return value;
};

/** `by` of two numbers, or of each part of a vector and a number. */
function each(
    a: FormulaValue,
    b: FormulaValue,
    by: (a: number, b: number) => number,
): FormulaValue {
    if (typeof a !== "number") return a.map((part) => by(part, number(b)));
    if (typeof b !== "number") return b.map((part) => by(a, part));
    return by(a, b);
}

/** One over `value`, which a function of Python's worked out. */
function oneOver(value: number): number {
    if (value === 0) throw new DividesByZero("1/0");
    return 1 / value;
}

/** Python's `max` and `min`: the first number, or a later one that `isPast` it.
 * None is past `NaN`, nor `NaN` past any, so that `max(0, NaN)` is 0. */
const furthest =
    (isPast: (a: number, b: number) => boolean) =>
    (...values: number[]) =>
        values.reduce((most, value) => (isPast(value, most) ? value : most));
const max = furthest((a, b) => a > b);
const min = furthest((a, b) => a < b);

/** A function that makes a number whole, which Python can't an infinity or
 * `NaN`. With a second number, as `round` may have in Python, it is an error:
 * neither core writes one. */
const whole = (by: (x: number) => number) => (x: number, places?: number) => {
    if (places !== undefined) throw Error("rounding to a number of places");
    if (!Number.isFinite(x)) throw new NoValue(`a whole number of ${x}`);
    return by(x);
};

/** A power, which is 1 of 1 whatever the exponent, and of -1 to an infinity. */
const power = (base: number, exponent: number): number =>
    base === 1 || (base === -1 && Math.abs(exponent) === Infinity)
        ? 1
        : base ** exponent;

/** The length NumPy has for a vector: 0 or infinite for one whose square is. */
export const lengthOf = (v: number[]): number =>
    Math.sqrt(v.reduce((sum, part) => sum + part * part, 0));

/** What NumPy's functions are of a vector, those a diagram gives one to. */
const OF_VECTORS: Record<string, (v: number[]) => FormulaValue> = {
    abs: (v) => v.map(Math.abs),
    max: (v) => max(...v),
    normalize: (v) => v.map((part) => (1 / lengthOf(v)) * part),
};

const FUNCTIONS: Record<string, (...args: number[]) => number> = {
    ...Object.fromEntries(
        (
            "sin cos tan asin acos atan sinh cosh tanh asinh acosh atanh " +
            "exp log10 sqrt cbrt abs atan2"
        )
            .split(" ")
            .map((name) => [name, (Math as any)[name]]),
    ),
    ln: Math.log,
    // A half goes to the even number.
    round: whole((x) => {
        const near = Math.round(x);
        return near - x === 0.5 && near % 2 !== 0 ? near - 1 : near;
    }),
    floor: whole(Math.floor),
    ceil: whole(Math.ceil),
    max,
    min,
    log: (x, base) =>
        base === undefined ? Math.log(x) : Math.log(x) / Math.log(base),
    sec: (x) => 1 / Math.cos(x),
    csc: (x) => oneOver(Math.sin(x)),
    cot: (x) => oneOver(Math.tan(x)),
    copysign: (size, sign) =>
        Math.abs(size) * (sign < 0 || Object.is(sign, -0) ? -1 : 1),
    gamma: (x) => (me as any).math.gamma(x),
    erf: (x) => (me as any).math.erf(x),
};
const CONSTANTS: Record<string, number> = {
    pi: Math.PI,
    e: Math.E,
    inf: Infinity,
};

const OPERATORS: Record<string, (a: number, b: number) => number> = {
    "+": (a, b) => a + b,
    "-": (a, b) => a - b,
    "*": (a, b) => a * b,
    "/": (a, b) => a / b,
};

/** The formula written `text`. One that isn't a formula, or that calls a
 * function neither PreFigure nor the diagram has, is an error. */
export function readFormula(
    text: string,
    defined: Map<string, DefinedFunction> = new Map(),
): Formula {
    const tokens =
        text.match(
            /\d+\.?\d*(?:e[+-]?\d+)?|\.\d+(?:e[+-]?\d+)?|[A-Za-z_]\w*|\S/gi,
        ) ?? [];
    let at = 0;
    const take = (...wanted: string[]) =>
        wanted.includes(tokens[at]) ? tokens[at++] : undefined;
    const fail = (): never => {
        throw Error(`a formula PreFigure can't read: ${text}`);
    };

    /** Things joined by operators, from left to right. */
    function joined(part: () => Formula, ...operators: string[]): Formula {
        let value = part();
        for (let op = take(...operators); op; op = take(...operators)) {
            const [left, right, by] = [value, part(), OPERATORS[op]];
            value = (names) => each(left(names), right(names), by);
        }
        return value;
    }
    const sum = (): Formula => joined(() => joined(signed, "*", "/"), "+", "-");
    function signed(): Formula {
        if (take("-")) {
            const value = signed();
            return (names) => -number(value(names));
        }
        const base = atom();
        if (!take("^")) return base;
        // A power binds tighter than a sign before it, and not one after it.
        const exponent = signed();
        return (names) => power(number(base(names)), number(exponent(names)));
    }
    /** What parentheses hold, after the first of them. */
    function listed(): Formula[] {
        const parts = [sum()];
        while (take(",")) parts.push(sum());
        if (!take(")")) fail();
        return parts;
    }
    function atom(): Formula {
        const token = tokens[at++] ?? fail();
        if (token === "(") {
            const parts = listed();
            return parts.length === 1
                ? parts[0]
                : (names) => parts.map((part) => number(part(names)));
        }
        if (/^[\d.]/.test(token)) {
            const value = Number(token);
            return Number.isFinite(value) ? () => value : fail();
        }
        if (!/^\w/.test(token)) fail();
        if (take("(")) {
            const args = listed();
            const own = defined.get(token);
            if (own) return (names) => own(...args.map((arg) => arg(names)));
            const ofVector = Object.hasOwn(OF_VECTORS, token)
                ? OF_VECTORS[token]
                : undefined;
            const call = Object.hasOwn(FUNCTIONS, token)
                ? FUNCTIONS[token]
                : undefined;
            if (!call && !ofVector) fail();
            return (names) => {
                const given = args.map((arg) => arg(names));
                if (ofVector && Array.isArray(given[0])) {
                    return ofVector(given[0]);
                }
                const values = given.map(number);
                const value = call ? call(...values) : fail();
                if (
                    (!Number.isFinite(value) &&
                        values.every(Number.isFinite)) ||
                    (Number.isNaN(value) && !values.some(Number.isNaN))
                ) {
                    throw new NoValue(`${token}(${values.join(", ")})`);
                }
                return value;
            };
        }
        return (names) => names[token] ?? CONSTANTS[token] ?? fail();
    }

    const formula = sum();
    return at === tokens.length ? formula : fail();
}

/** The function written `name(x)=formula`: its name, and its value at each
 * number given. Its formula may call the functions `defined`. */
export function readFunction(
    text: string,
    defined?: Map<string, DefinedFunction>,
): {
    name: string;
    at: DefinedFunction;
} {
    const [, name, variables, formula] =
        text.match(/^(\w+)\(([\w, ]+)\)=(.*)$/s) ?? [];
    if (formula === undefined) throw Error(`not a function: ${text}`);
    const names = variables.split(",").map((variable) => variable.trim());
    const value = readFormula(formula, defined);
    return {
        name,
        at: (...values) =>
            value(Object.fromEntries(names.map((n, i) => [n, values[i]]))),
    };
}
