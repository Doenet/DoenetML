/**
 * The editor's diagnostics: the cells worker sends each with a code, the
 * values that fill its message in and the English, and the editor renders it
 * in its `uiLocale` (#2944).
 */
import { describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { stripBidiIsolates } from "@doenet/i18n";
import type { DiagnosticRecord } from "@doenet/utils";
import {
    diagnosticFormatterFor,
    diagnosticLines,
} from "../src/editor/components/diagnostics-format";

/** As the cells worker sends a reference that names nothing. */
const reference: DiagnosticRecord = {
    type: "error",
    code: "doenet-w0104",
    args: { reference: "$nope" },
    message: "unknown reference '$nope'",
    position: {
        start: { line: 1, column: 4, offset: 3 },
        end: { line: 1, column: 9, offset: 8 },
    },
};

/** A cells-core code the catalogs do not know. */
const uncoded: DiagnosticRecord = {
    type: "warning",
    code: "cells-unsupported",
    message: "unsupported tag <wibble>",
};

const ES = {
    es: fs.readFileSync(
        path.resolve(__dirname, "../../i18n/locales/es/diagnostics.ftl"),
        "utf-8",
    ),
};

describe("the editor's diagnostics", () => {
    it("renders a coded diagnostic in Spanish, with where it points", () => {
        const [line] = diagnosticLines(
            [reference],
            diagnosticFormatterFor("es", ES),
        );
        expect(line.where).toBe("1:4");
        expect(stripBidiIsolates(line.message)).toBe(
            "No se encontró ningún referente para la referencia: `$nope`",
        );
    });

    it("renders it in English with the English catalog", () => {
        const [line] = diagnosticLines(
            [reference],
            diagnosticFormatterFor("en"),
        );
        expect(line.message).toContain("No referent found for reference");
        expect(line.message).toContain("$nope");
    });

    it("keeps the worker's English for a code the catalogs do not know", () => {
        const [line] = diagnosticLines(
            [uncoded],
            diagnosticFormatterFor("es", ES),
        );
        expect(line).toEqual({
            type: "warning",
            where: null,
            message: "unsupported tag <wibble>",
        });
    });
});
