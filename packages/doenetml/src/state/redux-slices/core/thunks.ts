import * as Comlink from "comlink";
import { type RefusalNote, refusalNotes } from "../../refusal-notes";
import { cidFromText } from "@doenet/utils";
import { createLoggingAsyncThunk } from "../../hooks";
import type { ActionResponse } from "@doenet/doenetml-worker-rust";
import type {
    CoreAction,
    DoenetCoreWorker,
    GeneratedVariant,
    ScoreAndStateReport,
} from "@doenet/doenetml-worker";
import type { LocaleData } from "@doenet/i18n";
import type { DiagnosticRecord, ReaderStyleOverrides } from "@doenet/utils";
import { doenetGlobalConfig } from "../../../global-config";
import { shareCompiledWasm } from "../../../cells-wasm";
import {
    createCoreWorkerHandle,
    type CoreWorkerHandle,
} from "../../core-worker-pool";
import type { AppDispatch, RootState } from "../../store";
import type { CoreWorker, DoenetInstance } from "../../instance";
import {
    isStaleLoad,
    sendDiagnostics,
    whenLoadOvertaken,
} from "../../instance";
import { _coreReducerActions, selfSelector } from "./slice";
import { _dastReducerActions } from "../dast";
import { DoenetMLFlags, defaultFlags } from "../../../DoenetML";
import {
    endLoadingHold,
    holdStateSaves,
    takesAction,
    receiveStateReport,
    reportScoreAndState,
    releaseStateSaveHold,
    requestSolutionView,
    sendEvent,
} from "../../../host";
import { lazyRenderersSettled } from "../../../renderers/lazy-renderers";
import { isDocumentBuildError, isMissingFileError } from "../../boot";

/** The attempt a document loads as, and the state saved from it. */
export type Attempt = {
    activityId?: string;
    docId?: string;
    attemptNumber?: number;
    requestedVariantIndex?: number;
    /** The number the document's first division on a counter takes
     * (`DoenetML`'s `initializeCounters`, #3996). */
    initializeCounters?: Record<string, number>;
    initialState?: Record<string, any> | null;
    /** The host's locale and the catalogs to render the document's words
     * with (`DoenetML`'s `documentLocale` and `localeResources`); a
     * `<document lang>` overrides the locale. A new one reloads. */
    localeData?: LocaleData;
};

/** Mark the core as failed, and tell the host. */
export function enterErrorState(
    dispatch: (action: unknown) => unknown,
    instance: DoenetInstance,
) {
    dispatch(_coreReducerActions._setInErrorState(true));
    instance.host.setIsInErrorState?.(true);
}

/** The message of what made a load fail: empty when it had none, which
 * the viewer shows in the reader's language (`document-load-failed`). */
export function loadErrorMessage(error: unknown): string {
    return error instanceof Error ? error.message : String(error);
}

/**
 * A load failed: unless another load has overtaken it, mark the core as
 * failed, and tell the host, as `DoenetViewer` does, that this load will
 * not be initialized (`coreStartFailedCallback`), once a load. That is
 * whatever failed: the worker could not be created, or would not take the
 * source, the flags or the document. `DoenetViewer` reports a document its
 * core cannot load the same way, since a host that waits for each
 * document to start (`@doenet/standalone`'s boot slots) waits for either
 * `initializedCallback` or this.
 *
 * The host's diagnostics are replaced too, with none, of the source that
 * failed (#3998): the editor replaces its list only when called, and would
 * otherwise keep the previous source's, at that source's positions.
 * `DocViewer` sends none on a failed load; a document with errors is not
 * one, since it loads with them. Its structure is not sent, as `DocViewer`
 * does not: there is none, so the editor's save after "Update" is skipped.
 */
