/**
 * The Doenet virtual keyboard (`@doenet/virtual-keyboard`), as `DoenetViewer`
 * mounts it (`WrapWithKeyboard` in `packages/doenetml-legacy/src/doenetml.tsx`): the
 * tray, shared by every viewer on the page, or an external one the embedding
 * page provides (`externalVirtualKeyboardProvided`), whose keys arrive as
 * `keyboard` messages. A math input claims the keys while it has focus
 * (`useVirtualKeyboardKeys`).
 *
 * `DoenetViewer` keeps the keys in its Redux store and a math input notices a
 * new batch by its identity there; key presses are events, not state, so here
 * they go straight to the listeners, and only the reader's choice of the
 * device's keyboard (`systemKeyboardRequested`) is state.
 */
import React from "react";
import {
    VirtualKeyboard,
    getVirtualKeyboardElementContaining,
    getVirtualKeyboardTrayElement,
    isInVirtualKeyboardTray,
    type KeyCommand,
} from "@doenet/virtual-keyboard";
import "@doenet/virtual-keyboard/style.css";
import type { Direction, Translator } from "@doenet/i18n";
import {
    InDocumentMathKeyStrip,
    focusedMathInputBox,
} from "./in-document-math-key-strip";
import { useHasCoarsePrimaryPointer } from "./primary-pointer";

export { useHasCoarsePrimaryPointer };
export { getVirtualKeyboardTrayElement, isInVirtualKeyboardTray };
export type { KeyCommand };

/**
 * What a math input needs to be driven by a keyboard tray published before
 * it learned to decline focus, as in `DoenetViewer`
 * (`LegacyKeyboardTrayState`): such a tray blurs the input as it is pressed,
 * so its keys are matched to the release that press caused.
 */
export type LegacyKeyboardTrayState = {
    /** Whether such a tray has sent an `accessed` message. Sticky. */
    announced: boolean;
    /** The math input that last gave up its claim with nothing else in the
     * document focused, and when. */
    release: { input: HTMLElement; releasedAt: number } | null;
};

/** How soon after a release a press of an old tray must arrive to be read
 * as its cause, as in `DoenetViewer`. */
export const LEGACY_TRAY_RECLAIM_WINDOW_MS = 300;

type KeyListener = (keys: KeyCommand[]) => void;

export type VirtualKeyboardHub = {
    /** Whether the viewer has a Doenet keyboard, its own or the page's. */
    available: boolean;
    /** The element of the math input that holds the keys. */
    focused: React.MutableRefObject<HTMLElement | null>;
    legacy: React.MutableRefObject<LegacyKeyboardTrayState>;
    /** Hears each batch of keys the keyboard sends. */
    subscribe: (listener: KeyListener) => () => void;
    /** Whether the reader closed the tray, asking for the device's own
     * keyboard, and the subscription that tells of a change. */
    systemKeyboardRequested: () => boolean;
    subscribeSystemKeyboard: (listener: () => void) => () => void;
};

function createHub(available: boolean): VirtualKeyboardHub & {
    send: (keys: KeyCommand[]) => void;
    setSystemKeyboardRequested: (requested: boolean) => void;
    /** Whether anything (a math input) listens for keys, and the
     * subscription that tells of a change. */
    hasKeyListeners: () => boolean;
    subscribeKeyListeners: (listener: () => void) => () => void;
} {
    const listeners = new Set<KeyListener>();
    const systemListeners = new Set<() => void>();
    const listenerCountListeners = new Set<() => void>();
    const listenersChanged = () => {
        for (const listener of [...listenerCountListeners]) listener();
    };
    let systemKeyboardRequested = false;
    return {
        available,
        focused: { current: null },
        legacy: { current: { announced: false, release: null } },
        subscribe(listener) {
            listeners.add(listener);
            listenersChanged();
            return () => {
                listeners.delete(listener);
                listenersChanged();
            };
        },
        hasKeyListeners: () => listeners.size > 0,
        subscribeKeyListeners(listener) {
            listenerCountListeners.add(listener);
            return () => listenerCountListeners.delete(listener);
        },
        send(keys) {
            for (const listener of [...listeners]) listener(keys);
        },
        systemKeyboardRequested: () => systemKeyboardRequested,
        subscribeSystemKeyboard(listener) {
            systemListeners.add(listener);
            return () => systemListeners.delete(listener);
        },
        setSystemKeyboardRequested(requested) {
            if (requested === systemKeyboardRequested) return;
            systemKeyboardRequested = requested;
            for (const listener of [...systemListeners]) listener();
        },
    };
}

/** Outside a viewer that mounts a keyboard: none, and no keys. */
const NO_KEYBOARD = createHub(false);

