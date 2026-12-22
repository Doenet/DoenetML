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

/** A checked state, as `DoenetViewer`'s `calculateValidationState`. */
type CheckedState = "unvalidated" | "correct" | "incorrect" | "partialcorrect";

/**
 * What a verdict adds to a short description, as `DoenetViewer`'s
 * `addValidationStateToShortDescription`: "(Correct)", "(Incorrect)" or
 * "(Partially correct)"; nothing before one. The one place these words
 * are made, for inputs, check-work buttons and matchings alike.
 */
export function validationSuffix(
    state: CheckedState | undefined,
    t: Translator,
): string | undefined {
    switch (state) {
        case "correct":
            return t("validation-correct", undefined, "(Correct)");
        case "incorrect":
            return t("validation-incorrect", undefined, "(Incorrect)");
        case "partialcorrect":
            return t(
                "validation-partially-correct",
                undefined,
                "(Partially correct)",
            );
        default:
            return undefined;
    }
}

/** The verdict an input's credit class (`useInputCreditClass`) stands for. */
const CREDIT_CLASS_STATE: Record<string, CheckedState> = {
    "input-credit-correct": "correct",
    "input-credit-incorrect": "incorrect",
    "input-credit-partial": "partialcorrect",
};

/** What an input's credit adds to its short description once its answer is
 * checked ({@link validationSuffix}), by its credit class. */
export function creditSuffix(
    creditClass: string | undefined,
    t: Translator,
): string | undefined {
    return validationSuffix(
        creditClass ? CREDIT_CLASS_STATE[creditClass] : undefined,
        t,
    );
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
    state: CheckedState | undefined,
    t: Translator,
): string | undefined {
    const suffix = validationSuffix(state, t);
    const written = shortDescription?.trim() || undefined;
    if (suffix === undefined) {
        return written;
    }
    return (written ? written + " " : "") + suffix;
}
