import React from "react";
import { BasicComponent } from "../types";
import "./footnote.css";
import { useT } from "../../i18n";

type FootnoteData = {
    props: {
        /** Its number among the document's footnotes. */
        footnoteTag: string;
        text: string;
    };
};

/**
 * Footnote: its number, a button that shows and hides its text below it
 * (#3350), as `DoenetViewer`'s. The text is announced when it appears
 * (`aria-live`), and the button says what a press does. A star when the
 * core sends no number.
 */
export const Footnote: BasicComponent<FootnoteData> = ({ node, htmlId }) => {
    const { footnoteTag, text } = node.data.props;
    const [open, setOpen] = React.useState(false);
    const t = useT();
    return (
        <span className="footnote" id={htmlId}>
            <sup>
                <button
                    type="button"
                    className="footnote-marker"
                    aria-expanded={open}
                    title={
                        open
                            ? t("footnote-hide", undefined, "Hide footnote")
                            : t("footnote-show", undefined, "Show footnote")
                    }
                    onClick={() => setOpen((was) => !was)}
                >
                    [{footnoteTag || "*"}]
                </button>
            </sup>
            <span aria-live="polite">
                {open ? <span className="footnote-text">{text}</span> : null}
            </span>
        </span>
    );
};
