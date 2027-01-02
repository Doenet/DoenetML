import React from "react";
import * as JSG from "jsxgraph";
import {
    type DrawnLabel,
    type GraphLabelProps,
    type LabelKind,
    syncLabel,
} from "./label";
import {
    applyStyle,
    labelColor,
    markerColor,
    strokeColor,
    type StyleProps,
    type StyleTargets,
} from "./style";
import { isBoardPressed, pressMoved } from "./drag";
import { showCoordsOfDragged } from "./drag-object";
import { keepInOrder, settleOrder } from "./painting-order";
import { recordBoardObjectsSource } from "../../../source-navigation";
import { useAppSelector } from "../../../state/hooks";
import { darkModeSelector } from "../../../state/redux-slices/global";

/** The boards whose redraws are held until the end of the current task,
 * each with whether the hold suspended its updates. */
const held = new Map<JSG.Board, boolean>();

/**
 * Hold `board`'s redraws until the end of the current task, so every
 * element a render or a core update changes costs one redraw of the board
 * between them, not one each: call it before an element makes or changes
 * its objects. A redraw draws every object on the board, and JSXGraph
 * redraws the board as each object is made, so a board of n objects cost
 * n² object redraws to load (#2862, criterion 6: the SIR document's board,
 * 1,235 objects, took 6 s). The board's updates are suspended meanwhile,
 * and its one full update at the end brings every object up to date; a
 * board in the middle of its own update is only redrawn. A board removed
 * in the meantime is not drawn.
 */
export function holdRedraws(board: JSG.Board) {
    if (held.has(board)) {
        return;
    }
    const b = board as JSG.Board & {
        isSuspendedUpdate?: boolean;
        inUpdate?: boolean;
    };
    const suspends = !b.isSuspendedUpdate && !b.inUpdate;
    if (suspends) {
        board.suspendUpdate();
    }
    held.set(board, suspends);
    queueMicrotask(() => {
        held.delete(board);
        if (board.containerObj?.isConnected === false) {
            return;
        }
        settleOrder(board);
        if (suspends && b.isSuspendedUpdate) {
            board.unsuspendUpdate();
        } else {
            board.updateRenderer();
        }
    });
}

/** What a graph element made on its board. */
export type GraphObjects = {
    /** Every object made, each before the objects it is built on: removed
     * with the element, in this order. */
    objects: JSG.GeometryElement[];
};

/**
 * Keep a graph element's JSXGraph objects for the life of the component.
 * `create` makes them once the board exists and the props can be drawn;
 * `update` brings them in step with the props on every render, after which
 * the board is redrawn (once for all the elements that changed,
 * `holdRedraws`); they are removed when the element is, and made anew
 * when `remake` changes (a polygon's number of vertices).
 *
 * `ready` says whether the props can be drawn: an element that arrives
 * without the props its renderer needs (a core that sends another shape for
 * them) draws nothing, as an element with no renderer does.
 *
 * `create` is handed `resync`, which draws the latest props again: after a
 * drag the core may have refused or snapped the move while JSXGraph already
 * moved the object, so on `up` it is put back where the props say. During
 * the drag `onDrag` does the same at every move (#5902).
 *
 * `label` names the object that carries the element's label, how it is
 * placed and the element's color when it sends no style: after each update
 * its label is brought in step with the props' `labelForGraph` (#3344).
 *
 * `style` names the objects the element's style is drawn on (#2921): after
 * each update they are drawn in the props' `selectedStyle`, in the light
 * theme or the dark one, and what a drag moves is fixed when the props say
 * it is held in place (`fixed`, `fixLocation`, `movable`; #3292).
 *
 * Returned is the ref of the element's anchor, the `<span>` it draws in the
 * page: what it draws on the board is painted in the order of the anchors
 * (`painting-order.ts`).
 */
