/**
 * Click-to-navigate between the source and the rendering, for the editor
 * (`DoenetEditor`'s `onSourcePositionClick` and `scrollToSourceOffset`), as
 * `DoenetViewer` does it: a Cmd/Ctrl+click on the document reports the
 * clicked element's source range, and a source offset scrolls the document
 * to the element written there. The choices are `DocViewer`'s own
 * (`@doenet/doenetml/source-navigation.js`).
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
    hasNavigationModifier,
    mappedPositionForDomId,
    scrollSourceTargetIntoView,
    sourceScrollTarget,
    type SourcePosition,
} from "@doenet/doenetml/source-navigation.js";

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
        function onClick(event: MouseEvent) {
            const report = latest.current.onSourcePositionClick;
            if (!report || !hasNavigationModifier(event)) return;
            const positions = sourcePositions(
                nodes,
                latest.current.nodePosition,
            );
            const chosen = clickedSourcePosition(
                event.target as Element,
                element,
                (domId) => mappedPositionForDomId(positions, domId),
            );
            if (chosen) report(chosen);
        }
        // In the capture phase, as `DocViewer`'s, so a renderer that stops
        // the click does not stop the navigation.
        element.addEventListener("click", onClick, true);
        return () => element.removeEventListener("click", onClick, true);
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
