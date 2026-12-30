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

/** A number, or a pair of them. A power that has no real value, such as
 * `(-8)^(1/3)`, is a complex number in Python: `NaN` here. */
export type FormulaValue = number | number[];
type Names = Record<string, FormulaValue>;
type Formula = (names: Names) => FormulaValue;

const number = (value: FormulaValue): number => {
    if (typeof value !== "number") throw Error("a pair where a number goes");
    return value;
};

const FUNCTIONS: Record<string, (...args: number[]) => number> = {
    ...Object.fromEntries(
        (
            "sin cos tan asin acos atan sinh cosh tanh asinh acosh atanh " +
            "exp log10 sqrt cbrt abs floor ceil max min atan2"
        )
            .split(" ")
            .map((name) => [name, (Math as any)[name]]),
    ),
    ln: Math.log,
    log: (x, base) =>
        base === undefined ? Math.log(x) : Math.log(x) / Math.log(base),
    sec: (x) => 1 / Math.cos(x),
    csc: (x) => 1 / Math.sin(x),
    cot: (x) => 1 / Math.tan(x),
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

/** The formula written `text`. One that isn't a formula, or that calls a
 * function PreFigure doesn't have, is an error. */
export function readFormula(text: string): Formula {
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
            const [left, right, by] = [value, part(), op];
            value = (names) => {
                const a = number(left(names));
                const b = number(right(names));
                return by === "+"
                    ? a + b
                    : by === "-"
                      ? a - b
                      : by === "*"
                        ? a * b
                        : a / b;
            };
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
        return (names) => number(base(names)) ** number(exponent(names));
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
            const call = Object.hasOwn(FUNCTIONS, token)
                ? FUNCTIONS[token]
                : fail();
            return (names) => {
                const values = args.map((arg) => number(arg(names)));
                const value = call(...values);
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
 * number given. */
export function readFunction(text: string): {
    name: string;
    at: (...values: number[]) => FormulaValue;
} {
    const [, name, variables, formula] =
        text.match(/^(\w+)\(([\w, ]+)\)=(.*)$/s) ?? [];
    if (formula === undefined) throw Error(`not a function: ${text}`);
    const names = variables.split(",").map((variable) => variable.trim());
    const value = readFormula(formula);
    return {
        name,
        at: (...values) =>
            value(Object.fromEntries(names.map((n, i) => [n, values[i]]))),
    };
}
