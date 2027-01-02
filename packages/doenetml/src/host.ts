/**
 * What the prototype's `DoenetML` hands a host, as `DoenetViewer` does
 * (`packages/doenetml-legacy/src/Viewer/DocViewer.tsx`): its reports of score and
 * state, the events a document records, the requests to view a solution,
 * and the variant and structure of what it loaded. A host that passes a
 * callback receives it there; the rest go out as the same SPLICE messages
 * `DoenetViewer` posts (to the parent window under `flags.messageParent`,
 * else to this one).
 *
 * The store holds no functions, so each document's host settings are kept
 * beside its store (`DoenetInstance.host`, `state/instance.ts`), and the
 * functions here are given the host they report to.
 */
import type {
    DocumentStructure,
    GeneratedVariant,
    ScoreAndStateReport,
} from "@doenet/doenetml-worker";
import type {
    DiagnosticRecord,
    ErrorRecord,
    WarningRecord,
} from "@doenet/utils";
import { isErrorRecord, isWarningRecord } from "@doenet/utils";
import type { DoenetInstance, StateSaveHoldReason } from "./state/instance";

/** What `DoenetViewer`'s `reportScoreAndStateCallback` receives. */
export type StateReport = {
    score: number;
    state: unknown;
    activityId: string;
    docId: string;
};

/** The attempt a document is and the callbacks of its host. */
export type HostSettings = {
    activityId: string;
    docId: string;
    attemptNumber: number;
    userId?: string;
    messageParent: boolean;
    reportScoreAndStateCallback?: (data: StateReport) => void;
    generatedVariantCallback?: (data: GeneratedVariant) => void;
    documentStructureCallback?: (data: DocumentStructure) => void;
    setIsInErrorState?: (isInErrorState: boolean) => void;
    initializedCallback?: (data: { activityId: string; docId: string }) => void;
    /** Called after each load with all its diagnostics (`[]` for none)
     * and the source loaded, and again when an action changes them. */
    setDiagnosticsCallback?: (
        diagnostics: DiagnosticRecord[],
        source: string,
    ) => void;
    /** Called with `{ activityId, docId }`, at most once a load, when the
     * load fails, so the document will not be initialized. `Function`,
     * as `DocViewer` takes it. */
    coreStartFailedCallback?: Function;
    /** Called with the document's root element (`.doenet-document`) when
     * it is mounted. */
    onInit?: (element: HTMLElement) => void;
    /** Where the images of Doenet's media library are served, as
     * `DoenetViewer`'s `doenetImagesUrl`; an image's `doenet:<id>`
     * source is this and its id. */
    doenetImagesUrl?: string;
    /** The DoenetML a `copy`, `extend` or `copyWithState` of
     * `doenet:<id>` names, as `DoenetViewer` takes it; without it, such
     * a reference is not loaded. */
    fetchExternalDoenetML?: (arg: string) => Promise<string>;
};

/** A host's settings before `DoenetML` gives its own: its defaults. */
export const defaultHost: HostSettings = {
    activityId: "a",
    docId: "1",
    attemptNumber: 1,
    messageParent: false,
};

/** `DoenetViewer`'s default for `doenetImagesUrl`. */
export const DEFAULT_DOENET_IMAGES_URL = "https://media.doenet.org/images";

/** The URL of the image of Doenet's media library with id `imageId`, as
 * `DoenetViewer`'s `getUrlForImage` builds it. */
export function doenetImageUrl(
    host: HostSettings | undefined,
    imageId: string,
): string {
    const base = host?.doenetImagesUrl || DEFAULT_DOENET_IMAGES_URL;
    return base + (base.endsWith("/") ? "" : "/") + imageId;
}

function messageId() {
    return (
        globalThis.crypto?.randomUUID?.() ?? `${Date.now()}-${Math.random()}`
    );
}

function post(host: HostSettings, message: Record<string, unknown>) {
    const target = host.messageParent && window.parent ? window.parent : window;
    // "/": this window's origin, which is what `DoenetViewer`'s posts
    // without a target origin default to.
    target.postMessage(message, "/");
}

