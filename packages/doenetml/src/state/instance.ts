import type * as Comlink from "comlink";
import type {
    DoenetCoreWorker,
    ScoreAndStateReport,
} from "@doenet/doenetml-worker";
import type { DiagnosticFormatter } from "@doenet/i18n";
import type { DiagnosticRecord, ReaderStyleOverrides } from "@doenet/utils";
import type { HostSettings } from "../host";
import { defaultHost, flushPendingStateReport } from "../host";
import type { HandshakeBudget } from "./boot";

/** The cells core's worker, wrapped in Comlink. */
export type CoreWorker = Comlink.Remote<DoenetCoreWorker>;

/**
 * What one document on the page holds besides its Redux state: the
 * settings and callbacks of its host, and its core's worker. Neither is
 * serializable, so neither goes in the store; each store has one of these
 * (`createDoenetStore`), which its thunks get as their `extra` argument.
 * Two `DoenetML`s on one page so share nothing.
 */
export type StateSaveHoldReason =
    "host" | "refused" | "loading" | "asking" | "untouched";

export type DoenetInstance = {
    /** The host's attempt and callbacks; `PageViewer` puts the latest here. */
    host: HostSettings;
    /** The reader's style overrides (`DoenetML`'s `styleOverrides`), the
     * latest; `PageViewer` puts them here, and each load draws with them. */
    styleOverrides?: ReaderStyleOverrides | null;
    /** The core's worker, once a load has started one (`_loadWorker`). */
    worker?: CoreWorker;
    /** Whether `worker` is still to be given the wasm the page compiles
     * (`_loadWorker`). */
    workerWantsWasm?: boolean;
    /** The budget of the handshake running now: what downloads for it is
     * waited for outside it (`../boot`). */
    handshakeBudget?: HandshakeBudget;
    /** Ends the worker's core, and its thread unless other documents share
     * it; `suspectWedge` when the core stopped answering. None for a worker
     * this did not start. */
    terminate?: (suspectWedge?: boolean) => void;
    /** The latest report the worker's throttle holds back from the host
     * (`setPendingStateReporter`), for `flushPendingStateReport` to hand
     * over if the page goes away first; the worker's next report takes it
     * away. */
    pendingStateReport?: ScoreAndStateReport;
    /** The newest state the document on screen has sent, reported or held
     * back: what a reload of the same work goes on from
     * (`stateToGoOnFrom`). */
    latestState?: ScoreAndStateReport["state"];
    /** The host of the load last left for another (`leaveDocument`), and
     * its generation: a report of it still on its way goes there, not to
     * the document now loading. */
    left?: { generation: number; host: HostSettings };
    /**
     * Set while the reports are held back from the host because the saved
     * work it holds could not be restored, or isn't restored yet, and the
     * document on screen started without it (#2759, `holdStateSaves`): what
     * this document would report would replace that work for good. `held` is the newest
     * report kept back, the throttle's mirror included, for the reader's
     * `replaceSavedState` to hand over.
     */
    stateSaveHold?: {
        held?: ScoreAndStateReport;
        /** Why: the host could not give the saved work (`"host"`), or the
         * worker refused the state it gave (`"refused"`), which each load
         * finds again, or it is loading a state it may yet refuse
         * (`"loading"`, `endLoadingHold`), or the host was asked for the
         * saved work and has not answered (`"asking"`, #5943), or the reader
         * started without it and has done nothing yet (`"untouched"`,
         * `startWithoutSavedWork`). */
        reason: StateSaveHoldReason;
    };
    /**
     * Counts the loads started (`setSourceAndStartWorker`). A load holds
     * the count it started at, and once another has started it is stale:
     * it makes no further calls of the worker, and what it already asked
     * for (its flat DAST, its diagnostics, its reports to the host) is
     * dropped, so it cannot overwrite the newer load's.
     */
    loadGeneration: number;
    /** Whether the document can't be changed yet, as the host may still
     * answer with the saved work (`useSpliceSavedState`, #5943). */
    waitingForSavedWork?: boolean;
    /** The load a reader has done something in (`takesAction`). */
    readerActedIn?: number;
    /** Called once when the load running now is overtaken
     * (`startNewLoad`): what is waiting on its worker gives up. */
    onLoadOvertaken?: Set<() => void>;
    /** Cancels the timer that next tells the document the time
     * (`keepClock`). */
    cancelClock?: () => void;
    /** The source the latest load started with (`setSourceAndStartWorker`),
     * which a failed load's empty diagnostics are of (`failLoad`). */
    loadSource?: string;
    /** The load whose failure the host was last told of
     * (`coreStartFailedCallback`), so it hears once a load. */
    startFailureReportedFor?: number;
    /** The diagnostics last handed to `setDiagnosticsCallback`, as the
     * worker sent them (`raw`, and as JSON), and the source they were of:
     * an action reports them again only when they change, and a change of
     * language reports them again in the new one. */
    diagnosticsSent?: {
        json: string;
        source: string;
        raw: DiagnosticRecord[];
    };
    /** Renders a diagnostic's message in the chrome's language, which
     * `DiagnosticsLanguage` keeps up to date; without one, the host gets
     * the worker's English. */
    formatDiagnostic?: DiagnosticFormatter;
};

