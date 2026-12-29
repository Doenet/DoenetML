import * as Comlink from "comlink";
import init, {
    Action as _Action,
    ActionResponse,
    PublicDoenetMLCore,
    take_last_panic_message,
    DastRoot as DastRootInCore,
} from "@doenet/doenetml-worker-rust";
// TODO: for some reason `export type * from "@doenet/doenetml-worker-rust";` doesn't work. The generated .d.ts file
// has an incorrect path. As a workaround, we export the types directly from Rust here. Fix this if you can figure out
// why the paths are wrong...
export type * from "lib-doenetml-worker";
import type {
    DastError,
    FlatDastRoot as RustFlatDastRoot,
    FlatDastElement as RustFlatDastElement,
    ElementData as RustElementData,
    NormalizedRoot,
    PathToCheck,
    FlatFragment,
    IndexResolution,
    RefResolution,
    ContentVector,
    NodeList,
} from "@doenet/doenetml-worker-rust";
import type { DastRoot } from "@doenet/parser";
import type { FlatDastNode } from "./cells/flatDast";
import type { DiagnosticRecord, ReaderStyleOverrides } from "@doenet/utils";
import type { LocaleData } from "@doenet/i18n";
import {
    CancelAnimationFrame,
    CopyToClipboard,
    PublicDoenetMLCore as PublicDoenetMLCoreJavascript,
    ReportScoreAndStateCallback,
    RequestAnimationFrame,
    RequestSolutionView,
    SendEvent,
    UpdateRenderersCallback,
    flatDastFromJS,
    collectInstructionMaps,
    flatDastUpdateFromJS,
    seedInstructionMaps,
    type FlatDastElementUpdateFromJS,
    type UpdateInstruction,
} from "@doenet/doenetml-worker-javascript";
// The flat DAST's `data.props` (a module augmentation). A re-export, not a
// bare `import`, so that the declaration files keep it and a package that
// reads this one's types sees `props` too.
import { resolvePathImmediatelyToNodeIdx } from "@doenet/debug-hooks";
import { translateJsCoreActionName } from "./jsCoreActionNames";
// The WASM is not inlined into this bundle: it is located and fetched at run
// time. See the loading ladder documented in `./wasmLoading.ts`.
import { resolveWasmInput } from "./wasmLoading";
import { DOCUMENT_BUILD_ERROR_NAME } from "./documentBuildError";
import type {
    CoreAction,
    CoreInitializeOptions,
    CoreType,
    DocumentStructure,
    DoenetCoreWorker,
    GeneratedVariant,
    LoadedVariant,
    ScoreAndStateReport,
} from "./coreWorkerInterface";

/** An element's data in the flat DAST a worker sends: its id, and what
 * the core that sent it gives: the cells core its props, the props a
 * request may change and its html id (its tree's element, as the cells
 * worker sends it: `./cells/flatDast`); the
 * current cores their actions; and the JavaScript core the component an
 * element is adapted from (`adapted_from`, its flat DAST's). */
export interface ElementData
    extends
        RustElementData,
        Partial<
            Omit<Extract<FlatDastNode, { type: "element" }>["data"], "id">
        > {
    adapted_from?: number;
}

/** An element of the flat DAST a worker sends, with its data
 * (`ElementData`). */
export type FlatDastElement = Omit<RustFlatDastElement, "data"> & {
    data: ElementData;
};

/** The flat DAST a worker sends: the document's children, and its
 * elements in an array by id. */
export type FlatDastRoot = Omit<RustFlatDastRoot, "elements"> & {
    elements: FlatDastElement[];
};

/**
 * The correct type of `FlatDastRoot`. **This should be used instead of
 * `FlatDastRoot`**
 */
export interface FlatDastRootWithErrors extends Omit<FlatDastRoot, "elements"> {
    elements: (DastError | FlatDastElement)[];
    /** The document's diagnostics, each with its code, the values that
     * fill its message in, and its position, for a viewer to render in
     * `uiLocale`. The cells core sends them; the others do not yet. */
    diagnostics?: DiagnosticRecord[];
}

/**
 * A renderer's action, as every core takes it: the component's type, the
 * action's name, the element and its arguments. The Rust core's binding
 * types its own (`ActionsEnum`) as the few it carries out; the cells core
 * takes whatever its bridge's action map has (`RENDERER_ACTIONS`).
 */
export type Action = CoreAction;

type Flags = Record<string, unknown>;

// Due to vite issue https://github.com/vitejs/vite/issues/17570 (related: https://github.com/vitejs/vite/issues/12611 )
// vite assumes that globalThis.document is defined and relies on it when creating a WebWorker URL. Since it is not defined
// in a worker itself, we define it here to prevent the error.
// 2024-07-05
if (typeof globalThis !== "undefined" && !globalThis.document) {
    const url = new URL(
        typeof location !== "undefined" ? location.href : "http://localhost",
    );
    const baseUrl = url.protocol + "//" + url.host + url.pathname;
    // @ts-ignore
    globalThis.document = {
        URL: baseUrl,
        baseURI: baseUrl,
    };
}
/**
 * Initialize the WASM module exactly once per worker realm. wasm-bindgen's
 * `init` only guards *completed* initializations (`if (wasm !== undefined)`),
 * so concurrent in-flight calls — which happen when several hosted cores
 * (#1466) boot at once on one worker — would race and instantiate the module
 * multiple times, corrupting the module-level instance the glue points at.
 * Gate every caller behind one shared promise.
 */
let wasmInitPromise: Promise<unknown> | null = null;
function ensureWasmInitialized(): Promise<unknown> {
    if (!wasmInitPromise) {
        // Clear the cached promise on failure so a later core can retry the
        // init (including a fresh fetch) rather than every future caller
        // inheriting one rejected promise forever. Concurrent in-flight
        // callers still share (and all observe the rejection of) the single
        // attempt.
        wasmInitPromise = (async () => {
            const wasmInput = await resolveWasmInput();
            return await init({ module_or_path: wasmInput });
        })().catch((e) => {
            wasmInitPromise = null;
            throw e;
        });
    }
    return wasmInitPromise;
}

