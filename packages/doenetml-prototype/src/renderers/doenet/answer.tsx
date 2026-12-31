import React from "react";
import { AnswerDescriptionContext, useDescription } from "./_description";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { elementsArraySelector } from "../../state/redux-slices/dast";
import {
    AnswerJustSubmittedContext,
    AnswerSubmitContext,
    DelegatedCheckWorkContext,
} from "./_input-credit";
import {
    CheckWorkButton,
    useSubmitWithPending,
    validationState,
    defaultSubmitLabel,
    type CreditByAttempt,
} from "./_check-work";
import { defaultHtmlId, IdPrefixContext, suffixedId } from "../utils";
import { ownLabel } from "./_labeled-input";
import { useContentT } from "../../i18n";
import { AnswerResponseButton } from "./_answer-responses";
import { useCoreAction } from "./_core-action";

type AnswerData = {
    props: CreditByAttempt & {
        /** Its own `<description>` (`useDescription`, #2927). */
        descriptionElementId?: number;
        /** The credit the last submission earned, from 0 to 1; absent
         * when the host hides correctness. */
        creditAchieved?: number;
        numSubmissions: number;
        /** Whether what it was last submitted with is still what it
         * holds (ADR 0097). */
        justSubmitted?: boolean;
        numAttemptsLeft?: number | null;
        disabled?: boolean;
        /** Its button sits elsewhere: with a container's section-wide
         * check work (ADR 0097), which then shows none here, or with its
         * one input. */
        delegateCheckWork?: boolean;
        /** Its button sits with its one input, as the input's. */
        delegateCheckWorkToInput?: boolean;
        submitLabel?: string;
        submitLabelNoCorrectness?: string;
        forceFullCheckWorkButton?: boolean;
        forceSmallCheckWorkButton?: boolean;
        /** False when the document submits each entry itself
         * (`autoSubmit`): no check-work button then. Shown when a core
         * doesn't say. */
        showCheckWork?: boolean;
        /** False when the host hides correctness. */
        showCorrectness?: boolean;
        /** Its own label's text, drawn beside the button it draws itself. */
        label?: string;
        /** Its `<label>`, drawn with its markup. */
        labelElementId?: number;
        /** Written `inline`: it flows with the sentence whatever it holds
         * (not sent by the cells core yet, #2991). */
        inline?: boolean;
    };
};

/** What an answer needs of the one input it sits with: its HTML id, and
 * whether its button is the labelled one by default (a choice input that
 * is not inline, or an expanded text input). Whether the answer stacks is
 * `useHasBlockInput`'s, over all its inputs. */
type InputChild = {
    htmlId: string;
    fullButton: boolean;
    drawsButton: boolean;
    /** Whether the answer made it (from what the answer holds): it has no
     * node of the source. */
    made: boolean;
};

/** The inputs that draw a delegated check-work button in their own row
 * (`LabeledInput`), as `DoenetViewer`'s do. */
const DRAWS_BUTTON = new Set([
    "mathInput",
    "textInput",
    "booleanInput",
    "numberInput",
    "fractionInput",
]);

/** The inputs made of several boxes, where Enter in a box enters what they
 * hold and submits nothing, as in `DoenetViewer`: the rest may still be
 * empty. A choice's own inputs aren't the answer's either. */
const ENTER_ONLY_ENTERS = new Set([
    "matrixInput",
    "fractionInput",
    "choiceInput",
]);

type StoredElement = {
    type?: string;
    name?: string;
    children?: readonly unknown[];
    data?: {
        htmlId?: string;
        props?: Record<string, unknown>;
        /** Its node of the source; none for one the core made. */
        node?: number;
    };
};

/** The first input among an answer's children, by the flat DAST; none
 * unless `wanted`. */
function useInputChild(
    children: readonly unknown[],
    wanted: boolean,
): InputChild | null {
    const prefix = React.useContext(IdPrefixContext);
    const found = useAppSelector(
        (state) => {
            if (!wanted) return null;
            const elements = elementsArraySelector(state) as unknown[];
            for (const child of children) {
                if (typeof child !== "object" || child === null) continue;
                const id = (child as { id?: unknown }).id;
                if (typeof id !== "number") continue;
                const element = elements[id] as StoredElement | undefined;
                if (
                    element?.type !== "element" ||
                    !element.name?.endsWith("Input")
                ) {
                    continue;
                }
                const props = element.data?.props ?? {};
                return {
                    htmlId: element.data?.htmlId ?? defaultHtmlId(id),
                    // A choice input draws it too, inline or not, as
                    // `DoenetViewer`'s.
                    drawsButton:
                        DRAWS_BUTTON.has(element.name) ||
                        element.name === "choiceInput",
                    fullButton:
                        (element.name === "choiceInput" && !props.inline) ||
                        (element.name === "textInput" &&
                            Boolean(props.expanded)),
                    made: element.data?.node === undefined,
                };
            }
            return null;
        },
        (a, b) =>
            a?.htmlId === b?.htmlId &&
            a?.fullButton === b?.fullButton &&
            a?.drawsButton === b?.drawsButton &&
            a?.made === b?.made,
    );
    return React.useMemo(
        () =>
            found && prefix
                ? { ...found, htmlId: prefix + found.htmlId }
                : found,
        [found, prefix],
    );
}

