import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import "./_click-target.css";
import "../../../../doenetml/src/Viewer/renderers/utils/clickTarget.css";

type ClickTargetType = "text" | "number" | "image";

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
 * What makes a text, a number or an image a click target (ADR 0092): when
 * the core says something waits on a click of it (a button's
 * `triggerWhenObjectsClicked`), a click, Enter or Space sends the core
 * `<type>Clicked`, and a focus `<type>Focused`. Otherwise nothing.
 *
 * These attributes go on the element itself. A text or a number is wrapped
 * by `<ClickTarget>` instead, as the JS viewer draws it.
 */
export function useClickTarget(
    type: ClickTargetType,
    id: number,
    clickTarget: boolean | undefined,
): React.HTMLAttributes<HTMLElement> {
    const send = useSendClickAction(type, id);
    if (!clickTarget) {
        return {};
    }
    return {
        role: "button",
        tabIndex: 0,
        className: "click-target",
        onClick: () => send(`${type}Clicked`),
        onKeyDown: (e) => {
            if (e.key === "Enter" || e.key === " ") {
                e.preventDefault();
                send(`${type}Clicked`);
            }
        },
        onFocus: () => send(`${type}Focused`),
    };
}

/**
 * A click target drawn as the JS viewer's `ClickTargetButton` draws it: a
 * `span.doenet-click-target[role=button]` around the content, a tab stop,
 * activated by a click, by Enter on key down and by Space on key up
 * (without scrolling the page). The JS viewer's `clickTarget.css` styles it.
 * Without `clickTarget` the content is drawn alone.
 */
export function ClickTarget({
    type,
    id,
    clickTarget,
    block = false,
    children,
}: {
    type: ClickTargetType;
    id: number;
    clickTarget: boolean | undefined;
    block?: boolean;
    children: React.ReactNode;
}) {
    const send = useSendClickAction(type, id);
    const spacePressed = React.useRef(false);
    if (!clickTarget) {
        return <>{children}</>;
    }
    return (
        <span
            role="button"
            tabIndex={0}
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
