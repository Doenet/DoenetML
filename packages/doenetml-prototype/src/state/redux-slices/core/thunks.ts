import * as Comlink from "comlink";
import { createLoggingAsyncThunk } from "../../hooks";
import type {
    CellsCoreWorker,
    PropChange,
    ViewerReply,
} from "@doenet/doenetml-core";
import type { FlatDastRootWithErrors } from "@doenet/doenetml-worker";
import type { LocaleData } from "@doenet/i18n";
import { doenetGlobalConfig } from "../../../global-config";
import { RootState } from "../../store";
import { _coreReducerActions, selfSelector } from "./slice";
import { _dastReducerActions } from "../dast";
import { DoenetMLFlags, defaultFlags } from "../../../DoenetML";
import {
    getHost,
    reportScoreAndState,
    requestSolutionView,
    sendEvent,
} from "../../../host";

/** The attempt a document loads as, and the state saved from it. */
export type Attempt = {
    activityId?: string;
    docId?: string;
    attemptNumber?: number;
    requestedVariantIndex?: number;
    initialState?: Record<string, any> | null;
    /** The host's locale and the catalogs to render the document's words
     * with (`DoenetML`'s `documentLocale` and `localeResources`); a
     * `<document lang>` overrides the locale. A new one reloads. */
    localeData?: LocaleData;
};

/** Mark the core as failed, and tell the host. */
export function enterErrorState(dispatch: (action: unknown) => unknown) {
    dispatch(_coreReducerActions._setInErrorState(true));
    getHost().setIsInErrorState?.(true);
}

/** Clear a failure as a reload starts, and tell the host, as `DoenetViewer`
 * does when its document changes; nothing when there was none. */
export function leaveErrorState(
    dispatch: (action: unknown) => unknown,
    state: RootState,
) {
    if (!selfSelector(state).inErrorState) return;
    dispatch(_coreReducerActions._setInErrorState(false));
    getHost().setIsInErrorState?.(false);
}

/**
 * Create the cells core's worker (`cells-worker.js`), wrapped in Comlink for
 * a nice async API. The prototype viewer runs only the cells core.
 */
export function createWrappedCoreWorker() {
    const url = doenetGlobalConfig.doenetCellsWorkerUrl;
    if (!url) {
        throw Error(
            "The prototype viewer needs the cells core's worker (cells-worker.js), which this build does not provide",
        );
    }
    const worker = new Worker(url, {
        type: "classic",
    });

    return Comlink.wrap<CellsCoreWorker>(worker);
}

export const workerCache: {
    worker: Comlink.Remote<CellsCoreWorker>;
}[] = [];
// XXX: temporary for debugging
(window as any).wc = workerCache;

