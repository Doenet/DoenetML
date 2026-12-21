import React from "react";
import { FaRegComment } from "react-icons/fa";
import { BasicComponentWithPassthroughChildren } from "../types";
import "./feedback.css";

type FeedbackData = {
    props: {
        /** Its heading, in the document's language ("Feedback"). */
        heading?: string;
        /** From the JavaScript core: its text, shown before its content,
         * and whether it is hidden. */
        feedbackText?: string | null;
        hidden?: boolean;
    };
};

/**
 * Feedback: a box shown while its condition holds (the core sends none
 * otherwise), as `DoenetViewer` draws it: a title bar with an icon and
 * the heading, above a bordered body with its content.
 */
export const Feedback: BasicComponentWithPassthroughChildren<FeedbackData> = ({
    node,
    children,
    htmlId,
}) => {
    const { heading = "Feedback", feedbackText, hidden } = node.data.props;
    if (hidden) {
        return null;
    }
    return (
        <div className="feedback" id={htmlId}>
            {/* Focusable, as `DoenetViewer`'s, so a keyboard reaches it. */}
            <span className="feedback-heading" tabIndex={0}>
                <FaRegComment aria-hidden="true" /> {heading}
            </span>
            <aside className="feedback-body">
                {feedbackText}
                {children}
            </aside>
        </div>
    );
};
