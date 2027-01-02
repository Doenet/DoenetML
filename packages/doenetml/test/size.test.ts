import { expect, test } from "vitest";
import { sizeToCss } from "../src/renderers/doenet/_size";
import { sizeToCSS } from "../src/utils/size-to-css";

test("a size is drawn in its own unit (#2995)", () => {
    expect(sizeToCss({ size: 300, isAbsolute: true })).toBe("300px");
    expect(sizeToCss({ size: 50, isAbsolute: false })).toBe("50%");
    expect(sizeToCss({ size: 10, isAbsolute: true, unit: "em" })).toBe("10em");
    expect(sizeToCss({ size: NaN, isAbsolute: true })).toBeUndefined();
    expect(sizeToCss(null)).toBeUndefined();
});

test("what a table, a spreadsheet and a slider are sized by draws a unit too (#4020)", () => {
    expect(sizeToCSS({ size: 2, isAbsolute: true, unit: "em" })).toBe("2em");
    expect(sizeToCSS({ size: 300, isAbsolute: true })).toBe("300px");
    expect(sizeToCSS({ size: "50", isAbsolute: false })).toBe("50%");
    expect(sizeToCSS(undefined)).toBeUndefined();
});