export const coreThunks = {
    /**
     * Create an instance of the DoenetCore webworker. No initialization is done.
     */
    _loadWorker: createLoggingAsyncThunk(
        "core/loadWorker",
        async (_: void, { dispatch, getState }) => {
            const { workerCacheKey } = selfSelector(getState());
            if (workerCacheKey != null && workerCache[workerCacheKey]?.worker) {
                // There's already a worker loaded
                return;
            }

            const worker = createWrappedCoreWorker();
            const key = workerCache.length;
            workerCache[key] = { worker };
            dispatch(_coreReducerActions._setWorkerCacheKey(key));
        },
    ),
    /**
     * Initialize the worker with the flags and the attempt, and give it the
     * host's callbacks: its reports of score and state, its events, and its
     * requests to view a solution go to the host (`../../../host`).
     */
    setFlags: createLoggingAsyncThunk(
        "core/setFlags",
        async (
            {
                flags,
                attempt = {},
            }: { flags: DoenetMLFlags; attempt?: Attempt },
            { dispatch, getState },
        ) => {
            dispatch(_coreReducerActions._setFlags(flags));

            await dispatch(coreThunks._loadWorker());

            const worker = getWorker(getState());
            if (worker == null) {
                throw new Error("No worker loaded");
            }

            try {
                await worker.initialize({ flags, ...attempt });
                await worker.setStateReporter(
                    Comlink.proxy(reportScoreAndState),
                );
                await worker.setEventSender(Comlink.proxy(sendEvent));
                await worker.setSolutionViewRequester(
                    Comlink.proxy(requestSolutionView),
                );
            } catch (e) {
                enterErrorState(dispatch);
                console.warn("Error while setting flags", e);
            }
        },
    ),

    /**
     * Launch the DoenetCore webworker with the given source string and DAST tree.
     */
    retrieveDast: createLoggingAsyncThunk(
        "core/retrieveDast",
        async (_, { dispatch, getState }) => {
            let { flags } = selfSelector(getState());

            if (!flags) {
                await dispatch(coreThunks.setFlags({ flags: defaultFlags }));
                flags = defaultFlags;
            }

            const worker = getWorker(getState());
            if (worker == null) {
                throw new Error("No worker loaded");
            }

            try {
                // Replies the viewer did not ask for (the clock's ticks, a
                // solution the host allowed) come through this listener.
                await worker.setDiffListener(
                    Comlink.proxy((reply: ViewerReply) => {
                        applyReply(dispatch, reply);
                    }),
                );
                const reply = await worker.loadDocument();
                if (!reply.ok || !reply.diff) {
                    enterErrorState(dispatch);
                    return;
                }
                // A load's diff is the whole flat DAST.
                dispatch(
                    _dastReducerActions._setFlatDastRoot(wholeTree(reply.diff)),
                );
            } catch (e) {
                enterErrorState(dispatch);
                console.warn("Error while retrieving DAST", e);
                return;
            }
            await dispatch(coreThunks._reportLoad());
        },
    ),
    /**
     * Hand the host what the load reported, as `DoenetViewer` does: the
     * variant it loaded as, its structure, and that it is ready.
     */
    _reportLoad: createLoggingAsyncThunk(
        "core/reportLoad",
        async (_: void, { getState }) => {
            const worker = getWorker(getState());
            if (worker == null) {
                return;
            }
            const host = getHost();
            try {
                if (host.documentStructureCallback) {
                    const structure = await worker.documentStructure();
                    if (structure) host.documentStructureCallback(structure);
                }
                if (host.generatedVariantCallback) {
                    const variant = await worker.generatedVariant();
                    if (variant) host.generatedVariantCallback(variant);
                }
            } catch (e) {
                console.warn("Error while reporting the load to the host", e);
            }
            host.initializedCallback?.({
                activityId: host.activityId,
                docId: host.docId,
            });
        },
    ),
    /**
     * Ask for new values of public properties (ADR 0120, Decision 4), in
     * one tick: a reader's typing, choice or drag. A property not in its
     * element's `writable` is refused, and the reply's diff shows what the
     * document holds.
     */
    request: createLoggingAsyncThunk(
        "core/request",
        async (changes: PropChange[], { dispatch, getState }) =>
            call(dispatch, getState(), "request", (w) => w.request(changes)),
    ),
    /** Submit one answer, or all of them. */
    submit: createLoggingAsyncThunk(
        "core/submit",
        async (answer: number | undefined, { dispatch, getState }) =>
            call(dispatch, getState(), "submit", (w) => w.submit(answer)),
    ),
    /** Press a button, or click something a button waits on. */
    trigger: createLoggingAsyncThunk(
        "core/trigger",
        async (componentIdx: number, { dispatch, getState }) =>
            call(dispatch, getState(), "trigger", (w) =>
                w.trigger(componentIdx),
            ),
    ),
    /** Open a solution; the worker asks the host first when it must. */
    revealSolution: createLoggingAsyncThunk(
        "core/revealSolution",
        async (componentIdx: number, { dispatch, getState }) =>
            call(dispatch, getState(), "reveal a solution", (w) =>
                w.revealSolution(componentIdx),
            ),
    ),
};

export function getWorker(
    state: RootState,
): ReturnType<typeof createWrappedCoreWorker> | undefined {
    const { workerCacheKey } = selfSelector(state);
    if (workerCacheKey == null) {
        return undefined;
    }
    const { worker } = workerCache[workerCacheKey] ?? {};
    return worker;
}

/** A call on the worker, its reply applied to the flat DAST. A failed call
 * puts the viewer in its error state. */
async function call(
    dispatch: (action: unknown) => unknown,
    state: RootState,
    what: string,
    act: (worker: Comlink.Remote<CellsCoreWorker>) => Promise<ViewerReply>,
): Promise<ViewerReply | undefined> {
    const worker = getWorker(state);
    if (worker == null) {
        throw new Error("No worker loaded");
    }
    try {
        const reply = await act(worker);
        applyReply(dispatch, reply);
        return reply;
    } catch (e) {
        enterErrorState(dispatch);
        console.warn(`Error while asking the core to ${what}`, e);
    }
}

/** Apply a reply's diff: the root's children when they changed, then each
 * element's update. A reply that is not `ok` changes nothing it does not
 * show in its diff. */
export function applyReply(
    dispatch: (action: unknown) => unknown,
    reply: ViewerReply,
) {
    const diff = reply.diff;
    if (!diff) return;
    if (diff.root) {
        dispatch(_dastReducerActions._setRootChildren(diff.root as any));
    }
    if (Object.keys(diff.elements).length > 0) {
        dispatch(
            _dastReducerActions.processElementUpdates(diff.elements as any),
        );
    }
}

/** The whole flat DAST a load's diff holds, as the store keeps it: its
 * elements in an array, by id. */
export function wholeTree(
    diff: NonNullable<ViewerReply["diff"]>,
): FlatDastRootWithErrors {
    const elements: FlatDastRootWithErrors["elements"] = [];
    for (const [id, update] of Object.entries(diff.elements)) {
        if (update.newFlatDastElement) {
            elements[Number(id)] = update.newFlatDastElement as any;
        }
    }
    return {
        type: "root",
        children: (diff.root ?? []) as any,
        elements,
        warnings: [],
    } as FlatDastRootWithErrors;
}
