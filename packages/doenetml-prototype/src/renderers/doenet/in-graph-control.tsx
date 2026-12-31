import React from "react";
import { createPortal } from "react-dom";
import type * as JSG from "jsxgraph";
import { BasicComponent } from "../types";
import { GraphContext, GraphControlsContext, LAYER_OFFSETS } from "./graph";
import { positionOf, setPosition } from "./graph-value";
import {
    finite,
    isPoints,
    setFixed,
    setTextCoords,
    setVisible,
    useGraphObjects,
} from "./jsxgraph/use-graph-objects";
import { CLICK_SLOP_PX } from "./jsxgraph/drag";
import { onDrag } from "./jsxgraph/drag-object";
import { useCoreAction } from "./_core-action";
import { OnBoardContext } from "./on-board";
import { isHeld } from "./jsxgraph/style";

/** What an input placed in a graph is sent about its place in it. */
type Placement = {
    /** Where it is drawn, once its core places it (#4153). */
    numericalAnchor?: [number, number];
    /** Where it sits against its anchor (`center`, `upperright`, ...). */
    positionFromAnchor?: string;
    /** Whether a drag moves it. */
    draggable?: boolean;
    /** Held in place, whatever `draggable` says. */
    fixed?: boolean;
    fixLocation?: boolean;
};

/** Whether no drag moves it. */
function staysPut(placement: Placement): boolean {
    return isHeld(placement) || placement.draggable === false;
}

/**
 * An input placed in a graph. One its core places (`numericalAnchor`,
 * #4153) is drawn at its anchor, as DoenetViewer draws it: in a JSXGraph
 * html text there, which a drag moves (`moveInput`), with an empty span
 * left in its place in the page. One its core does not place is drawn as
 * it is in text among the graph's controls, over the board's corner. Not
 * drawn on the server, which has no board.
 */
export function inGraphControl<Data>(
    Component: BasicComponent<Data>,
    {
        dragsByPress = false,
        moveAction = "moveInput",
    }: {
        /** What it is drawn as may be a button: a press on it drags it, as
         * DoenetViewer's JSXGraph button, and is its click only if it
         * hardly moved. */
        dragsByPress?: boolean;
        /** The action a drag of it sends. */
        moveAction?: string;
    } = {},
): BasicComponent<Data> {
    function InGraphControl(props: React.ComponentProps<BasicComponent<Data>>) {
        const controls = React.useContext(GraphControlsContext);
        const placement = (props.node.data as { props?: Placement }).props;
        const control = (
            <OnBoardContext.Provider value={true}>
                <Component {...props} />
            </OnBoardContext.Provider>
        );
        if (placement && isPoints([placement.numericalAnchor])) {
            return (
                <AtAnchor
                    node={props.node}
                    placement={placement}
                    dragsByPress={dragsByPress}
                    moveAction={moveAction}
                >
                    {control}
                </AtAnchor>
            );
        }
        if (!controls) {
            return null;
        }
        return createPortal(
            <div className="graph-control">{control}</div>,
            controls,
        );
    }
    InGraphControl.displayName = `InGraph(${Component.displayName ?? Component.name})`;
    return InGraphControl;
}

/** What a press types in, or toggles, rather than drags. */
const FIELDS =
    "input, textarea, select, button, [contenteditable], .mq-editable-field";

/** What a press drags, where `dragsByPress`: a button, or a toggle button,
 * which is a label over its checkbox. */
const BUTTONS = "button, .doenet-button";

type AtAnchorMade = {
    objects: JSG.GeometryElement[];
    text: JSG.Text & {
        rendNode: HTMLElement;
        updateSize(): void;
        fullUpdate(): void;
    };
};

/** An input drawn at its anchor: in a JSXGraph html text that its core's
 * `numericalAnchor` places, made empty and filled by a portal. */
