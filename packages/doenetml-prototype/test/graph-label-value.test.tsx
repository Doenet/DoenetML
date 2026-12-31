// @vitest-environment jsdom
/**
 * A `<label>` placed in a graph (#3344), drawn as `DoenetViewer` draws it:
 * its text at its anchor, typeset when it holds math, placed against its
 * anchor as its `positionFromAnchor` says, and dragged with `moveLabel`.
 */
import "../src/index";
import React, { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { Provider } from "react-redux";
import { afterEach, beforeEach, describe, expect, test } from "vitest";
import JXG from "jsxgraph";
import type * as JSG from "jsxgraph";
import { GraphContext } from "../src/renderers/doenet/graph";
import {
    ValueInGraph,
    moveActionOf,
} from "../src/renderers/doenet/graph-value";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;
// jsdom has none; JSXGraph listens for printing through it.
window.matchMedia ??= (() => ({
    matches: false,
    addEventListener() {},
    removeEventListener() {},
    addListener() {},
    removeListener() {},
})) as unknown as typeof window.matchMedia;

let div: HTMLDivElement;
let host: HTMLDivElement;
let root: Root;
let board: JSG.Board;
beforeEach(() => {
    div = document.createElement("div");
    div.id = "board-" + Math.random().toString(36).slice(2);
    document.body.appendChild(div);
    board = JXG.JSXGraph.initBoard(div.id, {
        boundingBox: [-5, 5, 5, -5],
        axis: false,
        showNavigation: false,
        showCopyright: false,
    });
    host = document.createElement("div");
    document.body.appendChild(host);
    root = createRoot(host);
});
afterEach(() => {
    act(() => root.unmount());
    JXG.JSXGraph.freeBoard(board);
    div.remove();
    host.remove();
});

const store = {
    getState: () => ({ global: { renderingOnServer: false } }),
    subscribe: () => () => {},
    dispatch: () => Promise.resolve(),
} as any;

function drawLabel(props: Record<string, unknown>) {
    act(() =>
        root.render(
            <Provider store={store}>
                <GraphContext.Provider value={board}>
                    <ValueInGraph
                        node={
                            {
                                type: "element",
                                name: "label",
                                attributes: {},
                                children: [],
                                data: { id: 7, props },
                            } as any
                        }
                        ancestors=""
                    />
                </GraphContext.Provider>
            </Provider>,
        ),
    );
    return board.objectsList.filter(
        (o: any) => o.elType === "text" && o !== (board as any).infobox,
    ) as unknown as (JSG.Text & {
        plaintext?: string;
        htmlStr?: string;
    })[];
}

describe("a label placed in a graph", () => {
    test("is its text at its anchor, typeset when it holds math", () => {
        const [text] = drawLabel({
            value: "slope \\(m\\)",
            hasLatex: true,
            numericalAnchor: [1, 2],
            positionFromAnchor: "left",
            draggable: true,
        });
        expect(text).toBeDefined();
        expect(String(text.plaintext ?? text.htmlStr)).toBe("slope \\(m\\)");
        expect(text.visProp.usemathjax).toBe(true);
        expect([text.X(), text.Y()]).toEqual([1, 2]);
        expect(text.visProp.anchorx).toBe("right");
        expect(text.visProp.anchory).toBe("middle");
    });

    test("is plain text when it holds no math", () => {
        const [text] = drawLabel({
            value: "here",
            hasLatex: false,
            numericalAnchor: [0, 0],
        });
        expect(text.visProp.usemathjax).toBe(false);
    });

    test("is dragged with the current core's `moveLabel`", () => {
        expect(moveActionOf("label")).toBe("moveLabel");
        expect(moveActionOf("text")).toBe("moveText");
        expect(moveActionOf("number")).toBe("moveNumber");
        expect(moveActionOf("math")).toBe("moveMath");
    });
});
