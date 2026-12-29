/**
 * The tests the cells core, the default, fails today. Each runs on both
 * cores (`vitest.config.ts`): on the JavaScript core it is a plain test; on
 * the cells core it is `it.fails`, so it turns red when the cells core
 * starts to pass it, and its entry here goes. Each entry cites the open
 * issue the difference is listed under.
 */
import { it } from "vitest";

/** The core the default is in this run. */
export const CORE: "cells" | "javascript" =
    process.env.DOENET_HEADLESS_CORE === "javascript" ? "javascript" : "cells";

/**
 * `it`, or on the cells core `it.fails`: a test the cells core fails for
 * `reason`, listed under `issue`.
 */
export function failsOnCells(issue: `#${number}`, reason: string) {
    void issue;
    void reason;
    return CORE === "cells" ? it.fails : it;
}