export function failLoad(
    dispatch: (action: unknown) => unknown,
    instance: DoenetInstance,
    generation?: number,
    /** What failed, shown in place of the document. */
    error?: unknown,
) {
    if (isStaleLoad(instance, generation)) return;
    enterErrorState(dispatch, instance);
    if (error !== undefined) {
        dispatch(
            isDocumentBuildError(error)
                ? _coreReducerActions._setDocumentLoadError(
                      loadErrorMessage(error),
                  )
                : isMissingFileError(error)
                  ? _coreReducerActions._setMissingFileError(
                        loadErrorMessage(error),
                    )
                  : _coreReducerActions._setLoadError(loadErrorMessage(error)),
        );
    }
    if (loadFailed(instance)) return;
    instance.startFailureReportedFor = instance.loadGeneration;
    if (instance.loadSource !== undefined) {
        try {
            sendDiagnostics(instance, [], instance.loadSource);
        } catch (e) {
            console.warn("Error in the host's setDiagnosticsCallback", e);
        }
    }
    const { activityId, docId } = instance.host;
    instance.host.coreStartFailedCallback?.({ activityId, docId });
}

/** Whether the document last asked for could not be loaded. */
function loadFailed(instance: DoenetInstance): boolean {
    return instance.startFailureReportedFor === instance.loadGeneration;
}

/** Clear a failure as a reload starts, and tell the host, as `DoenetViewer`
 * does when its document changes; nothing when there was none. */
export function leaveErrorState(
    dispatch: (action: unknown) => unknown,
    state: RootState,
    instance: DoenetInstance,
) {
    if (!selfSelector(state).inErrorState) return;
    dispatch(_coreReducerActions._setInErrorState(false));
    dispatch(_coreReducerActions._setLoadError(null));
    instance.host.setIsInErrorState?.(false);
}

/**
 * Start the document's cells core, wrapped in Comlink
 * for a nice async API, and a function that ends it: on a worker of its
 * own, or one shared with other documents (`../../core-worker-pool`). The
 * prototype viewer runs only the cells core.
 */
export function createWrappedCoreWorker(): CoreWorkerHandle {
    return createCoreWorkerHandle();
}

/**
 * What became of the saved state the worker was given. The cells worker's
 * (`CellsCoreWorker.stateRestore`), not in the shared worker interface.
 */
async function stateRestore(worker: CoreWorker): Promise<string | undefined> {
    return (
        worker as unknown as { stateRestore?: () => Promise<string> }
    ).stateRestore?.();
}

/** The outcomes for work an earlier version of Doenet saved: the
 * JavaScript core, or an earlier minor release of the cells core. */
const OLDER_WORK = new Set(["otherCore", "earlierRelease"]);

/**
 * Tell the reader when the worker could not restore the saved state it was
 * given, whatever the reason, and hold the reports back: the document
 * started fresh, and its first report would replace the saved work for good
 * (#1944, #2759). Each load finds it again; one that restores, or has no
 * state, ends the notice.
 */
function savedStateOutcome(
    dispatch: (action: unknown) => unknown,
    instance: DoenetInstance,
    flags: DoenetMLFlags,
    restore: string | undefined,
) {
    if (restore === undefined || restore === "none" || restore === "restored") {
        dispatch(_coreReducerActions._setSavedStateRefused(null));
        return;
    }
    const held = flags.allowSaveState !== false;
    if (held) holdStateSaves(instance, "refused");
    dispatch(
        _coreReducerActions._setSavedStateRefused({
            held,
            older: OLDER_WORK.has(restore),
        }),
    );
}

/** The cells worker's response to a call (`CellsActionResponse`), not in the
 * shared worker interface. */
type Updates = ActionResponse & {
    refusedRequests?: RefusalNote[];
    wakeIn?: number | null;
};

/** Put what a call changed in the store. */
function takeUpdates(
    dispatch: (action: any) => unknown,
    instance: DoenetInstance,
    updates: Updates,
) {
    // An action that changed nothing on screen (an Enter that committed
    // what the core already had) is no store update: every rendered
    // element's selector would run for nothing.
    if (Object.keys(updates.payload).length > 0) {
        dispatch(_dastReducerActions.processElementUpdates(updates.payload));
    }
    // What it refused, told at the element for a moment, and kept nowhere
    // (ADR 0120 step D).
    const refused = updates.refusedRequests;
    if (refused?.length) refusalNotes(instance).show(refused);
    keepClock(dispatch, instance, updates);
}

