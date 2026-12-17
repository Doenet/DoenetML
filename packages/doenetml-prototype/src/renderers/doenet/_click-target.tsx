import React from "react";
import { useCore } from "./_core";
import "./_click-target.css";

/**
 * What makes a text, a number or an image a click target (ADR 0092): when
 * the core says something waits on a click of it (a button's
 * `triggerWhenObjectsClicked`), a click, Enter or Space is the core API's
 * `trigger` of it (ADR 0120, Decision 4). Otherwise nothing.
 */
export function useClickTarget(
    type: "text" | "number" | "image",
    id: number,
    clickTarget: boolean | undefined,
): React.HTMLAttributes<HTMLElement> {
    const core = useCore();
    const send = React.useCallback(() => {
        core.trigger(id);
    }, [core, id]);
    if (!clickTarget) {
        return {};
    }
    return {
        role: "button",
        tabIndex: 0,
        className: "click-target",
        onClick: send,
        onKeyDown: (e) => {
            if (e.key === "Enter" || e.key === " ") {
                e.preventDefault();
                send();
            }
        },
    };
}
