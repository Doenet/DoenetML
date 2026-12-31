/**
 * The cells core's state as a host keeps it: a report, sent after the ticks
 * that change it and on demand, which a host stores opaquely and hands back
 * as `initialState` (ADR 0017). It names its core and release, because only
 * a patch of the minor release that wrote a state can restore it (ADR 0148,
 * superseding ADR 0017 §6), and a state
 * the JavaScript core wrote cannot be read by the cells core, nor the
 * reverse.
 */
import { Core } from "@doenet/cells-core/pkg/cells_wasm.js";
import { isEarlierRelease, snapshotMismatch } from "./savedState";

/** One report of a document's state. */
export type CellsStateReport = {
    /** `cells-` and the version of the core's state format, which tells
     * this report from a JavaScript core's (`data_format_version` there). */
    data_format_version: string;
    coreKind: "cells";
    /** The core release that wrote `state` (`Core.release_id`). */
    release: string;
    /** What the core's `save_state` wrote. */
    state: string;
    activityId?: string;
    docId?: string;
    attemptNumber?: number;
    /** Whether a submission prompted the report. */
    onSubmission: boolean;
    /** The variant the document was loaded as, which a reload with this
     * state loads as again, whatever variant is requested: `state` keeps
     * only the seed of what the variant does not decide. */
    variantIndex?: number;
};

/**
 * What the worker reports, as the JavaScript core reports to the viewer's
 * `reportScoreAndStateCallback`: the state, and the credit that goes with
 * it. Credit changes only when a student submits (#3009), so a report after
 * other ticks carries the credit of the last submission. (In the cells
 * core, an answer whose award reads no input has its credit before any
 * submission.)
 */
export type CellsScoreAndState = {
    state: CellsStateReport;
    /** The document's `creditAchieved`, from 0 to 1. */
    score: number;
    /** Each answer's `creditAchieved`, in document order. */
    answerCredits: number[];
};

/**
 * The key a document's local state is kept under (`allowLocalState`): the
 * JavaScript core's key, `activityId|docId|attemptNumber|cid`, with the
 * core kind in front instead of the `cid`, so neither core finds the
 * other's. Without the `cid`, a state follows a safe edit of the source
 * (ADR 0017).
 */
export function localStateKey(attempt: CellsAttempt): string {
    return `cells|${attempt.activityId}|${attempt.docId}|${attempt.attemptNumber}`;
}

/** Who the reports are about (`initialize`'s attempt). */
export type CellsAttempt = {
    activityId?: string;
    docId?: string;
    attemptNumber?: number;
};

/** Wrap a state `save_state` wrote in a report. */
export function stateReport(
    state: string,
    attempt: CellsAttempt,
    onSubmission: boolean,
    variantIndex?: number,
): CellsStateReport {
    let version: unknown;
    try {
        version = JSON.parse(state).v;
    } catch {
        version = undefined;
    }
    return {
        data_format_version: `cells-${version ?? "unknown"}`,
        coreKind: "cells",
        release: Core.release_id(),
        state,
        activityId: attempt.activityId,
        docId: attempt.docId,
        attemptNumber: attempt.attemptNumber,
        onSubmission,
        ...(variantIndex !== undefined ? { variantIndex } : {}),
    };
}

/** Why a saved state was not restored. */
export type StateRefusal =
    /** Another core wrote it (the JavaScript core's has no `coreKind`). */
    | "otherCore"
    /** An earlier minor release of the cells core wrote it (ADR 0148). */
    | "earlierRelease"
    /** A later release of the cells core wrote it, or one that names no
     * version. */
    | "otherRelease"
    /** It is not a state report at all. */
    | "malformed"
    /** Its core could not restore it: the document changed since in a way
     * the state cannot follow (ADR 0017). */
    | "unrestorable";

/**
 * The state to restore from a host's `initialState`, or why it is refused.
 * A refused state is never applied: the document loads fresh, and the
 * worker's `stateRestore()` says why, for the viewer to tell the reader.
 */
export function readInitialState(
    initialState: unknown,
): { state: string; variantIndex?: number } | { refused: StateRefusal } {
    const mismatch = snapshotMismatch(initialState, {
        coreKind: "cells",
        release: Core.release_id(),
    });
    switch (mismatch) {
        case null: {
            const { state, variantIndex } = initialState as CellsStateReport;
            return Number.isInteger(variantIndex)
                ? { state, variantIndex }
                : { state };
        }
        case "notAState":
            return { refused: "malformed" };
        case "otherCore":
            return { refused: "otherCore" };
        default:
            return {
                refused: isEarlierRelease(
                    (initialState as CellsStateReport).release,
                    Core.release_id(),
                )
                    ? "earlierRelease"
                    : "otherRelease",
            };
    }
}
