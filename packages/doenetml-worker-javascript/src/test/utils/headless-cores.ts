/**
 * The headless factories of the two cores that tests judge through the
 * core-neutral `HeadlessCore` interface (`@doenet/utils`): the JavaScript core
 * (`createJavascriptHeadlessCoreFactory`) and the cells core
 * (`createCellsHeadlessCoreFactory`, `packages/doenetml-worker/src/cells/
 * headless.ts`). Shared by the principle cases (`../principles/cases.test.ts`)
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

export type CoreName = "js" | "cells";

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
        createCellsHeadlessCoreFactory({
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
