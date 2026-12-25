/**
 * The cells core's own diagnostic codes (`cells-…`, beside the registry's
 * `doenet-` ones) and the catalog.
 *
 * A `cells-` code with no entry (`CELLS_DIAGNOSTIC_CODES` lists those that
 * have one) reaches the reader in English only: an entry can't say what the core's English says until
 * the core sends the values its message names (most `cells-` diagnostics
 * send no args, and some fill in a whole English sentence). Until then each
 * code is listed in `AWAITING_ARGS`, so a code the core starts emitting
 * can't slip in unnoticed: this test reads the codes from cells-core's
 * source and fails on one that is on no list, on a listed code the source
 * no longer has, and on a listed code the catalog now answers (it then
 * comes off the list).
 */
import { describe, expect, it } from "vitest";

import {
    DIAGNOSTIC_CODES,
    formatEnglishDiagnostic,
    isDiagnosticCode,
    missingDiagnosticArgs,
} from "../src/diagnostics";
import { cellsCoreSource, cellsCodesRaised } from "../scripts/catalogUtils";

/** Codes the core emits whose message the catalog can't yet say, for want
 * of the args the message names. */
const AWAITING_ARGS = [
    "cells-action-never-acts",
    "cells-action-refused",
    "cells-action-unsupported",
    "cells-answer-in-math",
    "cells-bad-math",
    "cells-banned",
    "cells-chart-no-type",
    "cells-dropped-coordinate",
    "cells-field-outputs",
    "cells-internal",
    "cells-invalid-json",
    "cells-invalid-wire-format",
    "cells-is-response-outside-award",
    "cells-iterates-cannot",
    "cells-legend-label-unpaired",
    "cells-misplaced-cascade-message",
    "cells-missing-operand",
    "cells-number-of-blank",
    "cells-other-release",
    "cells-padded-coordinate",
    "cells-quotes-compared",
    "cells-request-lands-nowhere",
    "cells-request-reaches-its-source-twice",
    "cells-side-by-side-not-a-block",
    "cells-target-no-place",
    "cells-too-large",
    "cells-unchecked",
    "cells-unknown-feedback-code",
    "cells-unsupported",
];

/** Codes the core emits that never reach a catalog: the bridge reports a
 * parse error with no code of its own uncoded (`PARSE_ERROR_UNCODED`). */
const NOT_SHOWN = ["cells-parse-error"];

describe("the cells core's diagnostic codes", () => {
    const inSource = cellsCodesRaised();
    const listed = new Set([...AWAITING_ARGS, ...NOT_SHOWN]);

    it("are read from the source", () => {
        expect(inSource.size).toBeGreaterThan(0);
    });

    it("are each listed: a new one gets an entry or goes on a list", () => {
        const unlisted = [...inSource].filter(
            (code) => !listed.has(code) && !isDiagnosticCode(code),
        );
        expect(unlisted).toEqual([]);
    });

    it("are each still emitted: one the source no longer has comes off its list", () => {
        const gone = [...listed].filter((code) => !inSource.has(code));
        expect(gone).toEqual([]);
    });

    it("awaiting args have no entry yet: one the catalog answers comes off the list", () => {
        const answered = AWAITING_ARGS.filter((code) => isDiagnosticCode(code));
        expect(answered).toEqual([]);
    });

    it("are listed once", () => {
        expect(listed.size).toBe(AWAITING_ARGS.length + NOT_SHOWN.length);
    });

    it("with no value to fill in say in English what their entry says", () => {
        // A string literal's escaped quotes, as the text has them.
        const source = cellsCoreSource().replaceAll('\\"', '"');
        const differ = Object.keys(DIAGNOSTIC_CODES)
            .filter((code) => code.startsWith("cells-"))
            .filter(isDiagnosticCode)
            .filter((code) => missingDiagnosticArgs(code).length === 0)
            .filter((code) => !source.includes(formatEnglishDiagnostic(code)));
        expect(differ).toEqual([]);
    });
});
