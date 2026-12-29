/**
 * How long a reader has each component on screen, sent as the current
 * core's `isVisible` events (CORE-REQUESTS row 136). The cells core keeps
 * the arithmetic (`document/visibility.rs`); this keeps its clock, as the
 * current core's `VisibilityTracker` does
 * (`doenetml-worker-javascript/src/core/VisibilityTracker.ts`):
 *
 * - a renderer's `recordVisibilityChange` starts or ends a component's
 *   spell on screen (`processVisibilityChangedEvent`); the core passes over
 *   a type the current core does not measure;
 * - the totals go out a minute after the document is first on screen
 *   (`Core.onDocumentFirstVisible`), then every minute
 *   (`sendVisibilityChangedEvents`, `saveDelay` 60 000 ms);
 * - every event recorded, a visibility change among them, resumes
 *   measuring (`ProcessQueue.requestRecordEvent`), and three minutes with
 *   none suspends it, sending the totals so far once
 *   (`resumeVisibilityMeasuring`, `suspendDelay` 3 × 60 000 ms;
 *   `suspendVisibilityMeasuring`);
 * - the page hidden suspends it and shown again resumes it
 *   (`Core.handleVisibilityChange`), and the document closed suspends it
 *   (`Core.terminate`).
 */
import type { EventBody } from "./events";

/** `VisibilityTracker`'s `saveDelay`: the totals are sent every minute. */
export const VISIBILITY_SEND_MS = 60_000;
/** `VisibilityTracker`'s `suspendDelay`: three minutes without a recorded
 * event suspend measuring. */
export const VISIBILITY_SUSPEND_MS = 3 * 60_000;

/** What the clock needs of the cells core's document. */
export type VisibilityCore = {
    record_visibility(comp: number, visible: boolean, now: number): boolean;
    take_visibility_event_json(now: number): string | undefined;
    suspend_visibility_json(now: number): string | undefined;
    resume_visibility(now: number): void;
};

/** What the clock needs of the document it measures, read when used, so a
 * rebuild's new numbering is the one it reads. */
export type VisibilitySource = {
    /** The core's document, or undefined while none is loaded. */
    core(): VisibilityCore | undefined;
    /** The core's component of the viewer's `componentIdx`. */
    componentOf(id: number): number | undefined;
    /** The viewer's `componentIdx` of the core's component. */
    idOf(comp: number): number | undefined;
    /** The viewer's `componentIdx` of the document. */
    documentId(): number | undefined;
};

type Timer = ReturnType<typeof setTimeout>;

export class VisibilityClock {
    private sendTimer: Timer | null = null;
    private suspendTimer: Timer | null = null;
    private suspended = false;
    private documentHasBeenVisible = false;
    private stopped = false;

    constructor(
        private readonly source: VisibilitySource,
        /** Where an `isVisible` event goes (the host's events). */
        private readonly send: (event: EventBody) => void,
        private readonly now: () => number = Date.now,
    ) {}

    /**
     * A renderer's `recordVisibilityChange` for the viewer's component `id`:
     * as the current core's, only `isVisible` counts (`P.js` and the rest
     * record `{ isVisible }`); `isNear` is for the renderers' updates. Being
     * a recorded event, it resumes measuring first.
     */
    recordChange(id: number, args: { isVisible?: unknown }) {
        if (this.stopped) return;
        this.activity();
        const isVisible = args.isVisible === true;
        const comp = this.source.componentOf(id);
        const core = this.source.core();
        if (comp === undefined || !core) return;
        core.record_visibility(comp, isVisible, this.now());
        if (
            isVisible &&
            !this.documentHasBeenVisible &&
            id === this.source.documentId()
        ) {
            this.documentHasBeenVisible = true;
            // `Core.onDocumentFirstVisible`: a timer of its own, which a
            // suspend does not clear.
            setTimeout(() => this.sendNow(), VISIBILITY_SEND_MS);
        }
    }

    /**
     * An event recorded (`ProcessQueue.requestRecordEvent` calls
     * `resumeVisibilityMeasuring`): a suspended measuring counts again and
     * sends a minute on; the three minutes to the next suspend start again.
     */
    activity() {
        if (this.stopped) return;
        if (this.suspended) {
            this.suspended = false;
            this.source.core()?.resume_visibility(this.now());
            this.armSend();
        }
        if (this.suspendTimer !== null) clearTimeout(this.suspendTimer);
        this.suspendTimer = setTimeout(
            () => this.suspend(),
            VISIBILITY_SUSPEND_MS,
        );
    }

    /** The page hidden or shown again (`Core.handleVisibilityChange`). */
    pageVisibility(visible: boolean) {
        if (visible) this.activity();
        else this.suspend();
    }

    /** `suspendVisibilityMeasuring`: no timer until measuring resumes, and
     * the totals so far sent, once. */
    suspend() {
        this.clearTimers();
        if (this.suspended || this.stopped) return;
        this.suspended = true;
        this.emit(this.source.core()?.suspend_visibility_json(this.now()));
    }

    /** The document closed (`Core.terminate` suspends measuring, so the
     * time collected is sent); nothing is measured after. */
    stop() {
        this.suspend();
        this.stopped = true;
    }

    /** `sendVisibilityChangedEvents`: the totals since the last send, and
     * the next send a minute on unless measuring is suspended. */
    sendNow() {
        if (this.stopped) return;
        this.emit(this.source.core()?.take_visibility_event_json(this.now()));
        if (!this.suspended) this.armSend();
    }

    private armSend() {
        if (this.sendTimer !== null) clearTimeout(this.sendTimer);
        this.sendTimer = setTimeout(() => this.sendNow(), VISIBILITY_SEND_MS);
    }

    private clearTimers() {
        if (this.sendTimer !== null) clearTimeout(this.sendTimer);
        if (this.suspendTimer !== null) clearTimeout(this.suspendTimer);
        this.sendTimer = null;
        this.suspendTimer = null;
    }

    /** The core's event, its components renumbered as the viewer numbers
     * them, as the current core's events name them. */
    private emit(json: string | undefined) {
        if (!json) return;
        const event = JSON.parse(json) as {
            verb: string;
            object: { componentIdx: number; componentType: string };
            result: Record<string, number>;
        };
        const result: Record<string, number> = {};
        for (const [comp, seconds] of Object.entries(event.result)) {
            const id = this.source.idOf(Number(comp));
            if (id !== undefined) result[id] = seconds;
        }
        if (Object.keys(result).length === 0) return;
        this.send({
            verb: event.verb,
            object: {
                ...event.object,
                componentIdx:
                    this.source.documentId() ?? event.object.componentIdx,
            },
            result,
        });
    }
}
