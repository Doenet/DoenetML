/**
 * Scrolls the page while something is dragged near its top or bottom edge, so
 * that a drop target out of view is within a drag's reach: on a phone the
 * columns of a `<parsons>` or a `<matching>` are one above the other, and a
 * finger that drags does not scroll.
 */

/** How near an edge scrolls, and the most it scrolls in a frame, in px. */
const EDGE_PX = 48;
const MAX_STEP_PX = 14;

/** What can scroll up or down around `element`, the innermost first. */
function scrollersOf(element: Element): Element[] {
    const scrollers: Element[] = [];
    const page = element.ownerDocument.scrollingElement;
    for (let e = element.parentElement; e; e = e.parentElement) {
        if (e === page || e.scrollHeight <= e.clientHeight) continue;
        const { overflowY } = getComputedStyle(e);
        if (overflowY === "auto" || overflowY === "scroll") scrollers.push(e);
    }
    return page ? [...scrollers, page] : scrollers;
}

/** One drag's scrolling: made as it starts, told of each move, and stopped as
 * it ends. */
export class EdgeScroll {
    private readonly scrollers: Element[];
    private readonly startTops: number[];
    private y: number;
    private frame: number | null = null;

    /** A drag of `element` from the height `startY` in the window; `onScroll`
     * is called after each scroll, as what is under the pointer moved. */
    constructor(
        element: Element,
        private readonly startY: number,
        private readonly onScroll: () => void,
    ) {
        this.scrollers = scrollersOf(element);
        this.startTops = this.scrollers.map((s) => s.scrollTop);
        this.y = startY;
    }

    /** How far the page has scrolled under the pointer since the start. */
    get scrolled(): number {
        return this.scrollers.reduce(
            (sum, s, i) => sum + s.scrollTop - this.startTops[i],
            0,
        );
    }

    /** The pointer is at the height `y`. */
    moveTo(y: number) {
        this.y = y;
        if (this.frame === null) this.step();
    }

    stop() {
        if (this.frame !== null) cancelAnimationFrame(this.frame);
        this.frame = null;
    }

    private step = () => {
        this.frame = null;
        if (!this.scrollers.some((s) => this.scroll(s))) return;
        this.frame = requestAnimationFrame(this.step);
        this.onScroll();
    };

    /** Scrolls `scroller` by a frame's step, if the pointer is near one of its
     * edges and has come nearer to it since the start. False if it stays. */
    private scroll(scroller: Element): boolean {
        const isPage = scroller === scroller.ownerDocument.scrollingElement;
        const box = scroller.getBoundingClientRect();
        const top = isPage ? 0 : Math.max(0, box.top);
        const bottom = isPage
            ? window.innerHeight
            : Math.min(window.innerHeight, box.bottom);
        const past =
            this.y > this.startY
                ? Math.max(0, this.y - (bottom - EDGE_PX))
                : Math.min(0, this.y - (top + EDGE_PX));
        if (past === 0) return false;
        const before = scroller.scrollTop;
        const step = Math.min(1, Math.abs(past) / EDGE_PX) * MAX_STEP_PX;
        scroller.scrollTop = before + Math.sign(past) * Math.ceil(step);
        return scroller.scrollTop !== before;
    }
}
