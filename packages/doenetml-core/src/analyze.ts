/**
 * The core API's analysis alone (`DoenetCore.analyze`, ADR 0120), without
 * its document: for a consumer that only analyzes source, as the language
 * server does. `loadCore` brings the document, with its tables and words,
 * into a bundle that never makes one (#3163). Exported as
 * `@doenet/doenetml-core/analyze`.
 */
import type { DoenetCore, LoadCoreOptions } from "./index";
import { CellsAnalysis } from "./cells/analysis";
import { cellsCoreHandle } from "./cells/handle";

/** Instantiate the cells core, once per thread, for analysis alone; the
 * only asynchronous step. `analyze` is `loadCore`'s. */
export async function loadAnalyzer(
    options: LoadCoreOptions = {},
): Promise<Pick<DoenetCore, "analyze">> {
    const handle = await cellsCoreHandle(options.wasm);
    return {
        analyze: (source) => new CellsAnalysis(handle, source),
    };
}