function AtAnchor({
    node,
    placement,
    dragsByPress,
    moveAction,
    children,
}: {
    node: { name: string; data: { id: number } };
    placement: Placement & { numericalAnchor?: [number, number] };
    dragsByPress: boolean;
    moveAction: string;
    children: React.ReactNode;
}) {
    const board = React.useContext(GraphContext);
    const send = useCoreAction(node.name, node.data.id);
    const [host, setHost] = React.useState<AtAnchorMade["text"] | null>(null);
    // Read by the press handler, made once.
    const held = React.useRef(false);
    held.current = staysPut(placement);

    useGraphObjects(board, placement, {
        source: node,
        ready: ({ numericalAnchor }) => isPoints([numericalAnchor]),
        create: (board, placement, resync) => {
            const text = board.create("text", [0, 0, ""], {
                ...positionOf(placement.positionFromAnchor),
                fixed: staysPut(placement),
                parse: false,
                display: "html",
                // Over a text placed on it, which would take its presses.
                layer: LAYER_OFFSETS.overText,
                highlight: false,
                // The input's text inherits it: the theme's, as in
                // `DoenetViewer`, not JSXGraph's black.
                strokeColor: "var(--canvasText)",
                highlightStrokeColor: "var(--canvasText)",
            }) as AtAnchorMade["text"];
            // A press in a field types in it: it does not reach the board,
            // which would start a drag. What is around a field (its label)
            // drags it, as JSXGraph's own inputs do. In the bubbling phase,
            // so the field has the press first.
            // A button's press, though, reaches the board, which drags it:
            // only once it has moved further than a click's slop is it
            // moved, and then its click is not taken. One that stays put
            // keeps its press: the board would pan under it.
            let pressedAt: [number, number] | null = null;
            let moved = false;
            text.rendNode.addEventListener("pointerdown", (e) => {
                if (!(e.target instanceof Element)) {
                    return;
                }
                if (
                    dragsByPress &&
                    !held.current &&
                    e.target.closest(BUTTONS)
                ) {
                    pressedAt = [e.clientX, e.clientY];
                    moved = false;
                    return;
                }
                pressedAt = null;
                if (e.target.closest(FIELDS)) {
                    e.stopPropagation();
                }
            });
            text.rendNode.addEventListener(
                "click",
                (e) => {
                    if (moved) {
                        moved = false;
                        e.preventDefault();
                        e.stopPropagation();
                    } else if (dragsByPress && e.target instanceof Element) {
                        // The board took the press, and with it the focus
                        // a browser gives a button that is clicked.
                        const button = e.target.closest<HTMLElement>(BUTTONS);
                        (button?.querySelector("input") ?? button)?.focus({
                            preventScroll: true,
                        });
                    }
                },
                true,
            );
            text.on("drag", (e: Event) => {
                if (pressedAt && !moved) {
                    // A key moves it at once: only a pointer has a slop.
                    moved =
                        !(e instanceof MouseEvent) ||
                        Math.abs(e.clientX - pressedAt[0]) > CLICK_SLOP_PX ||
                        Math.abs(e.clientY - pressedAt[1]) > CLICK_SLOP_PX;
                }
            });
            onDrag(text, [text], resync, ([[x, y]]) => {
                if (pressedAt && !moved) {
                    return;
                }
                send(moveAction, { x, y });
            });
            setHost(text);
            return { objects: [text], text };
        },
        update: (made, placement) => {
            const [x, y] = placement.numericalAnchor!;
            setFixed(made.text, staysPut(placement));
            setPosition(made.text, placement.positionFromAnchor);
            setVisible(made.text, finite(x, y));
            setTextCoords(made.text, x, y);
        },
    });

    // JSXGraph places a text against its anchor by its size, which it
    // measures when it draws it: measured again whenever the input in it
    // changes size.
    React.useLayoutEffect(() => {
        if (!host || typeof ResizeObserver === "undefined") {
            return;
        }
        const placeAgain = () => {
            host.updateSize();
            host.fullUpdate();
        };
        placeAgain();
        const observer = new ResizeObserver(placeAgain);
        observer.observe(host.rendNode);
        return () => observer.disconnect();
    }, [host]);

    // Its place in the page, as in production: the board draws the rest.
    return (
        <>
            <span />
            {host && host.rendNode.isConnected
                ? createPortal(children, host.rendNode)
                : null}
        </>
    );
}
