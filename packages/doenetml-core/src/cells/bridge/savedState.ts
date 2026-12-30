/**
 * Which core, and which release of it, wrote a saved state: what a host
 * reads to decide where a resumed attempt runs (#2940).
 *
 * Saved state is never migrated between cores, nor across minor releases of
 * the cells core (ADR 0148 in `packages/cells-core`, superseding ADR 0017
 * §6): an attempt stays on the core and minor release it started with, and
 * a patch of that release restores it. The cells worker refuses a state
 * written by another core or by another minor release of the cells core. A JavaScript-core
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
export type SnapshotMismatch =
    /** It is no saved state of either core. */
    | "notAState"
    /** Another core wrote it. */
    | "otherCore"
    /** Another minor release of the core wrote it (ADR 0148). */
    | "otherRelease"
    /** It is in a format this release does not read. */
    | "otherFormat";

/**
 * The major and minor version of a release id (`0.1.0+rev`: `[0, 1]`), or
 * `null` when it starts with no version.
 */
export function releaseMinor(release: string): [number, number] | null {
    const m = /^(\d+)\.(\d+)(?:[.+-]|$)/.exec(release);
    return m ? [Number(m[1]), Number(m[2])] : null;
}

/**
 * Whether a core of release `core` restores state release `saved` wrote:
 * the same major and minor version, a patch or a build apart or none (ADR
 * 0148, step 4). An id with no version restores only under the same id.
 * As the cells core's `restores_release`.
 */
export function restoresRelease(saved: string, core: string): boolean {
    const a = releaseMinor(saved);
    const b = releaseMinor(core);
    return a && b ? a[0] === b[0] && a[1] === b[1] : saved === core;
}

/**
 * Why `state` cannot be restored by the core `expected` describes, or
 * `null` when nothing stands in the way. A field `expected` leaves out is
 * not compared; a release is compared by its minor release (ADR 0148).
 * Such a state is refused, never migrated.
 */
export function snapshotMismatch(
    state: unknown,
    expected: {
        coreKind: SavedStateCore;
        release?: string;
        dataFormatVersion?: string;
    },
): SnapshotMismatch | null {
    const origin = savedStateOrigin(state);
    if (origin === null) return "notAState";
    if (origin.coreKind !== expected.coreKind) return "otherCore";
    if (
        expected.release !== undefined &&
        (origin.release === null ||
            !restoresRelease(origin.release, expected.release))
    ) {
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
