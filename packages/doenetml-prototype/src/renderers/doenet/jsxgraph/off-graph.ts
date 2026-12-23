import React from "react";
import type * as JSG from "jsxgraph";

/**
 * Where a graph object sits against the edges of its board (#2921), as
 * `DoenetViewer`'s `offGraphIndicators.ts`: a point off the board is drawn
 * at its edge as a triangle pointing the way it went, and a drag keeps what
 * it moves just inside the board.
 */

/** For each coordinate, the side of the board it went off, as drawn: -1
 * for left or bottom, 1 for right or top, else 0 (a flipped axis
 * included). */
export type Sides = [number, number];

/** The board's limits, smallest first, and whether an axis is flipped. */
export function effectiveBox(board: JSG.Board) {
    let [xMin, yMax, xMax, yMin] = board.getBoundingBox();
    const flippedX = xMax < xMin;
    const flippedY = yMax < yMin;
    if (flippedX) [xMin, xMax] = [xMax, xMin];
    if (flippedY) [yMin, yMax] = [yMax, yMin];
    return { flippedX, flippedY, xMin, xMax, yMin, yMax };
}

/** The board's limits brought in by `buffer` of its width and height. */
function inset(board: JSG.Board, buffer: number) {
    const { flippedX, flippedY, xMin, xMax, yMin, yMax } = effectiveBox(board);
    const dx = (xMax - xMin) * buffer;
    const dy = (yMax - yMin) * buffer;
    return {
        flippedX,
        flippedY,
        xMin: xMin + dx,
        xMax: xMax - dx,
        yMin: yMin + dy,
        yMax: yMax - dy,
    };
}

/**
 * Where to draw a point at (`x`, `y`): off the board it is drawn at the
 * edge, 1% inside, and `sides` says which edge, as
 * `characterizeOffGraphPoint`. A coordinate that is not a number is left
 * as it is.
 */
export function placeOnBoard(
    x: number,
    y: number,
    board: JSG.Board,
): { x: number; y: number; sides: Sides } {
    const box = inset(board, 0.01);
    const sides: Sides = [0, 0];
    if (!Number.isFinite(x) || !Number.isFinite(y)) {
        return { x, y, sides };
    }
    if (x < box.xMin) {
        sides[0] = box.flippedX ? 1 : -1;
        x = box.xMin;
    } else if (x > box.xMax) {
        sides[0] = box.flippedX ? -1 : 1;
        x = box.xMax;
    }
    if (y < box.yMin) {
        sides[1] = box.flippedY ? 1 : -1;
        y = box.yMin;
    } else if (y > box.yMax) {
        sides[1] = box.flippedY ? -1 : 1;
        y = box.yMax;
    }
    return { x, y, sides };
}

/** Whether `sides` say the point is off the board. */
export function isOff(sides: Sides): boolean {
    return sides[0] !== 0 || sides[1] !== 0;
}

/** The face of a marker off the board on `sides`: a triangle pointing to
 * the edge it went off, as `normalizePointStyle`; else `face`. */
export function indicatorFace(face: string, sides: Sides): string {
    if (sides[1] === -1) return "triangledown";
    if (sides[1] === 1) return "triangleup";
    if (sides[0] === -1) return "triangleleft";
    if (sides[0] === 1) return "triangleright";
    return face;
}

/** (`x`, `y`) kept just inside the board, 1% from its edges, as a drag of
 * a point in `DoenetViewer` is. */
export function clampToBoard(
    x: number,
    y: number,
    board: JSG.Board,
): [number, number] {
    const box = inset(board, 0.01);
    return [
        Math.min(box.xMax, Math.max(box.xMin, x || 0)),
        Math.min(box.yMax, Math.max(box.yMin, y || 0)),
    ];
}

/** The corner of the board on `sides`, 1% inside. */
function cornerOf(board: JSG.Board, sides: Sides): [number, number] {
    const box = inset(board, 0.01);
    const xs = box.flippedX ? -1 : 1;
    const ys = box.flippedY ? -1 : 1;
    return [
        sides[0] * xs === 1 ? box.xMax : box.xMin,
        sides[1] * ys === 1 ? box.yMax : box.yMin,
    ];
}

/**
 * Where to draw the marker of a circle that is wholly off the board, as
 * `DoenetViewer`'s `placeCircleOffGraphIndicator`: at the edge nearest the
 * circle, or at the corner past which it lies, with the sides it is off;
 * `null` while any of the circle is on the board.
 */
export function placeCircleIndicator(
    [cx, cy]: [number, number],
    r: number,
    board: JSG.Board,
): { x: number; y: number; sides: Sides } | null {
    if (![cx, cy, r].every(Number.isFinite)) return null;
    const center = placeOnBoard(cx, cy, board);
    if (!isOff(center.sides)) return null;
    const box = inset(board, 0.01);
    const xs = box.flippedX ? -1 : 1;
    const ys = box.flippedY ? -1 : 1;
    // Back from the center toward the board by the radius: past one edge,
    // the circle's nearest point; past a corner, its bounding square's.
    const nearest = placeOnBoard(
        cx - center.sides[0] * xs * r,
        cy - center.sides[1] * ys * r,
        board,
    );
    if (center.sides[0] === 0 || center.sides[1] === 0) {
        return isOff(nearest.sides) ? nearest : null;
    }
    if (isOff(nearest.sides)) {
        const [x, y] = cornerOf(board, center.sides);
        return { x, y, sides: center.sides };
    }
    // The square reaches the board; whether the arc facing it does too.
    const [xEdge, yEdge] = cornerOf(board, center.sides);
    const yOnEdge =
        cy - ys * center.sides[1] * Math.sqrt(r ** 2 - (xEdge - cx) ** 2);
    const sign = center.sides[1] * ys;
    if (yOnEdge * sign > yEdge * sign) {
        return { x: xEdge, y: yEdge, sides: center.sides };
    }
    return null;
}

/**
 * Draw the component again when a pan or a zoom moves the board's edges
 * and `moved` says that changes where it is drawn (an object off the
 * board, or one that was): its edge marker follows the edge.
 */
export function useRedrawOnBoxChange(
    board: JSG.Board | null,
    moved: (board: JSG.Board) => boolean,
) {
    const [, redraw] = React.useReducer((n: number) => n + 1, 0);
    const latest = React.useRef(moved);
    latest.current = moved;
    React.useEffect(() => {
        if (!board) return;
        const onBox = () => {
            if (latest.current(board)) redraw();
        };
        board.on("boundingbox", onBox);
        return () => {
            board.off("boundingbox", onBox);
        };
    }, [board]);
}
