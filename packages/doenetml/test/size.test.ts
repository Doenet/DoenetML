import { expect, test } from "vitest";
import { sizeToCss } from "../src/renderers/doenet/_size";

test("a size is drawn in its own unit (#2995)", () => {
    expect(sizeToCss({ size: 300, isAbsolute: true })).toBe("300px");
    expect(sizeToCss({ size: 50, isAbsolute: false })).toBe("50%");
    expect(sizeToCss({ size: 10, isAbsolute: true, unit: "em" })).toBe("10em");
    expect(sizeToCss({ size: NaN, isAbsolute: true })).toBeUndefined();
    expect(sizeToCss(null)).toBeUndefined();
});
