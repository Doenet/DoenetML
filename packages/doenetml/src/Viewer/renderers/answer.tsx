import React, { useContext } from "react";
import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { DocContext } from "../DocViewer";
import { AnswerResponseButton } from "./utils/AnswerResponseButton";
import {
    calculateValidationState,
    createCheckWorkComponent,
    wantsFullCheckWorkButton,
} from "./utils/checkWork";
import { useSubmitActionWithDelay } from "./utils/useSubmitActionWithDelay";
import { DynamicMath } from "./utils/DynamicMath";
import { DescriptionPopover } from "./utils/Description";
import { AnswerLabelContext, useRenderedLabel } from "./utils/inputLabel";
import { useContentT } from "../../utils/i18n";

interface AnswerSVs {
    [key: string]: any;
    hidden: boolean;
    inline: boolean;
    label: string;
    labelHasLatex: boolean;
    justSubmitted: boolean;
    forceFullCheckWorkButton: boolean;
    forceSmallCheckWorkButton: boolean;
    haveBlockInputChild: boolean;
    inputChildIndices: any;
    descriptionChildInd: any;
    labelChildInd: number;
}

export default React.memo(function Answer(props: UseDoenetRendererProps) {
    let {
        componentIdx,
        id,
        rootName,
        SVs,
        docId,
        activityId,
        actions,
        children,
        flags,
        callAction,
    } = useDoenetRenderer<AnswerSVs>(props);
    const renderedLabel = useRenderedLabel({ SVs, children });

    // The check-work button follows the document's language, not the
    // reader's — see `useContentT`.
    const tContent = useContentT();

    const { showAnswerResponseButton, answerResponseCounts } =
        useContext(DocContext) || {};

    if (SVs.hidden) {
        return null;
    }

    const validationState = calculateValidationState(SVs);

    const { isPending, submitActionWithPending } = useSubmitActionWithDelay({
        actionKey: "submitAnswer",
        actions,
        callAction,
        validationState,
        justSubmitted: SVs.justSubmitted,
    });

    let label: React.ReactNode = SVs.label;
    if (SVs.labelHasLatex) {
        label = <DynamicMath latex={SVs.label} />;
    }
    if (renderedLabel && SVs.label) {
        label = renderedLabel;
    }
    // The label, when not shown with the check work component, for an input
    // created from sugar, which takes its label from the answer.
    let labelForInput: React.ReactNode =
        SVs.labelChildInd !== -1 ? children[SVs.labelChildInd] : null;

    const inputChildrenToRender = SVs.inputChildIndices.map(
        (ind: number) => children[ind],
    );

    const descriptionChild =
        SVs.descriptionChildInd !== -1 && children[SVs.descriptionChildInd];

    let descriptionId: string | undefined = undefined;
    let description: React.ReactNode | null = null;

    if (descriptionChild) {
        descriptionId = `${id}-description-content`;
        description = (
            <DescriptionPopover>
                <div id={descriptionId}>{descriptionChild}</div>
            </DescriptionPopover>
        );
    }

    let answerResponseButton = null;
    if (showAnswerResponseButton) {
        answerResponseButton = (
            <AnswerResponseButton
                answerId={rootName}
                answerComponentIdx={componentIdx}
                docId={docId}
                activityId={activityId}
                numResponses={answerResponseCounts?.[rootName]}
                flags={flags}
            />
        );
    }

    let checkWorkComponent = createCheckWorkComponent(
        SVs,
        id,
        validationState,
        submitActionWithPending,
        // An `<answer>` renders its own button only when it has no input
        // field to hang one off, so it stands on a line of its own: the full
        // labelled button is the default.
        wantsFullCheckWorkButton(SVs, true),
        isPending,
        tContent,
    );

    if (checkWorkComponent) {
        if (description) {
            // associate description with check work component
            checkWorkComponent = (
                <span
                    aria-details={descriptionId}
                    data-test="Details Associated"
                >
                    {checkWorkComponent}
                </span>
            );
        }

        if (label) {
            labelForInput = null;
            // if label was not moved via sugar to an input child,
            // then add the label to the check work component
            checkWorkComponent = (
                <label
                    // Here the label is the answer's own (it was not moved onto
                    // an input child), so it sits beside the check-work button
                    // rather than an input box. `display: inline` keeps the
                    // label and button flowing with the surrounding paragraph,
                    // and keeps the button from being stranded beside a wrapped
                    // label's first line — the same treatment the inputs apply
                    // for #1245.
                    style={{
                        display: "inline",
                    }}
                >
                    <span style={{ marginInlineEnd: "4px" }}>{label}</span>
                    {checkWorkComponent}
                </label>
            );
        }
    }

    return (
        <span
            id={id}
            style={{
                // `marginBottom` and `alignItems` only take effect in the
                // `flex` (block-input) branch below; an inline box ignores
                // vertical margins and `align-items`.
                marginBottom: "4px",
                // Inline (not inline-flex) in the inline case so the answer's
                // input(s) and check-work button flow with the surrounding
                // paragraph — text before and after the answer wraps together
                // with the label and input (#1245). Block-input answers keep
                // flex for their stacked layout.
                display:
                    SVs.inline || !SVs.haveBlockInputChild ? "inline" : "flex",
                alignItems: "start",
            }}
        >
            <AnswerLabelContext.Provider value={labelForInput}>
                {inputChildrenToRender}
            </AnswerLabelContext.Provider>
            {checkWorkComponent}
            {answerResponseButton}
            {description}
        </span>
    );
});
