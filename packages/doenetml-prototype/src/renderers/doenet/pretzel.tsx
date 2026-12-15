import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { Element } from "../element";
import { useAppDispatch, useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { coreActions } from "../../state/redux-slices/core";
import { extendAncestorChain } from "../utils";
import "./pretzel.css";

/** What a pretzel shows at one place: element ids, or null for a problem
 * written without one. */
type PretzelPlace = {
    /** The statement of the problem shown here. */
    statement: number | null;
    /** The given answer of the problem whose answer sits beside it. */
    answer: number | null;
    /** The box of the problem shown here. */
    response: number | null;
};

type PretzelData = {
    props: {
        places: PretzelPlace[];
        mode: string;
        /** At most this many problems a row, from 1 to 4. */
        maxNumColumns: number;
        /** The credit the last submission earned, from 0 to 1. */
        creditAchieved: number;
        numSubmissions: number;
        /** Whether what it was last submitted with is still what it holds. */
        justSubmitted: boolean;
        numAttemptsLeft: number | null;
        disabled: boolean;
        /** Under a container's section-wide check work (ADR 0097): that
         * container's button submits it, so it shows none. */
        delegateCheckWork: boolean;
    };
};

/**
 * Pretzel: its problems in a grid, each a box of the answer of another
 * problem over the box a student numbers it in (or marks `x`, a
 * distractor) and its statement, as the current viewer's pretzel; then a
 * Check Work button and the credit the last submission earned.
 */
export const Pretzel: BasicComponent<PretzelData> = ({
    node,
    htmlId,
    ancestors,
    annotation,
}) => {
    const onServer = useAppSelector(renderingOnServerSelector);
    const dispatch = useAppDispatch();
    const id = node.data.id;
    const {
        places,
        maxNumColumns,
        creditAchieved,
        numSubmissions,
        justSubmitted,
        numAttemptsLeft,
        disabled,
        delegateCheckWork,
    } = node.data.props;
    const inner = extendAncestorChain(ancestors, id, annotation);
    const element = (elementId: number | null) =>
        elementId === null ? null : (
            <Element id={elementId} ancestors={inner} />
        );

    const submit = () => {
        const action: Action = {
            component: "pretzel",
            componentIdx: id,
            actionName: "submitAnswer",
            args: {},
        };
        dispatch(coreActions.dispatchAction(action));
    };
    const credit = Number.isFinite(creditAchieved) ? creditAchieved : 0;
    const showCredit = numSubmissions > 0 && justSubmitted;
    const columns =
        Number.isFinite(maxNumColumns) && maxNumColumns >= 1
            ? Math.min(Math.round(maxNumColumns), 4)
            : 2;

    return (
        <div className="pretzel" id={htmlId}>
            <div
                className="pretzel-grid"
                style={{ "--pretzel-columns": columns } as React.CSSProperties}
            >
                {places.map((place, i) => (
                    <div className="pretzel-problem" key={i}>
                        <div className="pretzel-answer">
                            <b>Answer</b>: {element(place.answer)}
                        </div>
                        <div className="pretzel-input-statement">
                            <span className="pretzel-input">
                                {element(place.response)}
                            </span>
                            <div className="pretzel-statement">
                                {element(place.statement)}
                            </div>
                        </div>
                    </div>
                ))}
            </div>
            {onServer || delegateCheckWork ? null : (
                <div className="pretzel-check-work">
                    <button
                        type="button"
                        className="answer-submit"
                        onClick={submit}
                        disabled={
                            disabled ||
                            // None left; infinitely many arrive as null.
                            (typeof numAttemptsLeft === "number" &&
                                numAttemptsLeft <= 0)
                        }
                    >
                        Check Work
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
                    {typeof numAttemptsLeft === "number" &&
                    Number.isFinite(numAttemptsLeft) ? (
                        <span className="attempts-left">
                            {" "}
                            {numAttemptsLeft} attempt
                            {numAttemptsLeft === 1 ? "" : "s"} left
                        </span>
                    ) : null}
                </div>
            )}
        </div>
    );
};

type PretzelResponseData = {
    props: {
        value: string;
        /** A circuit's first box, which holds 1. */
        disabled: boolean;
    };
};

/**
 * A pretzel problem's box: the number of the problem in the student's
 * order, or `x` for a distractor. Every keystroke is sent.
 */
export const PretzelResponse: BasicComponent<PretzelResponseData> = ({
    node,
    htmlId,
}) => {
    const onServer = useAppSelector(renderingOnServerSelector);
    const dispatch = useAppDispatch();
    const id = node.data.id;
    const { value, disabled } = node.data.props;
    if (onServer) {
        return (
            <span className="pretzel-response" id={htmlId}>
                {value}
            </span>
        );
    }
    return (
        <input
            type="text"
            className="pretzel-response"
            id={htmlId}
            value={value}
            disabled={disabled}
            aria-label="Enter number in sequence for this answer or X if it is a distractor"
            onChange={(e) => {
                const action: Action = {
                    component: "_pretzelResponse",
                    componentIdx: id,
                    actionName: "updateImmediateValue",
                    args: { text: e.target.value },
                };
                dispatch(coreActions.dispatchAction(action));
            }}
        />
    );
};
