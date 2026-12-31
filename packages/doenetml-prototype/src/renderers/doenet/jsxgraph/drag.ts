/**
 * A reader's drag, named for the core (ADR 0120 A20, #3346): every move of
 * one drag carries the same `drag: { id }`, and its last `drag: { id, end:
 * true }`. While a drag is open the core holds every sort's order, and the
 * worker neither reports the state nor records an event; the end does both,
 * once, as the current core does for its transient moves.
 *
 * Two kinds of drag:
 * - on a board: the pointer goes down on it (`startBoardDrag`), each
 *   `move…` action sent until it comes up carries the drag, and as it comes
 *   up the last move is sent again with `end` (`endBoardDrag`). A press
 *   that moves nothing sends nothing.
 * - a control's (a graph control's slider), which marks its own moves
 *   `transient` and its last not: the first transient move opens a drag,
 *   the move that isn't transient ends it.
 *
 * A key's move (an arrow on a focused point) is neither: a plain move,
 * committed at once.
 */

type Args = Record<string, unknown>;
type Resend = (args: Args) => unknown;

let lastId = 0;

/** The board drag under way: its id and its last move, to send again. */
let boardDrag: {
    id: number;
    last: { resend: Resend; args: Args } | null;
} | null = null;

/** The open drag of each control, by the action it sends. */
const controlDrags = new Map<string, number>();

/** Whether an action moves something: `move` and every `move…`. */
function isMove(actionName: string): boolean {
    return actionName === "move" || /^move[A-Z]/.test(actionName);
}

/** The pointer went down on a board: a drag may start. */
export function startBoardDrag() {
    boardDrag = { id: ++lastId, last: null };
}

/** The pointer came up: the drag's last move is sent again, ending it. */
export function endBoardDrag() {
    const ended = boardDrag;
    boardDrag = null;
    if (ended?.last) {
        ended.last.resend({
            ...ended.last.args,
            drag: { id: ended.id, end: true },
        });
    }
}

/**
 * The args an action is sent with: a drag's move names its drag. `key`
 * says whose control it is; `resend` sends the same action again with
 * other args.
 */
export function withDrag(
    key: string,
    actionName: string,
    args: Args,
    resend: Resend,
): Args {
    if ("drag" in args) {
        return args;
    }
    if (typeof args.transient === "boolean") {
        const open = controlDrags.get(key);
        if (args.transient) {
            const id = open ?? ++lastId;
            controlDrags.set(key, id);
            return { ...args, drag: { id } };
        }
        if (open !== undefined) {
            controlDrags.delete(key);
            return { ...args, drag: { id: open, end: true } };
        }
        return args;
    }
    if (boardDrag && isMove(actionName)) {
        boardDrag.last = { resend, args };
        return { ...args, drag: { id: boardDrag.id } };
    }
    return args;
}

/** For tests: forget every drag. */
export function _resetDrags() {
    boardDrag = null;
    controlDrags.clear();
}
