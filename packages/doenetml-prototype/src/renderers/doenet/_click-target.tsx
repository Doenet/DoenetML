import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import "./_click-target.css";

/**
 * Controls a click target can sit in, or bring in with its content (a
 * `<ref>` link, a button's label, a choice). A click target there is drawn
 * plain, as `DoenetViewer`'s is: HTML allows no interactive element in
 * another, and its clicks would also reach the control.
 */
const CONTROL_SELECTOR =
    'a[href], button, input, select, textarea, label, [role="button"], [role="option"], [contenteditable="true"]';

/**
 * A text, a number or an image a click is waited on (ADR 0092), drawn as
 * `DoenetViewer`'s `ClickTargetButton` draws it: when the core says
 * something waits on a click of it (a button's `triggerWhenObjectsClicked`),
 * its content is wrapped in a `<span role="button">`, so a clickable phrase
 * wraps with the text around it. It is a tab stop; a click, Enter (on key
 * down) and Space (on key up, without scrolling the page) send the core
 * `<type>Clicked`, and a focus `<type>Focused`. Otherwise, or inside a
 * control, its content is drawn as it is.
 *
 * Set `block` for content drawn as a block (an image on its own line), and
 * `ariaDetails` to the id of the content's description: the button's
 * content is presentational, so an `aria-details` on it isn't announced.
 */
export function ClickTarget({
    type,
    id,
    clickTarget,
    block = false,
    ariaDetails,
    children,
}: React.PropsWithChildren<{
    type: "text" | "number" | "image";
    id: number;
    clickTarget: boolean | undefined;
    block?: boolean;
    ariaDetails?: string;
}>) {
    const dispatch = useAppDispatch();
    const ref = React.useRef<HTMLSpanElement>(null);
    // Whether Space went down on this button, so that its release activates it.
    const spacePressed = React.useRef(false);
    const [inControl, setInControl] = React.useState(false);

    const send = React.useCallback(
        (actionName: string) => {
            const action: Action = {
                component: type,
                actionName,
                componentIdx: id,
                args: {},
            };
            dispatch(coreActions.dispatchAction(action));
        },
        [dispatch, type, id],
    );

    // Look again whenever the content changes: a child can draw its control
    // after this mounts.
    React.useLayoutEffect(() => {
        const root = ref.current;
        if (!root) return;
        const check = () =>
            setInControl(
                !!root.parentElement?.closest(CONTROL_SELECTOR) ||
                    root.querySelector(CONTROL_SELECTOR) !== null,
            );
        check();
        const observer = new MutationObserver(check);
        observer.observe(root, { childList: true, subtree: true });
        return () => observer.disconnect();
    }, [clickTarget]);

    if (!clickTarget) {
        return <>{children}</>;
    }
    if (inControl) {
        return <span ref={ref}>{children}</span>;
    }
    const onClick = () => send(`${type}Clicked`);
    return (
        <span
            ref={ref}
            role="button"
            tabIndex={0}
            aria-details={ariaDetails}
            className={
                block
                    ? "doenet-click-target doenet-click-target--block"
                    : "doenet-click-target"
            }
            onClick={onClick}
            onKeyDown={(e) => {
                if (e.altKey || e.ctrlKey || e.metaKey) return;
                if (e.key === "Enter") {
                    e.preventDefault();
                    if (!e.repeat) onClick();
                } else if (e.key === " ") {
                    e.preventDefault();
                    spacePressed.current = true;
                }
            }}
            onKeyUp={(e) => {
                if (e.key === " " && spacePressed.current) {
                    e.preventDefault();
                    spacePressed.current = false;
                    onClick();
                }
            }}
            onBlur={() => {
                spacePressed.current = false;
            }}
            onFocus={() => send(`${type}Focused`)}
        >
            {children}
        </span>
    );
}
