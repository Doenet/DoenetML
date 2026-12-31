/**
 * Click-to-navigate between the source and the rendering, for the editor
 * (`DoenetEditor`'s `onSourcePositionClick` and `scrollToSourceOffset`), as
 * `DoenetViewer` does it: a Cmd/Ctrl+click on the document reports the
 * clicked element's source range, and a source offset scrolls the document
 * to the element written there. The choices are the ones `DocViewer` makes
 * (`@doenet/doenetml-editor/source-navigation.js`, which both use).
 *
 * The view names, for each element, the source node it was built from
 * (`data.node`, in the numbering of a diagnostic's `node`). As each element
 * renders, `recordSourceNode` notes its html id and node, with no change to
 * the page; a range is looked up only when it is needed, from the node.
 */
import React from "react";
import { dastNodes } from "@doenet/doenetml-core/dast-nodes";
import {
    clickedSourcePosition,
    containsRange,
    hasNavigationModifier,
    mappedPositionForDomId,
    scrollSourceTargetIntoView,
    sourceScrollTarget,
    type SourcePosition,
} from "@doenet/doenetml-editor/source-navigation.js";

export type { SourcePosition };

/** Each rendered element's source node, by its html id. */
export type SourceNodes = Map<string, number>;

/** Where the elements of the document drawn here note their source
 * nodes; null where no one navigates. */
export const SourceNodesContext = React.createContext<SourceNodes | null>(null);

/** Note that the element drawn as `htmlId` was built from source node
 * `element.data.node`, when it was. An id drawn again takes its newest
 * node; one no longer drawn stays, and is passed over, as `DocViewer`'s
 * map does. */
export function recordSourceNode(
    nodes: SourceNodes | null,
    htmlId: string | undefined,
    element: unknown,
) {
    const node = (element as { data?: { node?: unknown } } | null)?.data?.node;
    if (nodes && htmlId && typeof node === "number") {
        nodes.set(htmlId, node);
    }
}

/** A JSXGraph object drawn on a board: its id and its label's, and what
 * JSXGraph's own hit test asks of it. */
type BoardObject = {
    id?: unknown;
    label?: { id?: unknown } | null;
    elType?: string;
    visProp?: { visible?: unknown };
    hasPoint?: (x: number, y: number) => boolean;
    board?: { getMousePosition?: (e: Event) => number[] };
};

/** What each board draws, by graph element: the element's source node and
 * the JSXGraph objects it made. */
const boardObjects = new WeakMap<Element, Map<BoardObject[], number>>();

/**
 * Note that the JSXGraph `objects` drawn on the board in `box` (its
 * `containerObj`) were made by the graph element built from source node
 * `node`, when it was. JSXGraph draws them into the board's shared SVG
 * with no html id of their own, only `<board id>_<object id>`, so a
 * Cmd/Ctrl+click on one finds its element here (`DoenetViewer`'s graph
 * objects report themselves from their `up` handler). Returns what takes
 * the note out again.
 */
export function recordBoardObjectsSource(
    box: Element | null | undefined,
    objects: BoardObject[],
    node: unknown,
): () => void {
    if (!box || typeof node !== "number") return () => {};
    let drawn = boardObjects.get(box);
    if (!drawn) {
        drawn = new Map();
        boardObjects.set(box, drawn);
    }
    drawn.set(objects, node);
    return () => {
        drawn.delete(objects);
    };
}

/** The source node of the graph element whose JSXGraph object (or its
 * label) was clicked, inside `root`; else undefined. First the object
 * whose own node the click is on; else, as JSXGraph's hit test takes
 * a press near a point (`DoenetViewer`'s objects report from their `up`
 * handler), the one within its reach, a point before the rest. */
export function clickedBoardObjectNode(
    event: MouseEvent | KeyboardEvent,
    root: Element,
): number | undefined {
    const target = event.target as Element | null;
    let box: Element | null = target;
    while (box && box !== root && !boardObjects.has(box)) {
        box = box.parentElement;
    }
    const drawn = box && box !== root ? boardObjects.get(box) : undefined;
    if (!box || !drawn) return undefined;
    const prefix = `${box.id}_`;
    for (let el = target; el && el !== box; el = el.parentElement) {
        if (!el.id.startsWith(prefix)) continue;
        const id = el.id.slice(prefix.length);
        for (const [objects, node] of drawn) {
            if (objects.some((o) => o.id === id || o.label?.id === id)) {
                return node;
            }
        }
    }
    // A key is pressed on the focused object itself: nothing is near.
    if (!("clientX" in event)) return undefined;
    const entries = [...drawn].reverse();
    const board = entries.find(([objects]) => objects[0]?.board)?.[0][0]?.board;
    const at = board?.getMousePosition?.(event);
    if (!at) return undefined;
    const hit = (o: BoardObject) =>
        o.visProp?.visible !== false && o.hasPoint?.(at[0], at[1]) === true;
    for (const points of [true, false]) {
        for (const [objects, node] of entries) {
            if (
                objects.some((o) => (o.elType === "point") === points && hit(o))
            ) {
                return node;
            }
        }
    }
    return undefined;
}

