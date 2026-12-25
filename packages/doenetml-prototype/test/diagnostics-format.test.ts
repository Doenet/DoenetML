/**
 * The editor's diagnostics: the cells worker sends each with a code, the
 * values that fill its message in and the English, and the editor renders it
 * in a host's language through the formatter the host passes where the
 * diagnostics policy allows (`src/diagnostic-fallback.ts`), or in the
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
import { DIAGNOSTIC_POLICY } from "../src/i18n";

/** The editor's lines, through the policy the editor uses. */
const lines = (
    diagnostics: DiagnosticRecord[],
    format: ReturnType<typeof formatterFor>,
    policy = DIAGNOSTIC_POLICY,
) => diagnosticLines(diagnostics, format, policy);

/** The formatter a host makes for `locale` over its catalogs. */
function formatterFor(locale: string, resources: Record<string, string> = {}) {
    return createDiagnosticFormatter(
        createChromeTranslator(locale, resources),
        locale,
    );
}

/** As the cells worker sends a reference that names nothing: with no
 * other spelling to suggest (733fbe08b). */
const reference: DiagnosticRecord = {
    type: "error",
    code: "doenet-w0104",
    args: { reference: "$nope", hasSuggestion: "false" },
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
        const [line] = lines([reference], formatterFor("es", ES));
        expect(line.where).toBe("1:4");
        expect(stripBidiIsolates(line.message)).toBe(
            "No se encontró ningún referente para la referencia: `$nope`",
        );
    });

    it("shows the worker's own English to an English reader, though the English entry formats cleanly", () => {
        // The catalog's English is the JavaScript core's wording.
        expect(formatterFor("en")(reference)).toContain(
            "No referent found for reference",
        );
        const [line] = lines([reference], formatterFor("en"));
        expect(line.message).toBe("unknown reference '$nope'");
    });

    it("shows the worker's English where the locale only falls back to the English entry", () => {
        const [line] = lines([reference], formatterFor("es", {}));
        expect(line.message).toBe("unknown reference '$nope'");
    });

    it("shows the worker's English for a code whose entry isn't true of the cells core", () => {
        const [line] = lines([reference], formatterFor("es", ES), {
            ...DIAGNOSTIC_POLICY,
            messageOnly: new Set(["doenet-w0104"]),
        });
        expect(line.message).toBe("unknown reference '$nope'");
    });

    it("shows the worker's English for a code on CORE_MESSAGE_ONLY_CODES", () => {
        // doenet-w0203 is on @doenet/i18n's list (#4800). A Spanish entry
        // for it, filled, is used only once the code is off the list.
        const w0203: DiagnosticRecord = {
            type: "warning",
            code: "doenet-w0203",
            args: { source: "b" },
            message: "the worker's English",
        };
        const format = formatterFor("es", {
            es: "boolean-number-mix = mezcla { $source }",
        });
        expect(lines([w0203], format)[0].message).toBe("the worker's English");
        const [off] = lines([w0203], format, {
            ...DIAGNOSTIC_POLICY,
            messageOnly: new Set(),
            // The fake entry reads only `source`; the English one more.
            missing: () => [],
        });
        expect(stripBidiIsolates(off.message)).toBe("mezcla b");
    });

    it("keeps the worker's English for a code the catalogs do not know", () => {
        const [line] = lines([uncoded], formatterFor("es", ES));
        expect(line).toEqual({
            type: "warning",
            where: null,
            message: "unsupported tag <wibble>",
        });
    });

    it("shows the worker's English where the worker didn't send a value its message names", () => {
        const [line] = lines(
            [{ ...reference, args: {} }],
            formatterFor("es", ES),
        );
        expect(line.message).toBe("unknown reference '$nope'");
    });

    it("shows the worker's English where the worker didn't send a selector its entry reads", () => {
        // Without `hasSuggestion`, the entry's selector falls to its
        // default branch, which may say what the core didn't find.
        const [line] = lines(
            [{ ...reference, args: { reference: "$nope" } }],
            formatterFor("es", ES),
        );
        expect(line.message).toBe("unknown reference '$nope'");
        // With it, the Spanish entry.
        const [sent] = lines([reference], formatterFor("es", ES));
        expect(sent.message).not.toBe("unknown reference '$nope'");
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
