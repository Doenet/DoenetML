/**
 * What the prototype's `DoenetML` hands a host, as `DoenetViewer` does
 * (`packages/doenetml/src/Viewer/DocViewer.tsx`): its reports of score and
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
import type { DiagnosticRecord } from "@doenet/utils";
import type { DoenetInstance } from "./state/instance";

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
export const DEFAULT_DOENET_IMAGES_URL = "https://doenet.org/api/media";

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

/** A report of score and state, from the worker: to the host's callback,
 * else as `SPLICE.reportScoreAndState`. */
export function reportScoreAndState(
    host: HostSettings,
    report: ScoreAndStateReport,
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
    post(host, {
        score: report.score,
        state: report.state,
        subject: "SPLICE.reportScoreAndState",
        activity_id: activityId,
        doc_id: docId,
        message_id: messageId(),
    });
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
 * Answer the host's `SPLICE.flushState` (#1440), as `DoenetViewer` does:
 * the worker reports any state it holds back now, through the usual
 * `reportScoreAndState`, and then `SPLICE.flushState.response` tells the
 * host it may take the document away; `hadState` is whether a document
 * was loaded. Listens until the returned function is called.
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
    if (worker) {
        try {
            message.hadState = Boolean(await worker.flushState());
        } catch (err) {
            console.warn("Error while flushing the state", err);
            message.success = false;
        }
    }
    post(instance.host, message);
}
