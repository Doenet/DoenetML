/**
 * Load the PreFigure renderers (`doenet/prefigure.tsx`), a chunk of their
 * own so that a page with no PreFigure graph and no chart fetches none of
 * it (nor `DoenetViewer`'s PreFigure utilities it imports). A graph or a
 * chart loads them when first drawn; a load of a source that may draw one
 * starts this early (`dastThunks.setSource`), so that its first build is
 * asked for at once, as `DoenetViewer`'s is. A failed load is tried again
 * by the next call.
 */
type PrefigureRenderers = typeof import("./doenet/prefigure");

let loaded: PrefigureRenderers | undefined;
let loading: Promise<PrefigureRenderers> | undefined;

/** The PreFigure renderers, if they have loaded: drawn with no suspense,
 * which React would hold back before it showed them. */
export function prefigureRenderers(): PrefigureRenderers | undefined {
    return loaded;
}

export function loadPrefigureRenderers(): Promise<PrefigureRenderers> {
    loading ??= import("./doenet/prefigure").then(
        (m) => (loaded = m),
        (e) => {
            loading = undefined;
            throw e;
        },
    );
    return loading;
}

/** Whether `source` may draw through PreFigure: a graph that names the
 * renderer, or a chart. */
export function mayDrawWithPrefigure(source: string): boolean {
    return /\bprefigure\b/i.test(source) || /<chart\b/.test(source);
}