const VirtualKeyboardContext =
    React.createContext<VirtualKeyboardHub>(NO_KEYBOARD);

export function useVirtualKeyboard(): VirtualKeyboardHub {
    return React.useContext(VirtualKeyboardContext);
}

/**
 * The keyboard and its context around a viewer, as `DoenetViewer`'s
 * `WrapWithKeyboard`: with `addVirtualKeyboard` (the default), the tray, or
 * with `externalVirtualKeyboardProvided` the page's keyboard's messages.
 *
 * With `mathKeyStrip`, a row of math keys on top of a touch device's own
 * keyboard: drawn here, or with `externalVirtualKeyboardProvided` by the
 * embedding page. That page's keys and the focus reports it needs then come
 * and go without `addVirtualKeyboard` too, which stays off so the device's
 * keyboard stays up.
 */
export function WithVirtualKeyboard({
    addVirtualKeyboard,
    externalVirtualKeyboardProvided,
    mathKeyStrip = false,
    theme,
    translate,
    direction,
    sourceHasMathInput = false,
    children,
}: React.PropsWithChildren<{
    addVirtualKeyboard: boolean;
    externalVirtualKeyboardProvided: boolean;
    mathKeyStrip?: boolean;
    /** Whether the document's source writes a math input, known before the
     * core renders one. */
    sourceHasMathInput?: boolean;
    theme?: "dark" | "light";
    translate?: Translator;
    direction?: Direction;
}>) {
    const hub = React.useMemo(
        () => createHub(addVirtualKeyboard),
        [addVirtualKeyboard],
    );
    const onClick = React.useCallback(
        (keyCommands: KeyCommand[]) => {
            // `keyboardChoice` is a preference, not a key press (see
            // `KeyCommand`).
            const lastChoice = keyCommands
                .filter((command) => command.type === "keyboardChoice")
                .pop();
            if (lastChoice) {
                hub.setSystemKeyboardRequested(lastChoice.command === "system");
            }
            const keyPresses = keyCommands.filter(
                (command) => command.type !== "keyboardChoice",
            );
            if (keyPresses.length > 0) {
                hub.send(keyPresses);
            }
        },
        [hub],
    );
    // Whether the document has a math input: each subscribes for the keys
    // as it mounts.
    const hasMathInput = React.useSyncExternalStore(
        hub.subscribeKeyListeners,
        hub.hasKeyListeners,
        () => false,
    );
    const systemKeyboardRequested = React.useSyncExternalStore(
        hub.subscribeSystemKeyboard,
        hub.systemKeyboardRequested,
        () => false,
    );
    return (
        <VirtualKeyboardContext.Provider value={hub}>
            {children}
            {/* No `before-keyboard` marker after the document, which
                `DoenetViewer` draws inside its own wrapper: nothing reads it,
                and here it would stop the document's bottom margin from
                collapsing. The tray draws into a root of its own. */}
            {addVirtualKeyboard ||
            (mathKeyStrip && externalVirtualKeyboardProvided) ? (
                <>
                    <VirtualKeyboard
                        externalVirtualKeyboardProvided={
                            externalVirtualKeyboardProvided
                        }
                        ownerRef={hub.focused}
                        theme={theme}
                        translate={translate}
                        direction={direction}
                        getFocusedInputRect={focusedMathInputBox}
                        onClick={onClick}
                        // In a document without a math input, the keys are
                        // drawn only if the reader opens the tray, by its
                        // tab: a closed tray is inert and off the screen, so
                        // no reader meets them sooner, and their typesetting
                        // is ~10 MB the document otherwise needn't hold. A
                        // math input's focus opens the tray, so a document
                        // with one draws them as before.
                        deferKeysUntilOpened={
                            !(hasMathInput || sourceHasMathInput)
                        }
                    />
                </>
            ) : null}
            {mathKeyStrip && !externalVirtualKeyboardProvided ? (
                <InDocumentMathKeyStrip
                    ownerRef={hub.focused}
                    deviceKeyboardInPlay={
                        !addVirtualKeyboard || systemKeyboardRequested
                    }
                    onKeys={onClick}
                    theme={theme}
                    translate={translate}
                />
            ) : null}
        </VirtualKeyboardContext.Provider>
    );
}

/**
 * Whether a math input should keep the device's own on-screen keyboard down:
 * on a touch device, with a Doenet keyboard, unless the reader closed the
 * tray to ask for the device's keyboard, as in `DoenetViewer`.
 */
export function useSuppressSystemKeyboard(): boolean {
    const hub = useVirtualKeyboard();
    const coarse = useHasCoarsePrimaryPointer();
    const requested = React.useSyncExternalStore(
        hub.subscribeSystemKeyboard,
        hub.systemKeyboardRequested,
        () => false,
    );
    return hub.available && coarse && !requested;
}