/**
 * What the calls that need the document DAST throw once an initialization has
 * released it and no `setSource` has put it back (#1533). One string for all
 * of them, so a caller sees the same diagnosis whichever call it reached.
 */
const RELEASED_INITIALIZATION_DATA_MESSAGE =
    "Cannot initialize from the document DAST: it was released when the " +
    "previous initialization completed. Call setSource again before " +
    "re-initializing.";

export { DOCUMENT_BUILD_ERROR_NAME };

/**
 * Read and clear the panic message the Rust hook recorded, if any.
 *
 * Guarded, because it is only here to improve a message. Unguarded, a throw
 * from the read would be thrown in place of the real error, *unmarked* -- and
 * an unmarked failure is retried, which is the behavior this whole path exists
 * to stop. It is not hypothetical: the trapping entry points hold a
 * `WasmRefCell` borrow that the trap never drops, so an accessor taking `&self`
 * throws "recursive use of an object" instead of answering. (That is why
 * `take_last_panic_message` is a free function rather than a method.)
 */
function readPanicMessage(): string | undefined {
    try {
        return take_last_panic_message() ?? undefined;
    } catch (readErr) {
        console.error(readErr);
        return undefined;
    }
}

/**
 * Drop any panic message left over from earlier work on this worker.
 *
 * The slot is one per worker thread, and a `CoreWorker` can host several
 * independent cores (`createCore`/`destroyCore`). A panic on a path that never
 * reads the slot -- an action, a later `returnDast` -- would otherwise sit
 * there and be reported as the cause of the *next* document's build failure.
 * Clearing before each build makes anything read afterwards belong to that
 * build.
 */
function discardStalePanicMessage(): void {
    readPanicMessage();
}

/**
 * Re-throw `err` marked as a document-caused failure, preserving its message --
 * which is the one thing on the failure screen an author can act on.
 *
 * `panicMessage`, when the Rust core recorded one, replaces it. A panic in wasm
 * is a trap, and a trap reaches JavaScript as `RuntimeError: unreachable`: true,
 * and useless to everyone. The panic hook has the real message, with its file
 * and line, at the moment it fires.
 */
function throwAsDocumentBuildError(
    err: unknown,
    panicMessage?: string | undefined,
): never {
    const error =
        err instanceof Error ? err : new Error(String(err ?? "unknown error"));
    error.name = DOCUMENT_BUILD_ERROR_NAME;
    if (panicMessage) {
        error.message = panicMessage;
    }
    throw error;
}

export class CoreWorker implements DoenetCoreWorker {
    doenetCore?: PublicDoenetMLCore;
    javascriptCore?: PublicDoenetMLCoreJavascript;
    wasm_initialized = false;
    javascript_initialized = false;
    source_set = false;
    /**
     * Whether the document DAST the Rust core retains has been released since
     * the source was last set (#1533).
     *
     * `initializeJavascriptCore` and `returnFlatDastFromJS` end by releasing
     * it — the JavaScript core has consumed it by then, and the Rust core
     * keeps its copy only for the rust core-type's later
     * `returnNormalizedDastRoot` calls — so a second initialization with no
     * `setSource` in between has nothing to initialize from. `source_set`
     * cannot say so: the source was set, and still is; what is gone is the
     * DAST derived from it. Without this flag that second initialization
     * failed inside the Rust core with a message saying the source had never
     * been set, which is the opposite of what happened.
     */
    _initializationDataReleased = false;
    flags_set = false;
    core_type: "rust" | "javascript" = "rust";
    /**
     * The attempt `initialize` named, for the JavaScript core's flat-DAST
     * path (`returnFlatDastFromJS`), which otherwise builds activity `"a"`,
     * attempt 1, variant 1.
     */
    _attempt: Omit<CoreInitializeOptions, "flags" | "localeData"> = {};

    /**
     * The host's callbacks for the JavaScript core's flat-DAST path
     * (`setStateReporter`, `setEventSender`, `setSolutionViewRequester`).
     * The viewer of the 0.7 packages hands its own to
     * `generateJavascriptDast` instead.
     */
    _reporter: ((report: ScoreAndStateReport) => unknown) | undefined;
    _sendEvent: ((event: unknown) => unknown) | undefined;
    _requestSolutionView:
        ((componentIdx: number) => Promise<{ allowView: boolean }>) | undefined;
    /** What the flat-DAST load of the JavaScript core reported of the
     * document's variants and structure. */
    _flatJsLoaded:
        | { generatedVariant: GeneratedVariant; structure: DocumentStructure }
        | undefined;

    /**
     * Buffer of update batches pushed by the JS core's persistent
     * `updateRenderersCallback` (set up during the initial render). Drained by
     * `dispatchActionJavascriptFlat` to build the FlatDast update map.
     */
    _javascriptUpdateBuffer: UpdateInstruction[] = [];
    /**
     * Whether the persistent `updateRenderersCallback` should buffer pushes.
     * Only set while `dispatchActionJavascriptFlat` has an action in flight, so
     * pushes that arrive with no in-flight action (animations, deferred async
     * resolution — which this return-based API does not deliver anyway) are
     * dropped rather than accumulating in `_javascriptUpdateBuffer` unbounded
     * for the core's lifetime.
     */
    _capturingJavascriptUpdates = false;
    /**
     * Map from `componentIdx` to the JS component type/name, retained from the
     * initial render and extended by each update batch. Used to select the
     * JS->Rust prop fixup in `flatDastUpdateFromJS`.
     */
    _componentIdxToName: Record<number, string> = {};
    /**
     * Map from JS string id to `componentIdx`, required by the `ref` fixup.
     * Retained from the initial render and extended by each update batch.
     */
    _doenetIdToComponentIdx: Record<string, number> = {};
    /**
     * Whether `returnFlatDastFromJS` has run, installing the persistent
     * `updateRenderersCallback` and seeding the lookup maps above. Until then,
     * `dispatchActionJavascriptFlat` has no callback to capture pushes and no
     * maps to convert them, so it refuses to run rather than silently
     * returning an empty update map.
     */
    _javascriptInitialRenderDone = false;

    isProcessingPromise = Promise.resolve();

