import type Core from "../Core";
import { CircularDependencyError } from "./dependencies/CircularDependencyError";
type QueueEntry =
    | {
          type: "update";
          updateInstructions: any;
          transient: boolean;
          event: any;
          skippable: boolean;
          resolve: (v?: any) => void;
          reject: (v?: any) => void;
      }
    | {
          type: "action";
          componentIdx: number;
          actionName: string;
          args: any;
          skippable?: boolean;
          resolve: (v?: any) => void;
          reject: (v?: any) => void;
      }
    | {
          type: "recordEvent";
          event: any;
          resolve: (v?: any) => void;
          reject: (v?: any) => void;
      }
    | {
          type: "exclusive";
          run: () => Promise<any>;
          resolve: (v?: any) => void;
          reject: (v?: any) => void;
      };

/**
 * Owns the asynchronous request queue: the entry points
 * (`requestAction`, `requestUpdate`, `requestRecordEvent`) push work
 * onto the queue, and `executeProcesses` drains it serially by
 * dispatching to Core's `performAction` / `performUpdate` /
 * `performRecordEvent` (still on Core through Phase 3).
 *
 * Holds a back-reference to Core to read `flags`, invoke the perform
 * methods, run renderer-only short-circuits in read-only mode, resume
 * visibility measuring on event recording, and route visibility events.
 */
export class ProcessQueue {
    core: Core;
    queue: QueueEntry[];
    processing: boolean;
    stopProcessingRequests: boolean;
    /**
     * The message of the circular dependency that stopped the document after
     * load, or `null` while it runs. Once set, every request is rejected with
     * it; see `executeProcesses`.
     */
    stoppedByError: string | null;

    constructor({ core }: { core: Core }) {
        this.core = core;
        this.queue = [];
        this.processing = false;
        this.stopProcessingRequests = false;
        this.stoppedByError = null;
    }

    /**
     * Clear the queue and processing flags. Called from `Core.generateDast`
     * so state from any previous run does not leak in.
     */
    reset(): void {
        this.queue = [];
        this.processing = false;
        this.stopProcessingRequests = false;
        this.stoppedByError = null;
    }

    /**
     * Start `executeProcesses` if it's not already draining the queue.
     * Called from each request entry point after the new entry is pushed.
     */
    _kickoff(): void {
        if (!this.processing) {
            this.processing = true;
            this.executeProcesses().catch((e) => console.error(e));
        }
    }

