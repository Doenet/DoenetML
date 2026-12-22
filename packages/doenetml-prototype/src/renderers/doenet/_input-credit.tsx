import React from "react";
import "./_input-credit.css";
import type { Translator } from "../../i18n";

/**
 * Whether the answer an input sits in was just submitted: it has been
 * submitted and still holds what it was submitted with (ADR 0097). Only
 * then does an input show its credit, so nothing is colored before a
 * submission or after the student edits it.
 */
export const AnswerJustSubmittedContext = React.createContext<
    boolean | undefined
>(undefined);

/**
 * The submit of the answer an input sits in, when that answer shows its
 * own check-work button: Enter in the input commits what was typed, then
 * submits it, as in `DoenetViewer`. None outside such an answer.
 */
export const AnswerSubmitContext = React.createContext<(() => void) | null>(
    null,
);

/**
 * The class an input takes for the credit it shows (ADR 0077): its own,
 * when its answer colors its inputs separately, else its answer's, as the
 * bridge's `creditAchieved` gives it. None when no answer reads it or the
 * answer was not just submitted.
 */
export function useInputCreditClass(creditAchieved: number | undefined) {
    const justSubmitted = React.useContext(AnswerJustSubmittedContext);
    if (!justSubmitted || typeof creditAchieved !== "number") {
        return undefined;
    }
    if (Number.isNaN(creditAchieved)) {
        return undefined;
    }
    return creditAchieved >= 1
        ? "input-credit-correct"
        : creditAchieved > 0
          ? "input-credit-partial"
          : "input-credit-incorrect";
}

/**
 * The check-work button of an answer that delegates its check work to its
 * one input (`delegateCheckWorkToInput`), with that input's HTML id: the
 * input draws it in its own row, beside the control, as `DoenetViewer`'s
 * inputs do.
 */
export const DelegatedCheckWorkContext = React.createContext<{
    htmlId: string;
    button: React.ReactNode;
} | null>(null);

/** The check-work button an input with this id is to draw, if any. */
export function useDelegatedCheckWork(htmlId: string | undefined) {
    const delegated = React.useContext(DelegatedCheckWorkContext);
    return delegated && htmlId && delegated.htmlId === htmlId
        ? delegated.button
        : null;
}

/**
 * The validation state an input shows, as `DoenetViewer`'s
 * `calculateValidationState` names it, for its `…-correct` /
 * `…-incorrect` / `…-partialcorrect` / `…-unvalidated` classes: none
 * outside an answer, `unvalidated` until its answer was just submitted
 * (`undefined` context: no answer is around it).
 */
export function useInputValidationState(creditAchieved: number | undefined) {
    const justSubmitted = React.useContext(AnswerJustSubmittedContext);
    if (justSubmitted === undefined) {
        return undefined;
    }
    if (
        !justSubmitted ||
        typeof creditAchieved !== "number" ||
        Number.isNaN(creditAchieved)
    ) {
        return "unvalidated";
    }
    return creditAchieved >= 1
        ? "correct"
        : creditAchieved > 0
          ? "partialcorrect"
          : "incorrect";
}

/** What an input's credit adds to its short description once its answer is
 * checked, as `DoenetViewer`'s `addValidationStateToShortDescription`:
 * "(Correct)", "(Incorrect)" or "(Partially correct)", by its credit
 * class (`useInputCreditClass`). */
const CREDIT_SUFFIX: Record<string, (t: Translator) => string> = {
    "input-credit-correct": (t) =>
        t("validation-correct", undefined, "(Correct)"),
    "input-credit-incorrect": (t) =>
        t("validation-incorrect", undefined, "(Incorrect)"),
    "input-credit-partial": (t) =>
        t("validation-partially-correct", undefined, "(Partially correct)"),
};

export function creditSuffix(
    creditClass: string | undefined,
    t: Translator,
): string | undefined {
    return creditClass ? CREDIT_SUFFIX[creditClass]?.(t) : undefined;
}

/**
 * A short description with the credit an input shows appended, as
 * `DoenetViewer`'s `addValidationStateToShortDescription`: "(Correct)",
 * "(Partially correct)" or "(Incorrect)" once its answer was just
 * submitted, nothing before. With no short description, the suffix alone;
 * with neither, `undefined`.
 */
export function withValidationState(
    shortDescription: string | undefined,
    state: ReturnType<typeof useInputValidationState>,
    t: Translator,
): string | undefined {
    const suffix =
        state === "correct"
            ? t("validation-correct", undefined, "(Correct)")
            : state === "incorrect"
              ? t("validation-incorrect", undefined, "(Incorrect)")
              : state === "partialcorrect"
                ? t(
                      "validation-partially-correct",
                      undefined,
                      "(Partially correct)",
                  )
                : null;
    const written = shortDescription?.trim() || undefined;
    if (suffix === null) {
        return written;
    }
    return (written ? written + " " : "") + suffix;
}