/** The commands a math field takes from the keyboard. */
export type KeyTarget = {
    el(): HTMLElement;
    cmd(command: string): unknown;
    write(command: string): unknown;
    keystroke(command: string): unknown;
    typedText(command: string): unknown;
    focus(): unknown;
};

/**
 * Whether the keys the keyboard just sent belong to `input`: it holds the
 * claim, or an old tray's press released it a moment ago (see
 * `LegacyKeyboardTrayState`).
 */
export function claimsVirtualKeyboardKeys(
    hub: VirtualKeyboardHub,
    input: HTMLElement,
    now = Date.now(),
): boolean {
    if (hub.focused.current === input) {
        return true;
    }
    const { announced, release } = hub.legacy.current;
    return (
        announced &&
        hub.focused.current === null &&
        release?.input === input &&
        now - release.releasedAt < LEGACY_TRAY_RECLAIM_WINDOW_MS
    );
}

/**
 * Types a batch of keys into `field`, as `DoenetViewer`'s math input does:
 * the tray's Enter is the keyboard's Enter (`onEnter`), and an old tray that
 * took the caret gets it back.
 */
export function applyKeys(
    hub: VirtualKeyboardHub,
    field: KeyTarget,
    keys: KeyCommand[],
    onEnter: () => void,
    textarea: HTMLElement | null,
) {
    if (keys.some((key) => key.type === "accessed")) {
        hub.legacy.current.announced = true;
    }
    if (!claimsVirtualKeyboardKeys(hub, field.el())) {
        return;
    }
    for (const key of keys) {
        if (key.type === "keystroke" && key.command === "Enter") {
            onEnter();
            continue;
        }
        switch (key.type) {
            case "cmd":
                field.cmd(key.command);
                break;
            case "write":
                field.write(key.command);
                break;
            case "keystroke":
                field.keystroke(key.command);
                break;
            case "type":
                field.typedText(key.command);
                break;
            default:
                // `accessed` and `keyboardChoice` are not key presses.
                break;
        }
    }
    const active = textarea?.ownerDocument.activeElement ?? null;
    if (
        hub.legacy.current.announced &&
        active !== textarea &&
        !isInVirtualKeyboardTray(active)
    ) {
        field.focus();
    }
}

/**
 * The focus handling of a math input with the keyboard, as `DoenetViewer`'s:
 * focusing claims the keys; a blur into the tray (or the math key strip)
 * keeps the claim and the edit open until focus leaves it; any other blur releases the claim
 * and calls `onEndEditing` (the commit).
 */
export function useVirtualKeyboardFocus(
    getElement: () => HTMLElement | null,
    onEndEditing: () => void,
) {
    const hub = useVirtualKeyboard();
    const endRef = React.useRef(onEndEditing);
    endRef.current = onEndEditing;
    const stopWatching = React.useRef<(() => void) | null>(null);
    React.useEffect(() => () => stopWatching.current?.(), []);

    const endEditing = React.useCallback(
        (nextFocused: EventTarget | null) => {
            stopWatching.current?.();
            const el = getElement();
            if (el && hub.focused.current === el) {
                hub.focused.current = null;
                hub.legacy.current.release =
                    nextFocused === null
                        ? { input: el, releasedAt: Date.now() }
                        : null;
            }
            endRef.current();
        },
        [hub, getElement],
    );

    const onFocus = React.useCallback(
        (e: React.FocusEvent<HTMLElement>) => {
            hub.focused.current = e.currentTarget;
        },
        [hub],
    );

    const onBlur = React.useCallback(
        (e: React.FocusEvent<HTMLElement>) => {
            const relatedTarget = e.relatedTarget;
            if (!isInVirtualKeyboardTray(relatedTarget)) {
                endEditing(relatedTarget);
                return;
            }
            // Focus moved into the tray to type with it: the input is still
            // being edited until focus leaves the tray for elsewhere.
            const tray = getVirtualKeyboardElementContaining(relatedTarget);
            if (!tray) return;
            const handleTrayFocusOut = (event: FocusEvent) => {
                const next = event.relatedTarget;
                if (isInVirtualKeyboardTray(next)) return;
                stopWatching.current?.();
                if (next instanceof Node && getElement()?.contains(next)) {
                    return;
                }
                endEditing(next);
            };
            stopWatching.current?.();
            tray.addEventListener("focusout", handleTrayFocusOut);
            stopWatching.current = () => {
                tray.removeEventListener("focusout", handleTrayFocusOut);
                stopWatching.current = null;
            };
        },
        [endEditing, getElement],
    );

    return { onFocus, onBlur };
}
