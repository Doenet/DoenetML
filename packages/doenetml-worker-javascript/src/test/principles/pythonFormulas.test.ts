/** The self-tests of reading a PreFigure diagram's formulas
 * (`./pythonFormulas.ts`). */
import { describe, expect, it } from "vitest";
import { NoValue, readFormula, readFunction } from "./pythonFormulas";

const value = (text: string, x = 0) => readFormula(text)({ x });

describe("a formula in a PreFigure diagram", () => {
    it.each([
        ["1 + 2*3", 7],
        ["(1 + 2)*3", 9],
        ["10 - 3 - 2", 5],
        ["8/4/2", 1],
        // A power is read from the right, before a sign ahead of it.
        ["2^3^2", 512],
        ["-2^2", -4],
        ["(-2)^2", 4],
        ["2^-1", 0.5],
        ["-3*-2", 6],
        [".5 + 1.5e2 + 2e-1", 150.7],
    ])("is worked out as Python does: %s", (text, expected) => {
        expect(value(text)).toBeCloseTo(expected, 12);
    });

    it.each([
        ["sin(pi/2)", 1],
        ["ln(e)", 1],
        ["atan(inf)", Math.PI / 2],
        ["log(e)", 1],
        ["log(8, 2)", 3],
        ["log10(1000)", 3],
        ["sqrt(9) + cbrt(8)", 5],
        ["atan2(1, 1)", Math.PI / 4],
        ["max(1, 3, 2) - min(4, 2)", 1],
        ["sec(0) + csc(pi/2) + cot(pi/4)", 3],
        ["gamma(5)", 24],
        ["erf(0.5)", 0.5204998778],
        ["cos(0)", 1],
        ["tan(pi/4)", 1],
        ["asin(1)", Math.PI / 2],
        ["acos(0)", Math.PI / 2],
        ["atan(1)", Math.PI / 4],
        ["exp(1)", Math.E],
        ["sinh(1)", (Math.E - 1 / Math.E) / 2],
        ["cosh(1)", (Math.E + 1 / Math.E) / 2],
        ["tanh(0.5)", 0.46211715726],
        ["asinh(sinh(2))", 2],
        ["acosh(cosh(2))", 2],
        ["atanh(tanh(0.5))", 0.5],
        ["ceil(1.2) + floor(1.8)", 3],
        ["round(2.4) + round(-1.6)", 0],
        // A half goes to the even number.
        ["round(0.5) + round(1.5) + round(-2.5)", 0],
        ["copysign(2, -3)", -2],
        ["copysign(2, 0)", 2],
        ["copysign(2, -0.0)", -2],
        ["copysign(floor(abs(-2.5) + 0.5), -2.5)", -3],
    ])("has the functions PreFigure does: %s", (text, expected) => {
        expect(value(text)).toBeCloseTo(expected, 9);
    });

    it("has its variables, before a constant of the same name, and pairs", () => {
        expect(readFormula("e*gamma_")({ e: 2, gamma_: 5 })).toBe(10);
        expect(readFunction("c_0_r(t)=(3*t,t^2)")).toMatchObject({
            name: "c_0_r",
        });
        expect(readFunction("c_0_r(t)=(3*t,t^2)").at(2)).toEqual([6, 4]);
        expect(readFunction("f(x, y)=x - 2*y").at(5, 1)).toBe(3);
        // A complex number in Python, which PreFigure 0.7.6 can't draw.
        expect(value("x^(1/3)", -8)).toBeNaN();
    });

    it("takes the first of max and min, and powers of 1, as Python does", () => {
        // `x/x` is `NaN` at 0.
        expect(value("max(2, x/x) + min(3, x/x)")).toBe(5);
        expect(value("max(x/x, 2)")).toBeNaN();
        expect(value("1^(1/x) + (-1)^(1/x) + 1^(x/x)")).toBe(3);
    });

    it("has vectors, by numbers, and calls the functions defined before it", () => {
        const f = readFunction("f(x,y)=(3*x,4*y)");
        const unit = readFunction("u(v)=normalize(v/max(abs(v)))");
        const defined = new Map([f, unit].map(({ name, at }) => [name, at]));
        const at = (text: string) =>
            readFunction(`g(x,y)=${text}`, defined).at(1, -1);
        expect(at("f(2*x,y)")).toEqual([6, -4]);
        expect(at("f(x,y)/2 + 1")).toEqual([2.5, -1]);
        expect(at("2*f(x,y)")).toEqual([6, -8]);
        expect(at("u(f(x,y))")).toEqual([
            expect.closeTo(0.6, 12),
            expect.closeTo(-0.8, 12),
        ]);
        // One of no length has no direction.
        expect(at("u(f(0,0))")).toEqual([NaN, NaN]);
        // Nor has one whose squares are 0 or infinite.
        expect(at("normalize((1e200,1))")).toEqual([0, 0]);
        expect(at("normalize((1e-200,0))")).toEqual([Infinity, NaN]);
        expect(() => at("h(x)")).toThrow(/can't read/);
    });

    it.each([
        "sqrt(x)",
        "ln(x + 1)",
        "log10(x)",
        "asin(2*x)",
        "exp(-1000*x)",
        "csc(x + 1)",
        "floor(1/(x + 1))",
        "round((x + 1)/(x + 1))",
    ])("has no value where Python's function raises an error: %s", (text) => {
        expect(() => value(text, -1)).toThrow(NoValue);
    });

    it.each([
        "1 +",
        "$",
        "(1",
        "1)",
        "2 3",
        "sign(x)",
        "y",
        "x**2",
        "",
        "toString(1)",
        "sin()",
        "(1,2)^2",
        "sin((1,2))",
        "normalize(1)",
        "round(1.25, 1)",
        "1e999",
    ])("is an error where PreFigure can't read it: %s", (text) => {
        expect(() => value(text)).toThrow();
    });

    it("is of a function with a name and variables", () => {
        expect(() => readFunction("x^2")).toThrow(/not a function/);
    });
});
