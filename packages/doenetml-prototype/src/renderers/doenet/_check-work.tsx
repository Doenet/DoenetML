import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { useAppDispatch, useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { coreActions } from "../../state/redux-slices/core";

/** What the cells bridge sends of a container's section-wide check work
 * (ADR 0097), when it has any. */
export type CheckWorkProps = {
    createSubmitAllButton?: boolean;
    justSubmitted?: boolean;
    creditAchieved?: number;
    numSubmissions?: number;
    numAttemptsLeft?: number | null;
    submitLabel?: string;
};

/**
 * A container's button submitting every answer it holds (section-wide
 * check work, ADR 0097), and the credit they earned once they were just
 * submitted. Nothing for a container with no button of its own: one
 * without check work, or one under a container that has the button.
 */
export function SubmitAllButton({
    node,
}: {
    node: { name: string; data: { id: number; props: CheckWorkProps } };
}) {
    const onServer = useAppSelector(renderingOnServerSelector);
    const dispatch = useAppDispatch();
    const {
        createSubmitAllButton,
        justSubmitted,
        creditAchieved,
        numSubmissions,
        numAttemptsLeft,
        submitLabel,
    } = node.data.props;
    if (!createSubmitAllButton || onServer) {
        return null;
    }
    const submit = () => {
        const action: Action = {
            component: node.name,
            componentIdx: node.data.id,
            actionName: "submitAllAnswers",
            args: {},
        };
        dispatch(coreActions.dispatchAction(action));
    };
    const credit = Number.isFinite(creditAchieved) ? creditAchieved! : 0;
    // None left; infinitely many arrive as null.
    const noAttempts =
        typeof numAttemptsLeft === "number" && numAttemptsLeft <= 0;
    return (
        <div className="section-check-work">
            <button
                type="button"
                className="answer-submit"
                onClick={submit}
                disabled={noAttempts}
            >
                {submitLabel ?? "Check Work"}
            </button>
            {justSubmitted && (numSubmissions ?? 0) > 0 ? (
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
            {Number.isFinite(numAttemptsLeft) ? (
                <span className="attempts-left">
                    {" "}
                    {numAttemptsLeft} attempt
                    {numAttemptsLeft === 1 ? "" : "s"} left
                </span>
            ) : null}
        </div>
    );
}
