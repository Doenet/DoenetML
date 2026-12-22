/**
 * What the prototype's `DoenetML` hands a host, as `DoenetViewer` does
 * (`packages/doenetml/src/Viewer/DocViewer.tsx`): its reports of score and
 * state, the events a document records, the requests to view a solution,
 * and the variant and structure of what it loaded. A host that passes a
 * callback receives it there; the rest go out as the same SPLICE messages
 * `DoenetViewer` posts (to the parent window under `flags.messageParent`,
 * else to this one).
 *
 * The store holds no functions, so each viewer's callbacks are kept in a
 * `Host` of its own, which its store hands its thunks (`makeStore`): two
 * documents on one page report each to its own host.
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
};

/** The attempt a viewer starts as, before its host names one. */
export const DEFAULT_HOST_SETTINGS: HostSettings = {
    activityId: "a",
    docId: "1",
    attemptNumber: 1,
    messageParent: false,
};

function messageId() {
    return (
        globalThis.crypto?.randomUUID?.() ?? `${Date.now()}-${Math.random()}`
    );
}

/** One viewer's host: its attempt and callbacks, and the messages it posts
 * where it has no callback. Its methods are bound, so a worker can be
 * handed them. */
export class Host {
    settings: HostSettings = DEFAULT_HOST_SETTINGS;

    set(settings: HostSettings) {
        this.settings = settings;
    }

    private post(message: Record<string, unknown>) {
        const target =
            this.settings.messageParent && window.parent
                ? window.parent
                : window;
        // "/": this window's origin, which is what `DoenetViewer`'s posts
        // without a target origin default to.
        target.postMessage(message, "/");
    }

    /** A report of score and state, from the worker: to the host's
     * callback, else as `SPLICE.reportScoreAndState`. */
    reportScoreAndState = (report: ScoreAndStateReport) => {
        const { activityId, docId } = this.settings;
        if (this.settings.reportScoreAndStateCallback) {
            this.settings.reportScoreAndStateCallback({
                score: report.score,
                state: report.state,
                activityId,
                docId,
            });
            return;
        }
        this.post({
            score: report.score,
            state: report.state,
            subject: "SPLICE.reportScoreAndState",
            activity_id: activityId,
            doc_id: docId,
            message_id: messageId(),
        });
    };

    /** An event the document recorded: as `SPLICE.sendEvent`, which is
     * how `DoenetViewer` sends every event. */
    sendEvent = (event: unknown) => {
        this.post({
            data: event,
            subject: "SPLICE.sendEvent",
            message_id: messageId(),
            name: (event as { verb?: string } | null)?.verb,
        });
    };

    /**
     * Ask the host whether a solution may open, as
     * `SPLICE.requestSolutionView`, and wait for its
     * `SPLICE.requestSolutionView.response` to the same message id.
     */
    requestSolutionView = (
        componentIdx: number,
    ): Promise<{ allowView: boolean }> => {
        const id = messageId();
        const host = this.settings;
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
            this.post({
                subject: "SPLICE.requestSolutionView",
                message_id: id,
                activity_id: host.activityId,
                doc_id: host.docId,
                attempt_number: host.attemptNumber,
                user_id: host.userId,
                component_idx: componentIdx,
            });
        });
    };
}
