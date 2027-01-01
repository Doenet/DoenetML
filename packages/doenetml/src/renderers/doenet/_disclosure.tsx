import React from "react";
import { useChromeLangDir, useT } from "../../i18n";
import { useMathJaxOutOfTabOrder } from "@doenet/doenetml-editor/mathjax-tab-order.js";
import { DrawnDisabledContext } from "../../viewer/waiting-for-saved-work";

/**
 * The control that opens and closes a disclosure (a collapsible section or
 * aside, a hint, a solution), drawn as `DoenetViewer`'s `DisclosureButton`:
 * a native `<button type="button">`, so Enter and Space fire its `click`
 * and it is a tab stop of its own (`tabIndex` 0, for Safari). Its state is
 * `aria-expanded`; `aria-controls` names `contentId` only while the content
 * is drawn. MathJax makes each expression it typesets a tab stop, which
 * inside a button would be a second stop on the same control, so typeset
 * math in it is kept out of the tab order (#2927).
 *
 * While the viewer waits for the saved work it can't be pressed (#5943): it
 * is grayed and `aria-disabled`, and stays a tab stop, so that what it
 * heads can still be read.
 */
export function DisclosureButton({
    open,
    contentId,
    children,
    style,
    ...rest
}: {
    open: boolean;
    contentId: string | undefined;
    children: React.ReactNode;
} & Omit<
    React.ButtonHTMLAttributes<HTMLButtonElement>,
    "type" | "aria-expanded" | "aria-controls"
> &
    Record<`data-${string}`, string>) {
    const ref = React.useRef<HTMLButtonElement>(null);
    useMathJaxOutOfTabOrder(ref);
    const held = React.useContext(DrawnDisabledContext);
    return (
        <button
            ref={ref}
            type="button"
            tabIndex={0}
            aria-expanded={open}
            aria-controls={open ? contentId : undefined}
            {...rest}
            {...(held ? { "aria-disabled": true } : {})}
            style={held ? { ...style, ...HELD_STYLE } : style}
        >
            {children}
        </button>
    );
}

/** As the disabled buttons beside it. */
const HELD_STYLE: React.CSSProperties = {
    backgroundColor: "var(--mainGray)",
    color: "black",
    cursor: "not-allowed",
};

/**
 * The words after a disclosure's heading, "(click to open)" or "(click to
 * close)", as `DoenetViewer`'s `clickToToggleLabel`. They are hidden from
 * the button's name, which its `aria-expanded` already gives, unless
 * `inName` (a heading with no other text).
 */
export function ClickToToggle({
    open,
    inName = false,
}: {
    open: boolean;
    inName?: boolean;
}) {
    const t = useT();
    // The reader's language, re-declared where its direction differs
    // from the document's (#2930), as `DoenetViewer`'s does.
    const chromeLangDir = useChromeLangDir();
    return (
        <span {...chromeLangDir} aria-hidden={inName ? undefined : "true"}>
            {open
                ? t("collapsible-click-to-close", undefined, "(click to close)")
                : t("collapsible-click-to-open", undefined, "(click to open)")}
        </span>
    );
}

/** What a hint or a solution discloses, in `id`: boxed under its button
 * while open, and nothing while closed. */
export function DisclosedContent({
    id,
    open,
    children,
}: {
    id?: string;
    open: boolean;
    children?: React.ReactNode;
}) {
    return (
        <span
            id={id}
            style={
                open
                    ? {
                          display: "block",
                          margin: "0px 4px 12px 4px",
                          padding: "6px",
                          border: "2px solid var(--canvasText)",
                          borderTop: "0px",
                          borderBottomLeftRadius: "5px",
                          borderBottomRightRadius: "5px",
                          backgroundColor: "var(--canvas)",
                      }
                    : { display: "none" }
            }
        >
            {open ? children : null}
        </span>
    );
}
