/**
 * The editor's diagnostics: the cells worker sends each with a code, the
 * values that fill its message in and the English, and the editor renders it
 * in a host's language through the formatter the host passes, or in the
 * worker's English (#2944).
 */
import { describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import {
    createChromeTranslator,
    createDiagnosticFormatter,
    stripBidiIsolates,
} from "@doenet/i18n";
import type { DiagnosticRecord } from "@doenet/utils";
import { diagnosticLines } from "../src/editor/components/diagnostics-format";

/** The formatter a host makes for `locale` over its catalogs. */
function formatterFor(locale: string, resources: Record<string, string> = {}) {
    return createDiagnosticFormatter(
        createChromeTranslator(locale, resources),
        locale,
    );
}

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
        const [line] = diagnosticLines([reference], formatterFor("es", ES));
        expect(line.where).toBe("1:4");
        expect(stripBidiIsolates(line.message)).toBe(
            "No se encontró ningún referente para la referencia: `$nope`",
        );
    });

    it("renders it in English with the English catalog", () => {
        const [line] = diagnosticLines([reference], formatterFor("en"));
        expect(line.message).toContain("No referent found for reference");
        expect(line.message).toContain("$nope");
    });

    it("keeps the worker's English for a code the catalogs do not know", () => {
        const [line] = diagnosticLines([uncoded], formatterFor("es", ES));
        expect(line).toEqual({
            type: "warning",
            where: null,
            message: "unsupported tag <wibble>",
        });
    });

    it("shows the worker's English where the worker didn't send a value its message names", () => {
        const [line] = diagnosticLines(
            [{ ...reference, args: {} }],
            formatterFor("es", ES),
        );
        expect(line.message).toBe("unknown reference '$nope'");
    });

    it("shows the worker's English without a formatter", () => {
        expect(diagnosticLines([reference, uncoded])).toEqual([
            {
                type: "error",
                where: "1:4",
                message: "unknown reference '$nope'",
            },
            {
                type: "warning",
                where: null,
                message: "unsupported tag <wibble>",
            },
        ]);
    });

    it("leaves the prototype without a copy of @doenet/i18n: it is external to the build", () => {
        // The UI strings (#2930) import it at run time, from `src/i18n.tsx`
        // only, and from `@doenet/doenetml`'s copy (`@doenet/doenetml/i18n.js`,
        // external with every `@doenet/doenetml` subpath): that package's
        // build bundles its own, so a page holding both viewers holds one
        // (`npm run check:i18n-instances`). Nothing imports `@doenet/i18n`
        // itself at run time.
        const src = path.resolve(__dirname, "../src");
        const files = fs
            .readdirSync(src, { recursive: true })
            .map(String)
            .filter((f) => /\.(ts|tsx)$/.test(f));
        const importing = (from: string) =>
            files.filter((f) =>
                new RegExp(`^import (?!type )[^;]*from "${from}"`, "m").test(
                    fs.readFileSync(path.join(src, f), "utf-8"),
                ),
            );
        expect(importing("@doenet\\/i18n")).toEqual([]);
        expect(importing("@doenet\\/doenetml\\/i18n\\.js")).toEqual([
            "i18n.tsx",
        ]);
        const config = fs.readFileSync(
            path.resolve(__dirname, "../vite.config.ts"),
            "utf-8",
        );
        const subpaths = /const EXTERNAL_WITH_SUBPATHS = \[([^\]]*)\]/.exec(
            config,
        )?.[1];
        expect(subpaths).toContain('"@doenet/doenetml"');
    });
});
