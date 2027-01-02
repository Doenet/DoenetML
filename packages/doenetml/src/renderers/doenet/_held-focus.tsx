import React from "react";
import { Button } from "@doenet/ui-components";

/**
 * Keep the focus on a control that becomes disabled while it has it
 * (#2577): an answer that locks as it is checked, a paginator's Next on the
 * last page. The browser takes the focus from a natively `disabled` element
 * and gives it to the page, and a reader at the keyboard, or with a screen
 * reader, loses their place. Until the focus moves on, the control is
 * `held`: still focusable, `aria-disabled`, and doing nothing; after that it
 * is `disabled` as any other. A control disabled from the start can't get
 * the focus, so it is never held.
 *
 * Put `onFocus` and `onBlur` on the element that takes the focus.
 */
export function useHeldFocus(disabled: boolean) {
    const [focused, setFocused] = React.useState(false);
    const onFocus = React.useCallback(() => setFocused(true), []);
    const onBlur = React.useCallback(() => setFocused(false), []);
    const held = disabled && focused;
    return {
        /** Whether it is to do nothing, and yet keep the focus. */
        held,
        /** Its native `disabled`. */
        nativelyDisabled: disabled && !focused,
        onFocus,
        onBlur,
    };
}

/** `Button`, keeping the focus when it is disabled by its own press. */
export function HeldButton(props: React.ComponentProps<typeof Button>) {
    const { held, onFocus, onBlur } = useHeldFocus(Boolean(props.disabled));
    return (
        <Button
            {...props}
            accessibleWhenDisabled={held}
            onFocus={onFocus}
            onBlur={onBlur}
        />
    );
}

/** The keys that move in a field or leave it, and change nothing. */
const MOVING_KEYS = new Set([
    "Tab",
    "Shift",
    "Control",
    "Alt",
    "Meta",
    "ArrowLeft",
    "ArrowRight",
    "ArrowUp",
    "ArrowDown",
    "Home",
    "End",
    "Escape",
]);

/** Whether a key pressed in a held field may have its effect: one that
 * moves, selects everything or copies. */
export function movesOnly(e: {
    key: string;
    ctrlKey: boolean;
    metaKey: boolean;
}): boolean {
    return (
        MOVING_KEYS.has(e.key) ||
        ((e.ctrlKey || e.metaKey) && /^[ac]$/i.test(e.key))
    );
}