    /**
     * Drain `this.queue` serially, dispatching each entry to Core's
     * `performUpdate`/`performAction`/`performRecordEvent`. `skippable`
     * update/action entries are dropped (without resolving) when more work
     * is already queued behind them, so a flood of intermediate values
     * collapses to the latest.
     *
     * Errors from per-entry dispatch are caught and routed to the entry's
     * `reject`; throws outside that path bubble up via the `_kickoff`
     * `.catch(console.error)` so we don't drop them silently.
     */
    async executeProcesses(): Promise<void> {
        if (this.stoppedByError !== null) {
            this.rejectQueued(this.stoppedByError);
            this.processing = false;
            return;
        }
        if (this.stopProcessingRequests) {
            // nothing more is drained, so nothing is processing: a request
            // after `terminate` must not leave `processing` set, or work
            // queued with `runExclusive` would wait for a drain that never
            // comes
            this.processing = false;
            return;
        }

        while (this.queue.length > 0) {
            let nextUpdateInfo = this.queue.splice(0, 1)[0];
            let result;
            let failed = false;
            try {
                if (nextUpdateInfo.type === "update") {
                    if (
                        !nextUpdateInfo.skippable ||
                        this.requestsQueued() < 2
                    ) {
                        result = await this.core.performUpdate(nextUpdateInfo);
                    }

                    // TODO: if skip an update, presumably we should call reject???

                    // } else if (nextUpdateInfo.type === "getStateVariableValues") {
                    //   result = await this.core.performGetStateVariableValues(nextUpdateInfo);
                } else if (nextUpdateInfo.type === "action") {
                    if (
                        !nextUpdateInfo.skippable ||
                        this.requestsQueued() < 2
                    ) {
                        result = await this.core.performAction(nextUpdateInfo);
                    }

                    // TODO: if skip an update, presumably we should call reject???
                } else if (nextUpdateInfo.type === "recordEvent") {
                    result = await this.core.performRecordEvent(nextUpdateInfo);
                } else if (nextUpdateInfo.type === "exclusive") {
                    // Its errors are its caller's to report (a save's), not a
                    // failed request's: they reject only it, and do not stop
                    // the document.
                    try {
                        result = await nextUpdateInfo.run();
                    } catch (e) {
                        nextUpdateInfo.reject(e);
                        continue;
                    }
                } else {
                    throw Error(
                        `Unrecognized process type: ${(nextUpdateInfo as any).type}`,
                    );
                }
            } catch (e) {
                console.error(e);
                if (e instanceof CircularDependencyError) {
                    this._stopDocument(e, nextUpdateInfo);
                    return;
                }
                failed = true;
                nextUpdateInfo.reject(
                    typeof e === "object" &&
                        e &&
                        "message" in e &&
                        typeof (e as any).message === "string"
                        ? (e as any).message
                        : "Error in core",
                );
                if (
                    nextUpdateInfo.type !== "update" &&
                    nextUpdateInfo.type !== "action"
                ) {
                    continue;
                }
            }

            if (
                nextUpdateInfo.type === "update" ||
                nextUpdateInfo.type === "action"
            ) {
                // The inputs the request made, or showed again, show no edit
                // that wasn't entered (SAVING-2.4). Outside the request's `try`: the
                // request's work is done, so an error committing an input
                // doesn't reject it, and each input is committed on its own
                // (`commitUnenteredEdits`), so it doesn't drop the others
                // (#2614 item 6). Run also after a request that failed, for
                // what it made before it failed.
                try {
                    await this.core.commitUnenteredEdits();
                } catch (e) {
                    console.error(e);
                    if (e instanceof CircularDependencyError) {
                        this._stopDocument(e, nextUpdateInfo);
                        return;
                    }
                }
            }

            if (!failed) {
                nextUpdateInfo.resolve(result);
            }
        }

        this.processing = false;
    }

    /**
     * The request `entry` left a cycle in the graph, and evaluating anything
     * that reaches it would recurse until the worker runs out of memory
     * (#2137). Stop the document, as a cycle found during load does when the
     * document built again around one meets another (DIAGNOSTICS-2.5): this
     * request and every later one is rejected with the cycle's message, and
     * the viewer is told to show it in place of the document.
     */
    _stopDocument(e: CircularDependencyError, entry: QueueEntry): void {
        this.stoppedByError = e.message;
        this.stopProcessingRequests = true;
        entry.reject(e.message);
        this.rejectQueued(e.message);
        this.processing = false;
        this.core.reportDocumentStopped(e.message);
    }

    /**
     * The requests queued, not counting `runExclusive` work, so that work
     * queued by a save does not drop a skippable update or action ahead of
     * it that nothing queued would replace.
     */
    requestsQueued(): number {
        return this.queue.filter((entry) => entry.type !== "exclusive").length;
    }

    /**
     * Run `run` between requests, never during one, and return its result.
     * For work outside the queue that evaluates state variables over many
     * steps: an evaluation an update overtakes can store the value it began
     * with as current, losing the update. Once requests have stopped
     * (`terminate`) and none is running, nothing is queued to wait for, and
     * `run` runs at once; while one is still running, `run` is queued behind
     * it, as the drain in progress runs what is queued.
     */
    runExclusive<T>(run: () => Promise<T>): Promise<T> {
        if (this.stopProcessingRequests && !this.processing) {
            return run();
        }
        return new Promise<T>((resolve, reject) => {
            this.queue.push({ type: "exclusive", run, resolve, reject });
            this._kickoff();
        });
    }

    /** Reject every queued request with `message` and empty the queue. */
    rejectQueued(message: string): void {
        const queued = this.queue;
        this.queue = [];
        for (const entry of queued) {
            entry.reject(message);
        }
    }

