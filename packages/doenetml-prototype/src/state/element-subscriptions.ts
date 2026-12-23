import type { DoenetStore, RootState } from "./store";

/**
 * Each rendered element's own subscription to the store: an `Element`
 * is woken only when what it draws from changed, not on every update.
 * With a subscription per element through `useSelector`, every update
 * ran every rendered element's selectors: on a page of 43,000 elements,
 * about 12 ms an update for a keystroke that changed one.
 *
 * One store listener compares the elements before and after an update
 * and bumps the version of each element whose object changed (the
 * reducer keeps every other element's identity, `applyElementUpdates`).
 * Every element is woken when the document arrives or goes, and when the
 * render mode changes; an error box also when the diagnostics change, as
 * its "Found on line N." is read from them.
 */
export type ElementSubscriptions = {
    subscribe(id: number, wake: () => void): () => void;
    /** Changes whenever the element `id` is to render again. */
    version(id: number): number;
};

const byStore = new WeakMap<DoenetStore, ElementSubscriptions>();

export function elementSubscriptions(store: DoenetStore): ElementSubscriptions {
    const known = byStore.get(store);
    if (known) return known;

    const listeners = new Map<number, Set<() => void>>();
    // An element's version is the document's generation, bumped when
    // every element is to render again, plus its own count of changes.
    // Both only grow, so the sum changes whenever either does. Every
    // changed element is counted, woken or not, so one that changed
    // between its render and its subscription is still seen.
    const changes: number[] = [];
    let generation = 0;
    let before: RootState = store.getState();

    store.subscribe(() => {
        const after = store.getState();
        const was = before.dast.flatDastRoot;
        const now = after.dast.flatDastRoot;
        const modeChanged =
            before.global.renderMode !== after.global.renderMode;
        before = after;
        if (
            modeChanged ||
            (was.elements.length === 0) !== (now.elements.length === 0)
        ) {
            generation++;
            for (const set of [...listeners.values()])
                for (const wake of [...set]) wake();
            return;
        }
        const diagnostics = was.diagnostics !== now.diagnostics;
        if (!diagnostics && was.elements === now.elements) return;
        const woken: number[] = [];
        const n = Math.max(was.elements.length, now.elements.length);
        for (let id = 0; id < n; id++) {
            const element = now.elements[id];
            if (
                was.elements[id] !== element ||
                (diagnostics && element?.type === "error")
            ) {
                changes[id] = (changes[id] ?? 0) + 1;
                if (listeners.has(id)) woken.push(id);
            }
        }
        for (const id of woken)
            for (const wake of [...listeners.get(id)!]) wake();
    });

    const subscriptions: ElementSubscriptions = {
        subscribe(id, wake) {
            let set = listeners.get(id);
            if (!set) listeners.set(id, (set = new Set()));
            set.add(wake);
            return () => {
                set.delete(wake);
                if (set.size === 0) listeners.delete(id);
            };
        },
        version: (id) => generation + (changes[id] ?? 0),
    };
    byStore.set(store, subscriptions);
    return subscriptions;
}

const globalByStore = new WeakMap<
    DoenetStore,
    (wake: () => void) => () => void
>();

/**
 * A subscription to the store's `global` slice only (whether it renders on
 * a server, the dark mode, the render mode): woken when that slice
 * changes, which is at most when the host changes the dark mode, not on
 * each update of the document's elements (`useAppSelector`).
 */
export function globalSubscription(
    store: DoenetStore,
): (wake: () => void) => () => void {
    const known = globalByStore.get(store);
    if (known) return known;
    const listeners = new Set<() => void>();
    let before = store.getState().global;
    store.subscribe(() => {
        const after = store.getState().global;
        if (after === before) return;
        before = after;
        for (const wake of [...listeners]) wake();
    });
    const subscribe = (wake: () => void) => {
        listeners.add(wake);
        return () => {
            listeners.delete(wake);
        };
    };
    globalByStore.set(store, subscribe);
    return subscribe;
}
