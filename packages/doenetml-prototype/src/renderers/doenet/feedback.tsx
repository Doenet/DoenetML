import React from "react";
import { FontAwesomeIcon } from "@fortawesome/react-fontawesome";
import type { IconProp } from "@fortawesome/fontawesome-svg-core";
import { faComment } from "@fortawesome/free-regular-svg-icons";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useChromeLangDir, useT } from "../../i18n";
// `DoenetViewer`'s own stylesheet for the box, so the two can't drift.
import "../../../../doenetml/src/Viewer/renderers/feedback.css";

type FeedbackData = {
    props: {
        /** The heading, when the author gave one. */
        feedbackText: string | null;
        hide: boolean;
    };
};

/**
 * Feedback, shown when its condition holds, in `DoenetViewer`'s markup: a
 * focusable "Feedback" heading with a thought bubble, over the boxed note
 * (the `aside`, which carries its id).
 */
export const Feedback: BasicComponentWithPassthroughChildren<FeedbackData> = ({
    node,
    children,
    htmlId,
}) => {
    const { feedbackText, hide } = node.data.props;
    const t = useT();
    // The reader's language, re-declared where its direction differs
    // from the document's (#2930), as `DoenetViewer`'s does.
    const chromeLangDir = useChromeLangDir();
    if (hide) {
        return null;
    }
    return (
        <div className="feedback">
            <span tabIndex={0} {...chromeLangDir}>
                <FontAwesomeIcon icon={faComment as IconProp} />{" "}
                {t("feedback-heading", undefined, "Feedback")}
            </span>
            <aside id={htmlId}>
                {feedbackText}
                {children}
            </aside>
        </div>
    );
};
