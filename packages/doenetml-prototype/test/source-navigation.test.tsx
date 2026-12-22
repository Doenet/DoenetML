// @vitest-environment jsdom
import { describe, expect, it, vi } from "vitest";
import React from "react";
import { createRoot } from "react-dom/client";
import { act } from "react";
import {
    recordSourceNode,
    useSourceNavigation,
    type SourceNodes,
    type SourcePosition,
} from "../src/source-navigation";

(globalThis as any).IS_REACT_ACT_ENVIRONMENT = true;

const at = (start: number, end: number): SourcePosition => ({
    start: { line: 1, column: start + 1, offset: start },
    end: { line: 1, column: end + 1, offset: end },
});

// Source nodes 1..3: a section holding a p, and a p after it.
const nodePositions: Record<number, SourcePosition> = {
    1: at(0, 40),
    2: at(10, 25),
    3: at(50, 60),
};

function Harness(props: {
    nodes: SourceNodes;
    onSourcePositionClick?: (p: SourcePosition) => void;
    scrollToSourceOffset?: number | null;
}) {
    const [root, setRoot] = React.useState<HTMLElement | null>(null);
    useSourceNavigation({
        root,
        nodes: props.nodes,
        nodePosition: (node) => nodePositions[node],
        onSourcePositionClick: props.onSourcePositionClick,
        scrollToSourceOffset: props.scrollToSourceOffset,
    });
    return (
        <div className="doenet-document" ref={setRoot}>
            <section id="s">
                <p id="p1">
                    <span id="inner">one</span>
                </p>
            </section>
            <p id="p2">two</p>
        </div>
    );
}

function mount(element: React.ReactElement) {
    const host = document.createElement("div");
    document.body.appendChild(host);
    const root = createRoot(host);
    act(() => root.render(element));
    return { host, root };
}

function nodesFor() {
    const nodes: SourceNodes = new Map();
    recordSourceNode(nodes, "s", { data: { node: 1 } });
    recordSourceNode(nodes, "p1", { data: { node: 2 } });
    recordSourceNode(nodes, "p2", { data: { node: 3 } });
    // A generated element names no node, and is not recorded.
    recordSourceNode(nodes, "inner", { data: {} });
    return nodes;
}

describe("source navigation", () => {
    it("a Cmd/Ctrl+click reports the innermost recorded element's range", () => {
        const report = vi.fn();
        const { host, root } = mount(
            <Harness nodes={nodesFor()} onSourcePositionClick={report} />,
        );
        const inner = host.querySelector("#inner")!;
        act(() => {
            inner.dispatchEvent(
                new MouseEvent("click", { bubbles: true, ctrlKey: true }),
            );
        });
        expect(report).toHaveBeenCalledWith(at(10, 25));
        act(() => {
            host.querySelector("#p2")!.dispatchEvent(
                new MouseEvent("click", { bubbles: true, metaKey: true }),
            );
        });
        expect(report).toHaveBeenLastCalledWith(at(50, 60));
        act(() => root.unmount());
    });

    it("a plain click reports nothing", () => {
        const report = vi.fn();
        const { host, root } = mount(
            <Harness nodes={nodesFor()} onSourcePositionClick={report} />,
        );
        act(() => {
            host.querySelector("#inner")!.dispatchEvent(
                new MouseEvent("click", { bubbles: true }),
            );
        });
        expect(report).not.toHaveBeenCalled();
        act(() => root.unmount());
    });

    it("with no nodes recorded, a click reports nothing", () => {
        const report = vi.fn();
        const { host, root } = mount(
            <Harness nodes={new Map()} onSourcePositionClick={report} />,
        );
        act(() => {
            host.querySelector("#inner")!.dispatchEvent(
                new MouseEvent("click", { bubbles: true, ctrlKey: true }),
            );
        });
        expect(report).not.toHaveBeenCalled();
        act(() => root.unmount());
    });

    it("a source offset scrolls to the element written there", () => {
        const scrolled: string[] = [];
        const original = Element.prototype.scrollIntoView;
        Element.prototype.scrollIntoView = function (this: Element) {
            scrolled.push(this.id);
        };
        // jsdom lays nothing out: give each element a height, away from
        // the viewport's center, so the scroll is not skipped.
        const rect = Element.prototype.getBoundingClientRect;
        Element.prototype.getBoundingClientRect = () =>
            ({ top: 5000, height: 20, width: 100 }) as DOMRect;
        try {
            const nodes = nodesFor();
            const { root } = mount(
                <Harness nodes={nodes} scrollToSourceOffset={null} />,
            );
            act(() =>
                root.render(
                    <Harness nodes={nodes} scrollToSourceOffset={15} />,
                ),
            );
            // Inside the p: the p, the smallest element holding it.
            expect(scrolled).toEqual(["p1"]);
            act(() =>
                root.render(
                    <Harness nodes={nodes} scrollToSourceOffset={45} />,
                ),
            );
            // Between the section and the p after it: the following one.
            expect(scrolled).toEqual(["p1", "p2"]);
            act(() => root.unmount());
        } finally {
            Element.prototype.scrollIntoView = original;
            Element.prototype.getBoundingClientRect = rect;
        }
    });
});
