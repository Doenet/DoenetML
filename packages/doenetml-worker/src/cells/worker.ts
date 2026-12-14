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
import type { DisplayFlags } from "./bridge";
import { get as idbGet, set as idbSet } from "idb-keyval";
import {
    type CellsAttempt,
    localStateKey,
    type CellsScoreAndState,
    type StateRefusal,
    readInitialState,
    stateReport,
} from "./stateReport";

/** How long after a tick its state is reported, unless another tick comes
 * first: as the JavaScript core debounces its saves. */
export const STATE_REPORT_DELAY_MS = 1000;

/** Where local state is kept (`allowLocalState`): IndexedDB, as the
 * JavaScript core keeps its own. Replaceable, for a test. */
export const localStateStore: {
    get(key: string): Promise<unknown>;
    set(key: string, value: unknown): Promise<void>;
} = { get: idbGet, set: idbSet };

/** The host's display flags, each showing unless the host says otherwise,
 * as the JavaScript core's defaults do. */
export function displayFlags(flags: Record<string, unknown>): DisplayFlags {
    return {
        showCorrectness: flags.showCorrectness !== false,
        showFeedback: flags.showFeedback !== false,
        showHints: flags.showHints !== false,
        solutionDisplayMode:
            typeof flags.solutionDisplayMode === "string"
                ? flags.solutionDisplayMode
                : "button",
    };
}

/**
 * The host's `maxNumAttempts` flag as a number, as the JavaScript core reads
 * it (#2498): a number or a numeric string caps; `null`, `undefined`, an
 * empty or non-numeric string cap nothing. The core rounds a fraction down
 * and takes a negative number as 0.
 */
export function attemptsCap(flag: unknown): number | undefined {
    const n =
        typeof flag === "number"
            ? flag
            : typeof flag === "string" && flag.trim() !== ""
              ? Number(flag)
              : NaN;
    return Number.isNaN(n) ? undefined : n;
}

