import type * as JSG from "jsxgraph";

/**
 * Keeps what a board draws in the order written (graph.painting-order):
 * JSXGraph paints an object over those of its layer that were there when it
 * was made, so one that appears later, is made anew (a polygon of another
 * number of vertices) or changes its layer would be painted last (#5750).
 *
 * An element's place in the document is that of its anchor, the `<span>` it
 * draws in the page.
 */
type Drawn = { anchor: Element; objects: readonly JSG.GeometryElement[] };

/** Each board's elements, by their anchors. */
const drawn = new WeakMap<JSG.Board, Map<Element, Drawn>>();

/** The boards where something was drawn last in its layer since its order
 * was last settled. */
const unsettled = new WeakSet<JSG.Board>();

/** The drag times given here to objects that were never dragged. */
const given = new WeakMap<object, Date>();

/** Keep `objects`, those of the element of `anchor`, in their place on
 * `board`. Returned is what forgets them. */
export function keepInOrder(
    board: JSG.Board,
    anchor: Element,
    objects: readonly JSG.GeometryElement[],
): () => void {
    const elements = drawn.get(board) ?? new Map<Element, Drawn>();
    drawn.set(board, elements);
    const element = { anchor, objects };
    elements.set(anchor, element);
    for (const o of objects) {
        // It hasn't been dragged: when it was made says nothing.
        given.set(o, (o as Dragged).lastDragTime);
    }
    unsettled.add(board);
    return () => {
        if (elements.get(anchor) === element) {
            elements.delete(anchor);
        }
    };
}

/** An object of `board` was moved to another layer, last in it. */
export function layerChanged(board: JSG.Board) {
    unsettled.add(board);
}

type Dragged = JSG.GeometryElement & { lastDragTime: Date };

type Parts = {
    rendNode?: Element;
    borders?: object[];
    subs?: unknown;
};

/** What `o` is drawn with: its own node, its sides' and its parts'. */
function nodesOf(o: Parts): Element[] {
    const subs = Object.values((o.subs ?? {}) as Record<string, object>);
    return [o, ...(o.borders ?? []), ...subs].flatMap(
        (part) => (part as Parts).rendNode ?? [],
    );
}

/** Paint what is drawn on `board` in the order written, if something was
 * drawn out of it. */
export function settleOrder(board: JSG.Board) {
    if (!unsettled.delete(board)) {
        return;
    }
    const elements = drawn.get(board);
    const page = (board as unknown as { containerObj?: Element }).containerObj
        ?.parentElement;
    if (!elements || !page) {
        return;
    }
    const inOrder = [...page.querySelectorAll("span")].flatMap(
        (span) => elements.get(span) ?? [],
    );
    const rank = new Map<Element, number>();
    const layers = new Set<Element>();
    inOrder.forEach(({ objects }, place) => {
        for (const o of objects) {
            for (const node of nodesOf(o as Parts)) {
                rank.set(node, place);
                if (node.parentElement) {
                    layers.add(node.parentElement);
                }
            }
            takePressInOrder(o as Dragged, place);
        }
    });
    for (const layer of layers) {
        settleLayer(layer, rank);
    }
}

/** Of the objects of a layer under the pointer, JSXGraph drags the one
 * dragged last, or else made last. One that was never dragged counts as
 * made in its place, so that the one painted over the others is dragged. */
function takePressInOrder(o: Dragged, place: number) {
    if (o.lastDragTime === given.get(o)) {
        o.lastDragTime = new Date(place);
        given.set(o, o.lastDragTime);
    }
}

/** Put the ranked nodes of `layer` in the order of their ranks, moving as
 * few as can be: a node that is moved loses the focus. */
function settleLayer(layer: Element, rank: Map<Element, number>) {
    const nodes = [...layer.children].filter((node) => rank.has(node));
    const ranks = nodes.map((node) => rank.get(node)!);
    if (ranks.every((r, i) => i === 0 || ranks[i - 1] <= r)) {
        return;
    }
    const staying = longestInOrder(ranks);
    const sorted = nodes
        .map((node, i) => ({ node, rank: ranks[i], stays: staying.has(i) }))
        .sort((a, b) => a.rank - b.rank);
    let next: Element | null = null;
    for (const { node, stays } of sorted.reverse()) {
        if (!stays) {
            // The last of all goes right after the one it is painted over.
            const before: Element | null = next ?? lastStaying(sorted);
            layer.insertBefore(node, before);
        }
        next = node;
    }
}

/** What follows the last node of `sorted` (from the last) that stays. */
function lastStaying(
    sorted: { node: Element; stays: boolean }[],
): Element | null {
    return sorted.find(({ stays }) => stays)?.node.nextElementSibling ?? null;
}

/** The places of a longest run of `ranks` that are in order already. */
function longestInOrder(ranks: number[]): Set<number> {
    /** For each length, where the run of it with the least end ends. */
    const ends: number[] = [];
    const previous: number[] = [];
    ranks.forEach((r, i) => {
        let low = 0;
        let high = ends.length;
        while (low < high) {
            const middle = (low + high) >> 1;
            if (ranks[ends[middle]] <= r) {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        previous[i] = low > 0 ? ends[low - 1] : -1;
        ends[low] = i;
    });
    const run = new Set<number>();
    for (let i = ends[ends.length - 1] ?? -1; i >= 0; i = previous[i]) {
        run.add(i);
    }
    return run;
}