/**
 * A report of score and state, from the worker: to the host's callback,
 * else as `SPLICE.reportScoreAndState`.
 *
 * `synchronous` is for a page that is going away (`flushPendingStateReport`),
 * as `DocViewer`'s `deliverStateReport` takes it: a `postMessage` only queues
 * a task, which a document being unloaded never runs, so the message is
 * dispatched by hand instead, running the host's listeners at once with the
 * `data`, `origin` and `source` a post would have given them. A page around
 * of another origin can't be dispatched to; its message is posted.
 */
export function reportScoreAndState(
    host: HostSettings,
    report: ScoreAndStateReport,
    { synchronous = false }: { synchronous?: boolean } = {},
) {
    const { activityId, docId } = host;
    if (host.reportScoreAndStateCallback) {
        host.reportScoreAndStateCallback({
            score: report.score,
            state: report.state,
            activityId,
            docId,
        });
        return;
    }
    const message = {
        score: report.score,
        state: report.state,
        subject: "SPLICE.reportScoreAndState",
        activity_id: activityId,
        doc_id: docId,
        message_id: messageId(),
    };
    if (synchronous) {
        const target =
            host.messageParent && window.parent ? window.parent : window;
        try {
            target.dispatchEvent(
                new MessageEvent("message", {
                    data: message,
                    origin: window.location.origin,
                    source: window,
                }),
            );
            return;
        } catch (err) {
            console.warn(
                "Could not report the state at once; posting it instead",
                err,
            );
        }
    }
    post(host, message);
}

/**
 * A report from the worker (`setStateReporter`), or with `pending` the
 * mirror of one its throttle holds back (`setPendingStateReporter`): kept
 * while the saves are held (`holdStateSaves`), else the mirror kept for a
 * page hide, and a report delivered, superseding the mirror.
 */
export function receiveStateReport(
    instance: DoenetInstance,
    report: ScoreAndStateReport,
    { pending = false }: { pending?: boolean } = {},
) {
    const hold = instance.stateSaveHold;
    if (hold) {
        hold.held = report;
        return;
    }
    if (pending) {
        instance.pendingStateReport = report;
        return;
    }
    instance.pendingStateReport = undefined;
    reportScoreAndState(instance.host, report);
}

/**
 * Report nothing to the host, as `DocViewer` holds its saves (#2759): the
 * host could not hand back the reader's saved work, and the document on
 * screen started without it, so its first report would replace the work
 * the host could not read with a fresh attempt. Neither a report, nor a
 * `SPLICE.flushState`, nor a page hide sends anything while the hold is
 * up; what the throttle already held back is taken from the page-hide
 * mirror too. Ended by the reader's `replaceSavedState`, or by
 * `releaseStateSaveHold`.
 */
export function holdStateSaves(
    instance: DoenetInstance,
    reason: StateSaveHoldReason = "host",
) {
    const hold = instance.stateSaveHold;
    if (hold) {
        // One that lasts takes over from one that ends by itself.
        if (
            hold.reason === "loading" ||
            hold.reason === "asking" ||
            hold.reason === "untouched"
        ) {
            setHold(instance, { held: hold.held, reason });
        }
        return;
    }
    instance.stateSaveHold = { held: instance.pendingStateReport, reason };
    instance.pendingStateReport = undefined;
}

/** Raise `hold` in place of the one that is up, or end that one. */
function setHold(
    instance: DoenetInstance,
    hold: DoenetInstance["stateSaveHold"],
) {
    instance.stateSaveHold = hold;
}

/**
 * Hold the reports of a document whose saved work the host is being asked
 * for (`"asking"`) or has given (`"loading"`, until it is restored): what
 * was reported before is another document's, and is dropped.
 */
export function holdForSavedState(
    instance: DoenetInstance,
    reason: "asking" | "loading",
) {
    setHold(instance, { reason });
    instance.pendingStateReport = undefined;
}

