/**
 * The cells core's own worker (ADR 0020 in `packages/cells-core`), built as
 * `dist-cells/cells-worker.js`, apart from the worker that hosts the other
 * cores (`dist/index.js`). The published packages ship this one, as
 * `doenetml-worker/index.js`. It answers the calls the viewer makes of a core
 * worker, and carries neither the JavaScript core nor the Rust core: starting that
 * worker evaluates both, the JavaScript core's math library among them,
 * before it can answer anything. Both answer `DoenetCoreWorker`.
 */
import * as Comlink from "comlink";
import type { DastRoot } from "@doenet/parser";
import type { ReaderStyleOverrides } from "@doenet/utils";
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
    LoadedVariant,
} from "../coreWorkerInterface";
import { DocumentClock } from "./documentClock";
import {
    actionResponse,
    type CellsActionResponse,
    CellsSession,
    provideCellsWasmModule,
    theCore,
} from "./session";
import {
    type DisplayFlags,
    type ForceFlags,
    FORCE_FLAGS,
    forceFlags,
} from "../../../doenetml-core/src/cells/bridge/bridge";
import {
    type CellsEvent,
    type EventBody,
    eventPayload,
    actionEvent,
    beforeAction,
    matchEvent,
    matchesOf,
    experiencedEvent,
    inputEvent,
    inputEntry,
    boxValue,
    entryValue,
} from "../../../doenetml-core/src/cells/bridge/events";
import type {
    Update,
    Flags,
    HostQuestion,
    LocaleData,
    PropertyRequest,
    Tree,
    TreeChanges,
} from "../../../doenetml-core/src/index";
import type { CellsDocument } from "../../../doenetml-core/src/cells/document";
import { VisibilityClock } from "../../../doenetml-core/src/cells/bridge/visibility";
import {
    type CellsAttempt,
    type CellsScoreAndState,
    type StateRefusal,
    readInitialState,
    stateReport,
} from "../../../doenetml-core/src/cells/bridge/stateReport";

/** How long after a tick its state is reported, unless another tick comes
 * first: as the JavaScript core debounces its saves. */
export const STATE_REPORT_DELAY_MS = 1000;

/** How long after a report to the host the next one is held back, as the
 * JavaScript core throttles its saves to the database. A submission, a
 * `flushState`, `saveImmediately` and `terminate` report at once
 * regardless; what the throttle holds back goes to the main thread as a
 * `pending` mirror (`setPendingStateReporter`), for the viewer to hand the
 * host if the page goes away first (#1726). */
export const STATE_REPORT_THROTTLE_MS = 60_000;

/** How many times as long as the last mirror took to make the next one
 * waits: a mirror follows each change at once in an ordinary document
 * (saving its state takes well under a millisecond), and takes no more than
 * about a twentieth of the worker's time in a huge one. */
const MIRROR_WAIT_FACTOR = 20;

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

/** The viewer-facing part of a call's result (ADR 0120): whether it was
 * done, what changed in the tree, and what the host is asked. */
export type ViewerReply = {
    ok: boolean;
    changes?: TreeChanges;
    questions: HostQuestion[];
};

function viewerReply(result: Update): ViewerReply {
    return {
        ok: result.ok,
        ...(result.tree ? { changes: result.tree } : {}),
        questions: result.questions,
    };
}

/** What became of the state a load was to restore (`stateRestore`). */
type RestoreOutcome = "none" | "restored" | StateRefusal;

/** Whether a host's `initialState` says that nothing is saved: none, or an
 * empty object, which a host with an empty record may send. */
function isNoSavedState(initialState: unknown): boolean {
    return (
        initialState == null ||
        (typeof initialState === "object" &&
            !Array.isArray(initialState) &&
            Object.keys(initialState).length === 0)
    );
}

/** Whether a renderer action is a move of a drag that hasn't ended: its
 * `args.drag` names the drag, without `end` (ADR 0120 A20). */
export function isMidDrag(action: { args?: Record<string, any> }): boolean {
    const drag = action.args?.drag;
    return (
        typeof drag === "object" &&
        drag !== null &&
        typeof drag.id === "number" &&
        drag.end !== true
    );
}

