/**
 * The cells core's wasm, instantiated once per worker, and only when a cells
 * core is first loaded (ADR 0020). The glue is bundled into the worker; the
 * `.wasm` is fetched from beside the worker script, as the Rust core's is (see
 * `../wasmLoading.ts`).
 */
import init, {
    Core,
    __wbg_reset_state,
    take_last_panic_message,
} from "@doenet/cells-core/pkg/cells_wasm.js";
import { encodeDast } from "@doenet/cells-core/cdast-encode";
import type { DastRoot } from "@doenet/parser";
import { CellsBridge } from "./bridge";
import { dastNodes } from "./dastNodes";
import type { StyleDescriber } from "./styleWords";
import type { NestedWords } from "./words";

export const CELLS_WASM_FILE_NAME = "cells_wasm_bg.wasm";

let memoryPromise: Promise<WebAssembly.Memory> | null = null;
/** The current instance's memory, once instantiated: one for every holder
 * of the instance, so that a reset by one (`resetCellsCore`) reaches all. */
let currentMemory: WebAssembly.Memory | null = null;
/** How many times the instance was reset (`resetCellsCore`): a core loaded
 * under an earlier count belongs to a dropped instance. */
let generation = 0;

/** The current instance's count of resets; a session keeps the one its core
 * was loaded under. */
export function cellsCoreGeneration() {
    return generation;
}

/** Where the cells core's wasm comes from: its bytes, its compiled module,
 * a response or a URL. */
export type CellsWasmInput =
    BufferSource | WebAssembly.Module | Response | URL | string;

/** Instantiate the cells core's wasm, once. `wasm` says where it comes
 * from (the bytes, in a test), or is a function that finds it, called only
 * when nothing is instantiated yet (the cells worker's fetch beside its
 * script). With neither, it is the file beside the binding's glue. */
export function initCellsCore(
    wasm?: CellsWasmInput | (() => Promise<CellsWasmInput>),
): Promise<WebAssembly.Memory> {
    if (!memoryPromise) {
        // Cleared on failure, so a later load can retry the fetch.
        memoryPromise = (async () => {
            const input = typeof wasm === "function" ? await wasm() : wasm;
            const output = await init(
                input === undefined ? undefined : { module_or_path: input },
            );
            currentMemory = output.memory;
            return output.memory;
        })().catch((e) => {
            memoryPromise = null;
            throw e;
        });
    }
    return memoryPromise;
}

/**
 * Drop the wasm instance after a trap and instantiate the module afresh, from
 * the module already compiled. A trap aborts out of the instance with its
 * borrows held and its stack pointer where the panic left it, so nothing
 * loaded in it can be trusted again; every `Core` of the old instance is
 * dropped with it, and must not be freed (its `free` would reach the new
 * instance). The next load reads the new instance's memory.
 */
export function resetCellsCore() {
    if (!memoryPromise) return;
    __wbg_reset_state();
    generation++;
    // `init` answers with the current instance once there is one.
    memoryPromise = init().then((output) => (currentMemory = output.memory));
}

/** Settled once the current instance is ready: after a reset, when its new
 * instance is; nothing before the first instantiation. */
export async function cellsCoreReady(): Promise<void> {
    await memoryPromise;
}

/** The current instance's memory, or null before the first instantiation.
 * Until a reset's new instance is ready, the old one's: a load then fails,
 * and the caller loads again. */
export function cellsCoreMemory(): WebAssembly.Memory | null {
    return currentMemory;
}

/**
 * The message of the latest panic in the cells core, which the hook it
 * installs at instantiation records, clearing it; `undefined` when none was
 * recorded or the read fails. Guarded, because it only improves a message: a
 * throw from it must not replace the error being reported.
 */
export function takeCellsPanicMessage(): string | undefined {
    try {
        return take_last_panic_message() ?? undefined;
    } catch (e) {
        console.error(e);
        return undefined;
    }
}

