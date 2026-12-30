// @vitest-environment jsdom
/**
 * MathJax's output on a graph's board is kept out of the tab order, as
 * `DoenetViewer`'s graph keeps it, and JSXGraph's own stops are left.
 */
import React, { act } from "react";
import { createRoot } from "react-dom/client";
import { describe, expect, test } from "vitest";
import { useMathJaxOutOfTabOrder } from "@doenet/doenetml-editor/mathjax-tab-order.js";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

function Board() {
    const ref = React.useRef<HTMLDivElement>(null);
    useMathJaxOutOfTabOrder(ref);
    return <div ref={ref} id="board" />;
}

describe("math on a board", () => {
    test("is not a tab stop, now or when typeset later; JSXGraph's stops stay", async () => {
        const host = document.createElement("div");
        document.body.appendChild(host);
        const root = createRoot(host);
        await act(async () => root.render(<Board />));
        const board = host.querySelector("#board")!;
        // Math typeset after mount, beside a point JSXGraph made focusable.
        board.innerHTML =
            '<mjx-container tabindex="0"></mjx-container><svg><ellipse tabindex="0"></ellipse></svg>';
        await act(async () => {
            await new Promise((resolve) => setTimeout(resolve, 0));
        });
        expect(
            board.querySelector("mjx-container")!.getAttribute("tabindex"),
        ).toBe("-1");
        expect(board.querySelector("ellipse")!.getAttribute("tabindex")).toBe(
            "0",
        );
        // MathJax's explorer putting its stop back is undone too.
        board.querySelector("mjx-container")!.setAttribute("tabindex", "0");
        await act(async () => {
            await new Promise((resolve) => setTimeout(resolve, 0));
        });
        expect(
            board.querySelector("mjx-container")!.getAttribute("tabindex"),
        ).toBe("-1");
        act(() => root.unmount());
        host.remove();
    });
});