export class CellsCoreWorker implements DoenetCoreWorker {
    _cells = new CellsSession();
    /** How long each component is on screen, sent as the current core's
     * `isVisible` events (`bridge/visibility.ts`); one per document
     * loaded. */
    _visibility: VisibilityClock | null = null;
    /** Who the reports are about, from `initialize`. */
    _attempt: CellsAttempt = {};
    /** Where state reports go (`setStateReporter`). */
    _reporter: ((report: CellsScoreAndState) => unknown) | undefined;
    _reportTimer: ReturnType<typeof setTimeout> | null = null;
    /** Where the state not yet reported is mirrored
     * (`setPendingStateReporter`). */
    _pendingReporter: ((report: CellsScoreAndState) => unknown) | undefined;
    _mirrorTimer: ReturnType<typeof setTimeout> | null = null;
    /** How long the last mirror took to make, in ms. */
    _mirrorCost = 0;
    /** The state the page has, mirrored or reported. */
    _lastMirrored: string | undefined;
    /** Set while the host's reports are held back
     * (`STATE_REPORT_THROTTLE_MS`). */
    _throttleTimer: ReturnType<typeof setTimeout> | null = null;
    /** The state last reported (or loaded), so an unchanged one is not
     * reported again. */
    _lastReported: string | undefined;
    /** What became of `initialize`'s `initialState`. */
    _restore: RestoreOutcome = "none";
    /** The host's `allowSaveState`: whether reports go to the host. */
    _saveState = true;
    /** The host's `allowSaveEvents`: whether events are sent. */
    _saveEvents = true;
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

