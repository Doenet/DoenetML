import { useElementId } from "../utils";
import React from "react";
import { useDescription } from "./_description";
import { GraphErrorsContext } from "./_graph-errors";
import { useMathJaxOutOfTabOrder } from "@doenet/doenetml-editor/mathjax-tab-order.js";
import { createPortal } from "react-dom";
import {
    type DrawnLabel,
    standTextsOnTheirBottom,
    syncAxisLabel,
} from "./jsxgraph/label";
import {
    type GraphDisplay,
    displayOf,
    noAxes,
    syncAxes,
    syncMinorTicks,
} from "./jsxgraph/axes";
import { addNavigationButtons } from "./jsxgraph/navigation";
import { forwardKeys } from "./jsxgraph/keys";
import {
    endBoardDrag,
    startBoardDrag,
    trackBoardPointer,
} from "./jsxgraph/drag";
import * as JSG from "jsxgraph";
import { JSXGraph } from "jsxgraph";
import { BasicComponent } from "../types";
import "./graph.css";
import { Element } from "../element";
import { GraphPropsInText } from "@doenet/doenetml-worker";
import { arrayEq } from "../../utils/array";
import {
    GraphWithControls,
    type GraphControlsProps,
    hasGraphControls,
    useAvailableWidth,
} from "./graph-controls/layout";
import { useCoreAction } from "./_core-action";
import { sizeToCss } from "./_size";

(window as any).JSG = JSG;

export const GraphContext = React.createContext<JSG.Board | null>(null);

/**
 * Where a graph's HTML controls go: the inputs placed in it, drawn over the
 * board's corner until a core sends where each is anchored. Null on the
 * server and before the graph mounts, when they are not drawn.
 */
export const GraphControlsContext = React.createContext<HTMLElement | null>(
    null,
);

/**
 * Which layer each type of element is to be drawn on. These layers determine what shows up on top of what.
 *
 *  NOTE: there can be at most 10 different layer offsets,
 *  given that the DoenetML layer is multiplied by 10 and added to these offsets
 */
export const LAYER_OFFSETS = {
    base: 0,
    image: 1,
    line: 2,
    vertex: 3,
    controlPoint: 4,
    point: 5,
    text: 6,
    /** An input, a button and an object's own label, over the texts of
     * layer 0: JSXGraph's own layer for a text, which `DoenetViewer`
     * leaves them at. */
    overText: 9,
};

type GraphData = {
    props: GraphPropsInText & GraphDisplay & GraphLayout & AxisLabels;
};

/** Its axes' labels (#3344): their text, `""` for none, whether it holds
 * LaTeX, and where each sits; the current core's names. */
type AxisLabels = {
    xLabel?: string;
    xLabelHasLatex?: boolean;
    xLabelPosition?: string;
    yLabel?: string;
    yLabelHasLatex?: boolean;
    yLabelPosition?: string;
    yLabelAlignment?: string;
};

/** How a graph is laid out and what it lets a student do (#3345), as the
 * graph sends it; a graph sent without them is laid out as before. */
type GraphLayout = {
    /** Its width: pixels when `isAbsolute`, else a percent of the line. */
    width?: { size: number; isAbsolute: boolean };
    /** Width over height. */
    aspectRatio?: number;
    /** `left`, `center` or `right`, when it is a block. */
    horizontalAlign?: string;
    /** `block`, or `inline` in the line of text. */
    displayMode?: string;
    showBorder?: boolean;
    showNavigation?: boolean;
    /** A pan or a zoom is refused. */
    fixAxes?: boolean;
    /** What it shows, for a screen reader, when a core sends it. */
    shortDescription?: string;
    /** It leads a list item, drawn beside the item's number. */
    renderInlineForListItem?: boolean;
    /** Hidden from screen readers (DoenetViewer's `decorative`). */
    decorative?: boolean;
    /** Its own `<description>` (`useDescription`, #2927). */
    descriptionElementId?: number;
    /** Its controls panel (#3345): see `GraphControlsProps`. */
    addControls?: GraphControlsProps["addControls"];
    controlsPosition?: GraphControlsProps["controlsPosition"];
    graphicalDescendantsForControls?: GraphControlsProps["graphicalDescendantsForControls"];
};