    // --- Multi-core host support (#1466, stream E of #1441) ---------------
    //
    // One worker process can host several independent cores, collapsing the
    // ~104 MB per-worker fixed floor (script eval + WASM) to one copy per
    // page. The worker's default exposed instance doubles as the host: the
    // main thread calls `createCore` with a transferred `MessagePort` and
    // drives the new core over that port with the same Comlink API a
    // dedicated worker would offer. All cores share this worker's WASM
    // instance (wasm-bindgen `init` is idempotent per module scope); each
    // core is a separate `PublicDoenetMLCore` / JS core with its own state.

    /** Cores created via `createCore`, so `destroyCore` can release them. */
    _hostedCores: Map<number, { core: CoreWorker; port: MessagePort }> =
        new Map();
    _nextHostedCoreId = 1;
    /**
     * Whether this instance is a hosted core (created via `createCore`) rather
     * than the worker's default (host) instance. A hosted core shares the
     * worker thread with its siblings, so its `terminate()` must free only its
     * own Rust/JS cores and NOT `close()` the worker — that would take every
     * sibling core down with it.
     */
    _isHostedCore = false;

    /**
     * Create an additional, independent core in this worker and expose it on
     * `port` via Comlink. Returns an id for a later `destroyCore` call.
     */
    async createCore(port: MessagePort): Promise<number> {
        const core = new CoreWorker();
        core._isHostedCore = true;
        Comlink.expose(core, port);
        const id = this._nextHostedCoreId++;
        this._hostedCores.set(id, { core, port });
        return id;
    }

    /**
     * Release a core created by `createCore`: give it a graceful
     * `terminate()` (frees the Rust core and JS core), then close its port
     * and drop the reference. Best-effort — a torn-down document must never
     * take its sibling cores with it.
     */
    async destroyCore(id: number) {
        const entry = this._hostedCores.get(id);
        if (!entry) {
            return;
        }
        this._hostedCores.delete(id);
        try {
            await entry.core.terminate();
        } catch (err) {
            console.error("Error terminating hosted core", err);
        } finally {
            entry.port.close();
        }
    }

    setCoreType(core_type: CoreType) {
        if (core_type === "cells") {
            throw Error(
                "The cells core runs in its own worker (cells-worker.js)",
            );
        }
        this.core_type = core_type;
    }

    /**
     * Set the flags and, when given, the locale, and keep the attempt
     * (activity, document, attempt number, requested variant) for the
     * JavaScript core's flat-DAST load. The calls a viewer made before,
     * `setFlags` and `setLocaleData`, still work on their own.
     */
    async initialize({ flags, localeData, ...attempt }: CoreInitializeOptions) {
        await this.setFlags({ flags });
        if (localeData) {
            await this.setLocaleData({ localeData });
        }
        this._attempt = attempt;
    }

    async setSource(args: { source: string; dast: DastRoot }) {
        const isProcessingPromise = this.isProcessingPromise;
        let { promise, resolve } = promiseWithResolver();
        this.isProcessingPromise = promise;

        await isProcessingPromise;

        try {
            if (!this.wasm_initialized) {
                await ensureWasmInitialized();
                this.wasm_initialized = true;
            }

            if (!this.doenetCore) {
                this.doenetCore = PublicDoenetMLCore.new();
            }
            if (this.core_type === "javascript") {
                if (!this.javascriptCore) {
                    this.javascriptCore = new PublicDoenetMLCoreJavascript();
                }
                this.javascriptCore.setSource(args.source);
            }

            // We need to cast `args.dast` to `DastRootInCore` because
            // a real `DastRoot` allows things like comments and cdata, etc.
            // These are assume to be filtered out by the time we send data to core.
            this.doenetCore.set_source(
                args.dast as DastRootInCore,
                args.source,
            );
            this.source_set = true;
            this._initializationDataReleased = false;
        } catch (err) {
            console.error("Error when setting source", err);
            throw err;
        } finally {
            // Always release the queue, even on a throw (e.g. a transient WASM
            // init failure). Skipping this leaves `isProcessingPromise`
            // unresolved, which permanently deadlocks every later call — and
            // hangs the viewer with no way to recover. See
            // Doenet/DoenetApps#2957.
            resolve();
        }
    }

    async setFlags(args: { flags: Flags }) {
        const isProcessingPromise = this.isProcessingPromise;
        let { promise, resolve } = promiseWithResolver();
        this.isProcessingPromise = promise;

        await isProcessingPromise;

        try {
            if (!this.wasm_initialized) {
                await ensureWasmInitialized();
                this.wasm_initialized = true;
            }

            if (!this.doenetCore) {
                this.doenetCore = PublicDoenetMLCore.new();
            }
            if (this.core_type === "javascript") {
                if (!this.javascriptCore) {
                    this.javascriptCore = new PublicDoenetMLCoreJavascript();
                }
                this.javascriptCore.setFlags(args.flags);
            }

            this.doenetCore.set_flags(JSON.stringify(args.flags));
            this.flags_set = true;
        } finally {
            // Always release the queue, even if WASM init or set_flags throws,
            // so a transient failure doesn't deadlock all later calls
            // (Doenet/DoenetApps#2957).
            resolve();
        }
    }

    /**
     * Supply the content locale and the message catalogs to translate with.
     *
     * Optional — the core defaults to English — so, unlike `setFlags`, this is
     * not a precondition of `initializeJavascriptCore`. Catalogs cross as
     * plain FTL strings rather than URLs: depending on the bundling variant
     * this worker runs from a blob or an inlined script and cannot reliably
     * resolve a relative fetch.
     *
     * Only the JavaScript core consumes this; the Rust core computes no prose.
     */
    async setLocaleData(args: { localeData: LocaleData }) {
        const isProcessingPromise = this.isProcessingPromise;
        let { promise, resolve } = promiseWithResolver();
        this.isProcessingPromise = promise;

        await isProcessingPromise;

        try {
            if (this.core_type === "javascript") {
                if (!this.javascriptCore) {
                    this.javascriptCore = new PublicDoenetMLCoreJavascript();
                }
                this.javascriptCore.setLocaleData(args.localeData);
            }
        } finally {
            // Always release the queue, so a failure here cannot deadlock
            // every later call (Doenet/DoenetApps#2957).
            resolve();
        }
    }

