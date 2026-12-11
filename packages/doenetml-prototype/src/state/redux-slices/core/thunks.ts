import * as Comlink from "comlink";
import { createLoggingAsyncThunk } from "../../hooks";
import type { CoreAction, DoenetCoreWorker } from "@doenet/doenetml-worker";
import { doenetGlobalConfig } from "../../../global-config";
import { RootState } from "../../store";
import { _coreReducerActions, selfSelector } from "./slice";
import type { CoreType } from "./slice";
import { _dastReducerActions } from "../dast";
import { DoenetMLFlags, defaultFlags } from "../../../DoenetML";

/**
 * Create a DoenetCoreWorker that is wrapped in Comlink for a nice async API.
 * The cells core runs only in its own worker (`cells-worker.js`), which
 * answers the same calls (`DoenetCoreWorker`) and starts without the other
 * two cores.
 */
export function createWrappedCoreWorker(coreType?: CoreType) {
    let url = doenetGlobalConfig.doenetWorkerUrl;
    if (coreType === "cells") {
        if (!doenetGlobalConfig.doenetCellsWorkerUrl) {
            throw Error(
                "The cells core needs its own worker (cells-worker.js), which this build does not provide",
            );
        }
        url = doenetGlobalConfig.doenetCellsWorkerUrl;
    }
    const worker = new Worker(url, {
        type: "classic",
    });

    return Comlink.wrap<DoenetCoreWorker>(worker);
}

export const workerCache: {
    worker: Comlink.Remote<DoenetCoreWorker>;
    coreType: CoreType;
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
            const { workerCacheKey, coreType } = selfSelector(getState());
            const cachedWorker =
                workerCacheKey != null
                    ? workerCache[workerCacheKey]
                    : undefined;
            // Reuse the cached worker only if it is running the requested core.
            // `setCoreType` is applied once at creation, so a worker created for
            // a different core cannot be reused after `coreType` changes.
            if (cachedWorker?.worker && cachedWorker.coreType === coreType) {
                // There's already a worker loaded for this core
                return;
            }

            // The selected worker runs a different core. Before allocating a new
            // one, reuse any previously-created worker for the requested core
            // (e.g. after switching cores back and forth) so the cache doesn't
            // grow and leave duplicate workers running.
            const existingKey = workerCache.findIndex(
                (entry) => entry?.worker && entry.coreType === coreType,
            );
            if (existingKey !== -1) {
                dispatch(_coreReducerActions._setWorkerCacheKey(existingKey));
                return;
            }

            // We need to load a new worker

            const worker = createWrappedCoreWorker(coreType);
            await worker.setCoreType(coreType);
            const key = workerCache.length;
            workerCache[key] = { worker, coreType };
            dispatch(_coreReducerActions._setWorkerCacheKey(key));
        },
    ),
    setFlags: createLoggingAsyncThunk(
        "core/setFlags",
        async (flags: DoenetMLFlags, { dispatch, getState }) => {
            dispatch(_coreReducerActions._setFlags(flags));

            await dispatch(coreThunks._loadWorker());

            const worker = getWorker(getState());
            if (worker == null) {
                throw new Error("No worker loaded");
            }

            try {
                await worker.initialize({ flags });
            } catch (e) {
                dispatch(_coreReducerActions._setInErrorState(true));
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
                await dispatch(coreThunks.setFlags(defaultFlags));
                flags = defaultFlags;
            }

            const worker = getWorker(getState());
            if (worker == null) {
                throw new Error("No worker loaded");
            }

            try {
                const flatDast = await worker.returnDast();
                dispatch(_dastReducerActions._setFlatDastRoot(flatDast));
            } catch (e) {
                dispatch(_coreReducerActions._setInErrorState(true));
                console.warn("Error while retrieving DAST", e);
            }
        },
    ),
    dispatchAction: createLoggingAsyncThunk(
        "core/dispatchAction",
        async (action: CoreAction, { dispatch, getState }) => {
            const worker = getWorker(getState());
            if (worker == null) {
                throw new Error("No worker loaded");
            }

            try {
                // Every core returns the updates an action caused; the
                // JavaScript core's worker collects the ones that core pushes.
                const updates = await worker.dispatchAction(action);
                dispatch(
                    _dastReducerActions.processElementUpdates(updates.payload),
                );
            } catch (e) {
                dispatch(_coreReducerActions._setInErrorState(true));
                console.warn("Error while dispatching action", e);
            }
        },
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
