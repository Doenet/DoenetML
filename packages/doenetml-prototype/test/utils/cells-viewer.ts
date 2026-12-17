/**
 * The prototype's own path through the core API (ADR 0120, step 9), for a
 * test that draws a document and edits it: the store's thunks call an
 * in-process `CellsCoreWorker`, as they call the browser's worker, so a
 * renderer's requests and verbs reach the core and each reply's diff is
 * applied to the flat DAST.
 */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import type { PropChange } from "@doenet/doenetml-core";
import { initCellsCore } from "../../../doenetml-worker/src/cells/loadCellsCore";
import { CellsCoreWorker } from "../../../doenetml-core/src/cells/worker";
import { store } from "../../src/state/store";
import { dastActions } from "../../src/state/redux-slices/dast";
import {
    _coreReducerActions,
    coreActions,
} from "../../src/state/redux-slices/core";
import { workerCache } from "../../src/state/redux-slices/core/thunks";
import { defaultFlags } from "../../src/DoenetML";

type Flat = {
    children: { id: number }[];
    elements: ({
        name: string;
        data: { id: number; htmlId?: string; props: Record<string, any> };
    } | null)[];
};

/** The store as a page in a browser sees it: not rendering on a server. */
export const browserStore = {
    ...store,
    getState: () => {
        const state = store.getState();
        return {
            ...state,
            global: { ...state.global, renderingOnServer: false },
        };
    },
} as typeof store;

let ready: Promise<unknown> | undefined;
/** The cells core, read from its build as the worker's own tests read it. */
function initCells() {
    ready ??= initCellsCore(
        readFileSync(
            resolve(__dirname, "../../../cells-core/pkg/cells_wasm_bg.wasm"),
        ),
    );
    return ready;
}

/**
 * Load `source` into the store through the core API, and return what a
 * test reads and asks of it.
 */
export async function openWithCells(
    source: string,
    flags: Record<string, unknown> = {},
) {
    await initCells();
    const worker = new CellsCoreWorker();
    workerCache.push({ worker: worker as any });
    store.dispatch(
        _coreReducerActions._setWorkerCacheKey(workerCache.length - 1),
    );
    await store.dispatch(
        dastActions.setSourceAndStartWorker({
            source,
            flags: { ...defaultFlags, ...flags },
            attempt: {},
        }),
    );
    const flat = () => store.getState().dast.flatDastRoot as unknown as Flat;
    const idOf = (name: string, nth = 0) =>
        flat().elements.filter((e) => e?.name === name)[nth]!.data.id;
    return {
        worker,
        flat,
        idOf,
        /** Ask for new values, as a renderer does, and wait for the
         * reply to be applied. */
        request: (changes: PropChange[]) =>
            store.dispatch(coreActions.request(changes)),
    };
}