/** How long a document that waits for the saved work is left before it is
 * asked again whether it may run, in ms. */
const CLOCK_HELD_MS = 100;

/**
 * Tell the document the time once `wakeIn` ms have passed, and go on as each
 * answer says, so that its animations run whether or not they are drawn
 * (ADR 0116): one may be hidden, in a closed hint or on another page. The
 * core says with each answer when it next needs the time (`wakeIn`), null
 * for not at all; an answer without it says nothing of the time. The next
 * step waits for the answer to the last, so steps never queue up. None while
 * the document waits for the saved work.
 */
function keepClock(
    dispatch: (action: any) => unknown,
    instance: DoenetInstance,
    { wakeIn }: { wakeIn?: number | null },
) {
    if (wakeIn === undefined) return;
    instance.cancelClock?.();
    if (wakeIn === null) return;
    const generation = instance.loadGeneration;
    const timer = setTimeout(async () => {
        instance.cancelClock = undefined;
        const worker = instance.worker as unknown as
            { advanceClock?: () => Promise<Updates> } | undefined;
        if (!worker?.advanceClock || isStaleLoad(instance, generation)) return;
        if (!takesAction(instance, "advanceAnimation")) {
            keepClock(dispatch, instance, { wakeIn: CLOCK_HELD_MS });
            return;
        }
        try {
            const updates = await worker.advanceClock();
            if (isStaleLoad(instance, generation)) return;
            takeUpdates(dispatch, instance, updates);
        } catch (e) {
            if (isStaleLoad(instance, generation)) return;
            enterErrorState(dispatch, instance);
            console.warn("Error while telling the document the time", e);
        }
    }, wakeIn);
    instance.cancelClock = () => {
        clearTimeout(timer);
        instance.cancelClock = undefined;
    };
}

