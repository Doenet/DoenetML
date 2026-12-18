import React from "react";
import { useCoreAction } from "../../utils/use-core-action";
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
    const send = useCoreAction({ name: type, data: { id } });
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
