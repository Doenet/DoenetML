import React from "react";

import {
    reportMathInputFocus,
    UniqueKeyboardTray,
} from "./unique-keyboard-tray";
import { KeyCommand } from "./keys";

/**
 * A message that is sent from the parent window to the iframe
 */
export type IframeMessage = {
    keyCommands: KeyCommand[];
    subject: "keyboard";
};

/**
 * A message sent from the iframe up to the parent window, reporting whether a
 * math input inside it has focus.
 *
 * The tray lives in the parent, whose own focus events see no further than
 * "the iframe is focused" — they cannot distinguish a math input from a text
 * input inside it, and the two want opposite things from the tray. So the
 * iframe, which can tell, says so.
 *
 * Posted with a target origin of `"*"`, for the same reason `IframeMessage`
 * is: the two documents are routinely on different origins, and neither can
 * read the other's. Nothing here is sensitive — one bit about focus — and the
 * parent only acts on messages whose `event.source` is its own iframe.
 */
export type IframeFocusMessage = {
    subject: "keyboard-focus";
    mathInputFocused: boolean;
    /** The focused input's edges in the iframe's window, which the tray is
     * not to cover. Older viewers don't say. */
    top?: number;
    bottom?: number;
};

/**
 * The version of the keys protocol this package speaks: an iframe's viewer
 * telling the parent's tray whether its document wants the keys drawn
 * (`IframeKeysMessage`). A standalone bundle that speaks it says so with the
 * global `doenetKeyboardKeys`, set to this number, which the iframe passes
 * on to the parent; a later version is read as "not spoken", so a parent
 * never defers for a protocol it does not know.
 */
export const KEYBOARD_KEYS_PROTOCOL = 1;

/**
 * How long a tray holding its keys for an iframe waits to hear which bundle
 * it runs (`iframeKeysProtocol`) before drawing them anyway: an iframe whose
 * bundle fails to load, or loads slowly, must not leave the keys undrawn.
 * (An opening, or the tab's focus, draws them at once, before this.)
 */
export const IFRAME_KEYS_PROTOCOL_TIMEOUT_MS = 15_000;

/**
 * A message sent from the iframe up to the parent window, saying whether its
 * document wants the tray's keys drawn: it does once it has a math input,
 * whose focus opens the tray. Sent only by a viewer that defers its keys
 * (`deferKeysUntilOpened`), each time that changes. Posted with a target
 * origin of `"*"`, as `IframeFocusMessage` is.
 */
export type IframeKeysMessage = {
    subject: "keyboard-keys";
    version: number;
    wanted: boolean;
};

/**
 * Virtual keyboard that is connected via `<mathInput>` elements.
 */
export function ExternalVirtualKeyboard({
    theme,
    ownerRef,
    holdKeysForIframe = false,
    iframeKeysProtocol,
}: {
    theme?: "dark" | "light";
    ownerRef: React.RefObject<HTMLIFrameElement | null>;
    /**
     * Hold the tray's keys, and the MathJax that typesets them, until the
     * iframe's viewer says whether it wants them: a viewer that speaks the
     * keys protocol (`iframeKeysProtocol`) has them drawn only once its
     * document has a math input or the reader opens the tray; any other has
     * them drawn as soon as it is known not to speak it. Off by default.
     */
    holdKeysForIframe?: boolean;
    /**
     * The keys protocol the iframe's standalone bundle speaks, once it has
     * loaded (`KEYBOARD_KEYS_PROTOCOL`, or 0 for none); `undefined` until
     * then.
     */
    iframeKeysProtocol?: number;
}) {
    // The latest `wanted` of this keyboard's iframe, until it is replaced.
    const [iframeWantsKeys, setIframeWantsKeys] = React.useState<
        boolean | undefined
    >(undefined);
    React.useEffect(() => {
        setIframeWantsKeys(undefined);
        if (!holdKeysForIframe) {
            return;
        }
        function listener(event: MessageEvent<IframeKeysMessage | undefined>) {
            if (
                event.source !== ownerRef.current?.contentWindow ||
                event.data?.subject !== "keyboard-keys" ||
                event.data.version !== KEYBOARD_KEYS_PROTOCOL
            ) {
                return;
            }
            setIframeWantsKeys(event.data.wanted === true);
        }
        window.addEventListener("message", listener);
        return () => window.removeEventListener("message", listener);
    }, [holdKeysForIframe, ownerRef]);
    const [protocolTimedOut, setProtocolTimedOut] = React.useState(false);
    React.useEffect(() => {
        if (!holdKeysForIframe || iframeKeysProtocol !== undefined) {
            return;
        }
        const timeout = setTimeout(
            () => setProtocolTimedOut(true),
            IFRAME_KEYS_PROTOCOL_TIMEOUT_MS,
        );
        return () => clearTimeout(timeout);
    }, [holdKeysForIframe, iframeKeysProtocol]);
    const deferKeys =
        holdKeysForIframe &&
        ((iframeKeysProtocol === undefined && !protocolTimedOut) ||
            (iframeKeysProtocol === KEYBOARD_KEYS_PROTOCOL &&
                iframeWantsKeys !== true));

    React.useEffect(() => {
        let reportedFocused = false;

        function listener(event: MessageEvent<IframeFocusMessage | undefined>) {
            // Only this keyboard's own iframe may move this keyboard's tray.
            if (
                event.source !== ownerRef.current?.contentWindow ||
                event.data?.subject !== "keyboard-focus"
            ) {
                return;
            }
            reportedFocused = event.data.mathInputFocused;
            const { top, bottom } = event.data;
            reportMathInputFocus(ownerRef, reportedFocused, () => {
                const iframe = ownerRef.current;
                if (!iframe || top === undefined || bottom === undefined) {
                    return null;
                }
                const offset =
                    iframe.getBoundingClientRect().top + iframe.clientTop;
                return {
                    element: iframe,
                    top: offset + top,
                    bottom: offset + bottom,
                };
            });
        }

        window.addEventListener("message", listener);

        return () => {
            window.removeEventListener("message", listener);
            if (reportedFocused) {
                // This keyboard is going away while its iframe still holds the
                // focused math input. Withdraw the claim, or the tray would
                // stay open for a viewer that is no longer on the page.
                reportMathInputFocus(ownerRef, false);
            }
        };
    }, [ownerRef]);

    return (
        <UniqueKeyboardTray
            ownerRef={ownerRef}
            theme={theme}
            deferKeysUntilOpened={holdKeysForIframe ? deferKeys : undefined}
            onClick={(events) => {
                if (!ownerRef.current) {
                    return;
                }
                ownerRef.current.contentWindow?.postMessage(
                    {
                        keyCommands: events,
                        subject: "keyboard",
                    } satisfies IframeMessage,
                    // Use "*" rather than window.location.origin: targetOrigin
                    // must match the *iframe document's* origin, not the parent's.
                    // The iframe may be cross-origin, so "*" is the only safe
                    // value here. The message is low-sensitivity (key commands
                    // only) and the recipient already validates event.source.
                    "*",
                );
            }}
        />
    );
}
