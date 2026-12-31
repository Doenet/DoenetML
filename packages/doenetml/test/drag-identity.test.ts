/**
 * A reader's drag, named for the core (ADR 0120 A20, #3346): a board
 * drag's moves carry its id and its end sends the last move again with
 * `end`; a control's transient moves open one and its committed move ends
 * it; a key's move, and anything not a move, carries none.
 */
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
    _resetDrags,
    endBoardDrag,
    startBoardDrag,
    withDrag,
} from "../src/renderers/doenet/jsxgraph/drag";

beforeEach(() => _resetDrags());

describe("a drag's moves", () => {
    it("on a board carry one id, and its end sends the last move again", () => {
        const resend = vi.fn();
        startBoardDrag();
        const first = withDrag("1:move", "move", { x: 1, y: 2 }, resend);
        const second = withDrag("1:move", "move", { x: 3, y: 4 }, resend);
        const id = (first.drag as { id: number }).id;
        expect(first.drag).toEqual({ id });
        expect(second.drag).toEqual({ id });
        endBoardDrag();
        expect(resend).toHaveBeenCalledExactlyOnceWith({
            x: 3,
            y: 4,
            drag: { id, end: true },
        });

        // The next drag is another.
        startBoardDrag();
        const next = withDrag("1:move", "move", { x: 0, y: 0 }, resend);
        expect((next.drag as { id: number }).id).not.toBe(id);
    });

    it("send nothing at the end of a press that moved nothing", () => {
        const resend = vi.fn();
        startBoardDrag();
        expect(withDrag("1:switchPoint", "switchPoint", {}, resend)).toEqual(
            {},
        );
        endBoardDrag();
        expect(resend).not.toHaveBeenCalled();
    });

    it("by a key name no drag", () => {
        expect(withDrag("1:move", "move", { x: 1, y: 2 }, vi.fn())).toEqual({
            x: 1,
            y: 2,
        });
    });

    it("of a control open a drag while transient and end it when not", () => {
        const a = withDrag(
            "2:movePoint",
            "movePoint",
            { transient: true },
            vi.fn(),
        );
        const b = withDrag(
            "2:movePoint",
            "movePoint",
            { transient: true },
            vi.fn(),
        );
        const id = (a.drag as { id: number }).id;
        expect(b.drag).toEqual({ id });
        expect(
            withDrag("2:movePoint", "movePoint", { transient: false }, vi.fn())
                .drag,
        ).toEqual({ id, end: true });
        // A committed move with no drag open is a plain one.
        expect(
            withDrag("2:movePoint", "movePoint", { transient: false }, vi.fn())
                .drag,
        ).toBeUndefined();
    });
});