export const coreThunks = {
    /**
     * Create the document's instance of the DoenetCore webworker, unless it
     * has one, and give it its wasm. No initialization is done.
     */
    _loadWorker: createLoggingAsyncThunk(
        "core/loadWorker",
        async (_: void, { extra: instance }) => {
            if (!instance.worker) {
                const { worker, terminate, takesWasm } =
                    createWrappedCoreWorker();
                instance.worker = worker;
                instance.terminate = terminate;
                instance.workerWantsWasm = takesWasm;
            }
            // It takes the wasm the page compiled once for all its documents
            // (about 9 MB a worker saved), before its core starts; on any
            // failure it fetches its own. A load that overtakes another may
            // find the worker still waiting for it. A worker the host lends
            // does as the host has it.
            if (instance.workerWantsWasm) {
                const { worker } = instance;
                await shareCompiledWasm(
                    worker,
                    doenetGlobalConfig.doenetCellsWasmUrl,
                    instance.handshakeBudget?.whileDownloading,
                );
                if (instance.worker === worker) {
                    instance.workerWantsWasm = false;
                }
            }
        },
    ),
    /**
     * Initialize the worker with the flags and the attempt, and give it the
     * host's callbacks: its reports of score and state, its events, and its
     * requests to view a solution go to the document's host
     * (`../../../host`), the latest `PageViewer` was given.
     */
    setFlags: createLoggingAsyncThunk(
        "core/setFlags",
        async (
            {
                flags,
                attempt = {},
                goOnFrom,
                generation,
            }: {
                flags: DoenetMLFlags;
                attempt?: Attempt;
                /** The state to restore in place of the attempt's, whether
                 * or not the host lets its own be loaded. */
                goOnFrom?: DoenetInstance["latestState"];
                /** The load's (`DoenetInstance.loadGeneration`). */
                generation?: number;
            },
            { dispatch, extra: instance },
        ) => {
            if (isStaleLoad(instance, generation)) return;
            dispatch(_coreReducerActions._setFlags(flags));

            await dispatch(coreThunks._loadWorker());
            if (isStaleLoad(instance, generation)) return;

            const worker = instance.worker;
            if (worker == null) {
                failLoad(dispatch, instance, generation);
                throw new Error("No worker loaded");
            }

            try {
                // Each state carries the hash of the source it was saved for
                // (`cid`), inside the state, as the JavaScript core's does: a
                // host keeps the state opaquely, and `SPLICE.getState`'s
                // answer is restored only for the same source
                // (`../../../splice-get-state`).
                // Hashed before the worker starts, so every report goes out
                // at once with it. A hash that fails leaves the state
                // without one, which `SPLICE.getState` then won't restore.
                const cid = await cidFromText(instance.loadSource ?? "").catch(
                    () => undefined,
                );
                if (isStaleLoad(instance, generation)) return;
                await worker.initialize({
                    flags: goOnFrom
                        ? { ...flags, allowLoadState: true }
                        : flags,
                    ...attempt,
                    ...(goOnFrom ? { initialState: goOnFrom } : {}),
                    // The latest, not the attempt's: a change while the
                    // load started is not lost. None is no key, which
                    // the worker reads as none.
                    ...(instance.styleOverrides
                        ? { styleOverrides: instance.styleOverrides }
                        : {}),
                });
                // Before the load's first report, which would replace saved
                // work the worker refuses.
                const restore = await stateRestore(worker);
                if (isStaleLoad(instance, generation)) return;
                // What the throttle held back is of the document going away,
                // and so is what a hold of the last load kept.
                instance.pendingStateReport = undefined;
                releaseStateSaveHold(instance, "refused");
                releaseStateSaveHold(instance, "loading");
                // Accepted, but the core can still refuse it as it loads
                // (`retrieveDast`), and reports a fresh document at once if
                // it does.
                if (restore === "restored") holdStateSaves(instance, "loading");
                savedStateOutcome(dispatch, instance, flags, restore);
                // While they are held, a report of a document another load
                // has replaced is not this one's to hand over (#5943).
                const receive = (
                    report: ScoreAndStateReport,
                    options?: { pending: boolean },
                ) => {
                    const named = withCid(report, cid);
                    if (isStaleLoad(instance, generation)) {
                        if (instance.stateSaveHold) return;
                        const { left } = instance;
                        if (left && left.generation === generation) {
                            // Newer than what was handed over as it was
                            // left, a mirror too: nothing reports it later.
                            reportScoreAndState(left.host, named);
                            return;
                        }
                    } else {
                        instance.latestState = named.state;
                    }
                    receiveStateReport(instance, named, options);
                };
                await worker.setStateReporter(
                    Comlink.proxy((report: ScoreAndStateReport) =>
                        receive(report),
                    ),
                );
                // The cells worker has it (the prototype runs no other).
                await (
                    worker as Partial<
                        Comlink.Remote<Required<DoenetCoreWorker>>
                    >
                ).setPendingStateReporter?.(
                    Comlink.proxy((report: ScoreAndStateReport) =>
                        receive(report, { pending: true }),
                    ),
                );
                await worker.setEventSender(
                    Comlink.proxy((event: unknown) =>
                        sendEvent(instance.host, eventWithCid(event, cid)),
                    ),
                );
                await worker.setSolutionViewRequester(
                    Comlink.proxy((componentIdx: number) =>
                        requestSolutionView(instance.host, componentIdx),
                    ),
                );
            } catch (e) {
                failLoad(dispatch, instance, generation, e);
                console.warn("Error while setting flags", e);
            }
        },
    ),

    /**
     * Load the document the worker was given and show it, then tell the
     * host (`_reportLoad`). Nothing of a load another has overtaken is
     * shown or reported.
     */
    retrieveDast: createLoggingAsyncThunk(
        "core/retrieveDast",
        async (
            arg: { generation?: number } | void,
            { dispatch, getState, extra: instance },
        ) => {
            const generation = (arg as { generation?: number } | undefined)
                ?.generation;
            let { flags } = selfSelector(getState());

            if (!flags) {
                await dispatch(
                    coreThunks.setFlags({ flags: defaultFlags, generation }),
                );
                flags = defaultFlags;
            }
            if (isStaleLoad(instance, generation)) return;

            const worker = instance.worker;
            if (worker == null) {
                failLoad(dispatch, instance, generation);
                throw new Error("No worker loaded");
            }

            let flatDast;
            try {
                flatDast = await worker.returnDast();
            } catch (e) {
                failLoad(dispatch, instance, generation, e);
                if (!isStaleLoad(instance, generation)) {
                    console.error("Error while retrieving DAST", e);
                }
                return;
            }
            // The renderers in chunks of their own that the load started
            // (`lazy-renderers.ts`), so that each draws on the first frame
            // it is in. They arrive long before the worker answers.
            await lazyRenderersSettled();
            // A saved state this core should read but could not restore
            // (ADR 0148), known only now that the document is loaded. The
            // reports are held already, for the load (`setFlags`), and stay so.
            const restore = await stateRestore(worker);
            if (isStaleLoad(instance, generation)) return;
            if (restore === "unrestorable") {
                savedStateOutcome(dispatch, instance, flags, restore);
            }
            // Restored, or none to restore (#5943).
            endLoadingHold(instance);
            dispatch(_dastReducerActions._setFlatDastRoot(flatDast));
            keepClock(dispatch, instance, { wakeIn: 0 });
            await dispatch(
                coreThunks._reportLoad({
                    diagnostics: flatDast.diagnostics ?? [],
                    source: getState().dast.source,
                    generation,
                }),
            );
        },
    ),
    /**
     * Hand the host what the load reported, as `DoenetViewer` does: its
     * diagnostics, with the source they are of, its structure, the variant
     * it loaded as, and that it is ready.
     */
    _reportLoad: createLoggingAsyncThunk(
        "core/reportLoad",
        async (
            {
                diagnostics = [],
                source,
                generation,
            }: {
                diagnostics?: DiagnosticRecord[];
                /** The source loaded; the store's, when not given. */
                source?: string;
                generation?: number;
            } = {},
            { getState, extra: instance },
        ) => {
            const worker = instance.worker;
            if (worker == null || isStaleLoad(instance, generation)) {
                return;
            }
            const host = instance.host;
            const loadedSource = source ?? getState().dast.source;
            // Always, `[]` too: the editor replaces its list with each call,
            // and shows its summary once it has had one.
            try {
                sendDiagnostics(instance, diagnostics, loadedSource);
            } catch (e) {
                console.warn("Error in the host's setDiagnosticsCallback", e);
            }
            try {
                if (host.documentStructureCallback) {
                    const structure = await worker.documentStructure();
                    if (isStaleLoad(instance, generation)) return;
                    if (structure) host.documentStructureCallback(structure);
                }
                if (host.generatedVariantCallback) {
                    const variant = await loadedVariant(worker, host);
                    if (isStaleLoad(instance, generation)) return;
                    if (variant) host.generatedVariantCallback(variant);
                }
            } catch (e) {
                console.warn("Error while reporting the load to the host", e);
            }
            if (isStaleLoad(instance, generation)) return;
            host.initializedCallback?.({
                activityId: host.activityId,
                docId: host.docId,
            });
        },
    ),
    /**
     * Send a renderer's action to the core and put the updates it caused in
     * the store. A plain thunk, not an async thunk: an async thunk's
     * `pending` and `fulfilled` change nothing here but are each a store
     * update every rendered element's selector runs on, which on a page of
     * 6,000 elements cost 3 ms apiece, twice a keystroke (criterion 6,
     * #2862). Like the async thunk, it never rejects: a failure is logged.
     */
    dispatchAction:
        (action: CoreAction) =>
        async (
            dispatch: AppDispatch,
            _getState: () => RootState,
            instance: DoenetInstance,
        ): Promise<void> => {
            const worker = instance.worker;
            if (worker == null) {
                console.warn(new Error("No worker loaded"));
                return;
            }
            // The worker may still hold the document before the one that
            // failed to load, whose elements say they are out of view as
            // they go.
            if (loadFailed(instance)) return;
            if (!takesAction(instance, action.actionName)) return;

            const generation = instance.loadGeneration;
            try {
                // The worker returns the updates the action caused. A load
                // started meanwhile replaces this worker, which may never
                // answer: the action then settles at once, so a field
                // waiting on it takes the new document's values, and an
                // answer that comes anyway is dropped, as a stale load's is.
                const { overtaken, cancel } = whenLoadOvertaken(instance);
                const updates = await Promise.race([
                    worker.dispatchAction(action),
                    overtaken.then(() => undefined),
                ]).finally(cancel);
                if (
                    updates === undefined ||
                    isStaleLoad(instance, generation)
                ) {
                    return;
                }
                takeUpdates(dispatch, instance, updates);
            } catch (e) {
                enterErrorState(dispatch, instance);
                console.warn("Error while dispatching action", e);
                return;
            }
            await refreshDiagnostics(instance, worker);
        },

    /**
     * The reader's style overrides changed (`null` for none): the loaded
     * document draws with them at once, as `DoenetViewer` sends its core
     * `setStyleOverrides`, and the updates go in the store as an action's.
     */
    setStyleOverrides:
        (overrides: ReaderStyleOverrides | null) =>
        async (
            dispatch: AppDispatch,
            _getState: () => RootState,
            instance: DoenetInstance,
        ): Promise<void> => {
            // The cells worker's, not in the shared worker interface.
            const worker = instance.worker as unknown as
                | {
                      setStyleOverrides?: (
                          overrides: ReaderStyleOverrides | null,
                      ) => ReturnType<CoreWorker["dispatchAction"]>;
                  }
                | null
                | undefined;
            if (!worker?.setStyleOverrides) return;
            const generation = instance.loadGeneration;
            try {
                const updates = await worker.setStyleOverrides(overrides);
                if (isStaleLoad(instance, generation)) return;
                if (Object.keys(updates.payload).length > 0) {
                    dispatch(
                        _dastReducerActions.processElementUpdates(
                            updates.payload,
                        ),
                    );
                }
            } catch (e) {
                enterErrorState(dispatch, instance);
                console.warn("Error while setting the style overrides", e);
            }
        },

    /**
     * Submit every answer of the document, as the host's
     * `SPLICE.submitAllAnswers` asks (`listenForSubmitAllAnswers`), and
     * resolve with whether it succeeded, as `DocViewer`'s `callAction` on
     * its document: `false` when there is no document loaded, or the action
     * failed. The updates go in the store as a renderer's action's do.
     */
    submitAllAnswers:
        () =>
        async (
            dispatch: AppDispatch,
            getState: () => RootState,
            instance: DoenetInstance,
        ): Promise<boolean> => {
            const worker = instance.worker;
            const root = getState().dast.flatDastRoot;
            const documentId = root.children
                .map((child) =>
                    typeof child === "object" && "id" in child
                        ? child.id
                        : undefined,
                )
                .find((id) => {
                    const element =
                        id === undefined ? undefined : root.elements[id];
                    return (
                        element !== undefined &&
                        "name" in element &&
                        element.name === "document"
                    );
                });
            if (worker == null || documentId === undefined) return false;
            if (!takesAction(instance, "submitAllAnswers")) return false;
            const generation = instance.loadGeneration;
            try {
                // As an action's (`dispatchAction`): a load started meanwhile
                // gives up on the answer, and the host is told so.
                const { overtaken, cancel } = whenLoadOvertaken(instance);
                const updates = await Promise.race([
                    worker.dispatchAction({
                        component: "document",
                        componentIdx: documentId,
                        actionName: "submitAllAnswers",
                        args: {},
                    }),
                    overtaken.then(() => undefined),
                ]).finally(cancel);
                if (
                    updates === undefined ||
                    isStaleLoad(instance, generation)
                ) {
                    return false;
                }
                if (Object.keys(updates.payload).length > 0) {
                    dispatch(
                        _dastReducerActions.processElementUpdates(
                            updates.payload,
                        ),
                    );
                }
                keepClock(dispatch, instance, updates as Updates);
            } catch (e) {
                enterErrorState(dispatch, instance);
                console.warn("Error while submitting all answers", e);
                return false;
            }
            await refreshDiagnostics(instance, worker);
            return true;
        },
};