/** The style of a graph's board, as `DoenetViewer`'s `GraphFrame` gives
 * it: its width and ratio (425 pixels and square when a core doesn't say),
 * no wider than the line, its border, 12 pixels above and below, and the
 * canvas colors. */
export function graphBoxStyle(props: GraphLayout): React.CSSProperties {
    const width = props.width;
    const style: React.CSSProperties = {
        width: (width && width.size > 0 && sizeToCss(width)) || "425px",
        aspectRatio:
            props.aspectRatio !== undefined &&
            Number.isFinite(props.aspectRatio) &&
            props.aspectRatio > 0
                ? String(props.aspectRatio)
                : "1",
        maxWidth: "100%",
        border:
            props.showBorder === false ? "none" : "2px solid var(--canvasText)",
        marginBottom: "12px",
        // None leading a list item, beside its number, as DoenetViewer's.
        marginTop: props.renderInlineForListItem ? "0px" : "12px",
        backgroundColor: "var(--canvas)",
        color: "var(--canvasText)",
    };
    return style;
}

/** The style of the box around a graph, as `DoenetViewer`'s `GraphFrame`
 * gives it: in the line of text, or a block aligned left, center or
 * right. */
export function graphPlacementStyle(props: GraphLayout): React.CSSProperties {
    if (props.displayMode === "inline") {
        return { display: "inline-block", verticalAlign: "middle" };
    }
    const align = ["left", "center", "right"].includes(
        props.horizontalAlign ?? "",
    )
        ? props.horizontalAlign
        : "center";
    return { display: "flex", justifyContent: align };
}
type BoundingBox = [x1: number, y1: number, x2: number, y2: number];

/**
 * A graph inside a graph draws no board of its own: its children are drawn
 * on the board of the graph it is in, after an empty `<span>` that carries
 * its id, as `DoenetViewer`'s `graph.tsx` does with `haveGraphParent`.
 */
export const GraphInGraph: BasicComponent<GraphData> = ({ node, htmlId }) => {
    const childIds = node.children
        .filter((n) => typeof n === "object" && "id" in n)
        .map((n) => (n as { id: number }).id);
    return (
        <>
            <span id={htmlId} />
            {childIds.map((id) => (
                <Element key={id} id={id} constraint="graph" />
            ))}
        </>
    );
};

/**
 * A graph: made anew, its board with it, when its controls panel comes or
 * goes (`addControls` from a reference). The board's element sits deeper in
 * the page beside a panel, so React replaces it, and a board draws only in
 * the element it was made in.
 */
export const Graph: BasicComponent<GraphData> = (props) => (
    <GraphWithBoard
        key={hasGraphControls(props.node.data.props) ? "controls" : "alone"}
        {...props}
    />
);

/**
 * A finger that starts on an empty place of a board that isn't panned scrolls
 * the page, as it would beside the board: on a phone a graph is as wide as
 * the page, and two in a row would hold it. One that starts on an object
 * JSXGraph drags, which it takes from a distance, drags only that object.
 * Returns what ends it.
 */
function scrollPageFromEmptyBoard(board: JSG.Board, element: HTMLElement) {
    // JSXGraph sets the element's own style at each touch (graph.css).
    element.classList.add("scrolls-page");
    // After JSXGraph's `pointerdown`, which has chosen what to drag.
    const keepDrag = (event: TouchEvent) => {
        if (board.mode !== board.BOARD_MODE_NONE && event.cancelable) {
            event.preventDefault();
        }
    };
    element.addEventListener("touchstart", keepDrag, { passive: false });
    return () => {
        element.classList.remove("scrolls-page");
        element.removeEventListener("touchstart", keepDrag);
    };
}

