// @vitest-environment jsdom
import { describe, expect, it, vi } from "vitest";
import React from "react";
import { createRoot } from "react-dom/client";
import { act } from "react";
import {
    recordBoardObjectsSource,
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

describe("source navigation on a graph's board", () => {
    // Source nodes: a graph at 0..40 holding a point at 10..25, and a
    // copy of the graph (`$g`) at 50..52, which holds the same point.
    const positions: Record<number, SourcePosition> = {
        1: at(0, 40),
        2: at(10, 25),
        4: at(50, 52),
    };

    function Boards(props: { onClick: (p: SourcePosition) => void }) {
        const [root, setRoot] = React.useState<HTMLElement | null>(null);
        const nodes = React.useMemo(
            () =>
                new Map([
                    ["g", 1],
                    ["g2", 4],
                ]),
            [],
        );
        useSourceNavigation({
            root,
            nodes,
            nodePosition: (node) => positions[node],
            onSourcePositionClick: props.onClick,
        });
        // As JSXGraph draws them: each board's objects in its shared SVG,
        // as `<board id>_<object id>`, with no html id of the element.
        return (
            <div className="doenet-document" ref={setRoot}>
                <div id="g">
                    <div id="board1" className="jxgbox">
                        <svg id="board1-svg">
                            <ellipse id="board1_jxgP" />
                            <ellipse id="board1_jxgOther" />
                        </svg>
                        <div id="board1_jxgPLabel">P</div>
                    </div>
                </div>
                <div id="g2">
                    <div id="board2" className="jxgbox">
                        <svg>
                            <ellipse id="board2_jxgP" />
                        </svg>
                    </div>
                </div>
            </div>
        );
    }

    function cmdClick(id: string) {
        act(() => {
            document
                .getElementById(id)!
                .dispatchEvent(
                    new MouseEvent("click", { bubbles: true, metaKey: true }),
                );
        });
    }

    it("a point reports its own range, its label too; a copy's reports the copy", () => {
        const onClick = vi.fn();
        const { host, root } = mount(<Boards onClick={onClick} />);
        const forget1 = recordBoardObjectsSource(
            document.getElementById("board1"),
            [{ id: "jxgP", label: { id: "jxgPLabel" } }],
            2,
        );
        recordBoardObjectsSource(
            document.getElementById("board2"),
            [{ id: "jxgP" }],
            2,
        );

        cmdClick("board1_jxgP");
        expect(onClick).toHaveBeenLastCalledWith(positions[2]);
        cmdClick("board1_jxgPLabel");
        expect(onClick).toHaveBeenLastCalledWith(positions[2]);
        // Something on the board no element noted: the graph.
        cmdClick("board1_jxgOther");
        expect(onClick).toHaveBeenLastCalledWith(positions[1]);
        // The copy holds the point, but wasn't written around it.
        cmdClick("board2_jxgP");
        expect(onClick).toHaveBeenLastCalledWith(positions[4]);

        // A press beside the point, on the board, where JSXGraph's hit test
        // reaches it: the point; where it doesn't, the graph.
        let near = true;
        const board = { getMousePosition: () => [5, 5] };
        const forgetNear = recordBoardObjectsSource(
            document.getElementById("board1"),
            [
                {
                    id: "jxgQ",
                    elType: "point",
                    board,
                    hasPoint: () => near,
                },
            ],
            2,
        );
        cmdClick("board1-svg");
        expect(onClick).toHaveBeenLastCalledWith(positions[2]);
        near = false;
        cmdClick("board1-svg");
        expect(onClick).toHaveBeenLastCalledWith(positions[1]);
        forgetNear();

        // Once the point is gone, its board reports the graph.
        forget1();
        cmdClick("board1_jxgP");
        expect(onClick).toHaveBeenLastCalledWith(positions[1]);

        act(() => root.unmount());
        host.remove();
    });
});
