import * as JSG from "jsxgraph";

/** Where something is, in the graph's coordinates. */
export type Position = [number, number];

/** What an object is placed by: a point, a text, an image. */
type Placed = JSG.GeometryElement & {
    coords: JSG.Coords;
    X(): number;
    Y(): number;
};

/** The point whose coordinates show as it is dragged, and whether a key
 * moves it (a pointer's drag ends with an `up`; a key's has no end). */
let dragged: { object: JSG.GeometryElement; byKey: boolean } | null = null;

/**
 * Send the moves of a drag of `o`, which is placed by `points` (itself, or
 * the points it is built on), and draw it, all the while, only where the
 * core puts it (#5902), as `DoenetViewer` does: JSXGraph has moved it under
 * the pointer by the time it tells of a drag, so at each move it is put
 * back (`resync`) where the last props say, and moves when the core's
 * answer changes them.
 *
 * `move` is handed where the drag asks for each of `points`: as far from
 * where it was when the pointer went down as the pointer now is from there,
 * never from where it is drawn, or a slow drag on a grid, each step put
 * back, would never leave its first grid point. It may return where it
 * asked for in the end (kept on the board). An arrow key's moves add up in
 * the same way until the core moves the object.
 */
export function onDrag(
    o: JSG.GeometryElement,
    points: JSG.GeometryElement[],
    resync: () => void,
    move: (asked: Position[]) => Position[] | void,
    /** Which of `points` is sure to move with `o`, whose own drag
     * JSXGraph may do by some of them alone (a polygon's side). */
    lead = 0,
) {
    const placed = points as Placed[];
    const where = () => placed.map((p): Position => [p.X(), p.Y()]);
    let press: {
        pointerId: unknown;
        at: [number, number];
        from: [number, number][];
    } | null = null;
    // What the last move asked for, and where the core had it then.
    let asked: Position[] | null = null;
    let seen: Position[] = [];

    o.on("down", (e: unknown) => {
        asked = null;
        press = isPointer(e)
            ? {
                  pointerId: e.pointerId,
                  at: pointerOn(o.board, e),
                  from: placed.map((p) => [
                      p.coords.scrCoords[1],
                      p.coords.scrCoords[2],
                  ]),
              }
            : null;
    });
    o.on("drag", (e: unknown) => {
        const now = where();
        resync();
        const drawn = where();
        let next: Position[];
        if (isPointer(e) && points[0] === o) {
            // JSXGraph puts it at the pointer, wherever it was drawn.
            next = now;
        } else if (isPointer(e) && press?.pointerId === e.pointerId) {
            const [x, y] = pointerOn(o.board, e);
            const [dx, dy] = [x - press!.at[0], y - press!.at[1]];
            next = press!.from.map(([sx, sy]) => {
                const { usrCoords } = new JSG.Coords(
                    JSG.COORDS_BY_SCREEN,
                    [sx + dx, sy + dy],
                    o.board,
                );
                return [usrCoords[1], usrCoords[2]];
            });
        } else {
            const [dx, dy] = [0, 1].map((k) => now[lead][k] - drawn[lead][k]);
            const from = asked && same(drawn, seen) ? asked : drawn;
            next = from.map(([x, y]) => [x + dx, y + dy]);
        }
        seen = drawn;
        asked = move(next) ?? next;
        if (points[0] === o) {
            dragged = { object: o, byKey: !isPointer(e) };
            o.board.updateInfobox(o);
        }
    });
    o.on("up", () => {
        if (dragged?.object === o) dragged = null;
        resync();
    });
}

/** The core moved one of `objects`: the coordinates shown beside it, when
 * it is the point being dragged, are its new ones. */
export function showCoordsOfDragged(
    board: JSG.Board,
    objects: JSG.GeometryElement[],
) {
    if (!dragged || !objects.includes(dragged.object)) return;
    board.updateInfobox(dragged.object);
    if (dragged.byKey) dragged = null;
}

/** Whether a drag is a pointer's, not a key's. */
function isPointer(e: unknown): e is PointerEvent {
    return typeof (e as PointerEvent | undefined)?.clientX === "number";
}

/** Where a pointer is on the board, in pixels from its corner. */
function pointerOn(board: JSG.Board, e: PointerEvent): [number, number] {
    return (board as any).getMousePosition(e);
}

function same(a: Position[], b: Position[]): boolean {
    return (
        a.length === b.length &&
        a.every(([x, y], i) => Object.is(x, b[i][0]) && Object.is(y, b[i][1]))
    );
}
