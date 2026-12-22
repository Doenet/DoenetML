/**
 * The core API's default flags are the viewer's: the API writes them out, as
 * it depends on `@doenet/cells-core` and `@doenet/parser` alone, and this
 * holds them equal to `defaultFlags` of `@doenet/utils`, which the viewer and
 * the JavaScript core load with.
 */
import { describe, expect, it } from "vitest";
// The flags' source alone: the package's index brings a math engine.
import { defaultFlags } from "../../utils/src/flags/flags";
import { DEFAULT_FLAGS } from "../../doenetml-core/src/cells/document";

describe("the core API's default flags", () => {
    it("are the viewer's", () => {
        for (const [name, value] of Object.entries(DEFAULT_FLAGS)) {
            expect(
                [name, value],
                `the API's default ${name} is the viewer's`,
            ).toEqual([name, defaultFlags[name as keyof typeof defaultFlags]]);
        }
    });
});
