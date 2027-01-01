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
 * with no state (nothing saved) or a state for another source leaves the
 * request open for another answerer on the page, as `DocViewer` does.
 *
 * The reports are held back from when the state is asked for (#5943): a
 * host slow to answer would else have stored the clean document over the
 * saved work by the time it reads it. A usable answer keeps the hold up
 * until the restored document has loaded, and drops what the clean one
 * reported; an answer with no state or an empty one ends it, and what it
 * kept back is reported. So does no answer for `GET_STATE_HOLD_MS`, once
 * the reader has done something (`hostAnswerOverdue`).
 *
 * An error answer leaves it open too, and its message is a notice beside
 * the document (`StateLoadNotice`), as `DocViewer`'s (#1741), with the
 * reports held back from the host so the work it could not hand back
 * isn't overwritten (#2759, `holdStateSaves`), until the reader replaces
 * that work, a later answer restores it, or the document is rebuilt. An
 * error that quotes no `message_id` is read as addressed to the open
 * request, as `DocViewer` reads it; a platform's code (an LTI platform's,
 * not a host's) and an error with no text are only logged.
 * Saved work the core can't restore (another core's or release's, or
 * damaged) is the worker's to refuse (`stateRestore`): the load then
 * tells of it and holds the saves (#1944, `savedStateOutcome`), whether
 * the state came from here or from `initialState`. Unlike `DocViewer`,
 * which tests the format first and leaves the request open for another
 * answerer, the prototype has used up its request on that state by then.
 */
import React from "react";
import { cidFromText } from "@doenet/utils";
import { startNewLoad, type DoenetInstance } from "./state/instance";
import {
    endAskingHold,
    GET_STATE_HOLD_MS,
    holdForSavedState,
    holdStateSaves,
    hostAnswerOverdue,
    releaseStateSaveHold,
    replaceSavedState,
} from "./host";

/**
 * The codes a page that is not a SPLICE host answers with (an LTI
 * platform's), as `DocViewer`'s `NON_SPLICE_PLATFORM_ERROR_CODES`: nothing
 * to tell the reader.
 */
const NON_SPLICE_PLATFORM_ERROR_CODES = new Set([
    "unsupported_subject",
    "unauthorized",
    "wrong_origin",
    "bad_request",
]);

/** What `useSpliceSavedState` gives. */
export type SpliceSavedState = {
    /** The restored state, or `undefined` until one is answered. */
    state: Record<string, any> | undefined;
    /** The host's words for why it could not give the saved work. */
    notice: string | null;
    /** Whether the reports are held back (`holdStateSaves`). */
    held: boolean;
    /** The reader's choice to save the document on screen in place of the
     * saved work: ends the hold and the notice, and closes the request. */
    replace: () => void;
};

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

/** Whether an answered state says that nothing is saved: none, or an empty
 * object, which is no saved work. */
function isNoSavedState(state: unknown): boolean {
    return (
        state == null ||
        (typeof state === "object" &&
            !Array.isArray(state) &&
            Object.keys(state).length === 0)
    );
}

function newMessageId() {
    return (
        globalThis.crypto?.randomUUID?.() ?? `${Date.now()}-${Math.random()}`
    );
}

/**
 * Ask for the saved state when `enabled`, again whenever the request's
 * fields change, a change that also ends the notice and the hold of the
 * last request. With `allowSaveState` false nothing is reported anyway, so
 * nothing is held.
 */
export function useSpliceSavedState(
    enabled: boolean,
    request: SpliceGetStateRequest,
    instance: DoenetInstance,
    allowSaveState: boolean,
): SpliceSavedState {
    const [restored, setRestored] = React.useState<{
        key: string;
        state: Record<string, any>;
    }>();
    const [notice, setNotice] = React.useState<{
        key: string;
        message: string;
        held: boolean;
    }>();
    const close = React.useRef<() => void>(undefined);
    const key = JSON.stringify(request);
    React.useEffect(() => {
        // A rebuild asks again, and its own answer puts a hold back up if it
        // is the same. What the last one held belongs to the document that
        // went away.
        if (enabled && allowSaveState) {
            holdForSavedState(instance, "asking");
        } else {
            releaseStateSaveHold(instance, "asking");
            releaseStateSaveHold(instance, "untouched");
            releaseStateSaveHold(instance, "host");
        }
        if (!enabled) return;
        const messageId = newMessageId();
        let open = true;
        const holdTimer = setTimeout(
            () => hostAnswerOverdue(instance),
            GET_STATE_HOLD_MS,
        );
        // Asked once the `cid` is known, so every answer can be checked.
        const cidRef: { current?: string } = {};
        const stop = () => {
            open = false;
            window.removeEventListener("message", listener);
        };
        const listener = (e: MessageEvent) => {
            if (
                !open ||
                !fromHostPage(e) ||
                e.data?.subject !== "SPLICE.getState.response"
            ) {
                return;
            }
            const quotesRequest = e.data.message_id === messageId;
            // Every viewer with a request open reads an unaddressed error as
            // its own, as `DocViewer`; an unaddressed state, never.
            const unaddressedError =
                e.data.message_id == null && Boolean(e.data.error);
            if (!quotesRequest && !unaddressedError) return;
            const state = e.data.state;
            if (
                quotesRequest &&
                state != null &&
                typeof state === "object" &&
                state.cid === cidRef.current
            ) {
                // One request, one answer: the first usable one. It ends an
                // earlier answerer's notice. The clean document's load is
                // over, and nothing is reported until the restored one's is.
                stop();
                startNewLoad(instance);
                if (allowSaveState) holdForSavedState(instance, "loading");
                setNotice(undefined);
                setRestored({ key, state });
                return;
            }
            if (!e.data.error) {
                // Nothing is saved, so nothing can be lost.
                if (isNoSavedState(state)) endAskingHold(instance);
                return;
            }
            const error = e.data.error;
            const code = error.code;
            const message =
                typeof error.message === "string" ? error.message : undefined;
            if (
                typeof code === "string" &&
                NON_SPLICE_PLATFORM_ERROR_CODES.has(code)
            ) {
                console.log(
                    `ignoring "${code}" answer to SPLICE.getState from a page that does not speak SPLICE`,
                    error,
                );
            } else if (message !== undefined) {
                console.log(
                    code === undefined
                        ? `error getting state: ${message}`
                        : `error ${code} getting state: ${message}`,
                );
                if (allowSaveState) holdStateSaves(instance);
                setNotice({ key, message, held: allowSaveState });
            } else {
                console.warn(
                    "Ignoring an unreadable error in a SPLICE.getState response; a reportable failure needs a string `message`:",
                    error,
                );
            }
        };
        window.addEventListener("message", listener);
        close.current = stop;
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
            stop();
            clearTimeout(holdTimer);
            if (close.current === stop) close.current = undefined;
            // The hold stays: a viewer that goes away while it is up ends
            // its worker, whose last report would replace the saved work.
            setNotice(undefined);
            // Asked again for the same document, the host may have newer.
            setRestored(undefined);
        };
    }, [enabled, key, instance, allowSaveState]);
    const replace = React.useCallback(() => {
        close.current?.();
        close.current = undefined;
        setNotice(undefined);
        replaceSavedState(instance);
    }, [instance]);
    const current = enabled && notice?.key === key ? notice : undefined;
    return {
        state: enabled && restored?.key === key ? restored.state : undefined,
        notice: current?.message ?? null,
        held: current?.held ?? false,
        replace,
    };
}
