import type { DoenetInstance } from "./instance";

/** A request the document refused, as the reader is told of it: at the
 * element they acted on, for a moment (ADR 0120 step D). Never an error
 * box and never a diagnostic: a refusal is kept nowhere. */
export type RefusalNote = {
    /** The element, as the tree numbers it; absent for none. */
    component?: number;
    code: string;
    message: string;
    reason: string;
};

/** How long a note is shown, ms. */
export const REFUSAL_NOTE_MS = 6000;

/** The notes shown in one document, and who is waiting on each element's. */
export type RefusalNotes = {
    /** Show what a call refused, replacing an element's earlier note. */
    show(notes: RefusalNote[]): void;
    /** Take every note down: a new document numbers its own elements. */
    clear(): void;
    /** The note shown at `id` now, if any. */
    get(id: number): RefusalNote | undefined;
    subscribe(id: number, wake: () => void): () => void;
};

const byInstance = new WeakMap<DoenetInstance, RefusalNotes>();

export function refusalNotes(instance: DoenetInstance): RefusalNotes {
    const known = byInstance.get(instance);
    if (known) return known;
    const shown = new Map<
        number,
        { note: RefusalNote; timer: ReturnType<typeof setTimeout> }
    >();
    const listeners = new Map<number, Set<() => void>>();
    const wake = (id: number) => {
        for (const listener of [...(listeners.get(id) ?? [])]) listener();
    };
    const notes: RefusalNotes = {
        show(refused) {
            for (const note of refused) {
                // A note about no element has nowhere to be shown.
                if (note.component === undefined) continue;
                const id = note.component;
                const earlier = shown.get(id);
                if (earlier) clearTimeout(earlier.timer);
                const timer = setTimeout(() => {
                    if (shown.get(id)?.note === note) {
                        shown.delete(id);
                        wake(id);
                    }
                }, REFUSAL_NOTE_MS);
                shown.set(id, { note, timer });
                wake(id);
            }
        },
        clear() {
            const ids = [...shown.keys()];
            for (const { timer } of shown.values()) clearTimeout(timer);
            shown.clear();
            ids.forEach(wake);
        },
        get: (id) => shown.get(id)?.note,
        subscribe(id, listener) {
            let set = listeners.get(id);
            if (!set) listeners.set(id, (set = new Set()));
            set.add(listener);
            return () => {
                set.delete(listener);
                if (set.size === 0) listeners.delete(id);
            };
        },
    };
    byInstance.set(instance, notes);
    return notes;
}