    async initializeJavascriptCore({
        activityId,
        docId,
        requestedVariantIndex,
        attemptNumber,
    }: {
        activityId: string;
        docId: string;
        requestedVariantIndex: number;
        attemptNumber: number;
    }) {
        const isProcessingPromise = this.isProcessingPromise;
        let { promise, resolve } = promiseWithResolver();
        this.isProcessingPromise = promise;

        await isProcessingPromise;

        // The preconditions below share this `try` without being part of the
        // document build, so the `catch` has to tell them apart; see there.
        let buildingDocument = false;

        try {
            // Checked inside the `try`, so that a failed precondition
            // releases the queue in the `finally` like every other failure
            // here. Thrown ahead of it, the queue stayed held and every later
            // call on this worker hung (Doenet/DoenetApps#2957; #1312 tracks
            // the methods below that still check ahead of their `try`).
            if (
                !this.source_set ||
                !this.flags_set ||
                !this.javascriptCore ||
                !this.doenetCore
            ) {
                throw Error(
                    "Cannot initialize javascript core before setting source and flags",
                );
            }
            if (this._initializationDataReleased) {
                throw Error(RELEASED_INITIALIZATION_DATA_MESSAGE);
            }

            buildingDocument = true;
            discardStalePanicMessage();

            let normalizedRoot = this.doenetCore.return_normalized_dast_root();

            const doenetCore = this.doenetCore;

            function updateRootNames(reportAll: boolean) {
                return doenetCore.update_root_names(reportAll);
            }

            function resolvePath(
                path: PathToCheck,
                origin: number,
                skip_parent_search: boolean,
            ): RefResolution {
                return doenetCore.resolve_path(
                    path,
                    origin,
                    skip_parent_search,
                );
            }
            function addNodesToResolver(
                flat_fragment: FlatFragment,
                index_resolution: IndexResolution,
            ) {
                doenetCore.add_nodes_to_resolver(
                    flat_fragment,
                    index_resolution,
                );
            }
            function replaceIndexResolutionsInResolver(
                components: ContentVector,
                index_resolution: IndexResolution,
            ) {
                doenetCore.replace_index_resolutions_in_resolver(
                    components,
                    index_resolution,
                );
            }
            function deleteNodesFromResolver(node_list: NodeList) {
                doenetCore.delete_nodes_from_resolver(node_list);
            }
            // so that a load stopping on a circular dependency is rebuilt from
            // the resolver as it was before (DIAGNOSTICS-2.5)
            function saveResolver() {
                doenetCore.save_resolver();
            }
            function restoreResolver() {
                return doenetCore.restore_resolver();
            }
            function releaseSavedResolver() {
                doenetCore.release_saved_resolver();
            }

            const initializedResult =
                await this.javascriptCore.initializeWorker({
                    activityId,
                    docId,
                    requestedVariantIndex,
                    attemptNumber,
                    normalizedRoot,
                    addNodesToResolver,
                    replaceIndexResolutionsInResolver,
                    deleteNodesFromResolver,
                    resolvePath,
                    updateRootNames,
                    saveResolver,
                    restoreResolver,
                    releaseSavedResolver,
                });
            this.javascript_initialized = true;
            // The JavaScript core has consumed the normalized DAST; free the
            // Rust core's retained copy of the document DAST (the rust
            // core-type path still needs it for later
            // `returnNormalizedDastRoot` calls, so only release here).
            this.doenetCore.release_initialization_data();
            this._initializationDataReleased = true;
            return initializedResult;
        } catch (err) {
            console.error(err);
            // The two preconditions are about this worker's own call sequence,
            // not about the document: no source set yet, or a second
            // initialization from a DAST the first one released (#1533, which
            // happened when two boot sequences interleaved on one worker).
            // Both are conditions a fresh worker would not be in, so they are
            // rethrown unmarked and stay retryable. Marking them would tell
            // the reader their document is broken and refuse the retry that
            // would have fixed it -- the opposite of #1920's point.
            if (!buildingDocument) {
                throw err;
            }

            // Past the preconditions, everything is this document being
            // built: the Rust core flattening its DAST, the resolver, the
            // JavaScript core's construction. A failure is deterministic, so
            // the boot ladder is told not to retry it and to show what broke
            // (#1920).
            //
            // The read also clears the slot, so a later failure in this worker
            // cannot report a panic that belonged to an earlier one.
            //
            // Read off the module rather than off `this.doenetCore`: the
            // failure this improves is the one where the wasm instance has
            // just trapped, and a method call on the core would throw
            // "recursive use of an object" instead of returning the message
            // (see `take_last_panic_message` in `lib-js-wasm-binding`).
            throwAsDocumentBuildError(err, readPanicMessage());
        } finally {
            resolve();
        }
    }

