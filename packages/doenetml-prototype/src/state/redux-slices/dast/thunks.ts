import {
    extractDastErrors,
    lezerToDast,
    normalizeDocumentDast,
} from "@doenet/parser";
import { createLoggingAsyncThunk } from "../../hooks";
import { _dastReducerActions } from "./slice";
import {
    coreThunks,
    enterErrorState,
    getWorker,
    leaveErrorState,
} from "../core/thunks";
import type { Attempt } from "../core/thunks";
import { DoenetMLFlags } from "../../../DoenetML";
import { _coreReducerActions } from "../core";
import type { CoreType } from "../core/slice";
import { initMathWasm } from "math-expressions";

export const dastThunks = {
    setSource: createLoggingAsyncThunk(
        "dast/setSource",
        async (source: string, { dispatch, getState }) => {
            dispatch(_dastReducerActions._setSource(source));

            // `@doenet/math` cannot compile its WASM core synchronously on the
            // browser main thread, so a renderer that reaches for math there —
            // `graph-point` does — throws until someone awaits the async
            // compile. Started here so it overlaps the parse and the worker
            // boot, awaited below so no renderer can run ahead of it.
            const mathWasmReady = initMathWasm();
            // Registering a handler now, rather than relying on the `await` below,
            // because the promise is held across several `await`s that can each throw.
            // If one does, nothing ever awaits this one and the runtime reports an
            // unhandled rejection that buries the real error. This does not swallow it:
            // `.catch` returns a *new* promise, and the `await` below still sees the
            // original reject. (AGENTS.md: no fire-and-forget promises.)
            mathWasmReady.catch(() => {});

            // We parse the source string to get the DAST tree.
            // This will get sent to the webworker
            const newDast = normalizeDocumentDast(lezerToDast(source));
            dispatch(_dastReducerActions._setDastFromSource(newDast));

            const errors = extractDastErrors(newDast);
            dispatch(_dastReducerActions._setDastErrors(errors));

            await dispatch(coreThunks._loadWorker());

            const worker = getWorker(getState());
            if (worker == null) {
                throw new Error("No worker loaded");
            }

            await mathWasmReady;

            try {
                await worker.setSource({ source, dast: newDast });
            } catch (e) {
                console.error("Error when setting source in Core.", e);
                enterErrorState(dispatch);
            }
        },
    ),
    setSourceAndStartWorker: createLoggingAsyncThunk(
        "dast/setSourceAndStartWorker",
        async (
            {
                source,
                flags,
                coreType = "rust",
                attempt = {},
            }: {
                source: string;
                flags: DoenetMLFlags;
                coreType?: CoreType;
                attempt?: Attempt;
            },
            { dispatch, getState },
        ) => {
            leaveErrorState(dispatch, getState());
            // Set the core type before `setSource` starts the worker, since
            // `_loadWorker` reads it from the store to call `setCoreType`.
            dispatch(_coreReducerActions._setCoreType(coreType));
            await dispatch(dastThunks.setSource(source));
            await dispatch(coreThunks.setFlags({ flags, attempt }));
            await dispatch(coreThunks.retrieveDast());
        },
    ),
};