    /**
     * The cells core's wasm, compiled once by the host for every worker it
     * starts (`compileCellsWasm`): this worker instantiates it in place of
     * fetching and compiling its own, which saves most of a worker's
     * memory. Call before `initialize`; false when the core was already
     * instantiated, and the worker goes on with its own. Without it, the
     * worker fetches the wasm beside its script, as before.
     */
    setWasmModule(module: WebAssembly.Module): Promise<boolean> {
        return this._run(() => provideCellsWasmModule(module));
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
        styleOverrides,
        requestedVariantIndex,
        initialState,
        activityId,
        docId,
        attemptNumber,
        initializeCounters,
    }: CoreInitializeOptions) {
        return this._run(async () => {
            this._attempt = { activityId, docId, attemptNumber };
            // Read-only saves nothing, whatever still changes in it: a hint
            // opened, a page turned.
            this._saveState =
                flags.allowSaveState !== false && flags.readOnly !== true;
            this._saveEvents = flags.allowSaveEvents !== false;
            this._solutionDisplayMode = displayFlags(flags).solutionDisplayMode;
            // A state is read by the core's release (`Core.release_id`):
            // the wasm is instantiated first, as no load may have yet.
            await theCore();
            // The host's state, which `allowLoadState` false refuses to load.
            let state: string | undefined;
            let savedVariant: number | undefined;
            this._restore = "none";
            if (
                !isNoSavedState(initialState) &&
                flags.allowLoadState !== false
            ) {
                const read = readInitialState(initialState);
                if ("refused" in read) {
                    // Never applied: the document loads fresh.
                    this._restore = read.refused;
                    console.warn(
                        `the cells worker did not restore the saved state: ${read.refused}`,
                    );
                } else {
                    this._restore = "restored";
                    state = read.state;
                    savedVariant = read.variantIndex;
                }
            }
            this._cells.initialize({
                // A saved state loads as the variant it was saved at, when
                // it says, whatever variant is asked for, as the JavaScript
                // viewer restores its own.
                variant: savedVariant ?? requestedVariantIndex,
                readOnly: flags.readOnly === true,
                autoSubmit: flags.autoSubmit === true,
                maxNumAttempts: attemptsCap(flags.maxNumAttempts),
                initializeCounters,
                display: displayFlags(flags),
                // The JavaScript viewer's `force*` props, as flags: each
                // only when true, so a host that passes none sees nothing
                // change.
                force: forceFlags(flags),
                localeData,
                styleOverrides,
                state,
            });
        });
    }

    /**
     * Whether the load restored a saved state: `"none"` when there was
     * none, else `"restored"` or why the host's `initialState` was refused
     * (another core's, another minor release's, not a report, or one the core
     * could not follow into the document as it now is), for the viewer to
     * tell the reader their saved work could not be loaded. Before the load
     * (`returnDast`) `"restored"` means only that the state was accepted:
     * the core may refuse it then (`"unrestorable"`).
     */
    stateRestore() {
        return this._run(() => this._restore);
    }

    /**
     * The document's diagnostics, as the flat DAST of the load carries
     * them, with the last tick's failed rebuild, if any, at the input whose
     * change it refused (#3042).
     */
    diagnostics() {
        return this._run(() => this._cells.diagnostics());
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
     * The variant the document loaded as: its index and name, and every
     * variant it may be. `null` before a load and for a load at a seed.
     * Unlike `generatedVariant`, there whatever the document holds, since
     * it does not say what each variant component picked.
     */
    variant(): Promise<LoadedVariant | null> {
        return this._run(() => {
            const variant = this._cells.variant();
            if (!variant) return null;
            return {
                index: variant.index,
                name: variant.name,
                allPossibleVariants: variant.allPossibleVariants,
            };
        });
    }

    /**
     * Send every report of state and score to `reporter`: a function the
     * main thread passes as a `Comlink.proxy`. A report follows the ticks
     * that change the state, `STATE_REPORT_DELAY_MS` after the last of them,
     * but no sooner than `STATE_REPORT_THROTTLE_MS` after the report before
     * it; and comes at once after every submission, `flushState`,
     * `saveImmediately` and `terminate`.
     */
    setStateReporter(
        reporter: ((report: CellsScoreAndState) => unknown) | null,
    ) {
        this._reporter = reporter ?? undefined;
    }

    /**
     * Send `reporter` the state not yet reported to the host, as the
     * JavaScript core marks such a report `pending`: a mirror made right
     * after each change (`MIRROR_WAIT_FACTOR`), which the viewer keeps and
     * hands the host when the page goes away (`pagehide`), with no time left
     * to ask this worker (#1726). The next report supersedes it.
     */
    setPendingStateReporter(
        reporter: ((report: CellsScoreAndState) => unknown) | null,
    ) {
        this._pendingReporter = reporter ?? undefined;
    }

    returnDast(args?: { variantIndex?: number }) {
        return this._run(() => this._load(args?.variantIndex));
    }

    /** Load, and return the flat DAST. */
    async _load(variantIndex?: number) {
        {
            this._cancelReport();
            this._cancelMirror();
            this._cancelThrottle();
            const args = { variantIndex };
            const root = await this._cells.load(args?.variantIndex);
            this._documentClock.start(this._cells.loadResult?.nextWakeAt);
            if (this._cells.unrestorable !== null) {
                this._restore = "unrestorable";
            } else if (this._restore === "unrestorable") {
                // An earlier load of this state failed to restore it.
                this._restore = "restored";
            }
            this._lastReported = this._cells.saveState();
            this._lastMirrored = this._lastReported;
            // As the current core (`Core.generateDast`): a load that
            // restored no state reports it once, after the load's reply, so
            // the host has the attempt's state and score from the start.
            // Not under `readOnly`, which saves and reports nothing. Nor
            // for a state that could not be restored, known only now: the
            // report would replace the reader's saved work before the
            // viewer could ask (`stateRestore`) and hold it (ADR 0148).
            if (this._restore === "unrestorable") {
                this._lastReported = undefined;
            } else if (this._restore !== "restored" && !this._cells._readOnly) {
                this._lastReported = undefined;
                this._run(() => this._report(false)).catch((err) =>
                    console.error("the cells worker could not report", err),
                );
            }
            // The document shown: the current core records it when the
            // document is first seen; a load is when the viewer draws it.
            const bridge = this._cells.bridge;
            this._visibility?.stop();
            this._visibility = this._newVisibilityClock();
            const shown = bridge ? experiencedEvent(bridge) : null;
            if (shown) this._recordEvent(shown);
            return root;
        }
    }

    dispatchAction(action: CoreAction): Promise<ActionResponse> {
        // What a reader has on screen changes no cell (`actions.ts`); the
        // current core records it as an event (`recordVisibilityChange`),
        // which the clock measures and sends.
        if (action.actionName === "recordVisibilityChange") {
            return this._run(async () => {
                this._visibility?.recordChange(
                    action.componentIdx,
                    action.args ?? {},
                );
                return { payload: {} };
            });
        }
        const current = this._cells.claim(action);
        return this._run(async () => {
            const reveal =
                action.component === "solution" &&
                action.actionName === "revealSolution";
            if (reveal && !(await this._solutionViewAllowed(action))) {
                return { payload: {} };
            }
            // An input's value, read before an entry and after it: the
            // current core records an entry that changed it (`answered`,
            // `selected`).
            const entry = this._cells.bridge
                ? inputEntry(this._cells.bridge, action)
                : undefined;
            const read = (prop?: string) => {
                if (!prop) return undefined;
                try {
                    return this._cells.doc?.readProperties(
                        action.componentIdx,
                        [prop],
                    )[prop];
                } catch {
                    return undefined;
                }
            };
            const value = () => {
                const bridge = this._cells.bridge;
                const math = entry && bridge && entryValue(bridge, action);
                if (math !== undefined && math !== null && math !== false)
                    return math;
                return entry?.box && bridge
                    ? boxValue(bridge, action.componentIdx)
                    : read(entry?.prop);
            };
            const before = entry ? value() : undefined;
            const matchesBefore =
                this._cells.bridge && matchesOf(this._cells.bridge, action);
            const props = (): Record<string, any> | undefined => {
                const sent =
                    this._cells.doc?.getTree().elements[action.componentIdx];
                return sent?.kind === "component" ? sent.properties : undefined;
            };
            const propsBefore =
                this._cells.bridge && this._eventsWanted()
                    ? beforeAction(this._cells.bridge, action, props)
                    : undefined;
            const { response, result } = this._cells.dispatch(action, current);
            if (result) {
                this._documentClock.next(result.nextWakeAt);
                response.wakeIn = this._documentClock.wakeIn();
            }
            if (entry && current() && this._cells.bridge) {
                const event = inputEvent(this._cells.bridge, action, before, {
                    value: value(),
                    text: read(entry.textProp),
                });
                if (event) this._recordEvent(event);
            }
            if (reveal) {
                this._recordEvent({
                    verb: "viewed",
                    object: {
                        componentIdx: action.componentIdx,
                        componentType: "solution",
                    },
                    result: {},
                });
            }
            const submitted = this._recordSubmissions(result);
            // A move of a reader's drag still under way (ADR 0120 A20: its
            // args name the drag, without `end`): no state report and no
            // event, as the current core skips them for a transient move.
            // The drag's end reports its state and records one event.
            const midDrag = isMidDrag(action);
            if (!midDrag || submitted) this._afterTick(submitted);
            if (current() && !midDrag) {
                const { bridge } = this._cells;
                const event = bridge
                    ? (actionEvent(bridge, action, props, propsBefore) ??
                      matchEvent(bridge, action, matchesBefore))
                    : null;
                if (event) this._recordEvent(event);
            }
            return response;
        });
    }

    /**
     * Send every event the document records to `send`, as the viewer's
     * `sendEvent` (a `Comlink.proxy` from the main thread): an
     * `interacted` for each move of a graph object, change of a graph's
     * view, edit of a spreadsheet and the like, a `selected` for a button
     * pressed or a page turned, a `viewed` and a `closed` for what a reader
     * opens and closes (`interactedEvent`), a video's `played`, `watched`,
     * `paused`, `skipped` and `completed`, a `submitted` for each answer
     * submitted (by its button, a check work, `autoSubmit` or
     * `submitAllAnswers`), a `viewed` for a solution opened, in the
     * current core's payload. None under `allowSaveEvents` false, nor for
     * what a read-only document refused.
     */
    setEventSender(send: ((event: CellsEvent) => unknown) | null) {
        this._sendEvent = send ?? undefined;
    }

    _sendEvent: ((event: CellsEvent) => unknown) | undefined;

    /**
     * Ask `request` before a solution opens, under `solutionDisplayMode`
     * `"buttonRequirePermission"`, as the viewer's `requestSolutionView`
     * (a `Comlink.proxy`): it answers `{allowView}` for the solution's
     * element id, and the solution opens only when it allows.
     */
    setSolutionViewRequester(
        request:
            ((componentIdx: number) => Promise<{ allowView: boolean }>) | null,
    ) {
        this._requestSolutionView = request ?? undefined;
    }

    _requestSolutionView:
        ((componentIdx: number) => Promise<{ allowView: boolean }>) | undefined;
    /** The host's `solutionDisplayMode`. */
    _solutionDisplayMode = "button";

    /** Whether a solution may open: always, but under
     * `"buttonRequirePermission"`, where the host must allow it. With no
     * one to ask, it stays closed. */
    async _solutionViewAllowed(action: CoreAction): Promise<boolean> {
        if (this._solutionDisplayMode !== "buttonRequirePermission") {
            return true;
        }
        if (!this._requestSolutionView) {
            console.warn(
                "a solution needs the host's permission to open, and no host was asked",
            );
            return false;
        }
        try {
            const answer = await this._requestSolutionView(action.componentIdx);
            return answer?.allowView === true;
        } catch (err) {
            console.error("the host's solution view request failed", err);
            return false;
        }
    }

    _eventsWanted(): boolean {
        return (
            this._sendEvent !== undefined &&
            this._saveEvents &&
            !this._cells._readOnly
        );
    }

    /**
     * The `submitted` event of each answer a call submitted, from what its
     * result says each answer submitted (`AnswerChange.submitted`), in the
     * current core's shape (`Answer.js`'s `submitAnswer`); whether any was.
     */
    _recordSubmissions(result: Update | undefined): boolean {
        // A container's check work first, as the current core sends it.
        for (const event of this._cells.doc?.takeCheckWorkEvents() ?? []) {
            this._recordEvent(event);
        }
        const submitted = (result?.answers ?? []).filter((a) => a.submitted);
        for (const answer of submitted) {
            const { context, ...said } = answer.submitted!;
            this._recordEvent({
                verb: "submitted",
                object: {
                    componentIdx: answer.component,
                    // A block scored as one (a `<matching>`) by its type.
                    componentType: answer.componentType ?? "answer",
                    answerNumber: answer.answerNumber,
                    rootName: answer.rootName,
                },
                result: {
                    ...said,
                    creditAchieved: answer.creditAchieved,
                    numSubmissions:
                        said.numSubmissions ?? answer.numSubmissions,
                    maxNumAttempts: answer.maxNumAttempts ?? null,
                    numAttemptsLeft:
                        said.numAttemptsLeft ?? answer.numAttemptsLeft ?? null,
                },
                context: { ...context },
            });
        }
        return submitted.length > 0;
    }

    _recordEvent(body: EventBody) {
        // Every event recorded resumes measuring what is on screen, as the
        // current core's `requestRecordEvent` does.
        this._visibility?.activity();
        this._emitEvent(body);
    }

    /** A clock measuring the loaded document's components on screen. */
    _newVisibilityClock(): VisibilityClock {
        return new VisibilityClock(
            {
                core: () => this._cells.bridge?.core,
                componentOf: (id) => this._cells.bridge?._componentById.get(id),
                idOf: (comp) => this._cells.bridge?._idByComponent.get(comp),
                documentId: () => {
                    const bridge = this._cells.bridge;
                    return bridge
                        ? bridge._idByComponent.get(bridge.table.root())
                        : undefined;
                },
            },
            // Its own events are sent as they are: they resume nothing
            // (`VisibilityTracker` sends them past `requestRecordEvent`).
            (event) => this._emitEvent(event),
        );
    }

    /** Send an event to the host, if it wants events. */
    _emitEvent(body: EventBody) {
        if (!this._eventsWanted()) return;
        const payload = eventPayload(
            body,
            this._attempt,
            this._cells.variant()?.index ?? 1,
        );
        Promise.resolve(this._sendEvent?.(payload)).catch((err) =>
            console.error("the cells worker's event sender failed", err),
        );
    }

    /** Report the state now after a submission, else soon, and mirror it
     * to the page meanwhile. */
    _afterTick(submitted: boolean) {
        if (submitted) {
            this._report(true);
            return;
        }
        // Not put off by the next change, as the report is: the page is
        // never far behind in a long run of them.
        if (this._saveState && this._pendingReporter) {
            this._mirrorTimer ??= setTimeout(() => {
                this._mirrorTimer = null;
                this._run(() => this._mirror()).catch((err) =>
                    console.error("the cells worker could not mirror", err),
                );
            }, this._mirrorCost * MIRROR_WAIT_FACTOR);
        }
        this._cancelReport();
        this._reportTimer = setTimeout(() => {
            this._reportTimer = null;
            this._run(() => this._report(false)).catch((err) =>
                console.error("the cells worker could not report", err),
            );
        }, STATE_REPORT_DELAY_MS);
    }

    /** Mirror the state to the page, unless the page has it. */
    _mirror() {
        const start = performance.now();
        const state = this._cells.saveState();
        if (state !== undefined && state !== this._lastMirrored) {
            this._sendMirror(state, this._scoreAndState(state, false));
        }
        this._mirrorCost = performance.now() - start;
    }

    _sendMirror(state: string, report: CellsScoreAndState) {
        this._lastMirrored = state;
        Promise.resolve(this._pendingReporter?.(report)).catch((err) =>
            console.error(
                "the cells worker's pending state reporter failed",
                err,
            ),
        );
    }

    _scoreAndState(state: string, onSubmission: boolean): CellsScoreAndState {
        return {
            state: stateReport(
                state,
                this._attempt,
                onSubmission,
                this._cells.variant()?.index,
            ),
            score: 0,
            answerCredits: [],
            ...this._cells.credits(),
        };
    }

    _cancelMirror() {
        if (this._mirrorTimer !== null) {
            clearTimeout(this._mirrorTimer);
            this._mirrorTimer = null;
        }
    }

    _cancelReport() {
        if (this._reportTimer !== null) {
            clearTimeout(this._reportTimer);
            this._reportTimer = null;
        }
    }

    _cancelThrottle() {
        if (this._throttleTimer !== null) {
            clearTimeout(this._throttleTimer);
            this._throttleTimer = null;
        }
    }

    /**
     * Report the state, unless it is what was last reported and no
     * submission prompted the report. While the throttle holds the host's
     * reports back, and nothing overrides it (`overrideThrottle`, which a
     * submission always does), the page keeps its mirror instead, and the
     * throttle's end reports it. A change taken back is mirrored too: the
     * page would else hand over what it was before.
     * Whether a document is loaded, so there is state to report.
     */
    _report(onSubmission: boolean, overrideThrottle = onSubmission): boolean {
        this._cancelReport();
        this._cancelMirror();
        const state = this._cells.saveState();
        if (state === undefined) return false;
        const unchanged = !onSubmission && state === this._lastReported;
        if (unchanged || (this._throttleTimer !== null && !overrideThrottle)) {
            if (this._saveState && state !== this._lastMirrored) {
                this._sendMirror(state, this._scoreAndState(state, false));
            }
            return true;
        }
        const report = this._scoreAndState(state, onSubmission);
        this._cancelThrottle();
        this._lastReported = state;
        this._lastMirrored = state;
        if (this._saveState) {
            Promise.resolve(this._reporter?.(report)).catch((err) =>
                console.error("the cells worker's state reporter failed", err),
            );
        }
        if (!this._terminated) {
            this._throttleTimer = setTimeout(() => {
                this._throttleTimer = null;
                this._run(() => this._report(false)).catch((err) =>
                    console.error("the cells worker could not report", err),
                );
            }, STATE_REPORT_THROTTLE_MS);
        }
        return true;
    }

    resolvePath(args: {
        path: PathToCheck;
        origin: number;
        skipParentSearch: boolean;
    }): Promise<RefResolution> {
        return this._run(() =>
            this._cells.resolvePath(args.path.path, args.origin),
        );
    }

    submitAllAnswers() {
        return this._run(() => {
            const call = this._cells.submitAllAnswers();
            this._recordSubmissions(call?.result);
            this._report(!this._cells._readOnly);
            return call?.response;
        });
    }

    /** For the benchmark: where the load and the ticks since the last call
     * spent their time. */
    cellsTimings() {
        return this._run(() => this._cells.timings());
    }

    /**
     * Every component's props, for a developer (#2948), as the JavaScript
     * worker's `returnAllStateVariables` gives a debugging page. With
     * `unpruned`, every prop, not only those a renderer or a grader reads
     * (`CellsSession.allStateVariables`).
     */
    returnAllStateVariables(consoleLogComponents = false, unpruned = false) {
        return this._run(async () => {
            const dump = await this._cells.allStateVariables(unpruned);
            if (consoleLogComponents) console.log(dump);
            return dump;
        });
    }

    async saveImmediately() {
        await this._run(() => this._report(false, true));
    }

    /** Report any change not yet reported, now; whether a document is
     * loaded, so a host can tell there was state to keep. */
    flushState() {
        return this._run(() => this._report(false, true));
    }

    /** The page hidden or shown again: as the current core's
     * `handleVisibilityChange`, measuring suspends or resumes. A change of
     * the last moment, not yet reported nor mirrored, is reported at once
     * when it is hidden, since a hidden page can be dropped with no other
     * word; what the throttle holds back the page hands over itself. */
    handleVisibilityChange(documentIsVisible: boolean) {
        this._visibility?.pageVisibility(documentIsVisible);
        if (documentIsVisible) return;
        // Behind the actions already sent.
        return this._run(() => {
            if (this._reportTimer !== null) this._report(false, true);
        });
    }

    // --- The core API's calls (ADR 0120, migration step 6) ----------------
    //
    // What a viewer that makes property requests and the verbs calls (step
    // 9), beside the renderer actions above. Each answers with the
    // viewer-facing part of its `Update`; the rest stays here: the
    // state reports, the events, the clock and the solution permission.

    /** Where replies the viewer did not ask for go: the clock's ticks and
     * a solution the host allowed (a `Comlink.proxy`). */
    setDiffListener(listener: ((reply: ViewerReply) => unknown) | null) {
        this._onDiff = listener ?? undefined;
    }

    _onDiff: ((reply: ViewerReply) => unknown) | undefined;

    /**
     * Load the document `setSource` and `initialize` gave, as `returnDast`
     * does, answered with the whole flat DAST as a diff. A document loaded
     * this way keeps its own time (`setTime` at `nextWakeAt`): its viewer
     * sends no `advanceAnimation`.
     */
    loadDocument(args?: { variantIndex?: number }): Promise<ViewerReply> {
        return this._run(async () => {
            this._clockOn = true;
            await this._load(args?.variantIndex);
            const result = this._cells.loadResult!;
            this._schedule(result.nextWakeAt);
            return viewerReply(result);
        });
    }

    getTree(): Promise<Tree> {
        return this._run(() => this._cells.tree());
    }

    /**
     * Ask for new values of properties, in one tick. While it waits behind
     * the calls ahead of it, a newer request naming the same properties
     * (the same component, property and item each) supersedes it: a drag
     * sends one per pointer event. A superseded request changes nothing.
     */
    request(changes: PropertyRequest[]): Promise<ViewerReply> {
        const key = JSON.stringify(
            changes
                .map((c) => [c.component, c.property, c.index ?? null])
                .sort(),
        );
        const ticket = ++this._requestTickets;
        this._latestRequest.set(key, ticket);
        return this._run(() => {
            if (this._latestRequest.get(key) !== ticket) {
                return { ok: true, questions: [], changes: { elements: {} } };
            }
            this._latestRequest.delete(key);
            return this._call("request", (doc) => doc.request(changes));
        });
    }

    _latestRequest = new Map<string, number>();
    _requestTickets = 0;

    submit(answer?: number): Promise<ViewerReply> {
        return this._run(() =>
            this._call("submit", (doc) => doc.submit(answer)),
        );
    }

    trigger(componentIdx: number): Promise<ViewerReply> {
        return this._run(() =>
            this._call("trigger", (doc) => doc.trigger(componentIdx)),
        );
    }

    /**
     * Open a solution. Under `"buttonRequirePermission"` the document asks
     * its host (a `solutionView` request), which this worker answers with
     * the viewer's `requestSolutionView`, and the solution opens, in a
     * reply pushed through `setDiffListener`, when it allows.
     */
    revealSolution(componentIdx: number): Promise<ViewerReply> {
        return this._run(() => {
            const reply = this._call("reveal a solution", (doc) =>
                doc.revealSolution(componentIdx),
            );
            for (const request of reply.questions) {
                if (request.type !== "solutionView") continue;
                void this._permission(request.component);
            }
            return { ...reply, questions: [] };
        });
    }

    /** Ask the host whether a solution may open, and open it if so. */
    async _permission(componentIdx: number) {
        if (
            !(await this._solutionViewAllowed({ componentIdx } as CoreAction))
        ) {
            return;
        }
        const reply = await this._run(() =>
            this._call("grant a solution", (doc) =>
                doc.grantSolutionView(componentIdx),
            ),
        );
        this._recordEvent({
            verb: "viewed",
            object: { componentIdx, componentType: "solution" },
            result: {},
        });
        this._push(reply);
    }

    /** The API's flags, and the JavaScript viewer's `force*` props among
     * them (`ForceFlags`), which the document takes apart; a force flag
     * left out keeps its value. */
    setFlags(flags: Flags & ForceFlags): Promise<ViewerReply> {
        return this._run(() =>
            this._call("set the flags", (doc) => {
                const force: ForceFlags = {};
                const rest: Record<string, unknown> = {};
                for (const [name, value] of Object.entries(flags)) {
                    if ((FORCE_FLAGS as readonly string[]).includes(name)) {
                        force[name as keyof ForceFlags] = value === true;
                    } else {
                        rest[name] = value;
                    }
                }
                return doc.setFlags(rest as Flags, force);
            }),
        );
    }

    /**
     * The reader's style overrides changed (`null` for none), as
     * `DoenetViewer`'s `setStyleOverrides`: the document draws with them at
     * once, and the updates come back as an action's.
     */
    setStyleOverrides(
        overrides: ReaderStyleOverrides | null,
    ): Promise<ActionResponse> {
        return this._run(async () =>
            this._cells.setStyleOverrides(overrides ?? null),
        );
    }

    setLocale(locale: LocaleData): Promise<ViewerReply> {
        return this._run(() =>
            this._call("set the locale", (doc) => doc.setLocale(locale)),
        );
    }

    setVariant(variantIndex: number): Promise<ViewerReply> {
        return this._run(() =>
            this._call("set the variant", (doc) =>
                doc.setVariant(variantIndex),
            ),
        );
    }

    /** A call on the document, and what this worker does after one: its
     * events, its state report, its clock. */
    _call(what: string, act: (doc: CellsDocument) => Update): ViewerReply {
        const result = this._cells.call(what, act);
        this._afterCall(result);
        return viewerReply(result);
    }

    _afterCall(result: Update) {
        const submitted = this._recordSubmissions(result);
        if (result.snapshotChanged) this._afterTick(submitted);
        this._schedule(result.nextWakeAt);
    }

    // --- The clock (`setTime` at `nextWakeAt`, ADR 0116) -------------------

    _documentClock = new DocumentClock();

    /**
     * Tell the document the time, if it needs it now: each running animation
     * steps, whether or not it is drawn. Answered with what changed and with
     * how long until the next call (`wakeIn`), which the viewer makes, as
     * each action is; the first once the document is loaded.
     */
    advanceClock(): Promise<CellsActionResponse> {
        return this._run(() => {
            const time = this._documentClock.due();
            let response: CellsActionResponse = { payload: {} };
            if (time !== null) {
                const result = this._cells.call("tell the time", (doc) =>
                    doc.setTime(time),
                );
                this._documentClock.next(result.nextWakeAt);
                const submitted = this._recordSubmissions(result);
                if (result.snapshotChanged) this._afterTick(submitted);
                response = actionResponse(result);
            }
            response.wakeIn = this._documentClock.wakeIn();
            return response;
        });
    }

    /** Whether this worker keeps the document's time: for a document
     * loaded with `loadDocument`. */
    _clockOn = false;
    _wakeTimer: ReturnType<typeof setTimeout> | null = null;

    /** Wake at `at` (the clock's time, `performance.now()`), and tell the
     * document the time then; none (null, as an update says it since step
     * D), and the clock sleeps. */
    _schedule(at: number | null | undefined) {
        if (this._wakeTimer !== null) {
            clearTimeout(this._wakeTimer);
            this._wakeTimer = null;
        }
        if (!this._clockOn || at == null) return;
        this._wakeTimer = setTimeout(
            () => {
                this._wakeTimer = null;
                this._run(() =>
                    this._call("tell the time", (doc) =>
                        doc.setTime(performance.now()),
                    ),
                )
                    .then((reply) => this._push(reply))
                    .catch((err) =>
                        console.error("the cells worker's clock failed", err),
                    );
            },
            Math.max(0, at - performance.now()),
        );
    }

    /** Send a reply the viewer did not ask for, when it changes anything. */
    _push(reply: ViewerReply) {
        const changed = Object.keys(reply.changes?.elements ?? {}).length > 0;
        if (!changed) return;
        Promise.resolve(this._onDiff?.(reply)).catch((err) =>
            console.error("the cells worker's diff listener failed", err),
        );
    }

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
    /** Set by `terminate`, after which the throttle is not armed again. */
    _terminated = false;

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
            // As the current core's `terminate`: measuring suspended, so
            // the time on screen collected is sent.
            this._visibility?.stop();
            this._visibility = null;
            this._terminated = true;
            // What a tick changed and the debounce or the throttle still
            // holds back.
            if (this._reportTimer !== null || this._throttleTimer !== null) {
                this._report(false, true);
            }
            this._cancelMirror();
            this._cancelThrottle();
            this._clockOn = false;
            this._schedule(undefined);
            this._cells.free();
        });
        if (!this._isHostedCore) {
            close();
        }
    }
}

Comlink.expose(new CellsCoreWorker());
