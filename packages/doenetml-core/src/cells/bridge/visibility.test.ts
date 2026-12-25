/**
 * The visibility clock (CORE-REQUESTS row 136): the current core's
 * `VisibilityTracker` timings over the cells core's totals. The core here
 * is a stand-in keeping the totals as `document/visibility.rs` does; the
 * viewer numbers components 100 more than the core does, so the clock's
 * renumbering shows.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { EventBody } from "./events";
import {
    VISIBILITY_SEND_MS,
    VISIBILITY_SUSPEND_MS,
    VisibilityClock,
    type VisibilityCore,
} from "./visibility";

const DOCUMENT = 0;
const P = 3;
/** A type the current core doesn't measure (an `<m>`). */
const M = 4;
const ID = (comp: number) => comp + 100;

/** The core's totals, as `document/visibility.rs` keeps them. */
function fakeCore(): VisibilityCore {
    const visible = new Map<number, number>();
    const pending = new Map<number, number>();
    let lastSent: number | undefined;
    let suspended = false;
    const from = (begin: number) =>
        lastSent === undefined ? begin : Math.max(lastSent, begin);
    const take = (now: number) => {
        const totals = new Map(pending);
        pending.clear();
        for (const [comp, begin] of visible) {
            totals.set(
                comp,
                (totals.get(comp) ?? 0) + (now - from(begin)) / 1000,
            );
        }
        lastSent = now;
        const result: Record<string, number> = {};
        for (const [comp, s] of totals) {
            if (Math.round(s) !== 0) result[comp] = Math.round(s);
        }
        if (Object.keys(result).length === 0) return undefined;
        return JSON.stringify({
            verb: "isVisible",
            object: { componentIdx: DOCUMENT, componentType: "document" },
            result,
        });
    };
    return {
        record_visibility(comp, isVisible, now) {
            if (comp === M) return false;
            if (isVisible) {
                if (!visible.has(comp)) visible.set(comp, now);
            } else if (visible.has(comp)) {
                const begin = visible.get(comp)!;
                visible.delete(comp);
                pending.set(
                    comp,
                    (pending.get(comp) ?? 0) + (now - from(begin)) / 1000,
                );
            }
            return true;
        },
        take_visibility_event_json: take,
        suspend_visibility_json(now) {
            if (suspended) return undefined;
            suspended = true;
            return take(now);
        },
        resume_visibility(now) {
            if (suspended) {
                suspended = false;
                lastSent = now;
            }
        },
    };
}

function setup() {
    const core = fakeCore();
    const sent: EventBody[] = [];
    const clock = new VisibilityClock(
        {
            core: () => core,
            componentOf: (id) => id - 100,
            idOf: ID,
            documentId: () => ID(DOCUMENT),
        },
        (event) => sent.push(event),
    );
    return { clock, sent };
}

/** The `isVisible` event the current core sends, as the viewer numbers
 * components. */
const isVisible = (result: Record<number, number>): EventBody => ({
    verb: "isVisible",
    object: { componentIdx: ID(DOCUMENT), componentType: "document" },
    result,
});