export function useGraphObjects<T extends GraphObjects, P>(
    board: JSG.Board | null,
    props: P,
    {
        ready,
        create,
        update,
        remake,
        label,
        style,
        source,
    }: {
        ready: (props: P) => boolean;
        create: (board: JSG.Board, props: P, resync: () => void) => T;
        update: (made: T, props: P) => void;
        remake?: unknown;
        label?: {
            of: (made: T) => JSG.GeometryElement;
            kind: LabelKind;
            color: string;
        };
        style?: (made: T, props: P) => StyleTargets;
        /** The element, whose source node (`data.node`) the editor's
         * click-to-navigate reports for the objects it draws. */
        source?: unknown;
    },
): React.RefObject<HTMLSpanElement | null> {
    const anchor = React.useRef<HTMLSpanElement>(null);
    const made = React.useRef<T | null>(null);
    const drawnLabel = React.useRef<DrawnLabel>({ key: null });
    const darkMode = useAppSelector(darkModeSelector);
    const updateWithLabel = (objects: T, current: P) => {
        update(objects, current);
        const styled = current as StyleProps;
        if (style) {
            applyStyle(style(objects, current), styled, darkMode);
        }
        if (label) {
            const own =
                (label.kind === "point"
                    ? markerColor(styled.selectedStyle, darkMode)
                    : strokeColor(styled.selectedStyle, darkMode)) ??
                label.color;
            syncLabel(
                label.of(objects),
                drawnLabel.current,
                label.kind,
                current as GraphLabelProps,
                own,
                labelColor(
                    { ...styled, applyStyleToLabel: false },
                    own,
                    darkMode,
                ),
            );
        }
    };
    const latest = React.useRef(props);
    latest.current = props;
    const latestSource = React.useRef<unknown>(undefined);
    latestSource.current = (source as { data?: { node?: unknown } } | undefined)
        ?.data?.node;
    const isReady = ready(props);

    React.useEffect(() => {
        if (!board || !isReady) {
            return;
        }
        const draw = () => {
            if (made.current && ready(latest.current)) {
                holdRedraws(board);
                updateWithLabel(made.current, latest.current);
            }
        };
        holdRedraws(board);
        const objects = create(board, latest.current, draw);
        made.current = objects;
        drawnLabel.current = { key: null };
        draw();
        const forgetSource = recordBoardObjectsSource(
            (board as any).containerObj,
            objects.objects,
            latestSource.current,
        );
        const forgetPlace = anchor.current
            ? keepInOrder(board, anchor.current, objects.objects)
            : undefined;
        return () => {
            forgetPlace?.();
            forgetSource();
            made.current = null;
            for (const o of objects.objects) {
                board.removeObject(o);
            }
        };
    }, [board, isReady, remake]);

    if (board && made.current && isReady) {
        holdRedraws(board);
        updateWithLabel(made.current, props);
        showCoordsOfDragged(board, made.current.objects);
    }
    return anchor;
}

/** Whether `value` is a list of points, of `n` of them when given. */
export function isPoints(
    value: unknown,
    n?: number,
): value is [number, number][] {
    return (
        Array.isArray(value) &&
        (n === undefined || value.length === n) &&
        value.every((p) => Array.isArray(p) && p.length === 2)
    );
}

/** Whether every coordinate is a finite number. */
export function finite(...values: number[]) {
    return values.every(Number.isFinite);
}

/** Where a point is. */
export function xy(p: JSG.Point): [number, number] {
    return [p.X(), p.Y()];
}

/** Put a point at `(x, y)`; drawn by the next redraw. */
export function setCoords(p: JSG.Point, x: number, y: number) {
    p.coords.setCoordinates(JSG.COORDS_BY_USER, [1, x, y]);
    refresh(p);
}

/** Put a text (a label) at `(x, y)`, where its anchor is; drawn by the
 * next redraw. */
export function setTextCoords(t: JSG.Text, x: number, y: number) {
    t.coords.setCoordinates(JSG.COORDS_BY_USER, [1, x, y]);
    // A drag of a text starts from its `actualCoords` (the board takes the
    // pointer's offset from them), which JSXGraph keeps only when it moves
    // the text itself: left at where it was made, a drag jumps the text
    // by that much.
    (
        t as JSG.Text & { actualCoords?: JSG.Coords }
    ).actualCoords?.setCoordinates(JSG.COORDS_BY_USER, [1, x, y]);
    refresh(t);
}

/** Bring an object's derived state up to date (it is drawn by the next
 * redraw). */
export function refresh(o: JSG.GeometryElement) {
    o.needsUpdate = true;
    o.update();
}