export class CellsCoreWorker implements DoenetCoreWorker {
    _cells = new CellsSession();
    /** Who the reports are about, from `initialize`. */
    _attempt: CellsAttempt = {};
    /** Where state reports go (`setStateReporter`). */
    _reporter: ((report: CellsScoreAndState) => unknown) | undefined;
    _reportTimer: ReturnType<typeof setTimeout> | null = null;
    /** The state last reported (or loaded), so an unchanged one is not
     * reported again. */
    _lastReported: string | undefined;
    /** What became of `initialize`'s `initialState`. */
    _restore: "none" | "restored" | StateRefusal = "none";
    /** The host's `allowSaveState` and `allowLocalState`: whether reports
     * go to the host, and whether they are kept locally too. */
    _saveState = true;
    _localState = false;
    /** Whether the state the load restores was kept locally. */
    _fromLocal = false;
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
        return this._run(() => this._cells.setSource(args.dast, args.source));
    }

    /**
     * The variant to load as, the state to restore, and the host's flags.
     * Of the flags, the core takes `readOnly`, `autoSubmit` and
     * `maxNumAttempts`; the bridge withholds what the display flags hide.
     * The locale (`localeData`, unless the root `<document lang>` names
     * another) gives the words the document shows (`cellsWords`). The
     * activity, document and attempt number name the state a later save
     * reports.
     */
    initialize({
        flags,
        localeData,
        requestedVariantIndex,
        initialState,
        activityId,
        docId,
        attemptNumber,
    }: CoreInitializeOptions) {
        return this._run(async () => {
            this._attempt = { activityId, docId, attemptNumber };
            this._saveState = flags.allowSaveState !== false;
            this._localState = flags.allowLocalState === true;
            let state: string | undefined;
            // As the JavaScript viewer: the state kept locally first, then
            // the host's, which `allowLoadState` false refuses to load. A
            // local state that does not read is ignored, unannounced.
            const local = this._localState
                ? readInitialState(await this._readLocal())
                : undefined;
            this._fromLocal = false;
            if (local && "state" in local) {
                state = local.state;
                this._restore = "restored";
                this._fromLocal = true;
            } else if (initialState == null || flags.allowLoadState === false) {
                this._restore = "none";
            } else {
                const read = readInitialState(initialState);
                if ("refused" in read) {
                    // Never applied: the document loads fresh.
                    console.warn(
                        `the cells worker did not restore the saved state: ${read.refused}`,
                    );
                    this._restore = read.refused;
                } else {
                    state = read.state;
                    this._restore = "restored";
                }
            }
            this._cells.initialize({
                variant: requestedVariantIndex,
                state,
                readOnly: flags.readOnly === true,
                autoSubmit: flags.autoSubmit === true,
                maxNumAttempts: attemptsCap(flags.maxNumAttempts),
                display: displayFlags(flags),
                localeData,
            });
        });
    }

    /**
     * Whether the load restored a saved state: `"none"` when there was
     * none, else `"restored"` or why the host's `initialState` was refused
     * (another core's, another release's, not a report, or one the core
     * could not follow into the document as it now is), for the viewer to
     * tell the reader their saved work could not be loaded. A local state
     * that cannot be restored is ignored, as the JavaScript viewer ignores
     * its own, and the load then reports `"none"`.
     */
    stateRestore() {
        return this._run(() => this._restore);
    }

    /** The state kept locally for this attempt; undefined when there is
     * none, or no store to read (a worker without IndexedDB). */
    async _readLocal(): Promise<unknown> {
        try {
            return await localStateStore.get(localStateKey(this._attempt));
        } catch {
            return undefined;
        }
    }

    /**
     * The document's structure, as the viewer hands it to a host's
     * `documentStructureCallback`: every variant it may be, and how many
     * of each type of component it holds at its top level. `null` before
     * a load.
     */
    documentStructure() {
        return this._run(() => {
            const info = this._cells.variantInfo();
            if (!info) return null;
            return {
                activityId: this._attempt.activityId,
                docId: this._attempt.docId,
                args: {
                    allPossibleVariants: info.allPossibleVariants,
                    baseComponentCounts: info.baseComponentCounts,
                },
            };
        });
    }

    /**
     * The variant the document loaded as, as the viewer hands it to a
     * host's `generatedVariantCallback`: what its variant components
     * picked (`variantInfo`, the current core's `generatedVariantInfo`)
     * and every variant it may be. `null` before a load, for a load at a
     * seed (no variant requested), and where the core does not report what
     * a variant component picked yet (ADR 0085).
     */
    generatedVariant() {
        return this._run(() => {
            const info = this._cells.variantInfo();
            if (!info?.generatedVariantInfo) return null;
            return {
                variantInfo: info.generatedVariantInfo,
                allPossibleVariants: info.allPossibleVariants,
                activityId: this._attempt.activityId,
                docId: this._attempt.docId,
            };
        });
    }

    /**
     * Send every report of state and score to `reporter`: a function the
     * main thread passes as a `Comlink.proxy`. A report follows the ticks
     * that change the state, `STATE_REPORT_DELAY_MS` after the last of them,
     * and comes at once after every submission, `flushState`,
     * `saveImmediately` and `terminate`.
     */
    setStateReporter(
        reporter: ((report: CellsScoreAndState) => unknown) | null,
    ) {
        this._reporter = reporter ?? undefined;
    }

    returnDast(args?: { variantIndex?: number }) {
        return this._run(async () => {
            this._cancelReport();
            const root = await this._cells.load(args?.variantIndex);
            if (this._cells.unrestorable !== null) {
                this._restore = this._fromLocal ? "none" : "unrestorable";
            }
            this._lastReported = this._cells.saveState();
            return root;
        });
    }

    dispatchAction(action: CoreAction): Promise<ActionResponse> {
        const current = this._cells.claim(action);
        return this._run(() => {
            const response = this._cells.dispatch(action, current);
            this._afterTick(this._cells.bridge?.lastActionSubmitted ?? false);
            return response;
        });
    }

    /** Report the state now after a submission, else soon. */
    _afterTick(submitted: boolean) {
        if (submitted) {
            this._report(true);
            return;
        }
        this._cancelReport();
        this._reportTimer = setTimeout(() => {
            this._reportTimer = null;
            this._run(() => this._report(false)).catch((err) =>
                console.error("the cells worker could not report", err),
            );
        }, STATE_REPORT_DELAY_MS);
    }

    _cancelReport() {
        if (this._reportTimer !== null) {
            clearTimeout(this._reportTimer);
            this._reportTimer = null;
        }
    }

    /**
     * Report the state, unless it is what was last reported and no
     * submission prompted the report. Whether a document is loaded, so
     * there is state to report.
     */
    _report(onSubmission: boolean): boolean {
        this._cancelReport();
        const state = this._cells.saveState();
        if (state === undefined) return false;
        if (!onSubmission && state === this._lastReported) return true;
        this._lastReported = state;
        const report: CellsScoreAndState = {
            state: stateReport(state, this._attempt, onSubmission),
            score: 0,
            answerCredits: [],
            ...this._cells.credits(),
        };
        if (this._saveState) {
            Promise.resolve(this._reporter?.(report)).catch((err) =>
                console.error("the cells worker's state reporter failed", err),
            );
        }
        if (this._localState) {
            localStateStore
                .set(localStateKey(this._attempt), report.state)
                .catch((err) =>
                    console.warn(
                        "the cells worker could not keep its state",
                        err,
                    ),
                );
        }
        return true;
    }

    resolvePath(args: {
        path: PathToCheck;
        origin: number;
        skipParentSearch: boolean;
    }): Promise<RefResolution> {
        return this._run(() => this._cells.resolvePath(args.path.path));
    }

    submitAllAnswers() {
        return this._run(() => {
            const response = this._cells.submitAllAnswers();
            this._report(!this._cells.bridge?.readOnly);
            return response;
        });
    }

    /** For the benchmark: where the load and the ticks since the last call
     * spent their time. */
    cellsTimings() {
        return this._run(() => this._cells.timings());
    }

    /** Report any change not yet reported, now. */
    async saveImmediately() {
        await this._run(() => this._report(false));
    }

    /** Report any change not yet reported, now; whether a document is
     * loaded, so a host can tell there was state to keep. */
    flushState() {
        return this._run(() => this._report(false));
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

    /** Report what changed since the last report, then free the
     * document. */
    async terminate() {
        await this._run(() => {
            if (this._reportTimer !== null) this._report(false);
            this._cells.free();
        });
        if (!this._isHostedCore) {
            close();
        }
    }
}

Comlink.expose(new CellsCoreWorker());
