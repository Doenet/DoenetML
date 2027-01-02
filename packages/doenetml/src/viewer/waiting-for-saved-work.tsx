import React from "react";

/** Why the saved work isn't there: the host is long in answering, or has
 * answered with work that belongs to another source. */
export type SavedWorkMessage = "late" | "otherVersion";

/**
 * A viewer waiting for the host's answer to `SPLICE.getState`, which may
 * hold the reader's saved work (#5943): the document is drawn and can be
 * read, but nothing in it can be changed, since an answer would replace
 * it. Until the host answers, or the reader starts without the saved work
 * (`StateLoadNotice`): no timer ends it.
 */
export type WaitingForSavedWork = {
    waiting: boolean;
    /** What the reader is told of it, once there is something to tell. */
    message: SavedWorkMessage | null;
    /** Whether the viewer saves, so that starting replaces the host's copy. */
    saves: boolean;
    /** The reader's choice to start without the saved work. */
    onStart: () => void;
};

export const WaitingForSavedWorkContext =
    React.createContext<WaitingForSavedWork>({
        waiting: false,
        message: null,
        saves: false,
        onStart: () => {},
    });

/** How long the host may take before the reader is told, and may start. */
export const SAVED_WORK_MESSAGE_MS = 5000;

/** How long a document on screen waits before its inputs look disabled, so
 * that a quick answer shows no flicker. */
export const DISABLED_LOOK_MS = 330;

/** Whether the elements are drawn disabled (`drawnDisabled`). */
export const DrawnDisabledContext = React.createContext(false);

/** What a renderer draws as not to be worked: a code editor by `readOnly`,
 * and the inputs that leave out their controls by `fixed`. */
const HELD_PROPS = ["disabled", "readOnly", "fixed"];

/** `node` as its renderer draws it disabled, when it can be. A `<ref>`'s
 * button goes somewhere and changes nothing. */
export function drawnDisabled<T extends object>(node: T): T {
    const { name, data } = node as {
        name?: string;
        data?: { props?: Record<string, unknown> };
    };
    const props = data?.props;
    const held = HELD_PROPS.filter((p) => props && p in props);
    if (name === "ref" || held.length === 0) return node;
    return {
        ...node,
        data: {
            ...data,
            props: {
                ...props,
                ...Object.fromEntries(held.map((p) => [p, true])),
            },
        },
    };
}

/** What a press works rather than reads. */
const WORKED = [
    "input",
    "textarea",
    "select",
    "button",
    "label",
    "summary",
    "video",
    "[contenteditable]",
    "[draggable='true']",
    "[tabindex]:not(.doenet-document)",
    "[role='button']",
    ".mq-editable-field",
    ".jxgbox",
].join(",");

/** What changes nothing in the document: what goes somewhere, and a
 * footnote's number, whose text is to be read. */
const READS = "a[href], .ref-button, sup > button";

const PRESSES = [
    "pointerdown",
    "mousedown",
    "touchstart",
    "click",
    "dblclick",
    "contextmenu",
    "dragstart",
    "drop",
] as const;
const ENTRIES = ["beforeinput", "paste", "cut", "keydown", "keyup"] as const;

/** The keys that move the focus or the page, or copy. */
function isReadingKey(e: KeyboardEvent, worked: boolean): boolean {
    if (e.key === "Tab" || e.key === "Escape" || /^F\d+$/.test(e.key)) {
        return true;
    }
    if (e.ctrlKey || e.metaKey) return !/^[vxzy]$/i.test(e.key);
    return !worked;
}

/** Keep `element`'s contents from being worked: no press, key or paste
 * reaches them, but text can be selected, a link followed and the page
 * scrolled. Returns a function that ends it. */
export function keepFromChanges(element: HTMLElement): () => void {
    const listener = (e: Event) => {
        const target = e.target instanceof Element ? e.target : null;
        if (target?.closest(READS)) return;
        const worked = target?.closest(WORKED) != null;
        if (e instanceof KeyboardEvent && isReadingKey(e, worked)) return;
        e.stopPropagation();
        // A touch on what can't be worked may be the start of a scroll; what
        // it would press is stopped at the click that follows.
        if (worked && (e.type !== "touchstart" || isRange(target))) {
            e.preventDefault();
        }
    };
    const types = [...PRESSES, ...ENTRIES];
    const options = { capture: true, passive: false };
    for (const type of types) element.addEventListener(type, listener, options);
    return () => {
        for (const type of types) {
            element.removeEventListener(type, listener, options);
        }
    };
}

/** Whether a touch alone would move it. */
function isRange(target: Element | null): boolean {
    return target instanceof HTMLInputElement && target.type === "range";
}

/**
 * For the document on screen: keeps what `element` holds from being
 * worked while the viewer waits, and says whether it is to look disabled.
 */
export function useHeldForSavedWork(
    element: React.RefObject<HTMLElement | null>,
): boolean {
    const { waiting } = React.useContext(WaitingForSavedWorkContext);
    const [looks, setLooks] = React.useState(false);
    React.useLayoutEffect(() => {
        if (!waiting || !element.current) return;
        const stop = keepFromChanges(element.current);
        const timer = setTimeout(() => setLooks(true), DISABLED_LOOK_MS);
        return () => {
            stop();
            clearTimeout(timer);
            setLooks(false);
        };
    }, [waiting, element]);
    return waiting && looks;
}
