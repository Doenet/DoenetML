import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import "../../../../doenetml/src/Viewer/renderers/utils/clickTarget.css";

type ClickTargetType = "text" | "number" | "image" | "label";

/**
 * Controls a click target can sit in, or bring in with its content (a
 * `<ref>` link, a button's label, a choice). A click target there is drawn
 * plain, as the JS viewer's is: HTML allows no interactive element in
 * another, and its clicks would also reach the control.
 */
const CONTROL_SELECTOR =
    'a[href], button, input, select, textarea, label, [role="button"], [role="option"], [contenteditable="true"]';

/** Send the core `<type><event>` for the component `id`. */
function useSendClickAction(type: ClickTargetType, id: number) {
    const dispatch = useAppDispatch();
    return React.useCallback(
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
}

/**
 * A click target drawn as the JS viewer's `ClickTargetButton` draws it: a
 * `span.doenet-click-target[role=button]` around the content, a tab stop,
 * activated by a click, by Enter on key down and by Space on key up
 * (without scrolling the page). The JS viewer's `clickTarget.css` styles it.
 * Without `clickTarget`, or in a control or around one, the content is drawn
 * alone.
 */
export function ClickTarget({
    type,
    id,
    clickTarget,
    block = false,
    ariaDetails,
    children,
}: {
    type: ClickTargetType;
    id: number;
    clickTarget: boolean | undefined;
    block?: boolean;
    /** The id of its content's description: the button, whose content is
     * presentational to a screen reader, carries it, as `DoenetViewer`'s
     * `ClickTargetButton`'s `ariaDetails`. */
    ariaDetails?: string;
    children: React.ReactNode;
}) {
    const send = useSendClickAction(type, id);
    const spacePressed = React.useRef(false);
    const ref = React.useRef<HTMLSpanElement>(null);
    const [inControl, setInControl] = React.useState(false);
    // Whether it sits in a control or holds one. Looked at again as its
    // content changes: a child can draw its control after this mounts.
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
            onClick={() => send(`${type}Clicked`)}
            onKeyDown={(e) => {
                if (e.altKey || e.ctrlKey || e.metaKey) {
                    return;
                }
                if (e.key === "Enter") {
                    e.preventDefault();
                    if (!e.repeat) {
                        send(`${type}Clicked`);
                    }
                } else if (e.key === " ") {
                    e.preventDefault();
                    spacePressed.current = true;
                }
            }}
            onKeyUp={(e) => {
                if (e.key === " " && spacePressed.current) {
                    e.preventDefault();
                    spacePressed.current = false;
                    send(`${type}Clicked`);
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
