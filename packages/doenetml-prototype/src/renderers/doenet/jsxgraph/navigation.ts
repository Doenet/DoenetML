import type * as JSG from "jsxgraph";

/**
 * A graph's navigation buttons (#3345), drawn as `DoenetViewer` draws them:
 * `-`, `o` and `+` (zoom out, reset, zoom in) in the navigation bar that
 * JSXGraph makes in the board, `<board id>_navigationbar`, each a
 * `JXG_navigation_button` span. A press doesn't reach the board under it,
 * so it doesn't start a pan or a drag.
 *
 * Returns what takes them out again.
 */
export function addNavigationButtons(board: JSG.Board): () => void {
    const container = (board as any).containerObj as HTMLElement | undefined;
    const bar = container?.ownerDocument.getElementById(
        `${container.id}_navigationbar`,
    );
    if (!bar) {
        return () => {};
    }

    const buttons: HTMLSpanElement[] = [];
    function stop(e: Event) {
        e.stopPropagation();
    }
    function button(label: string, onClick: () => void) {
        const span = bar!.ownerDocument.createElement("span");
        span.className = "JXG_navigation_button";
        span.setAttribute(
            "style",
            "color: var(--canvasText); opacity: 0.7; padding-left: 7px; padding-right: 7px;",
        );
        span.textContent = label;
        span.addEventListener("click", (e) => {
            e.stopPropagation();
            onClick();
        });
        for (const type of [
            "mouseup",
            "mousedown",
            "touchend",
            "touchstart",
            "pointerup",
            "pointerdown",
            "pointerleave",
        ]) {
            span.addEventListener(type, stop);
        }
        bar!.appendChild(span);
        buttons.push(span);
    }

    button("-", () => board.zoomOut());
    button("o", () => board.zoom100());
    button("+", () => board.zoomIn());

    return () => {
        for (const span of buttons) {
            span.remove();
        }
    };
}
