/**
 * Which words a coded diagnostic is shown in (the diagnostics policy,
 * 2026-12-24): the locale's own catalog entry, filled with the values the
 * core sent, only where that entry is in the reader's language and true of
 * what the cells core found; otherwise the core's own `message`.
 *
 * - An English reader, or a locale that falls back to the English entry,
 *   gets `message`: the catalog's English is the JavaScript core's
 *   wording, and for many codes the cells core's differs.
 * - A code on `messageOnly` (`CORE_MESSAGE_ONLY_CODES`) gets `message`:
 *   its entry describes a situation the cells core doesn't have.
 * - An entry with a value the core didn't send gets `message`: Fluent
 *   writes a missing variable as `{$name}` ("`{$reference}` names
 *   nothing"), which a reader should never see, and a selector it reads
 *   (`{ $hasSuggestion -> … }`) falls to its default branch, which may say
 *   what the core didn't find (`missingDiagnosticArgs`).
 *
 * Only types from `@doenet/i18n` here (`diagnostics-format.test.ts`): the
 * helpers come from `src/i18n.tsx`, which imports them at run time.
 */
import type { DiagnosticFormatter, FormattableDiagnostic } from "@doenet/i18n";

/** What the policy needs from `@doenet/i18n`, given by `src/i18n.tsx`. */
export type DiagnosticPolicy = {
    /** The code's entry in English, filled with `args`
     * (`formatEnglishDiagnostic`). */
    english: (diagnostic: FormattableDiagnostic) => string;
    /** The text without its bidi isolation marks (`stripBidiIsolates`). */
    strip: (text: string) => string;
    /** Codes whose entry is never true of the cells core's situation. */
    messageOnly: ReadonlySet<string>;
    /** The variables the code's entry reads, in its text, its selectors
     * and its terms, that the diagnostic's args don't give
     * (`missingDiagnosticArgs`). */
    missing: (diagnostic: FormattableDiagnostic) => string[];
};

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

/** `format`, giving the core's `message` wherever the policy says to. */
export function withDiagnosticPolicy(
    format: DiagnosticFormatter,
    policy: DiagnosticPolicy,
): DiagnosticFormatter {
    return (diagnostic) => {
        const message = diagnostic.message ?? "";
        const { code } = diagnostic;
        if (
            code == null ||
            policy.messageOnly.has(code) ||
            policy.missing(diagnostic).length > 0
        ) {
            return message;
        }
        const formatted = format(diagnostic);
        if (typeof formatted !== "string") {
            return message;
        }
        const bare = policy.strip(formatted);
        if (
            hasUnfilledPlaceholder(bare, message) ||
            bare === policy.strip(policy.english(diagnostic))
        ) {
            return message;
        }
        return formatted;
    };
}
