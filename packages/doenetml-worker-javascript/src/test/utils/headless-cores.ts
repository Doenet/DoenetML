/**
 * The headless factories of the two cores that tests judge through the
 * core-neutral `HeadlessCore` interface (`@doenet/utils`): the JavaScript core
 * (`createJavascriptHeadlessCoreFactory`) and the cells core, which is run
 * through the core API (`createCellsApiHeadlessCoreFactory`,
 * `packages/doenetml-core/src/headless.ts`; ADR 0120). Shared by the
 * principle cases (`../principles/cases.test.ts`) and the docs examples
 * (`../docsExamples/docsExamples.ts`).
 *
 * The cells worker's own `HeadlessCore` (`packages/doenetml-worker/src/cells/
 * headless.ts`) is not run here: every outside call into the cells core goes
 * through the core API, and so do these tests.
 *
 * Each reads its wasm from the package that builds it: the JavaScript core's
 * resolver from `doenetml-worker-rust/lib-js-wasm-binding/pkg`, the cells core
 * from `cells-core/pkg`. `npm run test:before` builds both.
 */
import fs from "node:fs";
import path from "node:path";
import type { HeadlessCoreFactory } from "@doenet/utils";
import { createJavascriptHeadlessCoreFactory } from "../../headless";
import { createCellsApiHeadlessCoreFactory } from "../../../../doenetml-core/src/headless";

/** A core the runners run the cases and examples on, and what an expected
 * failure and a known failure are listed under. */
export type CoreName = "js" | "cells";

/** Every core the runners run, in order. */
export const CORES: CoreName[] = ["js", "cells"];

const packages = path.resolve(import.meta.dirname, "../../../..");

/** Each core's factory, made once. */
const FACTORIES: Record<CoreName, () => Promise<HeadlessCoreFactory>> = {
    js: async () =>
        createJavascriptHeadlessCoreFactory({
            wasm: fs.readFileSync(
                path.join(
                    packages,
                    "doenetml-worker-rust/lib-js-wasm-binding/pkg/lib_doenetml_worker_bg.wasm",
                ),
            ),
        }),
    cells: () =>
        createCellsApiHeadlessCoreFactory({
            wasm: fs.readFileSync(
                path.join(packages, "cells-core/pkg/cells_wasm_bg.wasm"),
            ),
        }),
};

const factories = new Map<CoreName, Promise<HeadlessCoreFactory>>();

/** The headless factory of `core`, made on first use and reused after. */
export function headlessFactory(core: CoreName) {
    if (!factories.has(core)) factories.set(core, FACTORIES[core]());
    return factories.get(core)!;
}
