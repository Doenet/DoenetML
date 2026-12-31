/**
 * Which core, and which release of it, wrote a saved state: what a host
 * reads to decide where a resumed attempt runs (#2940).
 *
 * Saved state is never migrated between cores, nor across minor releases of
 * the cells core (ADR 0148 in `packages/cells-core`, superseding ADR 0017
 * §6): an attempt stays on the core and minor release it started with, and
 * an equal or later patch of that release restores it. The cells worker
 * refuses a state written by another core, by another minor release of the
 * cells core, or by a later patch (no rollback). A JavaScript-core
 * state names no release, and one 0.7 reported to its host names no format
 * either. The cells core starts only new attempts.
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
     * (`data_format_version` of `@doenet/utils`), or `cells-<v>`; `null`
     * when the state names none, as those 0.7 reported to a host don't. */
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
 * its `state`); a JavaScript-core state has no `coreKind` and carries a
 * `coreState`. Its `data_format_version` is not asked for: 0.7 wrote it only
 * into the state it kept in the browser, not into the one it reported.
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
    if (typeof state.coreState !== "string") return null;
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
    /** Another minor release of the core, or a later patch, wrote it (ADR
     * 0148: no rollback). */
    | "otherRelease"
    /** It is in a format this release does not read. */
    | "otherFormat";

/** A release id's version: major, minor, patch and prerelease part (empty
 * for none), the build after `+` left out; `null` with no version. */
function releaseVersion(
    release: string,
): [number, number, number, string] | null {
    const m = /^(\d+)\.(\d+)(?:\.(\d+))?(?:-([^+]*))?(?:\+.*)?$/.exec(release);
    return m
        ? [Number(m[1]), Number(m[2]), Number(m[3] ?? 0), m[4] ?? ""]
        : null;
}

/**
 * The major and minor version of a release id (`0.1.0+rev`: `[0, 1]`), or
 * `null` when it starts with no version.
 */
export function releaseMinor(release: string): [number, number] | null {
    const v = releaseVersion(release);
    return v ? [v[0], v[1]] : null;
}

/** Semver's precedence of two prerelease parts, as -1, 0 or 1: none ranks
 * above any, and identifiers compare numerically where both are numbers. */
function prereleaseOrder(a: string, b: string): number {
    if (a === b) return 0;
    if (a === "") return 1;
    if (b === "") return -1;
    const x = a.split(".");
    const y = b.split(".");
    for (let i = 0; i < Math.max(x.length, y.length); i++) {
        if (i >= x.length) return -1;
        if (i >= y.length) return 1;
        const p = x[i];
        const q = y[i];
        const pn = /^\d+$/.test(p);
        const qn = /^\d+$/.test(q);
        const o =
            pn && qn
                ? Math.sign(Number(p) - Number(q))
                : pn
                  ? -1
                  : qn
                    ? 1
                    : p < q
                      ? -1
                      : p > q
                        ? 1
                        : 0;
        if (o !== 0) return o;
    }
    return 0;
}

/**
 * Whether a core of release `core` restores state release `saved` wrote:
 * the same major and minor version, and no later patch than its own, a
 * build apart or none (ADR 0148, step 4). Rollback is not supported: a
 * later patch's state is refused as another release's. An id with no
 * version restores only under the same id. As the cells core's
 * `restores_release`.
 */
export function restoresRelease(saved: string, core: string): boolean {
    const a = releaseVersion(saved);
    const b = releaseVersion(core);
    if (!a || !b) return saved === core;
    if (a[0] !== b[0] || a[1] !== b[1]) return false;
    return a[2] < b[2] || (a[2] === b[2] && prereleaseOrder(a[3], b[3]) <= 0);
}

/** Whether release `saved` is an earlier version than release `core`, a
 * build apart or none; false when either names no version. */
export function isEarlierRelease(saved: string, core: string): boolean {
    const a = releaseVersion(saved);
    const b = releaseVersion(core);
    if (!a || !b) return false;
    for (const i of [0, 1, 2] as const) {
        if (a[i] !== b[i]) return a[i] < b[i];
    }
    return prereleaseOrder(a[3], b[3]) < 0;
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
