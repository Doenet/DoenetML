import { describe, expect, it } from "vitest";
import { describeMade, valueMatches } from "./values";

const made = (componentType: string, value?: unknown) => ({
    componentIdx: 1,
    componentType,
    ...(value === undefined ? {} : { value }),
});

describe("A reference check's value", () => {
    it("a number, at full precision, as a number or as a math's value", () => {
        expect(valueMatches(32.252609, [made("number", 32.252609)])).eq(true);
        expect(valueMatches(32.252609, [made("math", 32)])).eq(false);
        expect(valueMatches(3, [made("math", "3")])).eq(true);
        expect(valueMatches(0.3, [made("number", 0.1 + 0.2)])).eq(true);
    });

    it("a math, compared as math, from a tree, text or coordinates", () => {
        expect(valueMatches("(2,3)", [made("coords", ["vector", 2, 3])])).eq(
            true,
        );
        expect(valueMatches("(2,3)", [made("point", [2, 3])])).eq(true);
        expect(valueMatches("(2,3)", [made("point", ["2", "3"])])).eq(true);
        expect(valueMatches("x+x", [made("math", "2x")])).eq(true);
        expect(valueMatches("(2,3)", [made("point", [2, 4])])).eq(false);
    });

    it("an infinity, only as itself", () => {
        expect(valueMatches(Infinity, [made("number", Infinity)])).eq(true);
        expect(valueMatches(Infinity, [made("number", -Infinity)])).eq(false);
        expect(valueMatches(Infinity, [made("number", 5)])).eq(false);
        expect(valueMatches(Infinity, [made("number", 1e300)])).eq(false);
        expect(valueMatches(-Infinity, [made("number", Infinity)])).eq(false);
        expect(valueMatches(Infinity, [made("math", "∞")])).eq(true);
    });

    it("a point with a decimal coordinate, entry by entry", () => {
        // math-expressions' `equals` has the tuple `(2,1.5)` read from
        // text unequal to the same tuple as a tree; entry by entry, equal.
        for (const value of [
            ["vector", 2, 1.5],
            ["tuple", 2, 1.5],
            [2, 1.5],
            ["2", "1.5"],
            "(2,1.5)",
        ]) {
            expect(valueMatches("(2,1.5)", [made("point", value)])).eq(true);
            expect(valueMatches("(2,3/2)", [made("point", value)])).eq(true);
            expect(valueMatches("(2,1.25)", [made("point", value)])).eq(false);
            expect(valueMatches("(2,1.5,0)", [made("point", value)])).eq(false);
        }
        // a tuple is not a list, nor coordinates of another length
        expect(valueMatches("(2,1.5)", [made("math", ["list", 2, 1.5])])).eq(
            false,
        );
        expect(valueMatches("2,1.5", [made("point", ["vector", 2, 1.5])])).eq(
            false,
        );
        expect(valueMatches("(2,1.5)", [made("point", ["vector", 2])])).eq(
            false,
        );
        expect(valueMatches("(x,1.5)", [made("point", ["x", 1.5])])).eq(true);
        expect(valueMatches("(y,1.5)", [made("point", ["x", 1.5])])).eq(false);
        expect(
            valueMatches(
                ["(2,1.5)", "(0.5,1)"],
                [made("point", ["vector", 2, 1.5]), made("point", [0.5, 1])],
            ),
        ).eq(true);
    });

    it("a coordinate a rounding error off 0, within a number's tolerance", () => {
        // A circle through a fixed point, dragged and refused, leaves the
        // JavaScript core's other point at (-1, 1.2e-16); a point turned
        // about a center with a radius of 100 is off 0 by about 6e-15,
        // which math-expressions' `equals` alone has unequal to 0.
        for (const off of [1.2246467991473532e-16, 6e-15, 1e-12]) {
            expect(
                valueMatches("(-1,0)", [made("point", ["vector", -1, off])]),
            ).eq(true);
            expect(valueMatches("(-1,0)", [made("point", [-1, off])])).eq(true);
            expect(valueMatches("0", [made("math", off)])).eq(true);
        }
        expect(valueMatches("(100,0)", [made("point", [100 + 5e-11, 0])])).eq(
            true,
        );
        // Beyond the tolerance, unequal, as a number is.
        expect(valueMatches("(-1,0)", [made("point", [-1, 1e-9])])).eq(false);
        expect(valueMatches("0", [made("math", 1e-9)])).eq(false);
        expect(valueMatches(0, [made("math", 1e-9)])).eq(false);
        expect(valueMatches("(100,0)", [made("point", [100 + 1e-9, 0])])).eq(
            false,
        );
        // A symbol or a unit isn't a number: compared as math.
        expect(valueMatches("(x,0)", [made("point", ["x", 6e-15])])).eq(true);
        expect(valueMatches("0.1", [made("math", "10 %")])).eq(false);
    });

    it("a math with a unit, from a tree or text, only as the same units", () => {
        // The JavaScript core gives a tree, the cells core text.
        expect(valueMatches("$10", [made("math", ["unit", "$", 10])])).eq(true);
        expect(valueMatches("10%", [made("math", ["unit", 10, "%"])])).eq(true);
        expect(valueMatches("$10", [made("math", "$ 10")])).eq(true);
        expect(valueMatches("10%", [made("math", "10 %")])).eq(true);
        expect(valueMatches("$10", [made("math", "$ 12")])).eq(false);
        // A number never matches a unit, nor a unit a number, so a check
        // tells whether a unit was taken out.
        expect(valueMatches(10, [made("math", ["unit", "$", 10])])).eq(false);
        expect(valueMatches(10, [made("math", "$ 10")])).eq(false);
        expect(valueMatches(0.1, [made("math", "10 %")])).eq(false);
        expect(valueMatches("0.1", [made("math", "10 %")])).eq(false);
        expect(valueMatches("10%", [made("math", 0.1)])).eq(false);
        expect(valueMatches("$10", [made("math", ["unit", 10, "%"])])).eq(
            false,
        );
        expect(valueMatches(10, [made("math", "10")])).eq(true);
        // The unit is the operand that is a unit symbol, whatever the value
        // is: `$x` has the unit `$`, not `x`.
        expect(valueMatches("$(2x)/2", [made("math", ["unit", "$", "x"])])).eq(
            true,
        );
        expect(valueMatches("x%", [made("math", ["unit", "$", "x"])])).eq(
            false,
        );
        // A unit in an expression or a tuple, and `deg`.
        expect(
            valueMatches("$15", [
                made("math", ["+", ["unit", "$", 10], ["unit", "$", 5]]),
            ]),
        ).eq(true);
        expect(valueMatches(-10, [made("math", "-$10")])).eq(false);
        expect(valueMatches("($10,5%)", [made("point", ["$ 10", "5 %"])])).eq(
            true,
        );
        expect(valueMatches("($10,5)", [made("point", ["$ 10", "5 %"])])).eq(
            false,
        );
        expect(valueMatches("90 deg", [made("math", ["unit", 90, "deg"])])).eq(
            true,
        );
        expect(valueMatches("pi/2", [made("math", ["unit", 90, "deg"])])).eq(
            false,
        );
    });

    it("booleans and text as they are", () => {
        expect(valueMatches(true, [made("boolean", true)])).eq(true);
        expect(valueMatches(true, [made("number", 1)])).eq(false);
        expect(valueMatches("2x", [made("text", "x+x")])).eq(false);
        expect(valueMatches("hi", [made("text", "hi")])).eq(true);
    });

    it("a list, entry by entry", () => {
        expect(valueMatches([2, 3], [made("math", 2), made("math", 3)])).eq(
            true,
        );
        expect(valueMatches([2, 3], [made("mathList", [2, 3])])).eq(true);
        expect(valueMatches([2, 3], [made("math", 2)])).eq(false);
    });

    it("a failure writes NaN and the infinities as themselves, not as null", () => {
        expect(
            describeMade([
                made("number", NaN),
                made("number", -Infinity),
                made("math", ["vector", Infinity, 2]),
                made("mathList"),
            ]),
        ).eq(
            '["NaN","-Infinity",["vector","Infinity",2],"<mathList> with no value"]',
        );
    });

    it("nothing made, or no value, is no match", () => {
        expect(valueMatches(1, [])).eq(false);
        expect(valueMatches(1, [made("mathList")])).eq(false);
    });
});