describe("the visibility clock", () => {
    beforeEach(() => {
        vi.useFakeTimers();
        vi.setSystemTime(0);
    });
    afterEach(() => {
        vi.useRealTimers();
    });

    it("sends a minute after the document is first on screen, then every minute", () => {
        const { clock, sent } = setup();
        clock.recordChange(ID(DOCUMENT), { isVisible: true });
        clock.recordChange(ID(P), { isVisible: true });
        vi.advanceTimersByTime(VISIBILITY_SEND_MS - 1);
        expect(sent).toEqual([]);
        vi.advanceTimersByTime(1);
        expect(sent).toEqual([isVisible({ [ID(DOCUMENT)]: 60, [ID(P)]: 60 })]);
        // The paragraph leaves the screen 20 s into the next minute.
        vi.advanceTimersByTime(20_000);
        clock.recordChange(ID(P), { isVisible: false });
        vi.advanceTimersByTime(40_000);
        expect(sent[1]).toEqual(isVisible({ [ID(DOCUMENT)]: 60, [ID(P)]: 20 }));
    });

    it("sends nothing before the document itself is on screen", () => {
        const { clock, sent } = setup();
        clock.recordChange(ID(P), { isVisible: true });
        vi.advanceTimersByTime(VISIBILITY_SEND_MS * 2);
        expect(sent).toEqual([]);
    });

    it("counts isVisible only, not isNear, and passes over a type it doesn't measure", () => {
        const { clock, sent } = setup();
        clock.recordChange(ID(DOCUMENT), { isVisible: true });
        clock.recordChange(ID(P), { isVisible: false, isNear: true } as {
            isVisible: boolean;
        });
        clock.recordChange(ID(M), { isVisible: true });
        vi.advanceTimersByTime(VISIBILITY_SEND_MS);
        expect(sent).toEqual([isVisible({ [ID(DOCUMENT)]: 60 })]);
    });

    it("suspends after three minutes with no recorded event, sending the totals once", () => {
        const { clock, sent } = setup();
        clock.recordChange(ID(DOCUMENT), { isVisible: true });
        vi.advanceTimersByTime(VISIBILITY_SUSPEND_MS);
        // Sends at 1 and 2 minutes, then the suspend's at 3.
        expect(sent).toEqual([
            isVisible({ [ID(DOCUMENT)]: 60 }),
            isVisible({ [ID(DOCUMENT)]: 60 }),
            isVisible({ [ID(DOCUMENT)]: 60 }),
        ]);
        // Nothing more while suspended.
        vi.advanceTimersByTime(VISIBILITY_SEND_MS * 5);
        expect(sent).toHaveLength(3);
    });

    it("an event recorded restarts the three minutes", () => {
        const { clock, sent } = setup();
        clock.recordChange(ID(DOCUMENT), { isVisible: true });
        vi.advanceTimersByTime(VISIBILITY_SUSPEND_MS - 1_000);
        clock.activity();
        vi.advanceTimersByTime(VISIBILITY_SUSPEND_MS - 1_000);
        // Still measuring: sends at each minute, no suspend yet.
        expect(sent).toHaveLength(5);
        vi.advanceTimersByTime(1_000);
        expect(sent).toHaveLength(6);
    });

    it("resumes on the next recorded event, the time suspended left out, and sends a minute on", () => {
        const { clock, sent } = setup();
        clock.recordChange(ID(DOCUMENT), { isVisible: true });
        vi.advanceTimersByTime(30_000);
        clock.pageVisibility(false);
        expect(sent).toEqual([isVisible({ [ID(DOCUMENT)]: 30 })]);
        // Ten minutes hidden, then a reader action.
        vi.advanceTimersByTime(10 * 60_000);
        // The first-visible timer fired meanwhile, as the current core's
        // does (a suspend doesn't clear it), counting from the suspend.
        expect(sent).toHaveLength(2);
        clock.activity();
        vi.advanceTimersByTime(VISIBILITY_SEND_MS);
        expect(sent[2]).toEqual(isVisible({ [ID(DOCUMENT)]: 60 }));
    });

    it("the page shown again resumes measuring", () => {
        const { clock, sent } = setup();
        clock.recordChange(ID(DOCUMENT), { isVisible: true });
        vi.advanceTimersByTime(VISIBILITY_SEND_MS);
        clock.pageVisibility(false);
        vi.advanceTimersByTime(5 * 60_000);
        const before = sent.length;
        clock.pageVisibility(true);
        vi.advanceTimersByTime(VISIBILITY_SEND_MS);
        expect(sent.length).toBe(before + 1);
        expect(sent.at(-1)).toEqual(isVisible({ [ID(DOCUMENT)]: 60 }));
    });

    it("stop sends what was collected, then nothing", () => {
        const { clock, sent } = setup();
        clock.recordChange(ID(DOCUMENT), { isVisible: true });
        vi.advanceTimersByTime(12_000);
        clock.stop();
        expect(sent).toEqual([isVisible({ [ID(DOCUMENT)]: 12 })]);
        clock.recordChange(ID(P), { isVisible: true });
        vi.advanceTimersByTime(VISIBILITY_SEND_MS * 3);
        expect(sent).toHaveLength(1);
    });
});
