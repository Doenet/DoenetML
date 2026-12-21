/**
 * What the prototype's `DoenetML` hands a host, as `DoenetViewer` does
 * (`packages/doenetml/src/Viewer/DocViewer.tsx`): its reports of score and
 * state, the events a document records, the requests to view a solution,
 * and the variant and structure of what it loaded. A host that passes a
 * callback receives it there; the rest go out as the same SPLICE messages
 * `DoenetViewer` posts (to the parent window under `flags.messageParent`,
 * else to this one).
 *
 * The store holds no functions, so the callbacks of the viewer on the page
 * are kept here; there is one, since the store is one.
 */
import type {
    DocumentStructure,
    GeneratedVariant,
    ScoreAndStateReport,
} from "@doenet/doenetml-worker";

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
    /** Where the images of Doenet's media library are served, as
     * `DoenetViewer`'s `doenetImagesUrl`; an image's `doenet:<id>`
     * source is this and its id. */
    doenetImagesUrl?: string;
};

let host: HostSettings = {
    activityId: "a",
    docId: "1",
    attemptNumber: 1,
    messageParent: false,
};

export function setHost(settings: HostSettings) {
    host = settings;
}

export function getHost(): HostSettings {
    return host;
}

/** `DoenetViewer`'s default for `doenetImagesUrl`. */
export const DEFAULT_DOENET_IMAGES_URL = "https://doenet.org/api/media";

/** The URL of the image of Doenet's media library with id `imageId`. */
export function doenetImageUrl(imageId: string): string {
    const base = host.doenetImagesUrl || DEFAULT_DOENET_IMAGES_URL;
    return base + (base.endsWith("/") ? "" : "/") + imageId;
}

function messageId() {
    return (
        globalThis.crypto?.randomUUID?.() ?? `${Date.now()}-${Math.random()}`
    );
}

function post(message: Record<string, unknown>) {
    const target = host.messageParent && window.parent ? window.parent : window;
    // "/": this window's origin, which is what `DoenetViewer`'s posts
    // without a target origin default to.
    target.postMessage(message, "/");
}

/** A report of score and state, from the worker: to the host's callback,
 * else as `SPLICE.reportScoreAndState`. */
export function reportScoreAndState(report: ScoreAndStateReport) {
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
    post({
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
export function sendEvent(event: unknown) {
    post({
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
        post({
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
