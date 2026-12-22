import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { BasicComponent } from "../types";
import { Element } from "../element";
import { useAppDispatch, useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { coreActions } from "../../state/redux-slices/core";
import { extendAncestorChain, suffixedId } from "../utils";
import {
    CheckWorkButton,
    useSubmitWithPending,
    validationState,
    defaultSubmitLabel,
} from "./_check-work";
import "./pretzel.css";
import { useChromeLangDir, useContentT, useT } from "../../i18n";
import { AnswerResponseButton } from "./_answer-responses";

/** How many problems a grid holds, as the current viewer's. */
const PROBLEMS_PER_GRID = 12;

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
        /** False when the host hides correctness. */
        showCorrectness?: boolean;
    };
};

/**
 * Pretzel: its problems in grids of twelve, each the answer of another
 * problem over the box a student numbers it in (or marks `x`, a
 * distractor) and its statement; then a Check Work button. The current
 * viewer's pretzel, with its markup and CSS.
 */
export const Pretzel: BasicComponent<PretzelData> = ({
    node,
    htmlId,
    ancestors,
    annotation,
}) => {
    const t = useT();
    // The label is the reader's language and the answer the document's:
    // the label re-declares itself where the two directions disagree, or
    // the colon lands on the wrong end (#2930).
    const chromeLangDir = useChromeLangDir();
    const tContent = useContentT();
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
        showCorrectness = true,
    } = node.data.props;
    const inner = extendAncestorChain(ancestors, id, annotation);
    const element = (elementId: number | null) =>
        elementId === null ? null : (
            <Element id={elementId} ancestors={inner} />
        );

    const submit = React.useCallback(() => {
        const action: Action = {
            component: "pretzel",
            componentIdx: id,
            actionName: "submitAnswer",
            args: {},
        };
        return dispatch(coreActions.dispatchAction(action));
    }, [dispatch, id]);
    const { pending, submitWithPending } = useSubmitWithPending(submit);
    const columns =
        Number.isFinite(maxNumColumns) && maxNumColumns >= 1
            ? Math.min(Math.round(maxNumColumns), 4)
            : 2;

    const checkWork =
        onServer || delegateCheckWork ? null : (
            <CheckWorkButton
                id={suffixedId(htmlId, "_button")}
                state={validationState({
                    justSubmitted: numSubmissions > 0 && justSubmitted,
                    numAttemptsLeft,
                    creditAchieved,
                })}
                creditAchieved={creditAchieved}
                showCorrectness={showCorrectness}
                label={defaultSubmitLabel(tContent, showCorrectness)}
                showText={true}
                disabled={disabled}
                numAttemptsLeft={numAttemptsLeft}
                pending={pending}
                onSubmit={submitWithPending}
            />
        );

    // Twelve problems a grid, as the current viewer lays them out: each
    // grid's areas place its problems (`pretzel<n>`) for its columns.
    const grids: React.ReactNode[] = [];
    const numGroups = Math.ceil(places.length / PROBLEMS_PER_GRID);
    for (let grp = 0; grp < numGroups; grp++) {
        const problems = places
            .slice(grp * PROBLEMS_PER_GRID, (grp + 1) * PROBLEMS_PER_GRID)
            .map((place, k) => {
                const prob = grp * PROBLEMS_PER_GRID + k;
                return (
                    <div
                        className={`pretzel${k + 1} pretzelProblem`}
                        key={prob}
                        data-test="pretzel-problem-row"
                        data-row-index={prob}
                    >
                        <div
                            className="pretzelAnswer"
                            data-test="pretzel-row-answer"
                        >
                            <span {...chromeLangDir}>
                                <b>
                                    {t("pretzel-answer", undefined, "Answer")}
                                </b>
                                :
                            </span>{" "}
                            {element(place.answer)}
                        </div>
                        <div
                            className="pretzelInputStatement"
                            data-test="pretzel-row-input-statement"
                        >
                            <div data-test="pretzel-row-input">
                                <span>{element(place.response)}</span>
                            </div>
                            <div data-test="pretzel-row-statement">
                                {element(place.statement)}
                            </div>
                        </div>
                    </div>
                );
            });
        let gridClasses = `pretzelWrapper pretzelWrapper${columns}`;
        if (grp === 0) gridClasses += " pretzelWrapperTop";
        if (grp === numGroups - 1) gridClasses += " pretzelWrapperBottom";
        grids.push(
            <div className={gridClasses} key={grp}>
                {problems}
            </div>,
        );
    }

    return (
        <span
            id={htmlId}
            style={{ marginBottom: "4px" }}
            data-test="pretzel-root"
        >
            {grids}
            {checkWork}
            {onServer ? null : (
                <AnswerResponseButton htmlId={htmlId} componentIdx={id} />
            )}
        </span>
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
    const t = useT();
    const onServer = useAppSelector(renderingOnServerSelector);
    const dispatch = useAppDispatch();
    const id = node.data.id;
    const { value, disabled } = node.data.props;
    // As the current viewer's text input, which a pretzel's box is there.
    const field = onServer ? (
        <span className="text-input text-input-unvalidated">{value}</span>
    ) : (
        <input
            id={suffixedId(htmlId, "_input")}
            className="text-input text-input-unvalidated"
            value={value}
            disabled={disabled}
            aria-label={t(
                "pretzel-response-label",
                undefined,
                "Enter number in sequence for this answer or X if it is a distractor",
            )}
            style={{
                margin: "0px 4px 4px",
                color: "var(--canvasText)",
                background: "var(--canvas)",
                width: "15px",
                height: "20px",
            }}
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
    return (
        <span id={htmlId} style={{ display: "inline" }}>
            <span
                style={{
                    display: "inline-flex",
                    alignItems: "flex-start",
                    verticalAlign: "baseline",
                }}
            >
                {field}
            </span>
        </span>
    );
};
