import React from "react";
// The icons `DoenetViewer`'s check-work button draws, so the two look the
// same (FontAwesome's own CSS keeps them inline beside the text).
import { FontAwesomeIcon } from "@fortawesome/react-fontawesome";
import type { IconProp } from "@fortawesome/fontawesome-svg-core";
import {
    faCheck,
    faCloud,
    faLevelDownAlt,
    faSpinner,
    faTimes,
} from "@fortawesome/free-solid-svg-icons";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { suffixedId } from "../utils";
import { useContentT, type Translator } from "../../i18n";
// `DoenetViewer`'s own stylesheet for the button, so the two can't drift.
import { DrawnDisabledContext } from "../../viewer/waiting-for-saved-work";
import "@doenet/doenetml-editor/styles/renderers/utils/checkWork.css";
import { useCoreAction } from "./_core-action";
import { useHeldFocus } from "./_held-focus";

/** What the cells bridge sends of a container's section-wide check work
 * (ADR 0097), when it has any. */
export type CheckWorkProps = {
    createSubmitAllButton?: boolean;
    justSubmitted?: boolean;
    creditAchieved?: number;
    numSubmissions?: number;
    numAttemptsLeft?: number | null;
    /** Whether a press would be refused: it is disabled, or around it, or
     * the document is read-only. */
    disabled?: boolean;
    submitLabel?: string;
    submitLabelNoCorrectness?: string;
    /** False when the host hides correctness; the bridge then sends no
     * credit. */
    showCorrectness?: boolean;
};

/** What an answer whose credit falls with each incorrect submission
 * (`creditByAttempt`) tells its check-work button, for "Max credit
 * available" (CORE-REQUESTS row 252). */
export type CreditByAttempt = {
    creditIsReducedByAttempt?: boolean;
    /** Its incorrect submissions, the last one included. */
    numIncorrectSubmissions?: number;
    /** The factor its credit was given with. */
    creditFactorUsed?: number;
    /** The factor its next submission would be given credit with. */
    nextCreditFactor?: number;
};

/** The most credit left, in percent, as `DoenetViewer`'s `checkWork.tsx`
 * says it: all of it before an incorrect submission, then the factor its
 * credit was given with once it has some, else the next one; null when its
 * credit does not fall by attempt. */
export function maxCreditPercent(
    credit: CreditByAttempt | undefined,
    creditAchieved?: number,
): number | null {
    if (!credit?.creditIsReducedByAttempt) {
        return null;
    }
    if (!credit.numIncorrectSubmissions) {
        return 100;
    }
    const factor =
        creditOf(creditAchieved) > 0
            ? credit.creditFactorUsed
            : credit.nextCreditFactor;
    return typeof factor === "number" && Number.isFinite(factor)
        ? Math.round(100 * factor)
        : null;
}

/** Whether a check-work button reports a submission, and how it did. */
export type ValidationState =
    "unvalidated" | "correct" | "incorrect" | "partialcorrect";

/**
 * The state a check-work button shows, as `DoenetViewer`'s
 * `calculateValidationState`: its submission's credit while what was
 * submitted is still what its inputs hold, or once no attempts are left;
 * else nothing to report.
 */
export function validationState({
    justSubmitted,
    numAttemptsLeft,
    creditAchieved,
}: {
    justSubmitted?: boolean;
    numAttemptsLeft?: number | null;
    creditAchieved?: number;
}): ValidationState {
    if (!justSubmitted && !noAttemptsLeft(numAttemptsLeft)) {
        return "unvalidated";
    }
    const credit = creditOf(creditAchieved);
    return credit >= 1
        ? "correct"
        : credit <= 0
          ? "incorrect"
          : "partialcorrect";
}

/** None left; infinitely many arrive as null. */
export function noAttemptsLeft(numAttemptsLeft?: number | null) {
    return typeof numAttemptsLeft === "number" && numAttemptsLeft < 1;
}

function creditOf(creditAchieved?: number) {
    return typeof creditAchieved === "number" && Number.isFinite(creditAchieved)
        ? creditAchieved
        : 0;
}

/** How long a submission may take before its button shows it pending, so
 * a quick answer does not flicker (`DoenetViewer`'s delay). */
export const PENDING_DELAY_MS = 500;

/**
 * Calls `submit` once at a time, and reports it pending once it has taken
 * longer than [`PENDING_DELAY_MS`] to be answered.
 */
