import React from "react";
import "./_input-credit.css";

/**
 * Whether the answer an input sits in was just submitted: it has been
 * submitted and still holds what it was submitted with (ADR 0097). Only
 * then does an input show its credit, so nothing is colored before a
 * submission or after the student edits it.
 */
export const AnswerJustSubmittedContext = React.createContext(false);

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
