/**
 * `SPLICE.getState`, as `DoenetViewer`'s `DocViewer` asks it
 * (`requestStateViaSplice`): a host that sets `allowLoadState` and passes
 * no `initialState` keeps the saved work itself, and is asked for it when
 * the document loads. The document starts clean meanwhile; the first
 * usable answer restarts it from the saved state, which the worker
 * restores (with its own saved variant).
 *
 * An answer counts if it quotes the request's `message_id` and carries a
 * state saved for this source: its `cid`, which the prototype writes into
 * each state it reports, is the source's, as `DocViewer` requires. One
 * with no state (nothing saved), a state for another source, or an error
 * leaves the request open for another answerer on the page, as `DocViewer`
 * does.
 * (`DocViewer` also shows a notice for an error, and holds back its state
 * reports so the work it could not load isn't overwritten (#2759); the
 * prototype doesn't yet.)
 */
import React from "react";
import { cidFromText } from "@doenet/utils";

export type SpliceGetStateRequest = {
    doenetML: string;
    activityId?: string;
    docId?: string;
    attemptNumber?: number;
    userId?: string;
    messageParent?: boolean;
};

/** Whether a message comes from this page or the page around it. */
function fromHostPage(e: MessageEvent): boolean {
    if (e.origin === window.location.origin) return true;
    try {
        return e.origin === window.parent.location.origin;
    } catch {
        return false;
    }
}

function newMessageId() {
    return (
        globalThis.crypto?.randomUUID?.() ?? `${Date.now()}-${Math.random()}`
    );
}

/**
 * Ask for the saved state when `enabled`, again whenever the request's
 * fields change. Gives the restored state, or `undefined` until one is
 * answered.
 */
export function useSpliceSavedState(
    enabled: boolean,
    request: SpliceGetStateRequest,
): Record<string, any> | undefined {
    const [restored, setRestored] = React.useState<{
        key: string;
        state: Record<string, any>;
    }>();
    const key = JSON.stringify(request);
    React.useEffect(() => {
        if (!enabled) return;
        const messageId = newMessageId();
        let open = true;
        // Asked once the `cid` is known, so every answer can be checked.
        const cidRef: { current?: string } = {};
        const listener = (e: MessageEvent) => {
            if (
                !open ||
                !fromHostPage(e) ||
                e.data?.subject !== "SPLICE.getState.response" ||
                e.data.message_id !== messageId
            ) {
                return;
            }
            const state = e.data.state;
            if (
                state == null ||
                typeof state !== "object" ||
                state.cid !== cidRef.current
            ) {
                if (e.data.error) {
                    console.warn(
                        "The host could not give the saved state:",
                        e.data.error,
                    );
                }
                return;
            }
            // One request, one answer: the first usable one.
            open = false;
            window.removeEventListener("message", listener);
            setRestored({ key, state });
        };
        window.addEventListener("message", listener);
        const req = JSON.parse(key) as SpliceGetStateRequest;
        cidFromText(req.doenetML).then((cid) => {
            if (!open) return;
            cidRef.current = cid;
            const target =
                req.messageParent && window.parent ? window.parent : window;
            target.postMessage(
                {
                    subject: "SPLICE.getState",
                    message_id: messageId,
                    cid,
                    domain_id: "Doenet",
                    activity_id: req.activityId,
                    doc_id: req.docId,
                    attempt_number: req.attemptNumber,
                    user_id: req.userId,
                },
                "/",
            );
        });
        return () => {
            open = false;
            window.removeEventListener("message", listener);
        };
    }, [enabled, key]);
    return enabled && restored?.key === key ? restored.state : undefined;
}
