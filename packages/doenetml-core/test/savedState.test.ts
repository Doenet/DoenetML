import { describe, expect, it } from "vitest";
import {
    coreKindOfSavedState,
    isEarlierRelease,
    restoresRelease,
    snapshotMismatch,
    savedStateOrigin,
} from "../src/cells/bridge/savedState";
import { data_format_version } from "../../utils/src";

/** A JavaScript-core payload, as `reportScoreAndState` carries it. */
const JS = {
    data_format_version,
    cid: "bafk",
    coreInfo: "{}",
    coreState: "{}",
    rendererState: null,
    initializeCounters: {},
    docId: "doc",
    attemptNumber: 1,
    activityId: "act",
    onSubmission: false,
};

/** A payload as 0.7.27 reports it: it names no `data_format_version`, which
 * 0.7 writes only into the state it keeps in the browser. */
const { data_format_version: _, ...JS_07 } = JS;

/** A cells-core report (`stateReport` in the cells worker). */
const CELLS = {
    data_format_version: "cells-3",
    coreKind: "cells",
    release: "0.1.0+abc",
    state: '{"v":3}',
    activityId: "act",
    docId: "doc",
    attemptNumber: 1,
    onSubmission: false,
};

describe("saved state's core and release", () => {
    it("reads who wrote a state", () => {
        expect(savedStateOrigin(JS)).toEqual({
            coreKind: "javascript",
            release: null,
            dataFormatVersion: data_format_version,
        });
        expect(savedStateOrigin(CELLS)).toEqual({
            coreKind: "cells",
            release: "0.1.0+abc",
            dataFormatVersion: "cells-3",
        });
        expect(savedStateOrigin(JS_07)).toEqual({
            coreKind: "javascript",
            release: null,
            dataFormatVersion: null,
        });
        expect(coreKindOfSavedState(JS)).toBe("javascript");
        expect(coreKindOfSavedState(JS_07)).toBe("javascript");
        expect(coreKindOfSavedState(CELLS)).toBe("cells");
    });

    it("reads anything else as no saved state", () => {
        for (const x of [
            null,
            undefined,
            "a string",
            [JS],
            {},
            { data_format_version },
            { coreKind: "cells", state: "{}" },
            { coreKind: "cells", release: "r" },
            { ...JS, coreKind: "elsewhere" },
        ]) {
            expect(savedStateOrigin(x)).toBeNull();
            expect(coreKindOfSavedState(x)).toBeNull();
        }
    });

    it("says why a state cannot be restored, and refuses it", () => {
        const cells = { coreKind: "cells" as const, release: "0.1.0+abc" };
        const js = {
            coreKind: "javascript" as const,
            dataFormatVersion: data_format_version,
        };
        expect(snapshotMismatch(CELLS, cells)).toBeNull();
        expect(snapshotMismatch(JS, js)).toBeNull();
        expect(snapshotMismatch(JS, cells)).toBe("otherCore");
        expect(snapshotMismatch(JS_07, cells)).toBe("otherCore");
        expect(snapshotMismatch(JS_07, js)).toBe("otherFormat");
        expect(snapshotMismatch(CELLS, js)).toBe("otherCore");
        // Another build, or an earlier patch, of its minor release restores
        // it; another minor release doesn't (ADR 0148).
        expect(
            snapshotMismatch({ ...CELLS, release: "0.1.0+def" }, cells),
        ).toBeNull();
        // A later patch's is refused: no rollback.
        expect(
            snapshotMismatch({ ...CELLS, release: "0.1.7+def" }, cells),
        ).toBe("otherRelease");
        expect(
            snapshotMismatch(CELLS, {
                coreKind: "cells",
                release: "0.1.7+def",
            }),
        ).toBeNull();
        expect(restoresRelease("0.8.0+a", "0.8.0-alpha.2+a")).toBe(false);
        expect(restoresRelease("0.8.0-alpha.10", "0.8.0-alpha.2")).toBe(false);
        expect(restoresRelease("0.8.0-alpha.2", "0.8.0-alpha.10")).toBe(true);
        expect(restoresRelease("0.8.0-alpha.2", "0.8.0")).toBe(true);
        expect(restoresRelease("0.8.0-alpha", "0.8.0-alpha.1")).toBe(true);
        expect(
            snapshotMismatch({ ...CELLS, release: "0.2.0+abc" }, cells),
        ).toBe("otherRelease");
        expect(
            snapshotMismatch({ ...CELLS, release: "1.1.0+abc" }, cells),
        ).toBe("otherRelease");
        expect(snapshotMismatch({ ...CELLS, release: "custom" }, cells)).toBe(
            "otherRelease",
        );
        expect(
            snapshotMismatch({ ...JS, data_format_version: "0.7.0" }, js),
        ).toBe("otherFormat");
        expect(snapshotMismatch("junk", cells)).toBe("notAState");
        expect(isEarlierRelease("0.7.9+a", "0.8.0-alpha.1+a")).toBe(true);
        expect(isEarlierRelease("0.8.0-alpha.1", "0.8.0")).toBe(true);
        expect(isEarlierRelease("0.8.0+a", "0.8.0+b")).toBe(false);
        expect(isEarlierRelease("0.10.0", "0.9.0")).toBe(false);
        expect(isEarlierRelease("custom", "0.8.0")).toBe(false);
        // A field the caller leaves out is not compared.
        expect(
            snapshotMismatch(
                { ...CELLS, release: "other" },
                { coreKind: "cells" },
            ),
        ).toBeNull();
    });
});
