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
import fs from "node:fs";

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
    "cells-banned",
    "cells-chart-no-type",
    "cells-internal",
    "cells-too-large",
    "cells-unchecked",
    "cells-unsupported",
];

/** Codes the core emits that never reach a catalog: the bridge reports a
 * parse error with no code of its own uncoded (`PARSE_ERROR_UNCODED`), and
 * source or saved state the core can't take is thrown to the host, as no
 * diagnostic of a document. */
const NOT_SHOWN = [
    "cells-invalid-json",
    "cells-invalid-wire-format",
    "cells-other-release",
    "cells-parse-error",
];

/** The registry's codes the core emits whose message other languages have
 * (Spanish stands for them). A situation given another code loses those
 * translations, and its reader sees English: carry them to the new code's
 * entry in every locale that has them, then change this list. */
const TRANSLATED = [
    "doenet-a0001",
    "doenet-a0002",
    "doenet-a0003",
    "doenet-a0004",
    "doenet-a0005",
    "doenet-a0006",
    "doenet-a0007",
    "doenet-a0008",
    "doenet-a0009",
    "doenet-e0001",
    "doenet-e0002",
    "doenet-e0004",
    "doenet-e0005",
    "doenet-e0032",
    "doenet-e0033",
    "doenet-e0034",
    "doenet-e0036",
    "doenet-e0041",
    "doenet-e0042",
    "doenet-e0043",
    "doenet-e0044",
    "doenet-e0045",
    "doenet-e0051",
    "doenet-e0104",
    "doenet-e0105",
    "doenet-i0001",
    "doenet-i0002",
    "doenet-i0003",
    "doenet-i0017",
    "doenet-i0020",
    "doenet-i0023",
    "doenet-i0024",
    "doenet-i0025",
    "doenet-i0026",
    "doenet-i0027",
    "doenet-i0032",
    "doenet-i0034",
    "doenet-i0048",
    "doenet-w0004",
    "doenet-w0005",
    "doenet-w0007",
    "doenet-w0012",
    "doenet-w0017",
    "doenet-w0018",
    "doenet-w0019",
    "doenet-w0021",
    "doenet-w0022",
    "doenet-w0024",
    "doenet-w0026",
    "doenet-w0028",
    "doenet-w0029",
    "doenet-w0030",
    "doenet-w0031",
    "doenet-w0032",
    "doenet-w0033",
    "doenet-w0039",
    "doenet-w0045",
    "doenet-w0046",
    "doenet-w0049",
    "doenet-w0050",
    "doenet-w0051",
    "doenet-w0052",
    "doenet-w0053",
    "doenet-w0055",
    "doenet-w0056",
    "doenet-w0058",
    "doenet-w0060",
    "doenet-w0061",
    "doenet-w0063",
    "doenet-w0064",
    "doenet-w0070",
    "doenet-w0071",
    "doenet-w0073",
    "doenet-w0075",
    "doenet-w0076",
    "doenet-w0077",
    "doenet-w0078",
    "doenet-w0079",
    "doenet-w0081",
    "doenet-w0082",
    "doenet-w0083",
    "doenet-w0084",
    "doenet-w0086",
    "doenet-w0088",
    "doenet-w0089",
    "doenet-w0093",
    "doenet-w0096",
    "doenet-w0097",
    "doenet-w0098",
    "doenet-w0099",
    "doenet-w0102",
    "doenet-w0104",
    "doenet-w0106",
    "doenet-w0107",
    "doenet-w0108",
    "doenet-w0109",
    "doenet-w0119",
];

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

    it("that other languages have keep their translations", () => {
        const source = cellsCoreSource();
        const spanish = fs.readFileSync(
            new URL("../locales/es/diagnostics.ftl", import.meta.url),
            "utf8",
        );
        const raised = new Set(
            [...source.matchAll(/"(doenet-[a-z]\d{4})"/g)].map((m) => m[1]),
        );
        const translated = [...raised]
            .filter(isDiagnosticCode)
            .filter((code) => spanish.includes(`\n${DIAGNOSTIC_CODES[code]} =`))
            .sort();
        expect(translated).toEqual(TRANSLATED);
    });
});