const nodeLists = new WeakMap<object, unknown[]>();

/** Source node `node`'s range in `dast`, the normalized DAST the document
 * was loaded from: the node the core numbers `node`, as `dastNodes` lists
 * them (as a diagnostic's position is found). The list is made once a
 * DAST. */
export function dastNodePosition(dast: object, node: number): unknown {
    let nodes = nodeLists.get(dast);
    if (!nodes) {
        nodes = dastNodes(dast);
        nodeLists.set(dast, nodes);
    }
    return (nodes[node] as { position?: unknown } | undefined)?.position;
}

/** A source range with numeric offsets, which everything that navigates
 * does arithmetic on; else undefined. */
function checkedPosition(position: unknown): SourcePosition | undefined {
    const p = position as {
        start?: { offset?: unknown };
        end?: { offset?: unknown };
    } | null;
    return typeof p?.start?.offset === "number" &&
        typeof p?.end?.offset === "number"
        ? (p as SourcePosition)
        : undefined;
}

/** The elements' source ranges, by html id, from their nodes. */
export function sourcePositions(
    nodes: SourceNodes,
    nodePosition: (node: number) => unknown,
): Map<string, SourcePosition> {
    const positions = new Map<string, SourcePosition>();
    for (const [htmlId, node] of nodes) {
        const position = checkedPosition(nodePosition(node));
        if (position) positions.set(htmlId, position);
    }
    return positions;
}

/**
 * Navigation for the document drawn in `root` (its `.doenet-document`): with `onSourcePositionClick`,
 * a Cmd/Ctrl+click in it reports the source range of what was clicked;
 * with `scrollToSourceOffset`, it scrolls to that offset's element whenever
 * the offset changes (a host repeating a request passes null between).
 */
export function useSourceNavigation({
    root,
    nodes,
    nodePosition,
    onSourcePositionClick,
    scrollToSourceOffset,
}: {
    root: HTMLElement | null;
    nodes: SourceNodes;
    nodePosition: (node: number) => unknown;
    onSourcePositionClick?: (position: SourcePosition) => void;
    scrollToSourceOffset?: number | null;
}) {
    const latest = React.useRef({ nodePosition, onSourcePositionClick });
    latest.current = { nodePosition, onSourcePositionClick };
    React.useEffect(() => {
        if (!root) return;
        const element = root;
        function onClick(event: MouseEvent | KeyboardEvent) {
            const report = latest.current.onSourcePositionClick;
            if (!report || !hasNavigationModifier(event)) return;
            const positions = sourcePositions(
                nodes,
                latest.current.nodePosition,
            );
            let chosen = clickedSourcePosition(
                event.target as Element,
                element,
                (domId) => mappedPositionForDomId(positions, domId),
            );
            // An object drawn on a board reports its own range, unless the
            // graph around it wasn't written there to hold it (a copy like
            // `$g`), as `DoenetViewer`'s `reportGraphElementUp` decides.
            const objectNode = clickedBoardObjectNode(event, element);
            const own =
                objectNode === undefined
                    ? undefined
                    : checkedPosition(latest.current.nodePosition(objectNode));
            if (own && (!chosen || containsRange(chosen, own))) {
                chosen = own;
            }
            if (chosen) report(chosen);
        }
        // Cmd/Ctrl+Enter on a focused graph object navigates as a
        // Cmd/Ctrl+click on it does, as `DoenetViewer`'s objects take it
        // (`reportNavigationClick` on keyboard Enter; #2927). Only there:
        // Enter elsewhere is an input's or a button's.
        function onKeyDown(event: KeyboardEvent) {
            if (
                event.key === "Enter" &&
                clickedBoardObjectNode(event, element) !== undefined
            ) {
                onClick(event);
            }
        }
        // In the capture phase, as `DocViewer`'s, so a renderer that stops
        // the click does not stop the navigation.
        element.addEventListener("click", onClick, true);
        element.addEventListener("keydown", onKeyDown, true);
        return () => {
            element.removeEventListener("click", onClick, true);
            element.removeEventListener("keydown", onKeyDown, true);
        };
    }, [root, nodes]);

    React.useEffect(() => {
        if (scrollToSourceOffset == null || !root) return;
        const container = root;
        const target = sourceScrollTarget(
            sourcePositions(nodes, latest.current.nodePosition),
            scrollToSourceOffset,
            (id) => container.querySelector(`#${CSS.escape(id)}`),
        );
        if (target) scrollSourceTargetIntoView(target, container);
    }, [scrollToSourceOffset]);
}
