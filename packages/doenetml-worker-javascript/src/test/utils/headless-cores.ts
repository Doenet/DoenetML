/**
 * The headless factories of the two cores that tests judge through the
 * core-neutral `HeadlessCore` interface (`@doenet/utils`): the JavaScript core
 * (`createJavascriptHeadlessCoreFactory`) and the cells core
 * (`createCellsHeadlessCoreFactory`, `packages/doenetml-worker/src/cells/
 * headless.ts`), and the cells core again through the core API (`RunCore`).
 * Shared by the principle cases (`../principles/cases.test.ts`)
 * and the docs examples (`../docsExamples/docsExamples.ts`).
 *
 * Each reads its wasm from the package that builds it: the JavaScript core's
 * resolver from `doenetml-worker-rust/lib-js-wasm-binding/pkg`, the cells core
 * from `cells-core/pkg`. `npm run test:before` builds both.
 */
import fs from "node:fs";
import path from "node:path";
import type { HeadlessCoreFactory } from "@doenet/utils";
import { createJavascriptHeadlessCoreFactory } from "../../headless";
import { createCellsHeadlessCoreFactory } from "../../../../doenetml-worker/src/cells/headless";
import { createCellsApiHeadlessCoreFactory } from "../../../../doenetml-core/src/headless";

/** A core the cases' expectations name: what an expected failure and a
 * known failure are listed under. */
export type CoreName = "js" | "cells";

/**
 * A core the runners run the cases and examples on: each `CoreName`, and
 * the cells core through the core API (`cellsApi`, ADR 0120's migration
 * step 4: `createCellsApiHeadlessCoreFactory` in `@doenet/doenetml-core`).
 * The core API's is the cells core, so it is driven and judged as the cells
 * core is (`judgedAs`): by its renderer's actions, and against the cells
 * core's expected and known failures.
 */
export type RunCore = CoreName | "cellsApi";

/** Every core the runners run, in order. */
export const RUN_CORES: RunCore[] = ["js", "cells", "cellsApi"];

/** The core whose drivers and listed failures `core` takes. */
export function judgedAs(core: RunCore): CoreName {
    return core === "cellsApi" ? "cells" : core;
}

const packages = path.resolve(import.meta.dirname, "../../../..");

/** Each core's factory, made once. */
const FACTORIES: Record<RunCore, () => Promise<HeadlessCoreFactory>> = {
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
        createCellsHeadlessCoreFactory({
            wasm: fs.readFileSync(
                path.join(packages, "cells-core/pkg/cells_wasm_bg.wasm"),
            ),
        }),
    cellsApi: () =>
        createCellsApiHeadlessCoreFactory({
            wasm: fs.readFileSync(
                path.join(packages, "cells-core/pkg/cells_wasm_bg.wasm"),
            ),
        }),
};

const factories = new Map<RunCore, Promise<HeadlessCoreFactory>>();

/** The headless factory of `core`, made on first use and reused after. */
export function headlessFactory(core: RunCore) {
    if (!factories.has(core)) factories.set(core, FACTORIES[core]());
    return factories.get(core)!;
}
