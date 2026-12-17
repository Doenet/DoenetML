/**
 * The cells core's WebAssembly, instantiated once per thread, as a handle a
 * document holds: what both the API's core (`loadCore`) and the cells worker
 * make documents from. It carries no parser, so the cells worker, which
 * takes a DAST, stays small.
 */
import {
    cellsCoreGeneration,
    initCellsCore,
    resetCellsCore,
    takeCellsPanicMessage,
} from "../../../doenetml-worker/src/cells/loadCellsCore";

/** What a document needs of the instantiated core. */
export type CellsCoreHandle = {
    /** The current instance's memory. */
    memory(): WebAssembly.Memory;
    /** How many times the instance was reset: a document loaded under an
     * earlier count belongs to a dropped instance. */
    generation(): number;
    /** The message of the latest panic, cleared. */
    takePanicMessage(): string | undefined;
    /** Drop the poisoned instance after a panic and make a new one. */
    reset(): void;
};

/** Instantiate the cells core, once per thread, from `wasm` (its bytes or
 * a compiled module), else fetched from beside the script. */
export async function cellsCoreHandle(
    wasm?: BufferSource | WebAssembly.Module,
): Promise<CellsCoreHandle> {
    let memory = await initCellsCore(wasm);
    return {
        memory: () => memory,
        generation: cellsCoreGeneration,
        takePanicMessage: takeCellsPanicMessage,
        reset() {
            resetCellsCore();
            // The new instance's memory, for the documents loaded after.
            // A load before it is ready fails, and the caller loads again.
            void initCellsCore().then((m) => {
                memory = m;
            });
        },
    };
}
