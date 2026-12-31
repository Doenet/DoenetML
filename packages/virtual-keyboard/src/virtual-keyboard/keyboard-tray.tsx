import React from "react";
import { createPortal } from "react-dom";
import { OnClick } from "./keyboard";
import { ManagedKeyboard } from "./managed-keyboard";
import classNames from "classnames";
import type { Direction, Translator } from "@doenet/i18n";
import { VIRTUAL_KEYBOARD_PART_ATTRIBUTE } from "./math-key-strip";
import "./keyboard-tray.css";

/**
 * Renders the English string the call site already supplies.
 *
 * A type-only import of `@doenet/i18n` is erased at build time, so this keeps
 * the catalogs out of the keyboard bundle. `@doenet/doenetml` bundles both
 * this package's output and `@doenet/i18n`, and a runtime import here would
 * inline a second copy of the English catalogs into the result.
 */
const untranslated: Translator = (key, _args, fallback) => fallback ?? key;

/**
 * The id of the tray's root element. Only one tray exists per page, so an id
 * identifies it; `keyboard-tray.css` styles it by the same name.
 */
export const VIRTUAL_KEYBOARD_TRAY_ID = "virtual-keyboard-tray";

/** The tray's root element, or `null` when no tray is on the page. */
export function getVirtualKeyboardTrayElement(): HTMLElement | null {
    return document.getElementById(VIRTUAL_KEYBOARD_TRAY_ID);
}

/**
 * The virtual keyboard `node` is inside — the tray, or another part that types
 * into math inputs, such as the math key strip — or `null`.
 */
export function getVirtualKeyboardElementContaining(
    node: EventTarget | null,
): HTMLElement | null {
    if (!(node instanceof Node)) {
        return null;
    }
    const tray = getVirtualKeyboardTrayElement();
    if (tray?.contains(node)) {
        return tray;
    }
    const element = node instanceof Element ? node : node.parentElement;
    return (
        element?.closest<HTMLElement>(`[${VIRTUAL_KEYBOARD_PART_ATTRIBUTE}]`) ??
        null
    );
}

/**
 * Whether `node` is inside the keyboard tray, or another part of the virtual
 * keyboard (the math key strip).
 *
 * How a math input tells a blur that hands over to the keyboard from one that
 * leaves the input for good, and how the tray tells that focus is being kept
 * inside itself rather than moving away from the input it types into.
 */
export function isInVirtualKeyboardTray(node: EventTarget | null): boolean {
    return getVirtualKeyboardElementContaining(node) !== null;
}

const KeyboardIcon = () => (
    <svg
        stroke="currentColor"
        fill="currentColor"
        strokeWidth="0"
        viewBox="0 0 576 512"
        aria-hidden="true"
        focusable="false"
        height="1em"
        width="1em"
        xmlns="http://www.w3.org/2000/svg"
    >
        <path d="M528 448H48c-26.51 0-48-21.49-48-48V112c0-26.51 21.49-48 48-48h480c26.51 0 48 21.49 48 48v288c0 26.51-21.49 48-48 48zM128 180v-40c0-6.627-5.373-12-12-12H76c-6.627 0-12 5.373-12 12v40c0 6.627 5.373 12 12 12h40c6.627 0 12-5.373 12-12zm96 0v-40c0-6.627-5.373-12-12-12h-40c-6.627 0-12 5.373-12 12v40c0 6.627 5.373 12 12 12h40c6.627 0 12-5.373 12-12zm96 0v-40c0-6.627-5.373-12-12-12h-40c-6.627 0-12 5.373-12 12v40c0 6.627 5.373 12 12 12h40c6.627 0 12-5.373 12-12zm96 0v-40c0-6.627-5.373-12-12-12h-40c-6.627 0-12 5.373-12 12v40c0 6.627 5.373 12 12 12h40c6.627 0 12-5.373 12-12zm96 0v-40c0-6.627-5.373-12-12-12h-40c-6.627 0-12 5.373-12 12v40c0 6.627 5.373 12 12 12h40c6.627 0 12-5.373 12-12zm-336 96v-40c0-6.627-5.373-12-12-12h-40c-6.627 0-12 5.373-12 12v40c0 6.627 5.373 12 12 12h40c6.627 0 12-5.373 12-12zm96 0v-40c0-6.627-5.373-12-12-12h-40c-6.627 0-12 5.373-12 12v40c0 6.627 5.373 12 12 12h40c6.627 0 12-5.373 12-12zm96 0v-40c0-6.627-5.373-12-12-12h-40c-6.627 0-12 5.373-12 12v40c0 6.627 5.373 12 12 12h40c6.627 0 12-5.373 12-12zm96 0v-40c0-6.627-5.373-12-12-12h-40c-6.627 0-12 5.373-12 12v40c0 6.627 5.373 12 12 12h40c6.627 0 12-5.373 12-12zm-336 96v-40c0-6.627-5.373-12-12-12H76c-6.627 0-12 5.373-12 12v40c0 6.627 5.373 12 12 12h40c6.627 0 12-5.373 12-12zm288 0v-40c0-6.627-5.373-12-12-12H172c-6.627 0-12 5.373-12 12v40c0 6.627 5.373 12 12 12h232c6.627 0 12-5.373 12-12zm96 0v-40c0-6.627-5.373-12-12-12h-40c-6.627 0-12 5.373-12 12v40c0 6.627 5.373 12 12 12h40c6.627 0 12-5.373 12-12z"></path>
    </svg>
);

