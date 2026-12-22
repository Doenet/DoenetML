import type { GraphRenderers } from "./graph-renderers";

let loaded: GraphRenderers | undefined;
let loading: Promise<GraphRenderers> | undefined;

/** The graph renderers, if they have loaded. */
export function graphRenderers(): GraphRenderers | undefined {
    return loaded;
}

/**
 * Load the graph renderers (`graph-renderers.ts`), a chunk of their own
 * so that a page without a graph does not fetch JSXGraph. A graph loads
 * them when it is first drawn, behind its own Suspense boundary; a load
 * of a source with a graph starts this early (`dastThunks.setSource`), so
 * that a graph does not wait on it. A server render awaits it first, as
 * `renderToString` draws a boundary's fallback. A failed load is tried
 * again by the next call.
 */
export function loadGraphRenderers(): Promise<GraphRenderers> {
    loading ??= import("./graph-renderers").then(
        (m) => (loaded = m.GRAPH_RENDERERS),
        (e) => {
            loading = undefined;
            throw e;
        },
    );
    return loading;
}