/**
 * End the hold for the host's answer, which says that nothing is saved, and
 * hand the host what it kept back. A hold raised for another reason stays.
 */
export function endAskingHold(instance: DoenetInstance) {
    const hold = instance.stateSaveHold;
    if (hold?.reason !== "asking" && hold?.reason !== "untouched") return;
    setHold(instance, undefined);
    if (hold.held) receiveStateReport(instance, hold.held);
}

/**
 * The reader starts without the saved work the host hasn't answered with
 * (`StateLoadNotice`). The document isn't reported yet: it says nothing, and
 * would replace that work though the reader may only reload to try again. It
 * is held until they do something (`takesAction`).
 */
export function startWithoutSavedWork(instance: DoenetInstance) {
    const hold = instance.stateSaveHold;
    if (hold?.reason === "asking") {
        setHold(instance, { held: hold.held, reason: "untouched" });
    }
}

/** What renderers send with no reader's doing, or none that is work. */
const NOT_READERS = new Set([
    "recordVisibilityChange",
    "recordVideoReady",
    "focusChanged",
    "advanceAnimation",
]);

/**
 * Whether an action may be sent to the core. While the viewer waits for
 * the saved work, none that changes the document, an animation's steps
 * among them. After that, the reader's first is what the document is
 * reported from, when they started without the saved work
 * (`startWithoutSavedWork`): what was held of it before says nothing, and is
 * dropped.
 */
export function takesAction(
    instance: DoenetInstance,
    actionName: string,
): boolean {
    const readers = !NOT_READERS.has(actionName);
    if (instance.waitingForSavedWork) {
        return !readers && actionName !== "advanceAnimation";
    }
    if (readers) {
        instance.readerActedIn = instance.loadGeneration;
        releaseStateSaveHold(instance, "untouched");
    }
    return true;
}

/** Whether the reader has done something in the document on screen. */
export function readerActed(instance: DoenetInstance): boolean {
    return instance.readerActedIn === instance.loadGeneration;
}

/**
 * End the hold, dropping what it kept back: the saved work is being
 * restored, or the document rebuilt, so that belongs to a document going
 * away. With a `reason`, only a hold raised for it.
 */
export function releaseStateSaveHold(
    instance: DoenetInstance,
    reason?: StateSaveHoldReason,
) {
    if (reason === undefined || instance.stateSaveHold?.reason === reason) {
        setHold(instance, undefined);
    }
}

/**
 * End the hold a load had up until its saved state was restored, and hand
 * the host what it kept back. A hold raised for another reason stays.
 */
export function endLoadingHold(instance: DoenetInstance) {
    const hold = instance.stateSaveHold;
    if (hold?.reason !== "loading") return;
    instance.stateSaveHold = undefined;
    if (hold.held) receiveStateReport(instance, hold.held);
}

/**
 * The reader's choice to give up the saved work that could not be loaded,
 * and save the document on screen in its place (#2759): the hold ends, the
 * newest report it kept back goes to the host at once, and the worker is
 * asked to flush what its throttle holds, so what the reader did meanwhile
 * is saved now rather than at their next change.
 */
export function replaceSavedState(instance: DoenetInstance) {
    const held = instance.stateSaveHold?.held;
    instance.stateSaveHold = undefined;
    if (held) {
        try {
            reportScoreAndState(instance.host, held);
        } catch (err) {
            console.warn("Could not deliver the state kept back", err);
        }
    }
    instance.worker
        ?.flushState()
        .catch((err) => console.warn("Error while flushing the state", err));
}

/**
 * Hand the host the report the worker's throttle is holding back
 * (`DoenetInstance.pendingStateReport`), at once, as `DocViewer` does when
 * the page hides or the viewer goes away (#1726). Taken before it is
 * delivered, so it goes out once; a report the worker sends after carries
 * the same state or newer. Synchronous throughout: a page being unloaded
 * gives no time to ask the worker.
 */
