import React from "react";
import { BasicComponent } from "../types";
import { useT } from "../../i18n";

type FootnoteData = {
    props: {
        /** Its number among the document's footnotes. */
        footnoteTag: string;
        text: string;
    };
};

/** `DoenetViewer`'s footnote button: no border, the canvas behind it. */
const BUTTON_STYLE: React.CSSProperties = {
    backgroundColor: "var(--canvas)",
    border: "none",
    color: "var(--whiteBlankLink)",
    padding: "0",
};

/** `DoenetViewer`'s footnote text, below its number when shown. */
const TEXT_STYLE: React.CSSProperties = {
    padding: "10px",
    borderRadius: "5px",
    backgroundColor: "var(--revealButtonSurface)",
    color: "var(--canvasText)",
    display: "block",
};

/** `DoenetViewer`'s tooltip over the button. */
const TOOLTIP_STYLE: React.CSSProperties = {
    position: "fixed",
    zIndex: 50,
    backgroundColor: "var(--canvas)",
    color: "var(--canvasText)",
    border: "1px solid var(--canvasText)",
    padding: "0.2em 0.5em",
    whiteSpace: "nowrap",
};

/**
 * Footnote, as `DoenetViewer` draws it: its number, a button that shows
 * and hides its text below it (#3350), announced when it appears
 * (`aria-live`). Over the button, while it is hovered or focused, a
 * tooltip says what a press does, as `DoenetViewer`'s does; the button is
 * described by it then, and says whether the text is shown
 * (`aria-expanded`). A star when the core sends no number.
 */
export const Footnote: BasicComponent<FootnoteData> = ({ node, htmlId }) => {
    const { footnoteTag, text } = node.data.props;
    const t = useT();
    const [open, setOpen] = React.useState(false);
    const [tip, setTip] = React.useState<{ x: number; y: number } | null>(null);
    const tipId = `${React.useId()}-tip`;
    const showTip = (button: HTMLElement) => {
        const box = button.getBoundingClientRect();
        setTip({ x: box.left, y: box.bottom + 4 });
    };
    const hideTip = () => setTip(null);
    return (
        <span id={htmlId}>
            <sup>
                <button
                    type="button"
                    style={BUTTON_STYLE}
                    aria-expanded={open}
                    aria-describedby={tip ? tipId : undefined}
                    onClick={() => setOpen((was) => !was)}
                    onMouseEnter={(e) => showTip(e.currentTarget)}
                    onMouseLeave={hideTip}
                    onFocus={(e) => showTip(e.currentTarget)}
                    onBlur={hideTip}
                    onKeyDown={(e) => {
                        if (e.key === "Escape") hideTip();
                    }}
                >
                    [{footnoteTag || "*"}]
                </button>
            </sup>
            {tip ? (
                <span
                    role="tooltip"
                    id={tipId}
                    style={{ ...TOOLTIP_STYLE, left: tip.x, top: tip.y }}
                >
                    {open
                        ? t("footnote-hide", undefined, "Hide footnote")
                        : t("footnote-show", undefined, "Show footnote")}
                </span>
            ) : null}
            <span aria-live="polite">
                {open ? <span style={TEXT_STYLE}>{text}</span> : null}
            </span>
        </span>
    );
};
