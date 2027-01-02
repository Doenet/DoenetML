/**
 * The cells core's WebAssembly, instantiated once per thread, as a handle a
 * document holds: what both the API's core (`loadCore`) and the cells worker
 * make documents from. It carries no parser, so the cells worker, which
 * takes a DAST, stays small.
 */
import {
    cellsCoreGeneration,
    cellsCoreMemory,
    type CellsWasmInput,
    initCellsCore,
    resetCellsCore,
    takeCellsPanicMessage,
} from "./bridge/loadCellsCore";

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
    wasm?: CellsWasmInput | (() => Promise<CellsWasmInput>),
): Promise<CellsCoreHandle> {
    const first = await initCellsCore(wasm);
    return {
        // The instance's, not this handle's: the API's core and the
        // worker's sessions share one instance, and a reset by either
        // replaces it for both (#3865).
        memory: () => cellsCoreMemory() ?? first,
        generation: cellsCoreGeneration,
        takePanicMessage: takeCellsPanicMessage,
        // A load before the new instance is ready fails, and the caller
        // loads again.
        reset: resetCellsCore,
    };
}

/**
 * Whether `err`, thrown by a call into the core, stopped the core for good:
 * a panic (a trap reaching here as a `RuntimeError`, or one whose message
 * the core's hook recorded), or the stack running out inside it, which the
 * browser throws as an error of its own kind (`RangeError: Maximum call
 * stack size exceeded`, Firefox's `InternalError: too much recursion`).
 * What the core was writing is left as it was, so its instance can't be
 * used again: the next document would fail too (#3939).
 */
export function coreStopped(
    err: unknown,
    panicMessage: string | undefined,
): boolean {
    return (
        panicMessage !== undefined ||
        err instanceof WebAssembly.RuntimeError ||
        (err instanceof Error &&
            /call stack|too much recursion/i.test(err.message) &&
            (err instanceof RangeError || err.name === "InternalError"))
    );
}