export function flushPendingStateReport(
    instance: DoenetInstance,
    host: HostSettings = instance.host,
) {
    const pending = instance.pendingStateReport;
    if (!pending) return;
    instance.pendingStateReport = undefined;
    try {
        reportScoreAndState(host, pending, { synchronous: true });
    } catch (err) {
        // A host's callback threw; there is nothing left to retry.
        console.warn("Could not deliver the pending state report", err);
    }
}

/**
 * The document on screen is about to be replaced by another load: another
 * attempt, variant or source, or the same with other flags. What its
 * throttle holds back, up to a minute's work, is handed over first, to
 * `host`, the one it was loaded for: its ids and its callback name the
 * attempt the work is of, and the instance's are the new one's already.
 */
export function leaveDocument(instance: DoenetInstance, host: HostSettings) {
    instance.left = { generation: instance.loadGeneration, host };
    flushPendingStateReport(instance, host);
}

/**
 * The state a reload of the same work (the same source and attempt, with
 * other flags or another language) goes on from: what the reader has done,
 * not what the host gave when it was first loaded. The host replaces it by
 * giving, with the new flags, another `initialState` (`givenNow`) than it
 * gave until then (`given`), unless that is what this document reported. None while the
 * reports are held: the saved work couldn't be restored, and the host is to
 * be asked, and told, as at first.
 */
export function stateToGoOnFrom(
    instance: DoenetInstance,
    given: unknown,
    givenNow: unknown,
): ScoreAndStateReport["state"] | undefined {
    const { latestState } = instance;
    if (latestState === undefined || instance.stateSaveHold) return undefined;
    const now = JSON.stringify(givenNow ?? null);
    return now === JSON.stringify(given ?? null) ||
        now === JSON.stringify(latestState)
        ? latestState
        : undefined;
}

/**
 * Report the pending state (`flushPendingStateReport`) when the page hides
 * (`pagehide`: the tab is closed, a new address typed, a link followed) or
 * is hidden (`visibilitychange`: a backgrounded tab can be discarded with no
 * other event), as `DocViewer` does. The two overlap on an ordinary unload,
 * and the second finds nothing left. Listens until the returned function is
 * called.
 */
export function listenForPageHide(instance: DoenetInstance): () => void {
    const flush = () => flushPendingStateReport(instance);
    const onVisibility = () => {
        if (document.visibilityState === "hidden") flush();
        // As `DocViewer`'s: the core suspends measuring what is on screen
        // while the page is hidden, and resumes it when it is shown again
        // (CORE-REQUESTS row 136).
        Promise.resolve(
            instance.worker?.handleVisibilityChange(
                document.visibilityState === "visible",
            ),
        ).catch((err) =>
            console.warn(
                "The core could not follow the page's visibility",
                err,
            ),
        );
    };
    window.addEventListener("pagehide", flush);
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
        window.removeEventListener("pagehide", flush);
        document.removeEventListener("visibilitychange", onVisibility);
    };
}

/** An event the document recorded: as `SPLICE.sendEvent`, which is how
 * `DoenetViewer` sends every event. */
export function sendEvent(host: HostSettings, event: unknown) {
    post(host, {
        data: event,
        subject: "SPLICE.sendEvent",
        message_id: messageId(),
        name: (event as { verb?: string } | null)?.verb,
    });
}

/**
 * Ask the host whether a solution may open, as `SPLICE.requestSolutionView`,
 * and wait for its `SPLICE.requestSolutionView.response` to the same
 * message id.
 */
export function requestSolutionView(
    host: HostSettings,
    componentIdx: number,
): Promise<{ allowView: boolean }> {
    const id = messageId();
    return new Promise((resolve) => {
        const listener = (e: MessageEvent) => {
            if (
                e.data?.subject === "SPLICE.requestSolutionView.response" &&
                e.data.messageId === id
            ) {
                window.removeEventListener("message", listener);
                resolve({ allowView: e.data.allowView === true });
            }
        };
        window.addEventListener("message", listener);
        post(host, {
            subject: "SPLICE.requestSolutionView",
            message_id: id,
            activity_id: host.activityId,
            doc_id: host.docId,
            attempt_number: host.attemptNumber,
            user_id: host.userId,
            component_idx: componentIdx,
        });
    });
}

