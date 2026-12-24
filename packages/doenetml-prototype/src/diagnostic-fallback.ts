/**
 * A diagnostic formatted from its code and values falls back to the core's
 * own English (`message`) when a value its message names was not sent:
 * Fluent writes a missing variable as `{$name}`, which a reader should
 * never see ("`{$reference}` names nothing"). Only types from
 * `@doenet/i18n` here (`diagnostics-format.test.ts`).
 */
import type { DiagnosticFormatter } from "@doenet/i18n";

/** A Fluent variable left unfilled, as it is written out. */
const PLACEHOLDER = /\{\s*\$[A-Za-z][\w-]*\s*\}/g;

/** Whether `formatted` has a placeholder `message` doesn't have. */
export function hasUnfilledPlaceholder(
    formatted: string,
    message: string,
): boolean {
    const own = new Set(message.match(PLACEHOLDER) ?? []);
    return (formatted.match(PLACEHOLDER) ?? []).some((p) => !own.has(p));
}

/** `format`, giving the core's `message` where a value was missing. */
export function withMessageFallback(
    format: DiagnosticFormatter,
): DiagnosticFormatter {
    return (diagnostic) => {
        const formatted = format(diagnostic);
        const message = diagnostic.message ?? "";
        return typeof formatted === "string" &&
            hasUnfilledPlaceholder(formatted, message)
            ? message
            : formatted;
    };
}
