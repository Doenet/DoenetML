/**
 * How the editor renders the diagnostics a core sent, apart from React and
 * the store: the worker sends a code, the values that fill its message in
 * and the English. A host that shows its chrome in another language passes
 * a formatter (`@doenet/i18n`'s `createDiagnosticFormatter`) to render the
 * message in it; without one, the worker's English is shown.
 *
 * Only types come from `@doenet/i18n` here. The prototype carries no copy
 * of it (it is external to the build, `vite.config.ts`), so a page that
 * also has `@doenet/doenetml` holds one, as its instance check requires
 * (`npm run check:i18n-instances`).
 */
import type { DiagnosticFormatter } from "@doenet/i18n";
import type { DiagnosticRecord } from "@doenet/utils";
import {
    type DiagnosticPolicy,
    withDiagnosticPolicy,
} from "../../diagnostic-fallback";

/** One diagnostic as the list shows it. */
export type DiagnosticLine = {
    type: DiagnosticRecord["type"];
    /** `line:column` of where it points, or null for the whole document. */
    where: string | null;
    message: string;
};

/**
 * The diagnostics the core sent, each in `format`'s language where
 * `policy` allows it (the editor passes `DIAGNOSTIC_POLICY`), or as the
 * worker wrote it in English when there is no `format`.
 */
export function diagnosticLines(
    diagnostics: readonly DiagnosticRecord[],
    format?: DiagnosticFormatter,
    policy?: DiagnosticPolicy,
): DiagnosticLine[] {
    // The host's words only where the diagnostics policy allows them
    // (`src/diagnostic-fallback.ts`); else the core's own message.
    const shown =
        format && policy ? withDiagnosticPolicy(format, policy) : format;
    return diagnostics.map((d) => ({
        type: d.type,
        where: d.position
            ? `${d.position.start.line}:${d.position.start.column}`
            : null,
        message: shown ? shown(d) : d.message,
    }));
}