const GraphWithBoard: BasicComponent<GraphData> = ({ node, htmlId }) => {
    // The board is the element named as the graph, as `DoenetViewer`'s is,
    // so JSXGraph names its parts after it (`<id>_navigationbar`).
    const boardId = useElementId(htmlId);
    const boardRef = React.useRef<HTMLDivElement>(null);
    // Its labels' math is part of the picture, not a tab stop.
    useMathJaxOutOfTabOrder(boardRef);
    const [board, setBoard] = React.useState<JSG.Board | null>(null);
    const previousBoundingBox = React.useRef<BoundingBox | null>(null);
    // While the board's canvas is resized to its box (below).
    const resizing = React.useRef(false);
    const [controls, setControls] = React.useState<HTMLDivElement | null>(null);
    // Where what is drawn over the board goes once JSXGraph has made it:
    // an element in the board, since JSXGraph empties the board's element
    // when it starts.
    const [overBoard, setOverBoard] = React.useState<HTMLElement | null>(null);

    const send = useCoreAction("graph", node.data.id);
    const fixAxes = Boolean(node.data.props.fixAxes);

    React.useLayoutEffect(() => {
        if (!boardRef.current) {
            return;
        }

        const boundingBox: BoundingBox = [
            node.data.props.xMin,
            node.data.props.yMax,
            node.data.props.xMax,
            node.data.props.yMin,
        ];
        previousBoundingBox.current = boundingBox;

        JSG.Options.navbar.highlightFillColor = "var(--canvasText)";
        JSG.Options.navbar.strokeColor = "var(--canvasText)";
        const board = JSXGraph.initBoard(boardRef.current, {
            axis: false,
            grid: false,
            showNavigation: false,
            showCopyright: false,
            boundingBox: boundingBox,
            // A graph whose axes are fixed is neither panned nor zoomed.
            pan: { enabled: !fixAxes, needShift: false },
            zoom: { wheel: !fixAxes, needShift: true },
            // Sometimes needed to keep the board from continually expanding
            resize: { enabled: false, throttle: 100 },
            renderer: "svg",
        });
        board.options.text.display = "internal";
        standTextsOnTheirBottom(board);
        // An object's label is drawn in the board's SVG, on JSXGraph's
        // layer for texts: painted last, it is over an image or a filled
        // shape of any `layer` (graph.painting-order).
        const { svgRoot, layer } = board.renderer as unknown as {
            svgRoot: SVGElement;
            layer: SVGElement[];
        };
        svgRoot.appendChild(layer[LAYER_OFFSETS.overText]);

        board.on("boundingbox", () => {
            // A resize of the canvas is not the reader's pan or zoom.
            if (resizing.current) return;
            const newBoundingBox = board.getBoundingBox();
            const [xMin, yMax, xMax, yMin] = newBoundingBox;

            // look for a change in bounding box that isn't due to round-off error
            const xScale = Math.abs(xMax - xMin);
            const yScale = Math.abs(yMax - yMin);
            const diffs = newBoundingBox.map((v, i) =>
                Math.abs(v - (previousBoundingBox.current?.[i] ?? 0)),
            );
            const eps = 1e-12;
            if (
                diffs[0] / xScale > eps ||
                diffs[1] / yScale > eps ||
                diffs[2] / xScale > eps ||
                diffs[3] / yScale > eps
            ) {
                previousBoundingBox.current = newBoundingBox;

                send("changeBoundingBox", { xMin, xMax, yMin, yMax });
            }
        });

        const over = boardRef.current.ownerDocument.createElement("div");
        over.className = "graph-over-board";
        boardRef.current.appendChild(over);
        setOverBoard(over);
        setBoard(board);
        const stopForwardingKeys = forwardKeys(board);
        // A pointer's drag on the board, which its moves name (#3346).
        board.on("down", startBoardDrag);
        board.on("move", trackBoardPointer);
        board.on("up", endBoardDrag);

        return () => {
            stopForwardingKeys();
            board.off("down", startBoardDrag);
            board.off("move", trackBoardPointer);
            board.off("up", endBoardDrag);
            over.remove();
            board.off("boundingbox");
        };
    }, [boardRef]);

    const boundingBox: BoundingBox = [
        node.data.props.xMin,
        node.data.props.yMax,
        node.data.props.xMax,
        node.data.props.yMin,
    ];

    // Once drawn, not while drawing: what follows the board's bounds (a point
    // drawn at the edge it is past) is told, and draws itself again.
    React.useLayoutEffect(() => {
        if (
            !board ||
            (previousBoundingBox.current &&
                arrayEq(boundingBox, previousBoundingBox.current))
        ) {
            return;
        }
        // Noted first: the board tells of any change of its bounds, and one the
        // core made is no pan or zoom to send back to it.
        previousBoundingBox.current = boundingBox;
        board.setBoundingBox(boundingBox);
        // seem to need to call fullUpdate to get the ticks correct
        board.fullUpdate();
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [board, ...boundingBox]);

    const props = node.data.props;

    // Its size: the board's box follows its width and ratio (a width from
    // an input the reader types in) and the room the page has (a phone
    // turned, a panel of controls moved above the board), but JSXGraph, made
    // with no resize of its own (it kept growing), keeps the canvas it was
    // made with, and the ticks it laid out for it, until told. Told once a
    // change is drawn, keeping its bounds, as a board made at that size
    // draws it.
    const box = graphBoxStyle(props);
    const boxKey = `${box.width}|${box.aspectRatio}`;
    const fitBoard = React.useCallback(() => {
        const element = boardRef.current;
        if (!board || !element) return;
        const { clientWidth: width, clientHeight: height } = element;
        // One not shown now has no size, and keeps the one it had.
        if (!width || !height) return;
        if (width === board.canvasWidth && height === board.canvasHeight) {
            return;
        }
        resizing.current = true;
        try {
            board.resizeContainer(width, height, true, true);
            if (previousBoundingBox.current) {
                board.setBoundingBox(previousBoundingBox.current);
            }
            board.fullUpdate();
        } finally {
            resizing.current = false;
        }
    }, [board]);
    React.useLayoutEffect(fitBoard, [fitBoard, boxKey]);
    React.useEffect(() => {
        const element = boardRef.current;
        if (!element || typeof ResizeObserver !== "function") return;
        const observer = new ResizeObserver(fitBoard);
        observer.observe(element);
        return () => observer.disconnect();
    }, [fitBoard]);

    // Its axes and grid (#3345): each axis made, remade or removed as what
    // it shows changes, and a grid of its own spacings.
    const drawnAxes = React.useRef(noAxes());
    const display = displayOf(props);
    const displayKey = JSON.stringify(display);
    // Its axes' labels, drawn on the axes as they are now, and drawn
    // again on an axis made anew.
    const xDrawn = React.useRef<DrawnLabel & { on?: unknown }>({ key: null });
    const yDrawn = React.useRef<DrawnLabel & { on?: unknown }>({ key: null });
    const labelsKey = JSON.stringify([
        props.xLabel,
        props.xLabelHasLatex,
        props.xLabelPosition,
        props.yLabel,
        props.yLabelHasLatex,
        props.yLabelPosition,
        props.yLabelAlignment,
    ]);
    React.useEffect(() => {
        if (!board) return;
        syncAxes(board, drawnAxes.current, display);
        const { x, y } = drawnAxes.current;
        for (const [axis, drawn, label] of [
            [
                x,
                xDrawn.current,
                {
                    text: props.xLabel ?? "",
                    hasLatex: Boolean(props.xLabelHasLatex),
                    position: props.xLabelPosition,
                },
            ],
            [
                y,
                yDrawn.current,
                {
                    text: props.yLabel ?? "",
                    hasLatex: Boolean(props.yLabelHasLatex),
                    position: props.yLabelPosition,
                    alignment: props.yLabelAlignment,
                },
            ],
        ] as const) {
            if (drawn.on !== axis) {
                drawn.on = axis;
                drawn.key = null;
            }
            if (axis) {
                syncAxisLabel(axis, drawn, axis === x ? "x" : "y", label);
            }
        }
        board.fullUpdate();
    }, [board, displayKey, labelsKey]);

    // Its axes' minor ticks, 3 or 4 as the scale reads best, as
    // DoenetViewer's, set again when an axis or the region it shows changes.
    React.useEffect(() => {
        if (board) syncMinorTicks(board, drawnAxes.current);
    });

    // Whether a pan or a zoom is refused, as it changes.
    React.useEffect(() => {
        if (!board) return;
        const attr = (board as any).attr;
        if (attr?.pan) attr.pan.enabled = !fixAxes;
        if (attr?.zoom) attr.zoom.wheel = !fixAxes;
        if (fixAxes && boardRef.current) {
            return scrollPageFromEmptyBoard(board, boardRef.current);
        }
    }, [board, fixAxes]);

    const elementChildrenIds = React.useMemo(
        () =>
            node.children
                .filter((n) => typeof n === "object" && "id" in n)
                .map((n) => (n as any).id) as number[],
        [node.children],
    );

    // Navigation buttons, unless they are turned off or the axes are fixed.
    const showNavigation = (props.showNavigation ?? true) && !fixAxes;
    React.useEffect(() => {
        if (!board || !showNavigation) return;
        return addNavigationButtons(board);
    }, [board, showNavigation]);
    const inline = props.displayMode === "inline";
    const { descriptionId, description } = useDescription(
        props,
        htmlId,
        undefined,
        !inline,
    );

    // The box the inputs placed in it are drawn in (`InGraphControl`
    // portals them there), in the board once it is made, over what JSXGraph
    // draws; before that (on a server), beside it.
    const containerRef = React.useRef<HTMLDivElement | null>(null);
    const availableWidth = useAvailableWidth(containerRef);
    const controlsBox = (
        <div className="graph-controls" ref={setControls}></div>
    );
    // The errors written in it, drawn after it (`GraphErrorsContext`), in
    // a box made only while it has some.
    const [errorsBox, setErrorsBox] = React.useState<HTMLDivElement | null>(
        null,
    );
    const [errorCount, setErrorCount] = React.useState(0);
    const registerError = React.useCallback(() => {
        setErrorCount((n) => n + 1);
        return () => setErrorCount((n) => n - 1);
    }, []);
    const errors = React.useMemo(
        () => ({ box: errorsBox, register: registerError }),
        [errorsBox, registerError],
    );

    // As `DoenetViewer`'s `GraphFrame` and `JSXGraphRenderer` draw it: the
    // placement, `<id>-container`; the description, `<id>-description`;
    // and the board, `<id>` itself, `jxgbox`, which JSXGraph draws in, its
    // children's anchors after it. The inputs placed in it are in the board,
    // over what JSXGraph draws, as `DoenetViewer`'s are.
    // Its board, and what is drawn in it and after it.
    const content = (
        <>
            <div
                className="jxgbox"
                id={boardId}
                ref={boardRef}
                style={graphBoxStyle(props)}
                // Coordinates and mathematical notation stay left-to-right in
                // a right-to-left language, as in `DoenetViewer`.
                dir="ltr"
            ></div>
            {overBoard ? createPortal(controlsBox, overBoard) : controlsBox}
            <GraphErrorsContext.Provider value={errors}>
                <GraphContext.Provider value={board}>
                    <GraphControlsContext.Provider value={controls}>
                        {elementChildrenIds.map((id) => (
                            <Element key={id} id={id} constraint="graph" />
                        ))}
                    </GraphControlsContext.Provider>
                </GraphContext.Provider>
            </GraphErrorsContext.Provider>
        </>
    );
    // A graph with a controls panel is a group, as `DoenetViewer`'s is.
    const withControls = hasGraphControls(props);
    // DoenetViewer's: an image named by its short description (empty when
    // it has none), a group with controls, nothing a screen reader sees
    // when decorative. Until the core sends `decorative`, an undescribed
    // graph gets no role, so a decorative one is not an unnamed image.
    const knowsDecorative = typeof props.decorative === "boolean";
    const role = withControls
        ? "group"
        : props.decorative
          ? undefined
          : props.shortDescription || knowsDecorative
            ? "img"
            : undefined;
    const ariaLabel = props.decorative
        ? undefined
        : knowsDecorative
          ? (props.shortDescription ?? "")
          : props.shortDescription || undefined;

    return (
        <>
            <div
                style={graphPlacementStyle(props)}
                id={htmlId ? `${htmlId}-container` : undefined}
                ref={containerRef}
            >
                <div
                    style={
                        inline
                            ? {
                                  display: "inline-flex",
                                  alignItems: "start",
                                  width: "100%",
                              }
                            : { maxWidth: "100%" }
                    }
                >
                    <div
                        id={htmlId ? `${htmlId}-description` : undefined}
                        // Named for a screen reader only when a core sends what
                        // it shows; an image with no name is an axe violation.
                        role={role}
                        aria-label={ariaLabel}
                        // Written out, as DoenetViewer's is (until `decorative`).
                        aria-hidden={props.decorative === true}
                        style={{ maxWidth: "100%" }}
                        aria-details={descriptionId}
                    >
                        <GraphWithControls
                            htmlId={boardId}
                            props={props}
                            availableWidth={availableWidth}
                        >
                            {content}
                        </GraphWithControls>
                    </div>
                    {description}
                </div>
            </div>
            {errorCount > 0 ? (
                <div
                    id={htmlId ? `${htmlId}-errors` : undefined}
                    ref={setErrorsBox}
                />
            ) : null}
        </>
    );
};
