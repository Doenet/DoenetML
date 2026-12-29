/**
 * The cores `@doenet/doenetml-headless` runs: the cells core by default, and
 * the JavaScript core when a caller asks for it.
 *
 * This is the only file that knows which core is the default. Everything else
 * in the package works through the `HeadlessCoreFactory` interface from
 * `@doenet/utils`, so a caller can also pass any factory as the `coreFactory`
 * option.
 */
import { createJavascriptHeadlessCoreFactory } from "@doenet/doenetml-worker-javascript/headless";
import { createCellsApiHeadlessCoreFactory } from "../../doenetml-worker/src/cells/headless";
import type { HeadlessCoreFactory } from "@doenet/utils";
import { readResolverWasm } from "./resolverWasm";
import { readCellsWasm } from "./cellsWasm";

/**
 * The JavaScript core, over the resolver WASM beside this package's code.
 * The default until 0.8; a caller still on it passes it as `coreFactory`
 * until the JavaScript core is retired.
 */
export const javascriptCoreFactory: HeadlessCoreFactory =
    createJavascriptHeadlessCoreFactory({ wasm: readResolverWasm });

/**
 * The environment variable that makes the JavaScript core the default
 * (`javascript`), for a host that grades on it until it is retired;
 * `cells`, or unset, is the cells core.
 */
export const CORE_ENV = "DOENET_HEADLESS_CORE";

let cellsCoreFactory: Promise<HeadlessCoreFactory> | null = null;

/**
 * The default core: the cells core, through the core API, unless
 * `DOENET_HEADLESS_CORE` is `javascript`. The cells core's factory is
 * made once per process, on first use, because it instantiates the cells
 * WASM (read from beside this package's code), and the `data_format_version`
 * it reads comes from that WASM. A failed load is tried again on the next
 * call.
 */
export function loadDefaultCoreFactory(): Promise<HeadlessCoreFactory> {
    const chosen = process.env[CORE_ENV];
    if (chosen === "javascript") {
        return Promise.resolve(javascriptCoreFactory);
    }
    if (chosen !== undefined && chosen !== "" && chosen !== "cells") {
        return Promise.reject(
            Error(
                `${CORE_ENV} must be cells or javascript, not ${JSON.stringify(chosen)}.`,
            ),
        );
    }
    if (!cellsCoreFactory) {
        const loading = createCellsApiHeadlessCoreFactory({
            wasm: readCellsWasm,
        });
        cellsCoreFactory = loading;
        loading.catch(() => {
            if (cellsCoreFactory === loading) {
                cellsCoreFactory = null;
            }
        });
    }
    return cellsCoreFactory;
}

/** `coreFactory` when the caller gave one, else the default. */
export async function coreFactoryOrDefault(
    coreFactory: HeadlessCoreFactory | undefined,
): Promise<HeadlessCoreFactory> {
    return coreFactory ?? (await loadDefaultCoreFactory());
}