    async generateJavascriptDast(
        args: {
            coreId: string;
            userId?: string;
            cid: string | null;
            theme?: "dark" | "light";
            /** The reader's style overrides, which the JavaScript core
             * applies to its renderers' styles. */
            styleOverrides?: ReaderStyleOverrides | null;
            requestedVariant?: Record<string, any>;
            stateVariableChanges?: string;
            initializeCounters: Record<string, number>;
        },
        updateRenderersCallback: UpdateRenderersCallback,
        reportScoreAndStateCallback: ReportScoreAndStateCallback,
        requestAnimationFrame: RequestAnimationFrame,
        cancelAnimationFrame: CancelAnimationFrame,
        copyToClipboard: CopyToClipboard,
        sendEvent: SendEvent,
        requestSolutionView: RequestSolutionView,
    ): Promise<
        | (FlatDastRootWithErrors & {
              success: true;
              [key: string]: any;
          })
        | { success: false; errMsg: string; coreId?: string }
    > {
        const isProcessingPromise = this.isProcessingPromise;
        let { promise, resolve } = promiseWithResolver();
        this.isProcessingPromise = promise;

        await isProcessingPromise;

        if (!this.javascript_initialized || !this.javascriptCore) {
            throw Error(
                "Cannot return javascript dast before initializing javascript core",
            );
        }

        try {
            discardStalePanicMessage();
            const result = (await this.javascriptCore?.createCoreGenerateDast(
                args,
                updateRenderersCallback,
                reportScoreAndStateCallback,
                requestAnimationFrame,
                cancelAnimationFrame,
                copyToClipboard,
                sendEvent,
                requestSolutionView,
            )) as any;

            // A trap does not arrive here as a rejection. The JavaScript core
            // catches its own throws and reports them by returning
            // `{ success: false, errMsg }`, and a Rust trap during evaluation
            // -- the core calls back into the resolver throughout -- is a throw
            // like any other, so it comes back as `errMsg: "unreachable"`.
            // Left alone it would reach the reader as that bare word, skipping
            // both the recorded panic message and the teardown a poisoned wasm
            // instance needs.
            //
            // A message in the slot is the evidence: it was cleared above, so
            // anything in it now was recorded during this build.
            if (result?.success === false) {
                const panicMessage = readPanicMessage();
                if (panicMessage !== undefined) {
                    throwAsDocumentBuildError(
                        new Error(result.errMsg ?? ""),
                        panicMessage,
                    );
                }
            }

            return result;
        } catch (err) {
            console.error(err);
            // `createCoreGenerateDast` reports an ordinary core failure by
            // returning `{ success: false, errMsg }`, which the caller already
            // shows. A *rejection* here got as far as evaluating the document
            // and is likewise deterministic.
            //
            // The panic message is read here too, not only on the
            // initialization path: `createCoreGenerateDast` builds `Core`
            // before its own `try`, and that constructor calls back into the
            // Rust core (`updateRootNames`). A trap there would otherwise
            // reach the reader as the bare word `unreachable`.
            throwAsDocumentBuildError(err, readPanicMessage());
        } finally {
            resolve();
        }
    }

    /**
     * Return the document, run through core, as flat DAST. `variantIndex` picks which
     * variant of the document to build (1 unless given); only the JavaScript core has
     * variants.
     */
    async returnDast({
        variantIndex = this._attempt.requestedVariantIndex ?? 1,
    }: { variantIndex?: number } = {}): Promise<FlatDastRootWithErrors> {
        const isProcessingPromise = this.isProcessingPromise;
        let { promise, resolve } = promiseWithResolver();
        this.isProcessingPromise = promise;

        await isProcessingPromise;

        if (!this.source_set || !this.flags_set || !this.doenetCore) {
            throw Error("Cannot return dast before setting source and flags");
        }

        try {
            // The current cores send the flat DAST in their own types,
            // which predate the core API's (no `writable`); a viewer reads
            // them as it reads the cells core's.
            if (this.core_type === "javascript") {
                return (await this.returnFlatDastFromJS(
                    variantIndex,
                )) as unknown as FlatDastRootWithErrors;
            } else {
                return this.doenetCore.return_dast() as FlatDastRootWithErrors;
            }
        } catch (err) {
            console.error(err);
            throw err;
        } finally {
            resolve();
        }
    }

    /**
     * Return the pre-expansion normalized DAST (every source element keeps its
     * resolver-known id even when its expansion errors).  Used by the LSP's
     * `RustResolverAdapter` to map reference-making composites like
     * `<module copy="$x">` that would otherwise be replaced with id-less error
     * entries in the post-expansion `returnDast` output (#1154).
     */
    async returnNormalizedDastRoot() {
        if (!this.source_set || !this.doenetCore) {
            throw Error(
                "Cannot return normalized dast root before setting source",
            );
        }
        if (this.core_type === "javascript") {
            // The JS core doesn't expose a normalized DAST today; the LSP's
            // resolver path uses the rust core, so this is unreachable for
            // resolver consumers — return the minimal shape consumers expect.
            return { nodes: [] };
        }
        if (this._initializationDataReleased) {
            throw Error(RELEASED_INITIALIZATION_DATA_MESSAGE);
        }
        return this.doenetCore.return_normalized_dast_root();
    }