/** The name of the first input at any depth among `children` (in a `<p>`,
 * say), by the flat DAST. */
function firstInputName(
    elements: unknown[],
    children: readonly unknown[],
): string | undefined {
    for (const child of children) {
        if (typeof child !== "object" || child === null) continue;
        const id = (child as { id?: unknown }).id;
        if (typeof id !== "number") continue;
        const element = elements[id] as StoredElement | undefined;
        if (element?.type !== "element") continue;
        if (element.name?.endsWith("Input")) return element.name;
        const inside = firstInputName(elements, element.children ?? []);
        if (inside) return inside;
    }
    return undefined;
}

/** Whether Enter in the answer's one input, wherever in it that is written,
 * submits it; `wanted` says that it has just one. */
function useEnterSubmits(
    children: readonly unknown[],
    wanted: boolean,
): boolean {
    return useAppSelector((state) => {
        if (!wanted) return false;
        const name = firstInputName(
            elementsArraySelector(state) as unknown[],
            children,
        );
        return name !== undefined && !ENTER_ONLY_ENTERS.has(name);
    });
}

/** Whether an answer stacks its inputs and button, as `DoenetViewer`'s
 * (`haveBlockInputChild`): one of its inputs is a choice input that is not
 * inline. An expanded text input leaves the answer inline. */
function useHasBlockInput(children: readonly unknown[]): boolean {
    return useAppSelector((state) => {
        const elements = elementsArraySelector(state) as unknown[];
        return children.some((child) => {
            if (typeof child !== "object" || child === null) return false;
            const id = (child as { id?: unknown }).id;
            if (typeof id !== "number") return false;
            const element = elements[id] as StoredElement | undefined;
            return (
                element?.type === "element" &&
                element.name === "choiceInput" &&
                !element.data?.props?.inline
            );
        });
    });
}

/**
 * Answer renders its inputs and its check-work button, as `DoenetViewer`'s
 * answer: a labelled button on a line of its own, or a compact one beside
 * the one input it delegates its check work to. None when a container's
 * section-wide check work submits it.
 */
