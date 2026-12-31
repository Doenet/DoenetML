import React from "react";
import "./_input-credit.css";
import type { Translator } from "../../i18n";
import { asText } from "./_view-values";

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
 * The submit of the answer an input sits in, when the input is the answer's
 * only one, so its check-work button is the input's: Enter in it commits
 * what was typed, then submits it, as in `DoenetViewer`. None outside such
 * an answer, in an answer with several inputs, and in an input of several
 * boxes (a matrix's, a fraction's): there Enter only commits, as the other
 * boxes may still be empty and a submission may use an attempt.
 */
export const AnswerSubmitContext = React.createContext<(() => void) | null>(
    null,
);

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
 * for an input no answer is for, `unvalidated` until its answer was just
 * submitted. An input in an answer learns that from the answer around it
 * (`AnswerJustSubmittedContext`); one outside the answer it names with
 * `forAnswer` from its own `answerJustSubmitted`, which the core sends it
 * (#3879).
 */
export function useInputValidationState(
    creditAchieved: number | undefined,
    answerJustSubmitted?: boolean,
) {
    const around = React.useContext(AnswerJustSubmittedContext);
    const justSubmitted =
        around ??
        (typeof answerJustSubmitted === "boolean"
            ? answerJustSubmitted
            : undefined);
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
    const written = asText(shortDescription)?.trim() || undefined;
    if (suffix === undefined) {
        return written;
    }
    return (written ? written + " " : "") + suffix;
}
