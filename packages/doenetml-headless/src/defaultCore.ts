/**
 * The core `@doenet/doenetml-headless` runs unless a caller gives another:
 * the cells core.
 *
 * This is the only file that knows which core that is. Everything else in the
 * package works through the `HeadlessCoreFactory` interface from
 * `@doenet/utils`, so a caller can pass any factory as the `coreFactory`
 * option.
 */
import { createCellsApiHeadlessCoreFactory } from "../../doenetml-worker/src/cells/headless";
import type { HeadlessCoreFactory } from "@doenet/utils";
import { readCellsWasm } from "./cellsWasm";

let cellsCoreFactory: Promise<HeadlessCoreFactory> | null = null;

/**
 * The default core: the cells core, through the core API. Its factory is made
 * once per process, on first use, because it instantiates the cells WASM (read
 * from beside this package's code), and the `data_format_version` it reads
 * comes from that WASM. A failed load is tried again on the next call.
 */
export function loadDefaultCoreFactory(): Promise<HeadlessCoreFactory> {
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
