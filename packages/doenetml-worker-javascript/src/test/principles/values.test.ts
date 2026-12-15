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
