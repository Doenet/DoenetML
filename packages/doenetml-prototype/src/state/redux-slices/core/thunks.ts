import * as Comlink from "comlink";
import { createLoggingAsyncThunk } from "../../hooks";
import type {
    CoreAction,
    DoenetCoreWorker,
    ScoreAndStateReport,
} from "@doenet/doenetml-worker";
import type { LocaleData } from "@doenet/i18n";
import { doenetGlobalConfig } from "../../../global-config";
import type { RootState } from "../../store";
import type { CoreWorker, DoenetInstance } from "../../instance";
import { _coreReducerActions, selfSelector } from "./slice";
import { _dastReducerActions } from "../dast";
import { DoenetMLFlags, defaultFlags } from "../../../DoenetML";
import {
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
export function enterErrorState(
    dispatch: (action: unknown) => unknown,
    instance: DoenetInstance,
) {
    dispatch(_coreReducerActions._setInErrorState(true));
    instance.host.setIsInErrorState?.(true);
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
    instance.host.setIsInErrorState?.(false);
}

/**
 * Create the cells core's worker (`cells-worker.js`), wrapped in Comlink for
 * a nice async API, and a function that ends its thread. The prototype
 * viewer runs only the cells core.
 */
export function createWrappedCoreWorker(): {
    worker: CoreWorker;
    terminate: () => void;
} {
    const url = doenetGlobalConfig.doenetCellsWorkerUrl;
    if (!url) {
        throw Error(
            "The prototype viewer needs the cells core's worker (cells-worker.js), which this build does not provide",
        );
    }
    const worker = new Worker(url, {
        type: "classic",
    });

    return {
        worker: Comlink.wrap<DoenetCoreWorker>(worker),
        terminate: () => worker.terminate(),
    };
}

export const coreThunks = {
    /**
     * Create the document's instance of the DoenetCore webworker, unless it
     * has one. No initialization is done.
     */
    _loadWorker: createLoggingAsyncThunk(
        "core/loadWorker",
        async (_: void, { extra: instance }) => {
            if (instance.worker) {
                // There's already a worker loaded
                return;
            }
            const { worker, terminate } = createWrappedCoreWorker();
            instance.worker = worker;
            instance.terminate = terminate;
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
            }: { flags: DoenetMLFlags; attempt?: Attempt },
            { dispatch, extra: instance },
        ) => {
            dispatch(_coreReducerActions._setFlags(flags));

            await dispatch(coreThunks._loadWorker());

            const worker = instance.worker;
            if (worker == null) {
                throw new Error("No worker loaded");
            }

            try {
                await worker.initialize({ flags, ...attempt });
                await worker.setStateReporter(
                    Comlink.proxy((report: ScoreAndStateReport) =>
                        reportScoreAndState(instance.host, report),
                    ),
                );
                await worker.setEventSender(
                    Comlink.proxy((event: unknown) =>
                        sendEvent(instance.host, event),
                    ),
                );
                await worker.setSolutionViewRequester(
                    Comlink.proxy((componentIdx: number) =>
                        requestSolutionView(instance.host, componentIdx),
                    ),
                );
            } catch (e) {
                enterErrorState(dispatch, instance);
                console.warn("Error while setting flags", e);
            }
        },
    ),

    /**
     * Launch the DoenetCore webworker with the given source string and DAST tree.
     */
    retrieveDast: createLoggingAsyncThunk(
        "core/retrieveDast",
        async (_, { dispatch, getState, extra: instance }) => {
            let { flags } = selfSelector(getState());

            if (!flags) {
                await dispatch(coreThunks.setFlags({ flags: defaultFlags }));
                flags = defaultFlags;
            }

            const worker = instance.worker;
            if (worker == null) {
                throw new Error("No worker loaded");
            }

            try {
                const flatDast = await worker.returnDast();
                dispatch(_dastReducerActions._setFlatDastRoot(flatDast));
            } catch (e) {
                enterErrorState(dispatch, instance);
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
        async (_: void, { extra: instance }) => {
            const worker = instance.worker;
            if (worker == null) {
                return;
            }
            const host = instance.host;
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
    dispatchAction: createLoggingAsyncThunk(
        "core/dispatchAction",
        async (action: CoreAction, { dispatch, extra: instance }) => {
            const worker = instance.worker;
            if (worker == null) {
                throw new Error("No worker loaded");
            }

            try {
                // The worker returns the updates the action caused.
                const updates = await worker.dispatchAction(action);
                dispatch(
                    _dastReducerActions.processElementUpdates(updates.payload),
                );
            } catch (e) {
                enterErrorState(dispatch, instance);
                console.warn("Error while dispatching action", e);
            }
        },
    ),
};