    /**
     * Transform the initial output of the JavaScript core into the flat data structure
     * produces by the rust core and expected by the `doenetml-prototype`
     */
    private async returnFlatDastFromJS(variantIndex: number) {
        if (!this.javascriptCore || !this.doenetCore) {
            throw Error("Cannot return dast before setting source and flags");
        }
        if (this._initializationDataReleased) {
            throw Error(RELEASED_INITIALIZATION_DATA_MESSAGE);
        }

        let normalizedRoot = this.doenetCore.return_normalized_dast_root();
        const doenetCore = this.doenetCore;

        function updateRootNames(reportAll: boolean) {
            return doenetCore.update_root_names(reportAll);
        }

        function resolvePath(
            path: PathToCheck,
            origin: number,
            skip_parent_search: boolean,
        ): RefResolution {
            return doenetCore.resolve_path(path, origin, skip_parent_search);
        }
        function addNodesToResolver(
            flat_fragment: FlatFragment,
            index_resolution: IndexResolution,
        ) {
            doenetCore.add_nodes_to_resolver(flat_fragment, index_resolution);
        }
        function replaceIndexResolutionsInResolver(
            components: ContentVector,
            index_resolution: IndexResolution,
        ) {
            doenetCore.replace_index_resolutions_in_resolver(
                components,
                index_resolution,
            );
        }
        function deleteNodesFromResolver(node_list: NodeList) {
            doenetCore.delete_nodes_from_resolver(node_list);
        }
        // so that a load stopping on a circular dependency is rebuilt from
        // the resolver as it was before (DIAGNOSTICS-2.5)
        function saveResolver() {
            doenetCore.save_resolver();
        }
        function restoreResolver() {
            return doenetCore.restore_resolver();
        }
        function releaseSavedResolver() {
            doenetCore.release_saved_resolver();
        }

        this._flatJsLoaded = undefined;
        const initialized = await this.javascriptCore.initializeWorker({
            activityId: this._attempt.activityId ?? "a",
            docId: this._attempt.docId ?? "a",
            requestedVariantIndex: variantIndex,
            attemptNumber: this._attempt.attemptNumber ?? 1,
            normalizedRoot,
            addNodesToResolver,
            replaceIndexResolutionsInResolver,
            deleteNodesFromResolver,
            resolvePath,
            updateRootNames,
            saveResolver,
            restoreResolver,
            releaseSavedResolver,
        });
        this.javascript_initialized = true;
        // The JavaScript core has consumed the normalized DAST; free the
        // Rust core's retained copy of the document DAST (the rust core-type
        // path still needs it for later `returnNormalizedDastRoot` calls, so
        // only release here).
        this.doenetCore.release_initialization_data();
        this._initializationDataReleased = true;

        const args = {
            coreId: "a",
            cid: null,
            initializeCounters: {},
        };

        let updateInstructions = null;

        // The JS core pushes renderer updates through `updateRenderersCallback`.
        // The initial render arrives once with `{ init: true }`; every later
        // batch (e.g. triggered by `requestAction`) is appended to a buffer that
        // `dispatchActionJavascriptFlat` drains. This callback is installed once
        // on the persistent core, so it keeps receiving pushes for the core's
        // lifetime; later batches are only buffered while an action is in flight
        // (`_capturingJavascriptUpdates`) so out-of-action pushes don't grow the
        // buffer without bound.
        this._javascriptUpdateBuffer = [];
        const updateRenderersCallback = (args: any) => {
            if (args.init) {
                updateInstructions = args.updateInstructions;
            } else if (
                this._capturingJavascriptUpdates &&
                args.updateInstructions
            ) {
                this._javascriptUpdateBuffer.push(...args.updateInstructions);
            }
        };

        // The host's callbacks where it set them, else no-op stubs (a
        // non-interactive context, e.g. pretext export): the core requires
        // these to be functions. A report the core marks `pending` mirrors
        // what it is still holding back, which a host does not save.
        const reportScoreAndStateCallback = (args: any) => {
            if (args?.pending) return;
            // A `Comlink.proxy` answers with a promise, not awaited here.
            Promise.resolve(
                this._reporter?.({ score: args.score, state: args.state }),
            ).catch((err) =>
                console.error("the host's state reporter failed", err),
            );
        };
        const requestAnimationFrame = (_args: any) => {};
        const cancelAnimationFrame = (_args: any) => {};
        const copyToClipboard = (_args: any) => {};
        const sendEvent = (event: any) => {
            Promise.resolve(this._sendEvent?.(event)).catch((err) =>
                console.error("the host's event sender failed", err),
            );
        };
        const requestSolutionView = (componentIdx: number) =>
            this._requestSolutionView
                ? this._requestSolutionView(componentIdx)
                : Promise.resolve({ allowView: true });

        const coreResult = await this.javascriptCore.createCoreGenerateDast(
            args,
            updateRenderersCallback,
            reportScoreAndStateCallback,
            requestAnimationFrame,
            cancelAnimationFrame,
            copyToClipboard,
            sendEvent,
            requestSolutionView,
        );

        if (!coreResult.success) {
            console.error(coreResult.errMsg);
            throw Error(coreResult.errMsg);
        }

        if (updateInstructions === null) {
            throw Error(
                "Need to address case where do not get updateRenderersCallback before dast",
            );
        }

        const documentToRender = coreResult.coreInfo.documentToRender;

        const { activityId, docId } = this._attempt;
        this._flatJsLoaded = {
            generatedVariant: {
                // Plain JSON: a math value in it crosses as its serialized
                // form, which `serializedComponentsReviver` revives.
                variantInfo: JSON.parse(
                    coreResult.coreInfo.generatedVariantString,
                ),
                allPossibleVariants: coreResult.coreInfo.allPossibleVariants,
                activityId,
                docId,
            },
            structure: {
                activityId,
                docId,
                args: {
                    allPossibleVariants: initialized?.allPossibleVariants,
                    baseComponentCounts: initialized?.baseComponentCounts,
                },
            },
        };

        // Retain the maps that `flatDastUpdateFromJS` needs (element-type lookup
        // for fixups and the `ref` referent lookup), seeded with the document
        // root and extended with every component in the initial render.
        const { componentIdxToName, doenetIdToComponentIdx } =
            seedInstructionMaps(documentToRender, updateInstructions);
        this._componentIdxToName = componentIdxToName;
        this._doenetIdToComponentIdx = doenetIdToComponentIdx;
        this._javascriptInitialRenderDone = true;

        const flat_dast = flatDastFromJS(documentToRender, updateInstructions);
        return flat_dast;
    }

    /**
     * Dispatch the action `actionName` of `componentIdx` to the Javascript core,
     * which will execute that action and return the result.
     */
    async dispatchActionJavascript(actionArgs: {
        actionName: string;
        componentIdx: number | undefined;
        args: Record<string, any>;
    }) {
        const isProcessingPromise = this.isProcessingPromise;
        let { promise, resolve } = promiseWithResolver();
        this.isProcessingPromise = promise;

        await isProcessingPromise;

        if (!this.source_set || !this.flags_set || !this.javascriptCore) {
            throw Error("Cannot handle action before setting source and flags");
        }

        // TODO: handle case if dispatchAction is called before returnDast

        try {
            return await this.javascriptCore.requestAction(actionArgs);
        } catch (err) {
            console.error(err);
            throw err;
        } finally {
            resolve();
        }
    }

