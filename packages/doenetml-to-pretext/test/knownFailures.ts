/**
 * The tests of `pretext-export.test.ts` the cells core, the export's
 * default, fails today. The file runs on both cores (`vite.config.ts`'s
 * vitest projects): on the JavaScript core each is a plain test; on the
 * cells core it is `it.fails`, so it turns red once the cells core passes
 * it, and its marker goes. Each cites the open issue the difference is
 * listed under.
 */
import { it } from "vitest";
import { TEST_CORE } from "./utils/run-through-core";

/**
 * `it`, or on the cells core `it.fails`: a test the cells core fails for
 * `reason`, listed under `issue`.
 */
export function failsOnCells(issue: `#${number}`, reason: string) {
    void issue;
    void reason;
    return TEST_CORE === "cells" ? it.fails : it;
}
