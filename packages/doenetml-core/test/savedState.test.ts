import { describe, expect, it } from "vitest";
import {
    coreKindOfSavedState,
    savedStateMismatch,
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
        expect(coreKindOfSavedState(JS)).toBe("javascript");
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
        expect(savedStateMismatch(CELLS, cells)).toBeNull();
        expect(savedStateMismatch(JS, js)).toBeNull();
        expect(savedStateMismatch(JS, cells)).toBe("otherCore");
        expect(savedStateMismatch(CELLS, js)).toBe("otherCore");
        expect(
            savedStateMismatch({ ...CELLS, release: "0.1.0+def" }, cells),
        ).toBe("otherRelease");
        expect(
            savedStateMismatch({ ...JS, data_format_version: "0.7.0" }, js),
        ).toBe("otherFormat");
        expect(savedStateMismatch("junk", cells)).toBe("notAState");
        // A field the caller leaves out is not compared.
        expect(
            savedStateMismatch(
                { ...CELLS, release: "other" },
                { coreKind: "cells" },
            ),
        ).toBeNull();
    });
});