export const Answer: BasicComponentWithPassthroughChildren<AnswerData> = ({
    node,
    children,
    htmlId,
}) => {
    const tContent = useContentT();
    const onServer = useAppSelector(renderingOnServerSelector);
    const id = node.data.id;
    const {
        creditAchieved,
        numSubmissions,
        justSubmitted,
        numAttemptsLeft,
        disabled,
        creditIsReducedByAttempt,
        numIncorrectSubmissions,
        creditFactorUsed,
        nextCreditFactor,
        delegateCheckWork,
        delegateCheckWorkToInput,
        submitLabel,
        submitLabelNoCorrectness,
        forceFullCheckWorkButton,
        forceSmallCheckWorkButton,
        showCorrectness = true,
        showCheckWork = true,
    } = node.data.props;

    const send = useCoreAction("answer", id);
    // Pressed again with nothing changed, it submits nothing.
    const submitAnswer = React.useCallback(
        () => send("submitAnswer", { ifChanged: true }),
        [send],
    );
    const { pending, submitWithPending, submitEntry } =
        useSubmitWithPending(submitAnswer);

    const toInput = Boolean(delegateCheckWorkToInput);
    const input = useInputChild(node.children, toInput);
    const enterSubmits = useEnterSubmits(node.children, toInput);
    // Its description, as `DoenetViewer` draws it: in the input the
    // answer made, which takes the answer's description; else here, behind
    // an info button after its button, which names it, and no second time
    // in an input the author wrote in it, which the core gives it too
    // (`AnswerDescriptionContext`).
    const anyInput = useInputChild(node.children, true);
    const madeInputDraws = anyInput?.made === true;
    const ownDescription = madeInputDraws
        ? undefined
        : node.data.props.descriptionElementId;
    const { descriptionId, description } = useDescription(
        madeInputDraws ? {} : node.data.props,
        htmlId,
    );
    const stacked = useHasBlockInput(node.children) && !node.data.props.inline;

    // Its inputs show their credit while what it was submitted with is
    // what they hold (ADR 0077, ADR 0097).
    const submitted = numSubmissions > 0 && justSubmitted !== false;
    const inputs = (
        <AnswerDescriptionContext.Provider value={ownDescription}>
            <AnswerJustSubmittedContext.Provider value={!onServer && submitted}>
                {children}
            </AnswerJustSubmittedContext.Provider>
        </AnswerDescriptionContext.Provider>
    );

    const responses = (
        <AnswerResponseButton htmlId={htmlId} componentIdx={id} />
    );

    // A container's section-wide check work submits it.
    if (onServer || (delegateCheckWork && !toInput)) {
        return (
            <span id={htmlId} style={answerStyle(stacked)}>
                {inputs}
                {onServer ? null : responses}
            </span>
        );
    }

    // A document that submits each entry itself (`autoSubmit`) draws no
    // check-work button, its own or its input's, and Enter in an input
    // submits nothing more, as in `DoenetViewer`.
    if (!showCheckWork) {
        return (
            <span id={htmlId} style={answerStyle(stacked)}>
                {inputs}
                {responses}
                {description}
            </span>
        );
    }

    // Beside a word-sized input, the compact button; on a line of its
    // own (no input to sit with, or one taking a block), the labelled
    // one. Forcing the full button wins over forcing the small one.
    const fullByDefault = !toInput || Boolean(input?.fullButton);
    const showText = fullByDefault
        ? Boolean(forceFullCheckWorkButton) || !forceSmallCheckWorkButton
        : Boolean(forceFullCheckWorkButton);
    const label =
        (showCorrectness ? submitLabel : submitLabelNoCorrectness) ??
        defaultSubmitLabel(tContent, showCorrectness);

    const button = (
        <CheckWorkButton
            id={suffixedId(input ? input.htmlId : htmlId, "_button")}
            state={validationState({
                justSubmitted: submitted,
                numAttemptsLeft,
                creditAchieved,
            })}
            creditAchieved={creditAchieved}
            showCorrectness={showCorrectness}
            label={label}
            showText={showText}
            disabled={disabled}
            numAttemptsLeft={numAttemptsLeft}
            creditByAttempt={{
                creditIsReducedByAttempt,
                numIncorrectSubmissions,
                creditFactorUsed,
                nextCreditFactor,
            }}
            pending={pending}
            coreChecksChanged={true}
            onSubmit={submitWithPending}
        />
    );
    // An input that draws the button in its own row gets it from here.
    const delegated = input?.drawsButton
        ? { htmlId: input.htmlId, button }
        : null;

    return (
        <span id={htmlId} style={answerStyle(stacked)}>
            <AnswerSubmitContext.Provider
                value={enterSubmits && !disabled ? submitEntry : null}
            >
                <DelegatedCheckWorkContext.Provider value={delegated}>
                    {inputs}
                </DelegatedCheckWorkContext.Provider>
            </AnswerSubmitContext.Provider>
            {delegated
                ? null
                : withLabel(
                      descriptionId ? (
                          <span
                              aria-details={descriptionId}
                              data-test="Details Associated"
                          >
                              {button}
                          </span>
                      ) : (
                          button
                      ),
                      node.data.props.label,
                      node.data.props.labelElementId,
                  )}
            {responses}
            {description}
        </span>
    );
};

/** An answer's box, as `DoenetViewer`'s: inline, so its inputs and button
 * flow with the sentence around them, unless it holds a choice input that
 * is not inline, which stacks them. */
function answerStyle(block: boolean): React.CSSProperties {
    return {
        marginBottom: "4px",
        display: block ? "flex" : "inline",
        alignItems: "start",
    };
}

/** The button an answer draws itself, after its own label, as
 * `DoenetViewer`'s: inline in a `<label>`, so the two flow with the
 * paragraph (#1245). */
function withLabel(
    button: React.ReactNode,
    label: string | undefined,
    labelElementId: number | undefined,
) {
    const text = ownLabel({
        label: label ?? "",
        labelHasLatex: Boolean(label?.includes("\\(")),
        labelElementId,
    });
    if (!text) return button;
    return (
        <label style={{ display: "inline" }}>
            <span style={{ marginInlineEnd: "4px" }}>{text}</span>
            {button}
        </label>
    );
}