/** Shade an object's inside (`filled`), or leave it at `otherwise`. A
 * filled object whose style gives its fill's opacity (`styled`) is shaded
 * by its style (`applyStyle`), and left to it here. */
export function setFilled(
    o: JSG.GeometryElement,
    filled: boolean,
    otherwise = 0,
    styled = false,
) {
    if (filled && styled) return;
    const fillOpacity = filled ? 0.3 : otherwise;
    if (o.getAttribute("fillOpacity") !== fillOpacity) {
        o.setAttribute({ fillOpacity, highlightFillOpacity: fillOpacity });
    }
}

/** Let a drag move an object, or not. */
export function setFixed(o: JSG.GeometryElement, fixed: boolean) {
    if (o.getAttribute("fixed") !== fixed) {
        o.setAttribute({ fixed });
    }
}

/** Show or hide an object. */
export function setVisible(o: JSG.GeometryElement, visible: boolean) {
    if (o.getAttribute("visible") !== visible) {
        o.setAttribute({ visible });
    }
}

/** Call `handler` when `o` is clicked: pressed and let go with the pointer
 * hardly moved, whatever it was moving (an endpoint dragged is no click of
 * its segment), or, focused, given Enter, as `DoenetViewer` takes Enter on
 * a graph object for its click (#2927). The board hands an object its keys
 * (`forwardKeys`). */
export function onClick(o: JSG.GeometryElement, handler: (e: unknown) => void) {
    o.on("keydown", (e: Event) => {
        if ((e as KeyboardEvent).key === "Enter") {
            handler(e);
        }
    });
    o.on("up", (e: unknown) => {
        if (!pressMoved()) {
            handler(e);
        }
    });
}

/** The arguments of a click or a focus: the id of the gesture it is of, by
 * which the core presses once what waits on several objects under the
 * pointer (#3346). A key reaches the focused object alone, and is of no
 * gesture, as `DoenetViewer`'s. */
export function gestureArgs(e: unknown): { gestureId?: number } {
    const { type, timeStamp } = (e ?? {}) as Partial<Event>;
    return typeof timeStamp === "number" && !type?.startsWith("key")
        ? { gestureId: timeStamp }
        : {};
}

/** Sends a click's or a focus's action. */
type Send = (actionName: string, args: { gestureId?: number }) => unknown;

/** `send` once for one event, which JSXGraph hands to every object under
 * the pointer: a segment and its endpoint are one element. */
function oncePerEvent(send: (args: { gestureId?: number }) => unknown) {
    let last: unknown;
    return (e: unknown) => {
        if (e !== undefined && e === last) return;
        last = e;
        send(gestureArgs(e));
    };
}

/** Send the core `actionName` (`pointClicked`, `lineClicked`, …) when one
 * of `objects`, an element's own, is clicked (#3346): what waits on a click
 * of the element (`triggerWhenObjectsClicked`) acts. Returned is what adds
 * more of the element's objects, whose press with one of the first is one. */
export function sendClicked(
    objects: JSG.GeometryElement[],
    send: Send,
    actionName: string,
) {
    const once = oncePerEvent((args) => send(actionName, args));
    const add = (more: JSG.GeometryElement[]) => {
        for (const o of more) {
            onClick(o, once);
        }
    };
    add(objects);
    return add;
}

/** Send the core `actionName` (`pointFocused`, …) when one of `objects`,
 * an element's own, is pressed, or focused by a key (JSXGraph's `hit`), as
 * `DoenetViewer` does (#5903): what waits on its focus
 * (`triggerWhenObjectsFocused`) acts. The focus a press itself gives the
 * drawing is that press's. Returned is what adds more objects, as
 * `sendClicked`'s. */
export function sendFocused(
    objects: JSG.GeometryElement[],
    send: Send,
    actionName: string,
) {
    const once = oncePerEvent((args) => send(actionName, args));
    const add = (more: JSG.GeometryElement[]) => {
        for (const o of more) {
            o.on("down", once);
            o.on("hit", (e: unknown) => {
                if (!isBoardPressed()) {
                    once(e);
                }
            });
        }
    };
    add(objects);
    return add;
}