    /**
     * Dispatch the action `actionName` of `componentIdx` to the JavaScript core
     * and return the resulting FlatDast update map, matching the shape returned
     * by the rust core's `dispatchAction` (`ActionResponse["payload"]`).
     *
     * The JS core uses a push model: `requestAction` resolves with only
     * `{ actionId }`, while the actual renderer updates are pushed
     * asynchronously through the persistent `updateRenderersCallback` installed
     * during the initial render (see `returnFlatDastFromJS`). This method
     * bridges that push model to the prototype's pull-based `dispatchAction`
     * thunk: it clears the update buffer, awaits the action, then drains and
     * converts the buffered batches via `flatDastUpdateFromJS`.
     *
     * Requires the initial render (`returnFlatDastFromJS`, via `returnDast`) to
     * have run first — that is what installs the persistent callback and seeds
     * the lookup maps; otherwise this throws rather than returning an empty map.
     *
     * Known gaps (acceptable for this milestone):
     * - Updates that arrive with no in-flight action (animations, deferred async
     *   resolution) are not delivered by this return-based API. The persistent
     *   callback only buffers while an action is in flight, so such pushes are
     *   dropped rather than buffered.
     * - `requestAction` resolving does not guarantee every async renderer push
     *   has flushed; only synchronously-available batches are drained.
     */
    async dispatchActionJavascriptFlat(actionArgs: {
        actionName: string;
        componentIdx: number | undefined;
        args: Record<string, any>;
    }): Promise<Record<number, FlatDastElementUpdateFromJS>> {
        const isProcessingPromise = this.isProcessingPromise;
        let { promise, resolve } = promiseWithResolver();
        this.isProcessingPromise = promise;

        await isProcessingPromise;

        try {
            if (!this.source_set || !this.flags_set || !this.javascriptCore) {
                throw Error(
                    "Cannot handle action before setting source and flags",
                );
            }
            if (!this._javascriptInitialRenderDone) {
                // The persistent update callback and the lookup maps are
                // installed by `returnFlatDastFromJS`; without them this method
                // would capture nothing and return an empty update map.
                throw Error(
                    "Cannot dispatch a flat action before the initial render (returnDast) has run",
                );
            }

            this._javascriptUpdateBuffer = [];
            this._capturingJavascriptUpdates = true;

            // Translate the prototype's rust action name to the JS core's name
            // when they differ (e.g. point `move` -> `movePoint`).
            const componentType =
                actionArgs.componentIdx != null
                    ? this._componentIdxToName[actionArgs.componentIdx]
                    : undefined;
            const translatedActionName = translateJsCoreActionName(
                componentType,
                actionArgs.actionName,
            );

            const actionResult = await this.javascriptCore.requestAction({
                ...actionArgs,
                actionName: translatedActionName,
            });

            // `requestAction` reports failures by returning `{ success: false,
            // errMsg }` rather than throwing, so surface them instead of
            // silently returning an empty update map.
            if (
                actionResult &&
                typeof actionResult === "object" &&
                "success" in actionResult &&
                actionResult.success === false
            ) {
                const actionLabel =
                    translatedActionName === actionArgs.actionName
                        ? `"${actionArgs.actionName}"`
                        : `"${actionArgs.actionName}" (translated to "${translatedActionName}")`;
                throw Error(
                    `Action ${actionLabel} failed: ${
                        actionResult.errMsg ?? "unknown error"
                    }`,
                );
            }

            // Disable capture and snapshot+clear the buffer as one synchronous
            // unit. There is no `await` between these statements, so no
            // `updateRenderersCallback` push can interleave: turning capture off
            // first guarantees a push can never land in the fresh buffer before
            // we stop accepting, while the snapshot still holds everything that
            // accumulated during `requestAction`. (Pushes that arrive on later
            // ticks, after capture is off, are the documented animation/async
            // gap and are intentionally not delivered by this return-based API.)
            this._capturingJavascriptUpdates = false;
            const batches = this._javascriptUpdateBuffer;
            this._javascriptUpdateBuffer = [];

            // The components the viewer holds before this action; one the
            // action introduced is shipped whole. Then keep the lookup maps
            // current and convert the drained batches into the update map.
            const known = new Set(
                Object.keys(this._componentIdxToName).map(Number),
            );
            collectInstructionMaps(
                batches,
                this._componentIdxToName,
                this._doenetIdToComponentIdx,
            );

            return flatDastUpdateFromJS(
                batches,
                this._componentIdxToName,
                this._doenetIdToComponentIdx,
                known,
            );
        } catch (err) {
            console.error(err);
            throw err;
        } finally {
            this._capturingJavascriptUpdates = false;
            resolve();
        }
    }

    /**
     * Resolve `path` to a node, starting the search from node `origin` and
     * following the DoenetML core's name-scoping rules.  Used by the language
     * server to back `$ref` / `$ref.member` autocomplete.
     *
     * `setSource` and `setFlags` must have run first: like `dispatchAction`
     * and `returnDast`, this throws otherwise rather than resolving against an
     * empty core (which would yield confusing Rust-side panics).
     *
     * By default the search recurses into `origin`'s ancestor scopes to match
     * the first path segment; set `skipParentSearch` to search only
     * descendants of `origin` instead.
     */
    async resolvePath(args: {
        path: PathToCheck;
        origin: number;
        skipParentSearch: boolean;
    }): Promise<RefResolution> {
        const isProcessingPromise = this.isProcessingPromise;
        let { promise, resolve } = promiseWithResolver();
        this.isProcessingPromise = promise;

        await isProcessingPromise;

        if (!this.source_set || !this.flags_set || !this.doenetCore) {
            throw Error(
                "Cannot resolve a path before setting source and flags",
            );
        }

        try {
            return this.doenetCore.resolve_path(
                args.path,
                args.origin,
                args.skipParentSearch,
            );
        } finally {
            resolve();
        }
    }

    /**
     * Carry out a renderer action and return the element updates it caused.
     * The JavaScript core's go through `dispatchActionJavascriptFlat`, which
     * collects the updates that core pushes and converts them to flat DAST.
     */
    async dispatchAction(action: CoreAction): Promise<ActionResponse> {
        if (this.core_type === "javascript") {
            const updates = await this.dispatchActionJavascriptFlat({
                actionName: action.actionName,
                componentIdx: action.componentIdx,
                args: action.args ?? {},
            });
            const payload: ActionResponse["payload"] = {};
            for (const [idx, update] of Object.entries(updates)) {
                payload[Number(idx)] = { type: "elementUpdate", ...update };
            }
            return { payload };
        }

        const isProcessingPromise = this.isProcessingPromise;
        let { promise, resolve } = promiseWithResolver();
        this.isProcessingPromise = promise;

        await isProcessingPromise;

        if (!this.source_set || !this.flags_set || !this.doenetCore) {
            throw Error("Cannot handle action before setting source and flags");
        }

        // TODO: handle case if dispatchAction is called before returnDast

        try {
            // The Rust core's binding types its actions as the few it
            // carries out; it reports any other as an error.
            let flat_dast_element_updates = this.doenetCore.dispatch_action(
                action as unknown as _Action,
            );
            return flat_dast_element_updates;
        } catch (err) {
            console.error(err);
            throw err;
        } finally {
            resolve();
        }
    }

