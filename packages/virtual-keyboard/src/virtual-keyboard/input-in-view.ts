import { hasCoarsePrimaryPointer } from "@doenet/utils";
import { getVirtualKeyboardTrayElement } from "./keyboard-tray";

/**
 * Where the math input that has focus is: what the page scrolls to move it
 * (the input, or the iframe it is in), and its edges in the page's window.
 */
export type InputPlace = { element: Element; top: number; bottom: number };

export type InputInView = {
    /** A math input has focus, at `place`; `null`: none does. */
    focused: (place: (() => InputPlace | null) | null) => void;
    /** The tray opened or closed, or went away. */
    openChanged: () => void;
};

/** Room left between the input and the tray, and above an input too tall for
 * the room there is, in px. */
const GAP_PX = 8;

/** What can scroll up or down around `element`, the page first. */
function scrollersOf(element: Element): Element[] {
    const scrollers: Element[] = [];
    const page = document.scrollingElement;
    for (let e = element.parentElement; e; e = e.parentElement) {
        if (e === page || e.scrollHeight <= e.clientHeight) {
            continue;
        }
        const { overflowY } = getComputedStyle(e);
        if (overflowY === "auto" || overflowY === "scroll") {
            scrollers.unshift(e);
        }
    }
    return page ? [page, ...scrollers] : scrollers;
}

/**
 * Keeps the input being typed in above an open tray on a touch device (#2502).
 * The tray is fixed over the bottom of the window, most of a phone's, and the
 * page doesn't know: a device's own keyboard shrinks the window, and the
 * browser scrolls the input into what is left, which here is done by hand.
 */
export function createInputInView({
    isOpen,
    getSpacer,
}: {
    isOpen: () => boolean;
    /** The element given the tray's height at the end of the page. */
    getSpacer: () => HTMLElement | null;
}): InputInView {
    let getPlace: (() => InputPlace | null) | null = null;
    let observer: ResizeObserver | null = null;

    function keepInView() {
        const tray = getVirtualKeyboardTrayElement();
        if (!isOpen() || !hasCoarsePrimaryPointer() || !tray) {
            return;
        }
        // At the end of the page, as tall as the tray, so that an input near
        // the end can be scrolled above it.
        const spacer = getSpacer();
        if (spacer) {
            spacer.style.height = `${tray.offsetHeight}px`;
        }
        const place = getPlace?.();
        if (!place) {
            return;
        }
        // Where the tray ends up, not where it is as it slides in; its tab
        // stands on it.
        const tab = tray.querySelector<HTMLElement>(".open-keyboard-button");
        const limit =
            window.innerHeight -
            tray.offsetHeight -
            (tab?.offsetHeight ?? 0) -
            GAP_PX;
        let rest = Math.min(place.bottom - limit, place.top - GAP_PX);
        for (const scroller of scrollersOf(place.element)) {
            if (rest <= 0) {
                return;
            }
            const before = scroller.scrollTop;
            scroller.scrollTop = before + Math.ceil(rest);
            rest -= scroller.scrollTop - before;
        }
    }

    return {
        focused(place) {
            getPlace = place;
            keepInView();
        },
        openChanged() {
            observer?.disconnect();
            observer = null;
            if (!isOpen() || !hasCoarsePrimaryPointer()) {
                getSpacer()?.style.removeProperty("height");
                return;
            }
            keepInView();
            // Its keys may be drawn only as it opens, and another layout is
            // of another height.
            const tray = getVirtualKeyboardTrayElement();
            if (tray && typeof ResizeObserver !== "undefined") {
                observer = new ResizeObserver(keepInView);
                observer.observe(tray);
            }
        },
    };
}
