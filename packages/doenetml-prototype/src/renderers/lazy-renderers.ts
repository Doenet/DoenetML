/**
 * Renderers in chunks of their own, so a page whose document has none of
 * them fetches none of their code: one entry per renderer in
 * `LAZY_RENDERERS`, naming the module it is in and the tags of a source
 * that may draw it.
 *
 * A load of a source that names one of the tags starts loading the
 * renderer at once (`preloadRenderersFor`, from `dastThunks.setSource`,
 * and again for the expanded DAST, which may hold an external
 * document's), and the core's first view is shown only once the loads it
 * started have settled (`lazyRenderersSettled`, in
 * `coreThunks.retrieveDast`): the worker answers seconds after the chunk
 * arrives, so this holds nothing back, and a preloaded renderer draws on
 * the first frame it appears in, as one in the main chunk does.
 *
 * A renderer drawn with no load started (a tag the list doesn't name)
 * loads when first drawn, behind a boundary of its own, so the rest of the
 * document is drawn meanwhile. A failed load is tried again by the next
 * call.
 *
 * To make a renderer lazy: add its entry here, and in `renderers.ts` map
 * its tag to `lazyRenderer("<Name>")` in place of the component.
 */
import React from "react";
import type { DastRoot, DastRootContent } from "@doenet/parser";
import type { BasicComponent } from "./types";

type Entry = {
    /** The tags of a source that may draw the renderer: its own, and any
     * the core makes it from. */
    tags: readonly string[];
    load: () => Promise<BasicComponent<any>>;
};

export const LAZY_RENDERERS = {
    // MathQuill. An `<answer>` with no input of its own makes one, and a
    // `<matrixInput>` draws one in each cell.
    MathInput: {
        tags: ["mathInput", "answer", "matrixInput"],
        load: () =>
            import("./doenet/math-input").then(
                (m) => m.MathInput as BasicComponent<any>,
            ),
    },
    // react-select. An `<answer>` with choices makes one.
    ChoiceInput: {
        tags: ["choiceInput", "answer"],
        load: () =>
            import("./doenet/choice-input").then(
                (m) => m.ChoiceInput as BasicComponent<any>,
            ),
    },
} satisfies Record<string, Entry>;

export type LazyRendererName = keyof typeof LAZY_RENDERERS;

const NAMES = Object.keys(LAZY_RENDERERS) as LazyRendererName[];

const loaded = new Map<LazyRendererName, BasicComponent<any>>();
const loading = new Map<LazyRendererName, Promise<BasicComponent<any>>>();

/** Load the renderer `name` (once; again after a failure). */
export function loadLazyRenderer(
    name: LazyRendererName,
): Promise<BasicComponent<any>> {
    let promise = loading.get(name);
    if (!promise) {
        promise = LAZY_RENDERERS[name].load().then(
            (component) => {
                loaded.set(name, component);
                return component;
            },
            (e) => {
                loading.delete(name);
                throw e;
            },
        );
        loading.set(name, promise);
    }
    return promise;
}

/** Whether a tag of `tags` (as a source writes it, in any case) is one a
 * renderer is drawn for. */
function namesFor(has: (tag: string) => boolean): LazyRendererName[] {
    return NAMES.filter((name) =>
        LAZY_RENDERERS[name].tags.some((tag) => has(tag.toLowerCase())),
    );
}

/** Start loading every renderer `source` may draw. */
export function preloadRenderersFor(source: string) {
    const lower = source.toLowerCase();
    for (const name of namesFor((tag) =>
        new RegExp(`<${tag}\\b`).test(lower),
    )) {
        loadLazyRenderer(name).catch(() => {});
    }
}

/** Start loading every renderer `dast` may draw: an element of one of its
 * tags anywhere in it. */
export function preloadRenderersForDast(dast: DastRoot) {
    const tags = new Set<string>();
    const walk = (nodes: DastRootContent[]) => {
        for (const node of nodes) {
            if (node.type === "element") {
                tags.add(node.name.toLowerCase());
                walk(node.children);
            }
        }
    };
    walk(dast.children);
    for (const name of namesFor((tag) => tags.has(tag))) {
        loadLazyRenderer(name).catch(() => {});
    }
}

/** Once every load started so far has settled, loaded or not. Never
 * rejects. */
export async function lazyRenderersSettled(): Promise<void> {
    await Promise.allSettled([...loading.values()]);
}

/** Load every lazy renderer, for a render that can't wait on one, as a
 * server render's (`renderToString` draws a boundary's fallback). */
export async function loadAllLazyRenderers(): Promise<void> {
    await Promise.all(NAMES.map(loadLazyRenderer));
}

/**
 * The renderer `name` for the renderer map: drawn at once when it has
 * loaded, else once it loads, behind a boundary of its own.
 */
export function lazyRenderer(name: LazyRendererName): BasicComponent<any> {
    function Loaded(props: React.ComponentProps<BasicComponent<any>>) {
        const Component = loaded.get(name) ?? React.use(loadLazyRenderer(name));
        return React.createElement(Component, props);
    }
    Loaded.displayName = name;
    function Lazy(props: React.ComponentProps<BasicComponent<any>>) {
        // Its form is fixed when first drawn, so that a renderer that
        // loads meanwhile isn't drawn anew, losing its state (a field's
        // focus).
        const [Component] = React.useState(() => loaded.get(name));
        if (Component) return React.createElement(Component, props);
        return React.createElement(
            React.Suspense,
            { fallback: null },
            React.createElement(Loaded, props),
        );
    }
    Lazy.displayName = `Lazy(${name})`;
    return Lazy;
}