    /**
     * Attempt to resolve `path` immediately by forcibly resolving any composite components required
     * to determine the ref resolution. If the path is resolved to a node index without any unresolved path left,
     * then return the node index. Otherwise return -1.
     *
     * By default, the search for the path begins at the document root, node 0. Specify a node index for `origin`
     * to change where the search begins.
     *
     * By default, the search begins by recursing to the parents of `origin` to match the first part of the path.
     * Specify `skip_parent_search` to bypass that stage and only search descendants of `origin`.
     *
     * At present, this function is implemented only for string indices within the path.
     * An error is thrown if the index of a path contains any references to other nodes.
     */
    async resolvePathJavascript(name: string, origin = 0) {
        const isProcessingPromise = this.isProcessingPromise;
        let { promise, resolve } = promiseWithResolver();
        this.isProcessingPromise = promise;

        await isProcessingPromise;

        if (
            !this.source_set ||
            !this.flags_set ||
            !this.doenetCore ||
            !this.javascriptCore
        ) {
            throw Error("Cannot resolve path before setting source and flags");
        }

        try {
            let nodeIdx = await resolvePathImmediatelyToNodeIdx(
                name,
                this.doenetCore,
                this.javascriptCore,
                origin,
            );
            return nodeIdx;
        } catch (err) {
            console.error(err);
            throw err;
        } finally {
            resolve();
        }
    }

    async terminate() {
        const isProcessingPromise = this.isProcessingPromise;
        let { promise, resolve } = promiseWithResolver();
        this.isProcessingPromise = promise;

        await isProcessingPromise;

        // TODO: need to call terminate on doenetCore
        // so that it can attempt to send final state (to allow it to be saved)
        // before terminating

        this.doenetCore?.free();
        this.doenetCore = undefined;

        // Since we store source and flags in doenetCore,
        // we lose source and flags when terminating it.
        this.source_set = false;
        this.flags_set = false;

        if (this.javascriptCore) {
            try {
                await this.javascriptCore.terminate();
            } catch (err) {
                console.error(err);
                throw err;
            } finally {
                resolve();
            }
        } else {
            resolve();
        }

        // Terminate the worker itself — but only for the worker's default
        // (host) instance. A hosted core (#1466) shares the thread with its
        // sibling cores, so closing here would take them all down; its
        // teardown ends after freeing the Rust and JS cores above. The host
        // worker is instead force-terminated natively (or destroyed
        // per-core via `destroyCore`) from the main thread.
        if (!this._isHostedCore) {
            close();
        }
    }

    async returnAllStateVariables(consoleLogComponents = false) {
        if (this.javascriptCore) {
            return this.javascriptCore.returnAllStateVariables(
                consoleLogComponents,
            );
        } else {
            return {};
        }
    }

    setStateReporter(
        reporter: ((report: ScoreAndStateReport) => unknown) | null,
    ) {
        this._reporter = reporter ?? undefined;
    }

    setEventSender(send: ((event: unknown) => unknown) | null) {
        this._sendEvent = send ?? undefined;
    }

    setSolutionViewRequester(
        request:
            ((componentIdx: number) => Promise<{ allowView: boolean }>) | null,
    ) {
        this._requestSolutionView = request ?? undefined;
    }

    /** The JavaScript core's, after a flat-DAST load; the Rust core
     * reports none. */
    async generatedVariant(): Promise<GeneratedVariant | null> {
        return this._flatJsLoaded?.generatedVariant ?? null;
    }

    /** The JavaScript core's, after a flat-DAST load; the Rust core
     * reports none. */
    async documentStructure(): Promise<DocumentStructure | null> {
        return this._flatJsLoaded?.structure ?? null;
    }

    /** None: `generatedVariant` reports the JavaScript core's whole. */
    async variant(): Promise<LoadedVariant | null> {
        return null;
    }

    /** None apart from a load's: these cores do not send diagnostics in
     * their flat DAST yet. */
    async diagnostics(): Promise<DiagnosticRecord[]> {
        return [];
    }

    // Turn on or off recording of the visibility of document components,
    // depending if the document itself is visible
    handleVisibilityChange(documentIsVisible: boolean) {
        if (this.javascriptCore) {
            this.javascriptCore.handleVisibilityChange(documentIsVisible);
        }
    }

    /**
     * Call submitAnswer on all answers in the document
     */
    async submitAllAnswers() {
        if (this.javascriptCore) {
            // Awaited, so that a rejection (such as a document stopped by a
            // circular dependency) reaches the caller rather than going
            // unhandled.
            await this.javascriptCore.submitAllAnswers();
        }
    }

    /**
     * Immediately save all document state to the database,
     * ignoring any timeouts
     */
    async saveImmediately() {
        if (this.javascriptCore) {
            this.javascriptCore.saveImmediately();
        }
    }

    /**
     * Flush-state-on-demand (Doenet/DoenetML#1440): after letting in-flight
     * updates settle, push any pending state through the normal
     * `reportScoreAndState` pipeline so a persistence host saves it, letting a
     * host tear this document down losslessly. Returns whether this core held
     * any state (`false` when the core/document has not been created yet —
     * nothing to lose on teardown).
     */
    async flushState(): Promise<boolean> {
        if (this.javascriptCore) {
            return await this.javascriptCore.flushState();
        }
        return false;
    }

    async _getTests() {
        // This function is only used in a testing environment
        // and so doesn't need the usual amount of caution.
        return this.doenetCore?._get_tests();
    }

    async _runTest(testName: string) {
        // This function is only used in a testing environment
        // and so doesn't need the usual amount of caution.
        return this.doenetCore?._run_test(testName);
    }
}

function promiseWithResolver() {
    let resolve: (value: void) => void;
    let reject: (reason: unknown) => void;
    const promise: Promise<void> = new Promise((res, rej) => {
        resolve = res;
        reject = rej;
    });
    return { promise, resolve: resolve!, reject: reject! };
}

// We are exporting `void`, but we have to export _something_ to get the module to work correctly
export default Comlink.expose(new CoreWorker());