export function createDoenetInstance(
    host: HostSettings = defaultHost,
): DoenetInstance {
    return { host, loadGeneration: 0 };
}

/**
 * Start a load: the one running until now is overtaken, so what waits on
 * its worker (`whenLoadOvertaken`) gives up. Returns the new load's
 * generation.
 */
export function startNewLoad(instance: DoenetInstance): number {
    const waiting = instance.onLoadOvertaken;
    instance.onLoadOvertaken = undefined;
    instance.cancelClock?.();
    instance.loadGeneration++;
    waiting?.forEach((giveUp) => giveUp());
    return instance.loadGeneration;
}

/** A promise that settles once the load running now is overtaken, and
 * `cancel`, to stop waiting (what waited got its answer). */
export function whenLoadOvertaken(instance: DoenetInstance): {
    overtaken: Promise<void>;
    cancel: () => void;
} {
    let giveUp!: () => void;
    const overtaken = new Promise<void>((resolve) => {
        giveUp = resolve;
    });
    const waiting = (instance.onLoadOvertaken ??= new Set());
    waiting.add(giveUp);
    return { overtaken, cancel: () => waiting.delete(giveUp) };
}

/** Whether the load that started at `generation` has been overtaken by
 * another; a call with no generation is never stale. */
export function isStaleLoad(instance: DoenetInstance, generation?: number) {
    return generation !== undefined && generation !== instance.loadGeneration;
}

/** How long a worker's own `terminate` may take before its thread is
 * ended regardless, as `DocViewer`'s teardown allows (`coreWorkerBoot.ts`). */
export const GRACEFUL_TERMINATE_TIMEOUT_MS = 2000;

/**
 * End the instance's worker, if it has one; a later load starts another.
 * Any load still running is overtaken, so it reports nothing more. The
 * worker first gets its own `terminate`, which hands the host the state
 * it has not reported yet (the cells worker holds a report back for
 * `STATE_REPORT_DELAY_MS`, and `STATE_REPORT_THROTTLE_MS` after the one
 * before), as `DocViewer` does when it unmounts (#1726);
 * its thread is ended once that is done, or after
 * `GRACEFUL_TERMINATE_TIMEOUT_MS`, so a wedged worker is ended too.
 */
export async function terminateWorker(instance: DoenetInstance) {
    const { worker, terminate } = instance;
    instance.worker = undefined;
    instance.terminate = undefined;
    startNewLoad(instance);
    if (!terminate) return;
    let timedOut = false;
    let answered = false;
    if (worker) {
        let timer: ReturnType<typeof setTimeout> | undefined;
        try {
            await Promise.race([
                worker.terminate(),
                new Promise((resolve) => {
                    timer = setTimeout(() => {
                        timedOut = true;
                        resolve(undefined);
                    }, GRACEFUL_TERMINATE_TIMEOUT_MS);
                }),
            ]);
            answered = !timedOut;
        } catch {
            // Ended below regardless.
        } finally {
            clearTimeout(timer);
        }
    }
    // A worker that answered has sent what it held back, though that may
    // arrive after its answer; the pending report is what one that didn't
    // answer would lose.
    if (!answered) flushPendingStateReport(instance);
    terminate(timedOut);
}

/**
 * Hand the host `diagnostics` of `source`, each message in the chrome's
 * language (`formatDiagnostic`), as `DocViewer`'s `publishDiagnostics`
 * does (#3997), and remember them as sent. A record whose message the
 * formatter leaves as it was is handed on as it came, as
 * `localizeDiagnostics` (`packages/doenetml-editor/src/utils/diagnostics.ts`)
 * does.
 */
export function sendDiagnostics(
    instance: DoenetInstance,
    diagnostics: DiagnosticRecord[],
    source: string,
) {
    instance.diagnosticsSent = {
        json: JSON.stringify(diagnostics),
        source,
        raw: diagnostics,
    };
    instance.host.setDiagnosticsCallback?.(
        localizeDiagnostics(instance, diagnostics),
        source,
    );
}

/**
 * `diagnostics`, each message in the chrome's language
 * (`formatDiagnostic`). A record whose message the formatter leaves as it
 * was is kept as it came.
 */
export function localizeDiagnostics(
    instance: DoenetInstance,
    diagnostics: DiagnosticRecord[],
): DiagnosticRecord[] {
    const format = instance.formatDiagnostic;
    return format
        ? diagnostics.map((d) => {
              const message = format(d);
              return message === d.message ? d : { ...d, message };
          })
        : diagnostics;
}