    /**
     * Enqueue a component action (e.g. button click, input commit) and
     * return a Promise that resolves with the action's result once the
     * queue drains to it. `args.skippable === true` lets the queue drop
     * intermediate entries when newer work is queued behind them.
     */
    requestAction({
        componentIdx,
        actionName,
        args,
    }: {
        componentIdx: number;
        actionName: string;
        args?: any;
    }): Promise<any> {
        return new Promise((resolve, reject) => {
            let skippable = args?.skippable;

            this.queue.push({
                type: "action",
                componentIdx,
                actionName,
                args,
                skippable,
                resolve,
                reject,
            });

            this._kickoff();
        });
    }

    /**
     * Enqueue a state-variable update batch and return a Promise that
     * resolves once the queue drains to it. In read-only mode the update
     * is short-circuited to a renderer-only refresh (so the renderer can
     * revert any optimistic UI it showed) and the queue is skipped.
     */
    async requestUpdate({
        updateInstructions,
        transient = false,
        event,
        skippable = false,
        overrideReadOnly = false,
    }: {
        updateInstructions: any[];
        transient?: boolean;
        event?: any;
        skippable?: boolean;
        overrideReadOnly?: boolean;
    }): Promise<any> {
        // Note: `transient` is forwarded to `performUpdate`, which uses it to
        // send the update's own targets to the renderer immediately and defer
        // the rest of the fan-out (see `UpdateExecutor.performUpdate`).
        // In read-only mode it never gets that far: the update is
        // short-circuited below.

        if (this.core.flags.readOnly && !overrideReadOnly) {
            let sourceInformation: Record<number, any> = {};

            for (let instruction of updateInstructions) {
                let componentSourceInformation =
                    sourceInformation[instruction.componentIdx];
                if (!componentSourceInformation) {
                    componentSourceInformation = sourceInformation[
                        instruction.componentIdx
                    ] = {};
                }

                if (instruction.sourceDetails) {
                    Object.assign(
                        componentSourceInformation,
                        instruction.sourceDetails,
                    );
                }
            }

            await this.core.updateRendererInstructions({
                componentNamesToUpdate: updateInstructions.map(
                    (x) => x.componentIdx,
                ),
                sourceOfUpdate: { sourceInformation },
            });

            return;
        }

        return new Promise((resolve, reject) => {
            this.queue.push({
                type: "update",
                updateInstructions,
                transient,
                event,
                skippable,
                resolve,
                reject,
            });

            this._kickoff();
        });
    }

    /**
     * Enqueue an event for `performRecordEvent`, or for visibility-changed
     * events bypass the queue and route directly to the visibility tracker
     * (which manages its own debounced send). Resuming visibility measuring
     * here piggybacks on every recorded event so suspended documents wake
     * back up on the next interaction.
     */
    requestRecordEvent(event: any): Promise<any> | undefined {
        this.core.resumeVisibilityMeasuring();

        if (event.verb === "visibilityChanged") {
            return this.core.processVisibilityChangedEvent(event);
        }

        // Components and `UpdateExecutor` call this without awaiting it. Once
        // a circular dependency has stopped the document, the queue rejects
        // an event still queued or sent later, which would surface as an
        // unhandled rejection. Mark it handled; a caller that awaits still
        // sees the rejection, and `executeProcesses` has already logged any
        // error the event itself raised.
        const promise = this.sendRecordEvent(event);
        promise.catch(() => {});
        return promise;
    }

    /**
     * Push a recordEvent entry directly onto the queue and kick the drain
     * loop. Called by `VisibilityTracker.sendVisibilityChangedEvents` to
     * emit aggregated `isVisible` events. Bypasses `requestRecordEvent`
     * because that path routes inbound `visibilityChanged` events into
     * VisibilityTracker and calls `resumeVisibilityMeasuring` — both
     * inappropriate on the outbound batch path.
     */
    sendRecordEvent(event: any): Promise<void> {
        return new Promise<void>((resolve, reject) => {
            this.queue.push({
                type: "recordEvent",
                event,
                resolve,
                reject,
            });

            this._kickoff();
        });
    }
}
