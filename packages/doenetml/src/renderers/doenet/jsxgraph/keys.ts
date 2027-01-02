import type * as JSG from "jsxgraph";

/**
 * Hand a key pressed on a focused graph object to that object's `keydown`
 * handlers, as `DoenetViewer`'s board does (`JSXGraphRenderer.tsx`; #2927):
 * JSXGraph moves an object by the arrow keys itself but tells its handlers
 * of no key, so Enter, which clicks an object (`onClick`), would reach none.
 * An object's drawing is `<board id>_<object id>`.
 *
 * Returns what takes the listener off again.
 */
export function forwardKeys(board: JSG.Board): () => void {
    const container = (board as any).containerObj as HTMLElement | undefined;
    if (!container) {
        return () => {};
    }
    const prefix = `${container.id}_`;
    function forward(event: string, e: Event) {
        const id = (e.target as Element | null)?.id ?? "";
        if (!id.startsWith(prefix)) {
            return;
        }
        const object = (board as any).select(id.slice(prefix.length));
        object?.triggerEventHandlers?.([event], [e]);
    }
    const onKeyDown = (e: Event) => forward("keydown", e);
    const onFocusOut = (e: Event) => forward("keyfocusout", e);
    container.addEventListener("keydown", onKeyDown);
    container.addEventListener("focusout", onFocusOut);
    return () => {
        container.removeEventListener("keydown", onKeyDown);
        container.removeEventListener("focusout", onFocusOut);
    };
}
