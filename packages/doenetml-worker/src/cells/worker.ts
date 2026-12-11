/**
 * The cells core's own worker (ADR 0020 in `packages/cells-core`), built as
 * `dist-cells/cells-worker.js`, apart from the worker that hosts every core
 * (`dist/index.js`), so packages that publish that one do not carry it;
 * a page that runs the cells core serves both at one URL. It
 * answers the calls the prototype makes of `CoreWorker` for a cells document,
 * and carries neither the JavaScript core nor the Rust core: starting that
 * worker evaluates both, the JavaScript core's math library among them,
 * before it can answer anything. Both answer `DoenetCoreWorker`.
 */
import * as Comlink from "comlink";
import type { DastRoot } from "@doenet/parser";
import type {
    ActionResponse,
    PathToCheck,
    RefResolution,
} from "@doenet/doenetml-worker-rust";
import type {
    CoreAction,
    CoreInitializeOptions,
    CoreType,
    DoenetCoreWorker,
} from "../coreWorkerInterface";
import { CellsSession } from "./session";

export class CellsCoreWorker implements DoenetCoreWorker {
    _cells = new CellsSession();
    /** Calls run one at a time, in the order they arrive. */
    _queue: Promise<unknown> = Promise.resolve();

    _run<T>(call: () => T | Promise<T>): Promise<T> {
        const result = this._queue.then(call);
        // A failed call must not stop the ones after it; the caller still
        // sees its rejection through `result`.
        this._queue = result.catch(() => {});
        return result;
    }

    setCoreType(coreType: CoreType) {
        if (coreType !== "cells") {
            throw Error(`The cells worker runs only the cells core`);
        }
    }

    setSource(args: { source: string; dast: DastRoot }) {
        return this._run(() => this._cells.setSource(args.dast));
    }

    /**
     * The variant to load as and the state to restore. The cells core takes
     * no flags or locale yet; the activity, document and attempt number
     * name the state a later save reports.
     */
    initialize({ requestedVariantIndex, initialState }: CoreInitializeOptions) {
        return this._run(() =>
            this._cells.initialize({
                variant: requestedVariantIndex,
                state: initialState,
            }),
        );
    }

    returnDast(args?: { variantIndex?: number }) {
        return this._run(() => this._cells.load(args?.variantIndex));
    }

    dispatchAction(action: CoreAction): Promise<ActionResponse> {
        const current = this._cells.claim(action);
        return this._run(() => this._cells.dispatch(action, current));
    }

    resolvePath(args: {
        path: PathToCheck;
        origin: number;
        skipParentSearch: boolean;
    }): Promise<RefResolution> {
        return this._run(() => this._cells.resolvePath(args.path.path));
    }

    submitAllAnswers() {
        return this._run(() => this._cells.submitAllAnswers());
    }

    /** For the benchmark: where the load and the ticks since the last call
     * spent their time. */
    cellsTimings() {
        return this._run(() => this._cells.timings());
    }

    /** The cells core reports no state yet: nothing to save or flush. */
    saveImmediately() {
        return this._run(() => {});
    }

    flushState() {
        return this._run(() => false);
    }

    handleVisibilityChange(_documentIsVisible: boolean) {}

    // --- Hosted cores, as `CoreWorker` hosts them (#1466) -----------------
    //
    // Every core a worker hosts shares its one wasm instance; a trap in one
    // resets that instance, which ends the others' documents too (they
    // report it on their next call; see `CellsSession._checkInstance`).

    _hostedCores = new Map<
        number,
        { core: CellsCoreWorker; port: MessagePort }
    >();
    _nextHostedCoreId = 1;
    /** A hosted core shares the worker: its `terminate` must not close it. */
    _isHostedCore = false;

    async createCore(port: MessagePort): Promise<number> {
        const core = new CellsCoreWorker();
        core._isHostedCore = true;
        Comlink.expose(core, port);
        const id = this._nextHostedCoreId++;
        this._hostedCores.set(id, { core, port });
        return id;
    }

    async destroyCore(id: number) {
        const entry = this._hostedCores.get(id);
        if (!entry) return;
        this._hostedCores.delete(id);
        try {
            await entry.core.terminate();
        } catch (err) {
            console.error("Error terminating hosted core", err);
        } finally {
            entry.port.close();
        }
    }

    async terminate() {
        await this._run(() => this._cells.free());
        if (!this._isHostedCore) {
            close();
        }
    }
}

Comlink.expose(new CellsCoreWorker());
