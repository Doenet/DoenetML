/**
 * Renderers in chunks of their own, so a page whose document has none of
 * them fetches none of their code.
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
 * A renderer drawn with no load started (a tag no entry names) loads when
 * first drawn, behind a boundary of its own, so the rest of the document
 * is drawn meanwhile. A failed load is tried again by the next call.
 *
 * To make a renderer lazy, write its entry in the renderer map
 * (`renderers.ts`) as `lazyRenderer("<Export>", () => import("<its module>"))`,
 * and take its module out of `doenet/index.ts`'s exports, so that no
 * import from `./doenet` brings it back into the main chunk (the
 * package's `check:size` fails when something does). The map's tags it is drawn for are its tags
 * (`registerLazyTags`); `alsoFor` adds those of elements the core makes
 * it for.
 */
import React from "react";
import type { DastRoot, DastRootContent } from "@doenet/parser";
import type { BasicComponent } from "./types";

type Entry = {
    /** The tags of a source that may draw the renderer, in lower case:
     * those the map draws it for, and any the core makes it from. */
    tags: Set<string>;
    load: () => Promise<BasicComponent<any>>;
};

/** Every lazy renderer, by the name of its module's export. */
export const LAZY_RENDERERS: Record<string, Entry> = {};

const components = new Map<string, BasicComponent<any>>();
const nameOf = new WeakMap<object, string>();

const loaded = new Map<string, BasicComponent<any>>();
const loading = new Map<string, Promise<BasicComponent<any>>>();

/** Load the renderer `name` (once; again after a failure). */
export function loadLazyRenderer(name: string): Promise<BasicComponent<any>> {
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
function namesFor(has: (tag: string) => boolean): string[] {
    return Object.keys(LAZY_RENDERERS).filter((name) =>
        [...LAZY_RENDERERS[name].tags].some(has),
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
    await Promise.all(Object.keys(LAZY_RENDERERS).map(loadLazyRenderer));
}

/**
 * The renderer `name`, the export of that name of the module `load`
 * imports, for the renderer map: drawn at once when it has loaded, else
 * once it loads, behind a boundary of its own. One component per name,
 * however many entries draw it.
 */
export function lazyRenderer(
    name: string,
    load: () => Promise<Record<string, unknown>>,
    { alsoFor = [] }: { alsoFor?: readonly string[] } = {},
): BasicComponent<any> {
    const entry = (LAZY_RENDERERS[name] ??= {
        tags: new Set(),
        load: () =>
            load().then((module) => {
                const component = module[name];
                if (!component) {
                    throw new Error(`Its module has no renderer ${name}`);
                }
                return component as BasicComponent<any>;
            }),
    });
    for (const tag of alsoFor) entry.tags.add(tag.toLowerCase());
    let component = components.get(name);
    if (!component) {
        component = lazyComponent(name);
        components.set(name, component);
        nameOf.set(component, name);
    }
    return component;
}

/** Record the tags `map` draws a lazy renderer for as that renderer's. */
export function registerLazyTags(map: Record<string, { component: unknown }>) {
    for (const [tag, { component }] of Object.entries(map)) {
        const name = nameOf.get(component as object);
        if (name) LAZY_RENDERERS[name].tags.add(tag.toLowerCase());
    }
}

function lazyComponent(name: string): BasicComponent<any> {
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