/** Whether a message comes from this page or the page around it, as
 * `DoenetViewer` takes its hosts' SPLICE messages. */
function fromHostPage(e: MessageEvent): boolean {
    if (e.origin === window.location.origin) return true;
    try {
        return e.origin === window.parent.location.origin;
    } catch {
        // The page around is of another origin, so the message is not.
        return false;
    }
}

/**
 * The diagnostics callback to call, given the host's `setDiagnosticsCallback`
 * and the deprecated `setErrorsAndWarningsCallback`, as `DoenetViewer`
 * combines them: the second, when given, is called beside the first with
 * the errors and the warnings among the diagnostics.
 */
export function withErrorsAndWarnings(
    setDiagnosticsCallback: HostSettings["setDiagnosticsCallback"],
    setErrorsAndWarningsCallback:
        | ((errorsAndWarnings: {
              errors: ErrorRecord[];
              warnings: WarningRecord[];
          }) => void)
        | undefined,
): HostSettings["setDiagnosticsCallback"] {
    if (!setErrorsAndWarningsCallback) {
        return setDiagnosticsCallback;
    }
    return (diagnostics, source) => {
        setDiagnosticsCallback?.(diagnostics, source);
        setErrorsAndWarningsCallback({
            errors: diagnostics.filter(isErrorRecord),
            warnings: diagnostics.filter(isWarningRecord),
        });
    };
}

/**
 * Answer the host's `SPLICE.submitAllAnswers`, as `DocViewer` does: every
 * answer of the document is submitted (`submit`), and
 * `SPLICE.submitAllAnswers.response` says whether that succeeded. Nothing
 * is answered while no document is loaded, as `DocViewer` answers only
 * with a core. Listens until the returned function is called.
 */
export function listenForSubmitAllAnswers(
    instance: DoenetInstance,
    submit: () => Promise<boolean>,
    loaded: () => boolean,
): () => void {
    const listener = (e: MessageEvent) => {
        if (
            !fromHostPage(e) ||
            e.data?.subject !== "SPLICE.submitAllAnswers" ||
            !loaded()
        ) {
            return;
        }
        submit()
            .catch((err) => {
                console.warn("Error while submitting all answers", err);
                return false;
            })
            .then((success) =>
                post(instance.host, {
                    subject: "SPLICE.submitAllAnswers.response",
                    success,
                }),
            );
    };
    window.addEventListener("message", listener);
    return () => window.removeEventListener("message", listener);
}

/**
 * Answer the host's `SPLICE.flushState` (#1440), as `DoenetViewer` does:
 * the worker reports any state it holds back now, through the usual
 * `reportScoreAndState`, and then `SPLICE.flushState.response` tells the
 * host it may take the document away; `hadState` is whether a document
 * was loaded. While the viewer waits for the saved work there is nothing to
 * save, and the host is told so at once. Listens until the returned
 * function is called.
 */
export function listenForFlushState(instance: DoenetInstance): () => void {
    const listener = (e: MessageEvent) => {
        if (!fromHostPage(e) || e.data?.subject !== "SPLICE.flushState") {
            return;
        }
        answerFlushState(instance, e.data.message_id).catch((err) =>
            console.warn("Error while answering SPLICE.flushState", err),
        );
    };
    window.addEventListener("message", listener);
    return () => window.removeEventListener("message", listener);
}

async function answerFlushState(instance: DoenetInstance, messageId: unknown) {
    const message: Record<string, unknown> = {
        subject: "SPLICE.flushState.response",
        activity_id: instance.host.activityId,
        doc_id: instance.host.docId,
        message_id: messageId,
        success: true,
        hadState: false,
    };
    const worker = instance.worker;
    if (worker && !instance.waitingForSavedWork) {
        try {
            message.hadState = Boolean(await worker.flushState());
        } catch (err) {
            console.warn("Error while flushing the state", err);
            message.success = false;
        }
    }
    post(instance.host, message);
}