/**
 * The variant the load chose, for `generatedVariantCallback`. The worker's
 * `generatedVariant` is `null` for a document whose variant components the
 * cells core does not report the picks of yet: one holding a section,
 * problem or feedback, a group, a repeat, a `<conditionalContent>`, a
 * `<choiceInput>` or a random number (ADR 0085 in
 * `packages/cells-core/docs/adr/`). Then
 * the host still gets the variant's index and name and every variant,
 * which is all the editor's variant picker reads; `variantInfo` lacks the
 * `subvariants` that `DoenetViewer` reports, since the core does not say
 * what each component picked. `null` for a load at a seed.
 */
async function loadedVariant(
    worker: CoreWorker,
    host: DoenetInstance["host"],
): Promise<GeneratedVariant | null> {
    const generated = await worker.generatedVariant();
    if (generated) return generated;
    const variant = await worker.variant();
    if (!variant) return null;
    return {
        variantInfo: { index: variant.index, name: variant.name },
        allPossibleVariants: variant.allPossibleVariants,
        activityId: host.activityId,
        docId: host.docId,
    };
}

/**
 * After an action, hand the host the document's diagnostics again if they
 * changed: a tick can add some (a rebuild it refused, an `<updateValue>`
 * warning) or clear them, which the load's flat DAST does not show. Only
 * for a host that takes them, after a load has reported its own.
 */
