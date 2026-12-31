/**
 * The cells core's own diagnostic codes (`cells-…`, beside the registry's
 * `doenet-` ones) and the catalog.
 *
 * A `cells-` code with no entry reaches every reader in English only, so a
 * new one goes in with its entry (`CELLS_DIAGNOSTIC_CODES`, and the message
 * in `locales/en/diagnostics.ftl`), whose values the core sends as args.
 * This test reads the codes from cells-core's source and fails on one that
 * has none, but for a bug of the core's (`CORE_BUGS`) and what no reader is
 * shown (`NOT_SHOWN`).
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

/** Codes that say the core has a bug, not the document: they get no entry.
 * No other code goes here: one an author can meet has an entry. */
const CORE_BUGS = ["cells-internal", "cells-unchecked"];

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
    "doenet-e0035",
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
    "doenet-i0012",
    "doenet-i0013",
    "doenet-i0014",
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
    "doenet-w0043",
    "doenet-w0045",
    "doenet-w0046",
    "doenet-w0051",
    "doenet-w0052",
    "doenet-w0053",
    "doenet-w0055",
    "doenet-w0056",
    "doenet-w0057",
    "doenet-w0060",
    "doenet-w0061",
    "doenet-w0063",
    "doenet-w0064",
    "doenet-w0070",
    "doenet-w0071",
    "doenet-w0072",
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
    "doenet-w0111",
    "doenet-w0118",
    "doenet-w0119",
];

describe("the cells core's diagnostic codes", () => {
    const inSource = cellsCodesRaised();
    const listed = new Set([...CORE_BUGS, ...NOT_SHOWN]);

    it("are read from the source", () => {
        expect(inSource.size).toBeGreaterThan(0);
    });

    it("each have an entry: a new one goes in with its own", () => {
        const unlisted = [...inSource].filter(
            (code) => !listed.has(code) && !isDiagnosticCode(code),
        );
        expect(unlisted).toEqual([]);
    });

    it("are each still emitted: one the source no longer has comes off its list", () => {
        const gone = [...listed].filter((code) => !inSource.has(code));
        expect(gone).toEqual([]);
    });

    it("on a list have no entry", () => {
        const answered = [...listed].filter((code) => isDiagnosticCode(code));
        expect(answered).toEqual([]);
    });

    it("are listed once", () => {
        expect(listed.size).toBe(CORE_BUGS.length + NOT_SHOWN.length);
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
