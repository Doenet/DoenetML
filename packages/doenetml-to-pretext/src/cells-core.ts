import { loadCore } from "@doenet/doenetml-core";
import type { ApiCore } from "./utils/pretext/api-flat-dast";
// The cells core's WASM, inlined as a `data:` URL, as `index-inline-worker.ts`
// inlines the JavaScript core's: the package is one file that loads nothing
// else, in a browser, in Deno (the Python package) and under a test runner.
// @ts-ignore
import cellsWasmUrl from "@doenet/cells-core/pkg/cells_wasm_bg.wasm?url&inline";

let loading: Promise<ApiCore> | null = null;

/** The bytes of a `data:` URL (Vite's inlined asset). */
function dataUrlBytes(url: string): Uint8Array {
    const binary = atob(url.slice(url.indexOf(",") + 1));
    const bytes = new Uint8Array(binary.length);
    for (let i = 0; i < binary.length; i++) {
        bytes[i] = binary.charCodeAt(i);
    }
    return bytes;
}

/**
 * The cells core the export runs on by default, through the core API
 * (`loadCore` of `@doenet/doenetml-core`): instantiated once per realm, on
 * the first conversion, in process. A failed load is tried again by the next
 * conversion.
 */
export function loadDefaultCellsCore(): Promise<ApiCore> {
    if (!loading) {
        const attempt = (async () => {
            const wasm = String(cellsWasmUrl).startsWith("data:")
                ? dataUrlBytes(String(cellsWasmUrl))
                : new Uint8Array(
                      await (await fetch(String(cellsWasmUrl))).arrayBuffer(),
                  );
            // `ApiCore` is the part of `DoenetCore` the export reads, typed
            // as `fromApiFlatDast` reads it; only the flat DAST's index
            // signature (`number` keys, not `string | number`) differs.
            return (await loadCore({ wasm })) as unknown as ApiCore;
        })();
        loading = attempt;
        attempt.catch(() => {
            if (loading === attempt) {
                loading = null;
            }
        });
    }
    return loading;
}
