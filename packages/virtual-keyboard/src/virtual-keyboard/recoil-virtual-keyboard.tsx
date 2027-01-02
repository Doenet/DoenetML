import React from "react";

import {
    IframeFocusMessage,
    IframeKeysMessage,
    IframeMessage,
    KEYBOARD_KEYS_PROTOCOL,
} from "./external-virtual-keyboard";
import {
    reportMathInputFocus,
    UniqueKeyboardTray,
} from "./unique-keyboard-tray";
import { KeyCommand } from "./keys";
import type { Direction, Translator } from "@doenet/i18n";

/**
 * Virtual keyboard that can be made aware of an externally provided virtual keyboard (e.g., when used
 * in an iframe).
 */
export function ExternalAwareVirtualKeyboard({
    externalVirtualKeyboardProvided = false,
    onClick = () => {},
    theme,
    translate,
    direction,
    ownerRef,
    getFocusedInputRect,
    deferKeysUntilOpened,
}: {
    /**
     * Whether an external virtual keyboard (possibly with a different parent because Doenet is running in an iframe)
     * is provided. If true, this component is effectively a no-op.
     */
    externalVirtualKeyboardProvided?: boolean;
    /**
     * Callback function to be called when the keyboard is clicked.
     */
    onClick?: (events: KeyCommand[]) => void;
    /**
     * Resolved theme to apply to the keyboard tray. `"dark"` and `"light"` are
     * the only accepted values; `"system"` must be resolved to one of these
     * before passing here.
     */
    theme?: "dark" | "light";
    /**
     * Chrome translator for the tray's labels. Defaults to English when
     * omitted.
     */
    translate?: Translator;
    /**
     * Writing direction for the tray's own chrome. Defaults to left-to-right
     * when omitted. The keys stay left-to-right regardless — they are
     * mathematical notation.
     */
    direction?: Direction;
    /**
     * Element whose focus should be treated as this keyboard instance being
     * active when a document-wide shared tray is used.
     */
    ownerRef: React.RefObject<HTMLElement | null>;
    /**
     * The box of the focused math input (with its check button), in this
     * window's viewport. Sent up with the `keyboard-focus` report when an
     * external keyboard is provided, so the keyboard in the embedding page can
     * keep the input in view. See `IframeFocusMessage.inputRect`.
     */
    getFocusedInputRect?: (
        owner: HTMLElement,
    ) => { top: number; bottom: number } | null;
    /**
     * Draw the keys (and typeset their labels) only once the tray is first
     * opened, or about to be. See `UniqueKeyboardTray`. Off by default.
     */
    deferKeysUntilOpened?: boolean;
}) {
    // Read from the effect below through a ref, so a new function identity on
    // every render does not re-subscribe the focus listeners.
    const getFocusedInputRectRef = React.useRef(getFocusedInputRect);
    getFocusedInputRectRef.current = getFocusedInputRect;

    React.useEffect(() => {
        if (externalVirtualKeyboardProvided) {
            // If an external keyboard is provided, then we expect keyboard
            // events to be posted directly into this iframe window by the
            // parent wrapper.
            const listener = (
                event: MessageEvent<IframeMessage | undefined>,
            ) => {
                // Use event.source === window.parent rather than comparing
                // event.origin to window.parent.location.origin: accessing
                // window.parent.location throws a DOMException when the
                // parent is cross-origin, which is the normal deployment
                // scenario for an embedded DoenetML iframe.
                if (
                    event.source !== window.parent ||
                    event.data?.subject !== "keyboard"
                ) {
                    return;
                }

                onClick(event.data.keyCommands);
            };

            window.addEventListener("message", listener);

            return () => {
                window.removeEventListener("message", listener);
            };
        }
    }, [externalVirtualKeyboardProvided, onClick]);

    // Watch focus entering and leaving this viewer's math inputs, so the tray
    // can follow it on a touch device. `ownerRef` is the element of whichever
    // math input is currently focused, which makes it the signal: a text input
    // taking focus leaves it empty, and the tray gets out of the way of the
    // device's own keyboard.
    // A viewer that defers its keys tells the embedding page's tray whether
    // its document wants them (`IframeKeysMessage`). One that does not pass
    // `deferKeysUntilOpened` says nothing, so the parent draws them.
    React.useEffect(() => {
        if (
            !externalVirtualKeyboardProvided ||
            deferKeysUntilOpened === undefined
        ) {
            return;
        }
        window.parent.postMessage(
            {
                subject: "keyboard-keys",
                version: KEYBOARD_KEYS_PROTOCOL,
                wanted: !deferKeysUntilOpened,
            } satisfies IframeKeysMessage,
            "*",
        );
    }, [externalVirtualKeyboardProvided, deferKeysUntilOpened]);

    React.useEffect(() => {
        // Starts at `false` rather than "unknown": a viewer that has never had
        // a math input focused has nothing to announce, and saying so anyway
        // would be a report about the other viewers on the page as much as
        // about this one.
        let lastReported = false;
        // Which input the last "focused" report was about. Moving straight
        // from one math input to another leaves `mathInputFocused` true, but
        // an embedding page keeping the input in view needs to hear about the
        // new one's position.
        let lastReportedOwner: HTMLElement | null = null;
        let pending: ReturnType<typeof setTimeout> | undefined;

        function send(mathInputFocused: boolean, owner: HTMLElement | null) {
            if (externalVirtualKeyboardProvided) {
                // The tray lives in the embedding page, which cannot see which
                // element inside this iframe has focus. See `IframeFocusMessage`
                // for why the target origin is "*".
                const message: IframeFocusMessage = {
                    subject: "keyboard-focus",
                    mathInputFocused,
                };
                const rect =
                    mathInputFocused && owner
                        ? getFocusedInputRectRef.current?.(owner)
                        : null;
                if (rect) {
                    message.inputRect = { top: rect.top, bottom: rect.bottom };
                }
                window.parent.postMessage(message, "*");
            } else {
                reportMathInputFocus(ownerRef, mathInputFocused);
            }
        }

        function report() {
            const activeElement = document.activeElement;
            const owner = ownerRef.current;
            const mathInputFocused =
                owner !== null &&
                activeElement instanceof Node &&
                owner.contains(activeElement);

            if (
                mathInputFocused === lastReported &&
                (!mathInputFocused ||
                    owner === lastReportedOwner ||
                    // Only the embedding page cares which input it is.
                    !externalVirtualKeyboardProvided)
            ) {
                return;
            }
            lastReported = mathInputFocused;
            lastReportedOwner = mathInputFocused ? owner : null;
            send(mathInputFocused, owner);
        }

        function scheduleReport() {
            // Focus passes through `<body>` on its way between two elements,
            // so wait for it to land before reading `document.activeElement`.
            // This also coalesces the focusout/focusin pair into one report.
            clearTimeout(pending);
            pending = setTimeout(report, 0);
        }

        // The embedding page asks again after its iframe loads a document
        // (see `IframeFocusQueryMessage`): answer if one of this viewer's
        // math inputs still has focus.
        function onMessage(event: MessageEvent) {
            if (
                event.source !== window.parent ||
                (event.data as { subject?: unknown } | null)?.subject !==
                    "keyboard-focus-query"
            ) {
                return;
            }
            if (lastReported) {
                send(true, lastReportedOwner);
            }
        }

        document.addEventListener("focusin", scheduleReport);
        document.addEventListener("focusout", scheduleReport);
        if (externalVirtualKeyboardProvided) {
            window.addEventListener("message", onMessage);
        }

        return () => {
            clearTimeout(pending);
            document.removeEventListener("focusin", scheduleReport);
            document.removeEventListener("focusout", scheduleReport);
            window.removeEventListener("message", onMessage);
            if (lastReported) {
                // This viewer is unmounting with one of its math inputs
                // focused. Withdraw the claim, or the tray would stay open for
                // a viewer that is no longer on the page.
                send(false, null);
            }
        };
    }, [externalVirtualKeyboardProvided, ownerRef]);

    // If an external keyboard is not provided,
    // then we add a reference to the keyboard here
    // that will return the events via a callback.
    return externalVirtualKeyboardProvided ? null : (
        <UniqueKeyboardTray
            onClick={onClick}
            ownerRef={ownerRef}
            theme={theme}
            translate={translate}
            direction={direction}
            deferKeysUntilOpened={deferKeysUntilOpened}
        />
    );
}
