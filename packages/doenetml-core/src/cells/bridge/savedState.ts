/**
 * Which core, and which release of it, wrote a saved state: what a host
 * reads to decide where a resumed attempt runs (#2940).
 *
 * Saved state is never migrated across DoenetML releases, nor between cores
 * (ADR 0017 §6 in `packages/cells-core`): an attempt stays on the core and
 * release it started with. The cells worker refuses a state written by
 * another core or by another release of the cells core. A JavaScript-core
 * state names no release, so `DoenetViewer` refuses it only when its format
 * (`data_format_version`) is not its own; it cannot tell another release's
 * state in the same format, which is why the host has to keep each attempt
 * on its release. The cells core starts only new attempts.
 *
 * Only the cells core reads it (its document and its state report), so it
 * lives with the core API rather than in `@doenet/utils`.
 */

/** The cores that write saved state. */
export type SavedStateCore = "javascript" | "cells";

/** Who wrote a saved state. */
export type SavedStateOrigin = {
    coreKind: SavedStateCore;
    /**
     * The release of the core that wrote it: the cells core's release id.
     * `null` for the JavaScript core, whose state names its format
     * (`dataFormatVersion`) but no release.
     */
    release: string | null;
    /** The state's `data_format_version`: the JavaScript core's format
     * (`data_format_version` of `@doenet/utils`), or `cells-<v>`. */
    dataFormatVersion: string | null;
};

function isRecord(x: unknown): x is Record<string, unknown> {
    return typeof x === "object" && x !== null && !Array.isArray(x);
}

/**
 * Who wrote `state`, a payload a host stored from `reportScoreAndState`
 * (its `state`), or `null` when it is no saved state of either core.
 *
 * A cells-core state names itself (`coreKind: "cells"`, its `release` and
 * its `state`); a JavaScript-core state has no `coreKind` and carries its
 * `data_format_version` and `coreState`.
 */
export function savedStateOrigin(state: unknown): SavedStateOrigin | null {
    if (!isRecord(state)) return null;
    const format =
        typeof state.data_format_version === "string"
            ? state.data_format_version
            : null;
    if (state.coreKind === "cells") {
        if (typeof state.release !== "string") return null;
        if (typeof state.state !== "string") return null;
        return {
            coreKind: "cells",
            release: state.release,
            dataFormatVersion: format,
        };
    }
    if (state.coreKind !== undefined) return null;
    if (format === null || typeof state.coreState !== "string") return null;
    return { coreKind: "javascript", release: null, dataFormatVersion: format };
}

/** The core that wrote `state`, or `null` (see `savedStateOrigin`). */
export function coreKindOfSavedState(state: unknown): SavedStateCore | null {
    return savedStateOrigin(state)?.coreKind ?? null;
}

/** Why a saved state cannot be restored where it was offered. */
export type SavedStateMismatch =
    /** It is no saved state of either core. */
    | "notAState"
    /** Another core wrote it. */
    | "otherCore"
    /** Another release of the core wrote it. */
    | "otherRelease"
    /** It is in a format this release does not read. */
    | "otherFormat";

/**
 * Why `state` cannot be restored by the core `expected` describes, or
 * `null` when nothing stands in the way. A field `expected` leaves out is
 * not compared. Such a state is refused, never migrated.
 */
export function savedStateMismatch(
    state: unknown,
    expected: {
        coreKind: SavedStateCore;
        release?: string;
        dataFormatVersion?: string;
    },
): SavedStateMismatch | null {
    const origin = savedStateOrigin(state);
    if (origin === null) return "notAState";
    if (origin.coreKind !== expected.coreKind) return "otherCore";
    if (expected.release !== undefined && origin.release !== expected.release) {
        return "otherRelease";
    }
    if (
        expected.dataFormatVersion !== undefined &&
        origin.dataFormatVersion !== expected.dataFormatVersion
    ) {
        return "otherFormat";
    }
    return null;
}
