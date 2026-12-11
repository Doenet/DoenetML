/**
 * How the editor renders the diagnostics a core sent, apart from React and
 * the store: the worker sends a code, the values that fill its message in
 * and the English, and the message is rendered here, in the chrome's
 * language (`uiLocale`).
 */
import {
    createChromeTranslator,
    createDiagnosticFormatter,
    type DiagnosticFormatter,
} from "@doenet/i18n";
import type { DiagnosticRecord } from "@doenet/utils";

/** One diagnostic as the list shows it. */
export type DiagnosticLine = {
    type: DiagnosticRecord["type"];
    /** `line:column` of where it points, or null for the whole document. */
    where: string | null;
    message: string;
};

/** The formatter for `uiLocale` over `resources`, the catalogs loaded for
 * it (English is bundled). */
export function diagnosticFormatterFor(
    uiLocale: string,
    resources: Record<string, string> = {},
): DiagnosticFormatter {
    return createDiagnosticFormatter(
        createChromeTranslator(uiLocale, resources),
        uiLocale,
    );
}

/**
 * The diagnostics the core sent, each in `format`'s language: the worker
 * sends a code, the values that fill its message in and the English, and the
 * message is rendered here, in the chrome's language (`uiLocale`).
 */
export function diagnosticLines(
    diagnostics: readonly DiagnosticRecord[],
    format: DiagnosticFormatter,
): DiagnosticLine[] {
    return diagnostics.map((d) => ({
        type: d.type,
        where: d.position
            ? `${d.position.start.line}:${d.position.start.column}`
            : null,
        message: format(d),
    }));
}