/** How a document loads (the wasm `Core` constructor's options). */
export type CellsLoadOptions = {
    /** The document seed, without a variant (0 by default). */
    seed?: number;
    /** The variant index requested, as the JavaScript core's
     * `requestedVariantIndex` (ADR 0085); its seed replaces `seed`. */
    variant?: number;
    /** A state `save_state` wrote, which the load restores. */
    state?: string;
    /** The host's `maxNumAttempts` flag: a cap on every answer's
     * submissions that only lowers a limit (#2498). */
    maxNumAttempts?: number;
    /** The host's `autoSubmit` flag: an answer submits as its response
     * changes. */
    autoSubmit?: boolean;
    /** False to compute every prop of every component, as a debug dump
     * reads them, not only those a renderer or a grader reads (true by
     * default). */
    prune?: boolean;
    /** The words of the document's language, by `@doenet/i18n` message
     * id (`CellsWords.core`); the core shows English without them. */
    words?: Record<string, string>;
    /** What renders a style's descriptions in the document's language
     * (`CellsWords.describe`); English without it. */
    describe?: StyleDescriber;
    /** The words of the languages of the documents in the document, where it
     * has some with a `lang` (#5574). */
    nestedWords?: NestedWords;
    /** The source the document was parsed from, which a component's
     * `doenetML` is cut from (PROPERTIES-2.3); without it the core writes
     * its tag back from the DAST. */
    source?: string;
    /** The host's `showCorrectness` flag: false, no answer shows whether a
     * response is correct, and a reference to `showCorrectness` reads
     * false (true by default). */
    showCorrectness?: boolean;
    /** The host's `showFeedback` flag: false, no award, choice, choice
     * input or answer gives feedback, so `$ans.feedbacks` is empty (true by
     * default). */
    showFeedback?: boolean;
    /** The host's `solutionDisplayMode`: `displayed`, every solution's
     * `open` is true, and `none`, false (`button` by default). */
    solutionDisplayMode?: string;
    /** The host's `initializeCounters`: the number the document's first
     * division on a counter takes, by the type of a division it counts
     * (`section`, `problem`), as the JavaScript core's (#3996). */
    initializeCounters?: Record<string, number>;
    /** A seed of the load's own, apart from the variant's: what a sampler
     * without `variantDeterminesSeed` draws from, so a new load in the
     * same variant draws again (#3011). The host gives a fresh one per
     * new load; a state restored brings back its draws. Without it such a
     * sampler draws from the variant's seed. */
    loadSeed?: number;
    /** References to show apart from the document (a core API
     * `showReference`, ADR 0120): each its reference and the path to where
     * it stands, as DAST macro nodes (`./showReference.ts`), the path none
     * for the document's root. They change nothing the document shows,
     * saves or reports. */
    sites?: [reference: unknown, at: unknown | null][];
};

/** `initializeCounters` as the core takes it: the entries that are numbers,
 * in their order, as the first for a counter is the one taken. */
function startCounters(
    given: Record<string, number> | undefined,
): string | undefined {
    const entries = Object.entries(given ?? {}).filter(([, first]) =>
        Number.isFinite(first),
    );
    return entries.length > 0 ? JSON.stringify(entries) : undefined;
}

/** What gives the core the source of an element by its node: the slice of
 * `source` it was parsed from, or of the source another document gave it in
 * (NAMES-1.6); undefined for one the author didn't write. */
function sourceReader(dast: DastRoot, source: string) {
    let nodes: any[] | undefined;
    return {
        written(node: number): string | undefined {
            nodes ??= dastNodes(dast);
            const n = nodes[node];
            const start = n?.position?.start?.offset;
            const end = n?.position?.end?.offset;
            const text = n?.source_doc ? dast.sources?.[n.source_doc] : source;
            return start === undefined || end === undefined
                ? undefined
                : text?.slice(start, end);
        },
    };
}

/** Load a document's normalized DAST into a new cells core, behind a bridge. */
export async function loadCellsDocument(
    dast: DastRoot,
    options: CellsLoadOptions = {},
): Promise<CellsBridge> {
    const memory = await initCellsCore();
    return loadCellsDocumentNow(memory, dast, options);
}

/**
 * `loadCellsDocument` once the wasm is instantiated (`initCellsCore`'s
 * `memory`): synchronous, as the core API's document loads (ADR 0120).
 */
export function loadCellsDocumentNow(
    memory: WebAssembly.Memory,
    dast: DastRoot,
    {
        seed = 0,
        variant,
        state,
        maxNumAttempts,
        autoSubmit,
        prune,
        words,
        describe,
        nestedWords,
        source,
        sites,
        showCorrectness,
        showFeedback,
        solutionDisplayMode,
        loadSeed,
        initializeCounters,
    }: CellsLoadOptions = {},
): CellsBridge {
    const start = performance.now();
    // The binary wire format (ADR 0002), which the core reads faster than
    // JSON and which takes a fraction of `JSON.stringify`'s time to write
    // (#3026); the core tells the two apart by their first bytes. JSON for
    // a document with a parser error, whose message the binary format does
    // not carry (ADR 0096).
    const bytes =
        encodeDast(dast, { refuseParserErrors: true }) ??
        new TextEncoder().encode(JSON.stringify(dast));
    const encoded = performance.now();
    const core = new Core(
        bytes,
        seed,
        prune,
        state,
        variant,
        maxNumAttempts,
        autoSubmit,
        words && Object.keys(words).length > 0
            ? JSON.stringify(words)
            : undefined,
        sites && sites.length > 0 ? JSON.stringify(sites) : undefined,
        showCorrectness,
        showFeedback,
        loadSeed,
        solutionDisplayMode,
        startCounters(initializeCounters),
        describe,
        source === undefined ? undefined : sourceReader(dast, source),
        nestedWords &&
            JSON.stringify(
                Object.fromEntries(
                    Object.entries(nestedWords).map(([l, w]) => [l, w.core]),
                ),
            ),
        nestedWords && {
            render: (lang: string, request: string, sides: number) =>
                nestedWords[lang]?.describe?.render(request, sides),
        },
    );
    const loaded = performance.now();
    const bridge = new CellsBridge(core, memory);
    bridge.loadTiming.encode = encoded - start;
    bridge.loadTiming.core = loaded - encoded;
    bridge.loadTiming.bridge = performance.now() - loaded;
    return bridge;
}