/**
 * An expandable keyboard tray.
 */
export function KeyboardTray({
    onClick,
    open,
    onOpenChange,
    theme,
    translate,
    direction,
    deferKeys = false,
    holdUntilTypeset = false,
    wrapKeys,
}: {
    onClick: OnClick;
    /**
     * Whether the tray is expanded. Controlled by `UniqueKeyboardTray`, which
     * also opens it when focus lands in a math input on a touch device.
     */
    open: boolean;
    onOpenChange: (open: boolean) => void;
    theme?: "dark" | "light";
    /**
     * Chrome translator for the tray's labels. Passed in rather than read from
     * React context because the tray is rendered into its own root, shared by
     * every viewer on the page — see `UniqueKeyboardTray`. Defaults to English
     * so a host that never configured a locale is unaffected.
     */
    translate?: Translator;
    /**
     * The reader's writing direction. Passed in for the same reason
     * `translate` is: this renders into its own root on `document.body` and
     * inherits nothing from the viewer that owns it.
     *
     * It governs the tray's own chrome — where the open/close tab sits, which
     * end the close button is on. The keys themselves stay left-to-right;
     * `keyboard.css` pins them, because they are notation.
     */
    direction?: Direction;
    /**
     * Draw the keys only once the tray has been opened, or is about to be:
     * the pointer over its tab, or the tab focused. Until then the closed
     * (`inert`) container holds only its close button, and a tray opened
     * before its keys are typeset slides in once they are. Off by default.
     */
    deferKeys?: boolean;
    /**
     * Show the tray open only once its keys are typeset: opened before
     * MathJax has typeset them (drawn as it opens, or a moment after the
     * page loads), the tray would slide in with its keys as raw TeX. Off by
     * default.
     */
    holdUntilTypeset?: boolean;
    /** Wraps the keys once drawn: the tray's `MathJaxContext`, when MathJax
     * is to load only with them. */
    wrapKeys?: (keys: React.ReactNode) => React.ReactNode;
}) {
    const t = translate ?? untranslated;
    // Once drawn, the keys stay: closing the tray only slides it away.
    const [keysWanted, setKeysWanted] = React.useState(!deferKeys || open);
    if ((!deferKeys || open) && !keysWanted) {
        setKeysWanted(true);
    }
    const wantKeys = deferKeys ? () => setKeysWanted(true) : undefined;
    // Held, the tray is not shown open until its keys are typeset: drawn as
    // the reader opens it, they would otherwise slide in as raw TeX for the
    // half second MathJax takes on a page that has typeset nothing else.
    const [keysTypeset, setKeysTypeset] = React.useState(false);
    const shown = open && (keysTypeset || !holdUntilTypeset);
    const openLabel = t("keyboard-open", undefined, "Open Keyboard");
    const closeLabel = t("keyboard-close", undefined, "Close Keyboard");

    const containerRef = React.useRef<HTMLDivElement>(null);
    const toggleRef = React.useRef<HTMLButtonElement>(null);

    React.useEffect(() => {
        const container = containerRef.current;
        if (!holdUntilTypeset || keysTypeset || !keysWanted || !container) {
            return;
        }
        const check = () => {
            const keys = container.querySelectorAll(".key.math");
            if (
                keys.length > 0 &&
                [...keys].every((key) => key.querySelector("mjx-container"))
            ) {
                setKeysTypeset(true);
            }
        };
        const observer = new MutationObserver(check);
        observer.observe(container, { childList: true, subtree: true });
        check();
        // Should MathJax never typeset them, the tray still opens.
        const fallback = setTimeout(() => setKeysTypeset(true), 5000);
        return () => {
            observer.disconnect();
            clearTimeout(fallback);
        };
    }, [holdUntilTypeset, keysTypeset, keysWanted]);

    /*
     * Open onto the top of the keyboard. The container below is a scroll port
     * on a screen with no room for the whole keyboard (see
     * `keyboard-tray.css`), and a closed tray keeps whatever scroll position
     * it was left at — so without this, a reader who had scrolled down to the
     * number pad would find the tray reopening onto the middle of it, with the
     * layout tabs, which are the first thing in the port, out of sight above.
     *
     * Before the paint, so the reset is never seen: the tray is still below
     * the fold at this point, since the slide-in transition has yet to run a
     * frame.
     */
    React.useLayoutEffect(() => {
        if (shown && containerRef.current) {
            containerRef.current.scrollTop = 0;
        }
    }, [shown]);

    /*
     * Closing makes the keyboard container inert, and a browser does not
     * leave focus inside an inert subtree: Chromium sends a `focusout` and
     * moves focus to the page body a frame later, so a keyboard user loses
     * the visible focus and their place. So when the focus is in the
     * container, hand it to the open/close tab first, which stays reachable
     * and sits where the reader was. Focus is in there after the reader
     * tabbed onto a key or the Close button; a pointer press does not move it
     * (see the root's `onPointerDown`), so a mouse click on the tab or on
     * Close with focus still on a key gets the same hand-off.
     */
    const closeTray = () => {
        if (containerRef.current?.contains(document.activeElement)) {
            toggleRef.current?.focus();
        }
        onOpenChange(false);
    };

    return createPortal(
        <div
            id={VIRTUAL_KEYBOARD_TRAY_ID}
            data-theme={theme}
            dir={direction}
            className={classNames({ open: shown })}
            // Decline focus for the whole tray, keys included: the events from
            // the buttons bubble to here, and cancelling the default action of
            // the pointer press is what stops focus from leaving the input the
            // reader is typing into. Without this the input blurs on every key
            // and has to be refocused, which on Android re-summons the system
            // keyboard on top of this tray (issue #1692), and which made the
            // keyboard unusable from the keyboard itself (issue #747) because
            // "which input receives keys" was tied to `document.activeElement`.
            //
            // `pointerdown` covers touch and mouse; `mousedown` is the fallback
            // for browsers that deliver no pointer events. Neither cancels the
            // subsequent `click`, so the keys themselves still work, and
            // neither affects moving focus into the tray with the Tab key.
            onPointerDown={(e) => e.preventDefault()}
            onMouseDown={(e) => e.preventDefault()}
        >
            <button
                className="open-keyboard-button"
                ref={toggleRef}
                onClick={() => {
                    if (open) {
                        closeTray();
                    } else {
                        onOpenChange(true);
                    }
                }}
                title={open ? closeLabel : openLabel}
                aria-label={open ? closeLabel : openLabel}
                // Deferred keys start drawing as the reader heads for the
                // tab, which shortens the wait for their typesetting.
                onPointerEnter={wantKeys}
                onFocus={wantKeys}
            >
                <KeyboardIcon />
            </button>
            {/*
             * A closed tray is only slid below the fold (`keyboard-tray.css`),
             * so without `inert` its close button and every key stayed in the
             * Tab order: a keyboard user tabbed through several dozen controls
             * nobody could see (WCAG 2.4.7, 2.4.11). The open/close tab above
             * is outside this container and stays reachable.
             */}
            <div
                className="keyboard-container"
                ref={containerRef}
                inert={!shown}
            >
                <button
                    className="close-keyboard-button"
                    onClick={closeTray}
                    title={closeLabel}
                    aria-label={closeLabel}
                >
                    &times;
                </button>
                {keysWanted
                    ? (wrapKeys ?? ((keys) => keys))(
                          <ManagedKeyboard onClick={onClick} />,
                      )
                    : null}
            </div>
        </div>,
        document.body,
    );
}