export function useSubmitWithPending(submit: () => unknown) {
    const [pending, setPending] = React.useState(false);
    const inFlight = React.useRef(false);
    const mounted = React.useRef(true);
    React.useEffect(
        () => () => {
            mounted.current = false;
        },
        [],
    );
    const submitWithPending = React.useCallback(() => {
        if (inFlight.current) {
            return;
        }
        inFlight.current = true;
        const timer = setTimeout(() => {
            if (mounted.current && inFlight.current) setPending(true);
        }, PENDING_DELAY_MS);
        const done = () => {
            clearTimeout(timer);
            inFlight.current = false;
            if (mounted.current) setPending(false);
        };
        Promise.resolve(submit()).then(done, done);
    }, [submit]);
    // Enter in an input: sent even while another is in flight, as what was
    // entered may be new since; the worker submits nothing where it isn't.
    const submitEntry = React.useCallback(() => {
        if (inFlight.current) {
            void submit();
        } else {
            submitWithPending();
        }
    }, [submit, submitWithPending]);
    return { pending, submitWithPending, submitEntry };
}

/**
 * A check-work button, as `DoenetViewer`'s `createCheckWorkComponent`:
 * before a submission, an arrow and its label; then the submission's
 * verdict (Correct, Incorrect, or its percent), or "Response Saved" when
 * correctness is hidden; a spinner while a slow submission is checked.
 * `showText` adds the words to the icon; without it the button is the
 * compact one beside an input. What a screen reader hears of a verdict
 * is announced as it changes. The attempts left follow it. Showing a
 * verdict, a press does nothing: what is entered was submitted already, and
 * a container's would use an attempt (answer.resubmit, #3973).
 */
export function CheckWorkButton({
    id,
    state,
    creditAchieved,
    showCorrectness = true,
    label,
    showText,
    disabled,
    numAttemptsLeft,
    creditByAttempt,
    pending,
    coreChecksChanged = false,
    onSubmit,
}: {
    /** The button's HTML id. */
    id?: string;
    state: ValidationState;
    creditAchieved?: number;
    showCorrectness?: boolean;
    /** Its label before a submission. */
    label: string;
    showText: boolean;
    disabled?: boolean;
    numAttemptsLeft?: number | null;
    /** Said after the button when its credit falls by attempt. */
    creditByAttempt?: CreditByAttempt;
    pending: boolean;
    /** Whether the worker submits nothing where nothing changed: then a press
     * is sent whatever verdict shows, which may be of an entry before. */
    coreChecksChanged?: boolean;
    onSubmit: () => void;
}) {
    // The document's language, not the reader's: the button's resting label
    // is the document's word (`submitLabel`), and what it says afterwards
    // answers to the same language, as in `DoenetViewer` (`useContentT`).
    const t = useContentT();
    const drawnDisabled = React.useContext(DrawnDisabledContext);
    const buttonDisabled =
        Boolean(disabled) || drawnDisabled || noAttemptsLeft(numAttemptsLeft);
    const { held, nativelyDisabled, onFocus, onBlur } =
        useHeldFocus(buttonDisabled);

    let kind: string;
    let icon: React.ReactNode;
    let text: string;
    // Read by a screen reader as it appears, unlike the resting label,
    // which is only part of the button's name.
    let liveLabel: string | undefined;
    let otherLabel: string | undefined;
    if (pending) {
        kind = "pending";
        icon = <FontAwesomeIcon icon={faSpinner as IconProp} spin={true} />;
        text = showCorrectness
            ? t("answer-checking", undefined, "Checking...")
            : t("answer-submitting", undefined, "Submitting...");
        liveLabel = showCorrectness
            ? t("answer-checking-status", undefined, "Checking answer")
            : t("answer-submitting-status", undefined, "Submitting answer");
    } else if (state === "unvalidated") {
        kind = "unvalidated";
        icon = (
            <FontAwesomeIcon
                icon={faLevelDownAlt as IconProp}
                transform={{ rotate: 90 }}
                title={label}
            />
        );
        text = label;
        otherLabel = label;
    } else if (!showCorrectness) {
        kind = "response-saved";
        text = liveLabel = t(
            "answer-response-saved",
            undefined,
            "Response Saved",
        );
        icon = <FontAwesomeIcon icon={faCloud as IconProp} title={text} />;
    } else if (state === "correct") {
        kind = "correct";
        text = liveLabel = t("answer-correct", undefined, "Correct");
        icon = <FontAwesomeIcon icon={faCheck as IconProp} title={text} />;
    } else if (state === "incorrect") {
        kind = "incorrect";
        text = liveLabel = t("answer-incorrect", undefined, "Incorrect");
        icon = <FontAwesomeIcon icon={faTimes as IconProp} title={text} />;
    } else {
        kind = "partialcorrect";
        const percent = Math.round(creditOf(creditAchieved) * 100);
        icon = null;
        // "Credit" where the credit is reduced by attempt, as
        // `DoenetViewer`'s: the percent is not of the response's
        // correctness then.
        text = liveLabel = creditByAttempt?.creditIsReducedByAttempt
            ? t("answer-percent-credit", { percent }, `${percent}% Credit`)
            : t("answer-percent-correct", { percent }, `${percent}% Correct`);
        if (!showText) {
            text = t("answer-percent-short", { percent }, `${percent} %`);
        }
    }

    const attempts = noAttemptsLeft(numAttemptsLeft)
        ? t("attempts-remaining", { count: 0 }, "no attempts remaining")
        : typeof numAttemptsLeft === "number" &&
            Number.isFinite(numAttemptsLeft)
          ? t(
                "attempts-remaining",
                { count: numAttemptsLeft },
                `${numAttemptsLeft} attempt${numAttemptsLeft === 1 ? "" : "s"} remaining`,
            )
          : null;

    // As `DoenetViewer`'s: the most credit left, then the attempts left,
    // joined in one parenthesis. The first falls with an incorrect
    // submission alone, so where correctness is hidden it would tell it
    // (answer.color-correctness: only that a response was submitted), and
    // isn't said; `DoenetViewer`'s says it.
    const maxPercent = showCorrectness
        ? maxCreditPercent(creditByAttempt, creditAchieved)
        : null;
    const messages = [
        maxPercent === null
            ? null
            : t(
                  "max-credit-available",
                  { percent: maxPercent },
                  `Max credit available: ${maxPercent}%`,
              ),
        attempts,
    ].filter((m): m is string => m !== null);

    return (
        <>
            <button
                className={`check-work check-work-${kind}`}
                id={id}
                tabIndex={nativelyDisabled ? -1 : 0}
                disabled={nativelyDisabled}
                aria-disabled={pending || held ? true : undefined}
                onFocus={onFocus}
                onBlur={onBlur}
                onClick={
                    !held && (coreChecksChanged || state === "unvalidated")
                        ? onSubmit
                        : undefined
                }
            >
                <span aria-hidden={true}>
                    {icon}
                    {showText || !icon ? (
                        <>
                            {icon ? "\u00a0 " : null}
                            {text}
                        </>
                    ) : null}
                </span>
                <span className="visually-hidden">
                    <span aria-live="polite" aria-atomic={true}>
                        {liveLabel}
                    </span>
                    <span>{otherLabel}</span>
                </span>
            </button>
            {messages.length > 0 ? (
                <span data-test="attempts-remaining">
                    ({messages.join("; ")})
                </span>
            ) : null}
        </>
    );
}

