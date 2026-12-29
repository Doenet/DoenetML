import React, { useContext } from "react";
import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { addCommasForCompositeRanges } from "./utils/composites";
import {
    calculateValidationState,
    createCheckWorkComponent,
} from "./utils/checkWork";
import { useSubmitActionWithDelay } from "./utils/useSubmitActionWithDelay";
import { useContentT } from "../../utils/i18n";
import { textRendererStyle } from "@doenet/utils";
import { DocContext } from "../DocViewer";

interface ContainerInlineSVs {
    [key: string]: any;
    hidden: boolean;
    _compositeReplacementActiveRange?: any;
    justSubmitted: boolean;
}

export default React.memo(function ContainerInline(
    props: UseDoenetRendererProps,
) {
    let { id, SVs, children, actions, callAction } =
        useDoenetRenderer<ContainerInlineSVs>(props);

    // Its words in the style the core sends, where it sends one (#4227).
    const { darkMode: textDarkMode } = useContext(DocContext) || {};
    const textStyle = SVs.selectedStyle
        ? textRendererStyle(textDarkMode ?? "light", SVs.selectedStyle)
        : undefined;

    // The check-work button follows the document's language, not the
    // reader's — see `useContentT`.
    const tContent = useContentT();

    if (SVs.hidden) {
        return null;
    }

    let checkWorkComponent = null;
    const validationState = calculateValidationState(SVs);
    const { isPending, submitActionWithPending } = useSubmitActionWithDelay({
        actionKey: "submitAllAnswers",
        actions,
        callAction,
        validationState,
        justSubmitted: SVs.justSubmitted,
    });

    if (actions.submitAllAnswers) {
        checkWorkComponent = createCheckWorkComponent(
            SVs,
            id,
            validationState,
            submitActionWithPending,
            true,
            isPending,
            tContent,
        );
    }

    if (SVs._compositeReplacementActiveRange) {
        children = addCommasForCompositeRanges({
            children,
            compositeReplacementActiveRange:
                SVs._compositeReplacementActiveRange,
            startInd: 0,
            endInd: children.length - 1,
        });
    }

    return (
        <span id={id} style={textStyle}>
            {children}
            {checkWorkComponent}
        </span>
    );
});
