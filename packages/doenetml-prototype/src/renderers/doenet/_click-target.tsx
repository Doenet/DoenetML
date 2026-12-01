import React from "react";
import type { Action } from "@doenet/doenetml-worker";
import { useAppDispatch } from "../../state/hooks";
import { coreActions } from "../../state/redux-slices/core";
import "./_click-target.css";

/**
 * What makes a text, a number or an image a click target (ADR 0092): when
 * the core says something waits on a click of it (a button's
 * `triggerWhenObjectsClicked`), a click, Enter or Space sends the core
 * `<type>Clicked`, and a focus `<type>Focused`. Otherwise nothing.
 */
export function useClickTarget(
    type: "text" | "number" | "image",
    id: number,
    clickTarget: boolean | undefined,
): React.HTMLAttributes<HTMLElement> {
    const dispatch = useAppDispatch();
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
