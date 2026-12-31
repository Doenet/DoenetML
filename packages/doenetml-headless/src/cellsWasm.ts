import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

/**
 * The environment variable that names a different cells core WASM file, for
 * a host that keeps it somewhere other than beside this package's code.
 */
export const CELLS_WASM_ENV = "DOENET_HEADLESS_CELLS_WASM";

/**
 * Read the cells core's WASM (`cells_wasm_bg.wasm`), the default core's.
 *
 * The build copies it beside the bundled code in `dist/`, so the published
 * package finds it relative to this module in plain Node, without a bundler
 * and without base64 in the code. `DOENET_HEADLESS_CELLS_WASM` names another file
 * instead; the package's own tests, which run from `src/`, use it to point at
 * the build in the repository.
 */
export async function readCellsWasm(): Promise<Uint8Array> {
    const override = process.env[CELLS_WASM_ENV];
    const location = override
        ? override
        : fileURLToPath(
              new URL(
                  /* @vite-ignore */ "./cells_wasm_bg.wasm",
                  import.meta.url,
              ),
          );
    try {
        return await readFile(location);
    } catch (e) {
        throw Error(
            `Could not read the DoenetML cells core WASM at ${location}` +
                (override ? ` (from ${CELLS_WASM_ENV})` : "") +
                `: ${e instanceof Error ? e.message : String(e)}`,
        );
    }
}