/**
 * A check-work button's label when the core sent none: the document's word
 * (`answer-submit-label*` in the `content` catalogs). Pass the document's
 * translator (`useContentT`).
 */
export function defaultSubmitLabel(
    t: Translator,
    showCorrectness: boolean,
): string {
    return showCorrectness
        ? t("answer-submit-label", undefined, "Check Work")
        : t("answer-submit-label-no-correctness", undefined, "Submit Response");
}

/**
 * A container's button submitting every answer it holds (section-wide
 * check work, ADR 0097), and the credit they earned once they were just
 * submitted. Nothing for a container with no button of its own: one
 * without check work, or one under a container that has the button.
 */
export function SubmitAllButton({
    node,
    htmlId,
    unwrapped = false,
}: {
    node: { name: string; data: { id: number; props: CheckWorkProps } };
    htmlId?: string;
    /** Draw the button alone, without the block around it: a list and a
     * list item end with it on their own last line, as `DoenetViewer`'s
     * `list.tsx` draws it. */
    unwrapped?: boolean;
}) {
    const onServer = useAppSelector(renderingOnServerSelector);
    const send = useCoreAction(node.name, node.data.id);
    const tContent = useContentT();
    const {
        createSubmitAllButton,
        justSubmitted,
        creditAchieved,
        numAttemptsLeft,
        disabled,
        submitLabel,
        submitLabelNoCorrectness,
        showCorrectness = true,
    } = node.data.props;
    const submit = React.useCallback(() => send("submitAllAnswers"), [send]);
    const { pending, submitWithPending } = useSubmitWithPending(submit);
    if (!createSubmitAllButton || onServer) {
        return null;
    }
    const button = (
        <CheckWorkButton
            id={suffixedId(htmlId, "_button")}
            // As `DoenetViewer`'s `calculateValidationState`: a container's
            // answers all just submitted validate its button, though it was
            // never pressed (`documentWideCheckWork` turned on after they were
            // submitted, CORE-REQUESTS row 53).
            state={validationState({
                justSubmitted,
                numAttemptsLeft,
                creditAchieved,
            })}
            creditAchieved={creditAchieved}
            showCorrectness={showCorrectness}
            label={
                (showCorrectness ? submitLabel : submitLabelNoCorrectness) ??
                defaultSubmitLabel(tContent, showCorrectness)
            }
            showText={true}
            disabled={disabled}
            numAttemptsLeft={numAttemptsLeft}
            pending={pending}
            onSubmit={submitWithPending}
        />
    );
    return unwrapped ? (
        button
    ) : (
        // As `DoenetViewer`'s `section.tsx`: a plain div, with no class.
        <div>{button}</div>
    );
}
