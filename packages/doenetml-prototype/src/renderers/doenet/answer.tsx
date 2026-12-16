import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppDispatch, useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { coreActions } from "../../state/redux-slices/core";
import { AnswerJustSubmittedContext } from "./_input-credit";
import { suffixedId } from "../utils";

type AnswerData = {
    props: {
        /** The credit the last submission earned, from 0 to 1. */
        creditAchieved: number;
        numSubmissions: number;
        /** Whether what it was last submitted with is still what it
         * holds (ADR 0097). */
        justSubmitted?: boolean;
        numAttemptsLeft?: number | null;
        disabled?: boolean;
        /** Under a container's section-wide check work (ADR 0097): that
         * container's button submits it, so it shows none. */
        delegateCheckWork?: boolean;
    };
};

/**
 * Answer renders its inputs, a Submit button, and the credit the last
 * submission earned.
 */
export const Answer: BasicComponentWithPassthroughChildren<AnswerData> = ({
    node,
    children,
    htmlId,
}) => {
    const onServer = useAppSelector(renderingOnServerSelector);
    const id = node.data.id;
    const {
        creditAchieved,
        numSubmissions,
        justSubmitted,
        numAttemptsLeft,
        disabled,
        delegateCheckWork,
    } = node.data.props;
    const credit = Number.isNaN(creditAchieved) ? 0 : creditAchieved;

    const dispatch = useAppDispatch();

    const submitAnswer = React.useCallback(() => {
        const action: Action = {
            component: "answer",
            componentIdx: id,
            actionName: "submitAnswer",
            args: {},
        };
        dispatch(coreActions.dispatchAction(action));
    }, [dispatch, id]);

    // Its inputs show their credit while what it was submitted with is
    // what they hold (ADR 0077, ADR 0097).
    const showCredit = numSubmissions > 0 && justSubmitted !== false;
    const inputs = (
        <AnswerJustSubmittedContext.Provider value={!onServer && showCredit}>
            {children}
        </AnswerJustSubmittedContext.Provider>
    );

    if (onServer || delegateCheckWork) {
        return (
            <span className="answer-input" id={htmlId}>
                {inputs}
            </span>
        );
    }

    return (
        <span className="answer-input" id={htmlId}>
            {inputs}
            <button
                type="button"
                id={suffixedId(htmlId, "_button")}
                className="answer-submit"
                onClick={submitAnswer}
                disabled={
                    disabled ||
                    // None left; infinitely many arrive as null.
                    (typeof numAttemptsLeft === "number" &&
                        numAttemptsLeft <= 0)
                }
            >
                Submit
            </button>
            {showCredit ? (
                <span
                    className={
                        credit >= 1
                            ? "answer-correct"
                            : credit > 0
                              ? "answer-partial"
                              : "answer-incorrect"
                    }
                >
                    {" "}
                    {Math.round(credit * 100)}%
                </span>
            ) : null}
        </span>
    );
};
