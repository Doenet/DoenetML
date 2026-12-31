import React, { useContext, useRef } from "react";
import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { addCommasForCompositeRanges } from "./utils/composites";
import { useRecordVisibilityChanges } from "../../utils/visibility";
import {
    calculateValidationState,
    createCheckWorkComponent,
} from "./utils/checkWork";
import { useSubmitActionWithDelay } from "./utils/useSubmitActionWithDelay";
import { useContentT } from "../../utils/i18n";
import { textRendererStyle } from "@doenet/utils";
import { DocContext } from "../DocViewer";

interface ContainerBlockSVs {
    [key: string]: any;
    hidden: boolean;
    _compositeReplacementActiveRange?: any;
    justSubmitted: boolean;
    renderInlineForListItem: boolean;
}

export default React.memo(function Container(props: UseDoenetRendererProps) {
    let { id, SVs, children, actions, callAction } =
        useDoenetRenderer<ContainerBlockSVs>(props);

    // Its words in the style the core sends, where it sends one (#4227).
    const { darkMode: textDarkMode } = useContext(DocContext) || {};
    const textStyle = SVs.selectedStyle
        ? textRendererStyle(textDarkMode ?? "light", SVs.selectedStyle)
        : undefined;

    // The check-work button follows the document's language, not the
    // reader's — see `useContentT`.
    const tContent = useContentT();

    const ref = useRef(null);

    useRecordVisibilityChanges(ref, callAction, actions);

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

        if (checkWorkComponent) {
            checkWorkComponent = <div>{checkWorkComponent}</div>;
        }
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
        <div
            id={id}
            ref={ref}
            // Suppress only top margin for list-item alignment while preserving
            // any existing bottom/other spacing styles on container blocks.
            style={
                SVs.renderInlineForListItem
                    ? { ...textStyle, marginTop: 0 }
                    : textStyle
            }
        >
            {children}
            {checkWorkComponent}
        </div>
    );
});