async function refreshDiagnostics(
    instance: DoenetInstance,
    worker: CoreWorker,
) {
    if (
        !instance.host.setDiagnosticsCallback ||
        !instance.diagnosticsSent ||
        // The worker has been ended (`terminateWorker`) since the action.
        instance.worker !== worker ||
        loadFailed(instance)
    ) {
        return;
    }
    const generation = instance.loadGeneration;
    let diagnostics: DiagnosticRecord[];
    try {
        diagnostics = await worker.diagnostics();
    } catch (e) {
        console.warn("Error while reading the diagnostics", e);
        return;
    }
    // The worker answers in order, so these are at least as new as any
    // sent since they were asked for.
    const sent = instance.diagnosticsSent;
    if (isStaleLoad(instance, generation) || loadFailed(instance) || !sent) {
        return;
    }
    const json = JSON.stringify(diagnostics);
    if (json === sent.json) return;
    sendDiagnostics(instance, diagnostics, sent.source);
}

/** `event` with the `cid` of its document's source, which the worker, not
 * given it, leaves null: a host tells by it which version of a document an
 * event is of. */
function eventWithCid(event: unknown, cid: string | undefined): unknown {
    return cid === undefined || event == null || typeof event !== "object"
        ? event
        : { ...event, cid };
}

/** `report` with `cid` inside its state. */
function withCid(
    report: ScoreAndStateReport,
    cid: string | undefined,
): ScoreAndStateReport {
    const state = report.state as unknown;
    if (cid === undefined || state == null || typeof state !== "object") {
        return report;
    }
    return { ...report, state: { ...state, cid } } as ScoreAndStateReport;
}
