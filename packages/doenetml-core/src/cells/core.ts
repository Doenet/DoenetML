/**
 * The cells core behind the core API: its WebAssembly, instantiated once
 * per thread, and the documents made from it (ADR 0120).
 */
import {
    cellsCoreGeneration,
    initCellsCore,
    resetCellsCore,
    takeCellsPanicMessage,
} from "../../../doenetml-worker/src/cells/loadCellsCore";
import type { DocumentAnalysis, DoenetCore } from "../index";
import { CellsDocument } from "./document";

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

/**
 * `createDocument`'s options with the internal one: `prune: false` makes a
 * document that renders compute every property too, as the cells
 * `HeadlessCore` reads both (`../headless.ts`). It is not the API's.
 */
export type CreateDocumentOptions = { render?: boolean; prune?: boolean };

/** Where the cells core's WebAssembly comes from: its bytes or a compiled
 * module; left out, it is fetched from beside the script. */
export type LoadCoreOptions = {
    wasm?: BufferSource | WebAssembly.Module;
};

/**
 * Instantiate the cells core, once per thread; the only asynchronous step of
 * the API. Every call on what it returns is synchronous.
 */
export async function loadCore(
    options: LoadCoreOptions = {},
): Promise<DoenetCore> {
    let memory = await initCellsCore(options.wasm);
    const handle: CellsCoreHandle = {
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
    return {
        createDocument(options: { render?: boolean } = {}) {
            const { render = true, prune } = options as CreateDocumentOptions;
            return new CellsDocument(handle, render, prune);
        },
        analyze(): DocumentAnalysis {
            throw Error(
                "`analyze` is not implemented yet: it comes in migration step 11 (ADR 0120).",
            );
        },
    };
}
