import React from "react";
import { MATH_INPUT_SLOT_PATTERN } from "@doenet/utils";

/**
 * Inputs drawn over the slots of a typeset expression, as `DoenetViewer`
 * draws an `<m>` that holds them: the inputs are measured first, the
 * expression is typeset around boxes of exactly their size, and each input
 * is then placed over its box from a layer of its own, so a re-typeset never
 * unmounts the input being used.
 *
 * Markup, as the current viewer's: `span.doenet-math-root` (the expression,
 * then `span.doenet-math-slot-layer`), a `span.doenet-math-slot` per input,
 * and, inside the expression, `\cssId{…}{\mathord{…}}` per slot with its
 * spoken label (`doenet-math-slot-label`), a zero-sized box on the baseline
 * and the reserved box (`doenet-math-slot-r<revision>`).
 */

/** An input's box: its width, and its extent above and below its baseline. */
export type SlotBox = { width: number; height: number; depth: number };

type SlotReport = { box: SlotBox; revision: number };

type SlotPosition = { left: number; baseline: number; revision: number };

type MathSlotContextValue = {
    reportSize(id: number, box: SlotBox, revision: number): void;
    positions: ReadonlyMap<number, SlotPosition>;
    /** An input in a slot began or stopped being edited. */
    setSlotEditing(id: number, editing: boolean): void;
};

const MathSlotContext = React.createContext<MathSlotContextValue | null>(null);

/**
 * True while rendering inside a slot, so an input keeps its visible label
 * out of the expression, as `DoenetViewer`'s does: the expression names the
 * input instead (its slot's label).
 */
const InMathSlotContext = React.createContext(false);

export function useInMathSlot() {
    return React.useContext(InMathSlotContext);
}

/**
 * How an input tells the expression around it that it is being edited, and
 * that it has just changed size, as `DoenetViewer`'s `MathSlotEditing`.
 * While an input is edited the expression is typeset in step with each
 * keystroke rather than a beat behind. Outside a slot both are no-ops, so
 * an input can call them unconditionally.
 */
export interface MathSlotEditing {
    /** The reader began using this input, or has finished with it. */
    setEditing(editing: boolean): void;
    /** The input's content just changed, in the event that changed it: its
     * new size is reported now, so the expression can be typeset around it
     * in the same frame, not once the resize observer notices. */
    resized(): void;
}

const notInASlot: MathSlotEditing = { setEditing() {}, resized() {} };

const MathSlotEditingContext = React.createContext(notInASlot);

export function useMathSlotEditing() {
    return React.useContext(MathSlotEditingContext);
}

const REVISION_CLASS_PREFIX = "doenet-math-slot-r";

function sameBox(a: SlotBox | null | undefined, b: SlotBox) {
    return (
        !!a &&
        a.width === b.width &&
        a.height === b.height &&
        a.depth === b.depth
    );
}

/** The ids marked in a template, in the order they appear. */
function slotIdsInTemplate(template: string): number[] {
    return [...template.matchAll(MATH_INPUT_SLOT_PATTERN)].map((m) =>
        Number(m[1]),
    );
}

/** Neutralize what would end `\text{…}` or start a control sequence. */
function escapeForTex(label: string): string {
    return label.replace(/[\\{}$&#^_~%<>]/g, " ");
}

/**
 * The template with each slot an invisible box of its input's measured
 * size, with a label only a screen reader hears; `null` while an input is
 * still unmeasured, so the expression is typeset once, with real sizes.
 */
export function substituteSlots({
    template,
    ids,
    sizes,
    slotElementId,
    slotBaselineElementId,
    slotLabel,
}: {
    template: string;
    ids: readonly number[];
    sizes: ReadonlyMap<number, SlotReport>;
    slotElementId: (id: number) => string;
    slotBaselineElementId: (id: number) => string;
    slotLabel: (id: number) => string;
}): string | null {
    let missing = false;
    const substituted = template.replace(
        MATH_INPUT_SLOT_PATTERN,
        (match, raw: string) => {
            const id = Number(raw);
            if (!ids.includes(id)) {
                return match;
            }
            const report = sizes.get(id);
            if (!report) {
                missing = true;
                return "";
            }
            const { box, revision } = report;
            const label = escapeForTex(slotLabel(id));
            return (
                `\\cssId{${slotElementId(id)}}{\\mathord{` +
                `\\class{doenet-math-slot-label}{\\rlap{\\text{${label}}}}` +
                `\\cssId{${slotBaselineElementId(id)}}{` +
                `\\Space{0px}{0px}{0px}}` +
                `\\class{${REVISION_CLASS_PREFIX}${revision}}{` +
                `\\Space{${box.width}px}{${box.height}px}{${box.depth}px}}}}`
            );
        },
    );
    return missing ? null : substituted;
}

/** The revision an output was typeset from, or `-1` if it does not say. */
function revisionOf(reserved: Element): number {
    const marked = reserved.querySelector(
        `[class*="${REVISION_CLASS_PREFIX}"]`,
    );
    const match = marked?.className
        .toString()
        .match(new RegExp(`${REVISION_CLASS_PREFIX}(\\d+)`));
    return match ? Number(match[1]) : -1;
}

/**
 * The slot registry of one expression: the sizes its inputs report, the
 * template typeset around them, and the positions read off the output.
 */
export function useMathSlots({
    rootId,
    template,
    embeddedInputs,
    describeSlot,
}: {
    rootId: string;
    template: string;
    embeddedInputs: readonly number[];
    describeSlot: (ordinal: number, total: number) => string;
}) {
    const rootRef = React.useRef<HTMLSpanElement>(null);
    const layerRef = React.useRef<HTMLSpanElement>(null);
    const [sizes, setSizes] = React.useState<ReadonlyMap<number, SlotReport>>(
        new Map(),
    );
    const [positions, setPositions] = React.useState<
        ReadonlyMap<number, SlotPosition>
    >(new Map());

    // Whether an input in a slot is being edited: the expression is then
    // typeset in step with it (`immediate`).
    const editingSlots = React.useRef(new Set<number>());
    const [editing, setEditing] = React.useState(false);
    const setSlotEditing = React.useCallback(
        (id: number, nowEditing: boolean) => {
            const slots = editingSlots.current;
            if (nowEditing) {
                slots.add(id);
            } else {
                slots.delete(id);
            }
            setEditing(slots.size > 0);
        },
        [],
    );

    const ids = React.useMemo(
        () =>
            slotIdsInTemplate(template).filter((id) =>
                embeddedInputs.includes(id),
            ),
        [template, embeddedInputs],
    );
    const slotElementId = React.useCallback(
        (id: number) => `${rootId}_mathSlot_${ids.indexOf(id) + 1}`,
        [rootId, ids],
    );
    const slotBaselineElementId = React.useCallback(
        (id: number) => `${rootId}_mathBaseline_${ids.indexOf(id) + 1}`,
        [rootId, ids],
    );
    const slotLabel = React.useCallback(
        (id: number) => describeSlot(ids.indexOf(id) + 1, ids.length),
        [ids, describeSlot],
    );

    const reportSize = React.useCallback(
        (id: number, box: SlotBox, revision: number) => {
            setSizes((previous) => {
                if (sameBox(previous.get(id)?.box, box)) {
                    return previous;
                }
                const next = new Map(previous);
                next.set(id, { box, revision });
                return next;
            });
        },
        [],
    );

    const latexForTypeset = React.useMemo(
        () =>
            ids.length === 0
                ? template
                : substituteSlots({
                      template,
                      ids,
                      sizes,
                      slotElementId,
                      slotBaselineElementId,
                      slotLabel,
                  }),
        [template, ids, sizes, slotElementId, slotBaselineElementId, slotLabel],
    );

    /** Each reserved box's position, read off the typeset output. */
    const readPositions = React.useCallback(() => {
        const root = rootRef.current;
        const layer = layerRef.current;
        if (!root || !layer) {
            return;
        }
        const origin = layer.getBoundingClientRect();
        const next = new Map<number, SlotPosition>();
        for (const id of ids) {
            const reserved = root.querySelector(
                `#${CSS.escape(slotElementId(id))}`,
            );
            const marker = root.querySelector(
                `#${CSS.escape(slotBaselineElementId(id))}`,
            );
            if (!reserved || !marker) {
                continue;
            }
            next.set(id, {
                left: reserved.getBoundingClientRect().left - origin.left,
                baseline: marker.getBoundingClientRect().bottom - origin.top,
                revision: revisionOf(reserved),
            });
        }
        setPositions((previous) => {
            if (previous.size === next.size) {
                let same = true;
                for (const [id, p] of next) {
                    const q = previous.get(id);
                    if (
                        !q ||
                        q.left !== p.left ||
                        q.baseline !== p.baseline ||
                        q.revision !== p.revision
                    ) {
                        same = false;
                        break;
                    }
                }
                if (same) {
                    return previous;
                }
            }
            return next;
        });
    }, [ids, slotElementId, slotBaselineElementId]);

    // The reserved boxes move when the line re-wraps, and once MathJax's
    // fonts arrive: read them again then.
    React.useEffect(() => {
        const root = rootRef.current;
        if (!root) {
            return;
        }
        let live = true;
        document.fonts?.ready
            .then(() => live && readPositions())
            .catch(() => {});
        if (typeof ResizeObserver === "undefined") {
            return () => {
                live = false;
            };
        }
        const observer = new ResizeObserver(() => readPositions());
        let block: Element = root;
        while (
            block.parentElement &&
            getComputedStyle(block).display.startsWith("inline")
        ) {
            block = block.parentElement;
        }
        observer.observe(block);
        return () => {
            live = false;
            observer.disconnect();
        };
    }, [readPositions]);

    const contextValue = React.useMemo<MathSlotContextValue>(
        () => ({ reportSize, positions, setSlotEditing }),
        [reportSize, positions, setSlotEditing],
    );

    return {
        rootRef,
        layerRef,
        latexForTypeset,
        readPositions,
        contextValue,
        editing,
    };
}

export function MathSlotProvider({
    value,
    children,
}: {
    value: MathSlotContextValue;
    children: React.ReactNode;
}) {
    return (
        <MathSlotContext.Provider value={value}>
            {children}
        </MathSlotContext.Provider>
    );
}

/**
 * One input over its slot: laid out hidden until the expression is typeset
 * around its measured box, then placed with its baseline on the slot's.
 */
export function MathSlot({
    id,
    children,
}: {
    id: number;
    children: React.ReactNode;
}) {
    const context = React.useContext(MathSlotContext);
    const wrapperRef = React.useRef<HTMLSpanElement>(null);
    const baselineRef = React.useRef<HTMLSpanElement>(null);
    const reserved = React.useRef<SlotBox | null>(null);
    const revision = React.useRef(0);
    const [heightAboveBaseline, setHeightAboveBaseline] = React.useState(0);

    const reportSize = context?.reportSize;
    const position = context?.positions.get(id);

    const measure = React.useCallback(() => {
        const wrapper = wrapperRef.current;
        const baseline = baselineRef.current;
        if (!wrapper || !baseline || !reportSize) {
            return;
        }
        const rect = wrapper.getBoundingClientRect();
        const baselineY = baseline.getBoundingClientRect().bottom;
        const box = {
            width: Math.ceil(rect.width),
            height: Math.max(0, Math.ceil(baselineY - rect.top)),
            depth: Math.max(0, Math.ceil(rect.bottom - baselineY)),
        };
        if (!sameBox(reserved.current, box)) {
            reserved.current = box;
            revision.current += 1;
        }
        setHeightAboveBaseline(box.height);
        reportSize(id, box, revision.current);
    }, [id, reportSize]);

    const setSlotEditing = context?.setSlotEditing;
    const editing = React.useRef(false);
    const slotEditing = React.useMemo<MathSlotEditing>(
        () => ({
            setEditing(nowEditing: boolean) {
                if (editing.current === nowEditing) {
                    return;
                }
                editing.current = nowEditing;
                setSlotEditing?.(id, nowEditing);
            },
            resized() {
                measure();
            },
        }),
        [id, measure, setSlotEditing],
    );

    // An input unmounted mid-edit would otherwise leave the expression
    // counting it as edited.
    React.useLayoutEffect(
        () => () => {
            if (editing.current) {
                editing.current = false;
                setSlotEditing?.(id, false);
            }
        },
        [id, setSlotEditing],
    );

    React.useLayoutEffect(() => {
        measure();
        if (typeof ResizeObserver === "undefined") {
            return;
        }
        const observer = new ResizeObserver(() => measure());
        if (wrapperRef.current) {
            observer.observe(wrapperRef.current);
        }
        return () => observer.disconnect();
    }, [measure]);

    return (
        <span
            ref={wrapperRef}
            className="doenet-math-slot"
            style={
                position
                    ? {
                          left: position.left,
                          top: position.baseline - heightAboveBaseline,
                      }
                    : { left: 0, top: 0, visibility: "hidden" }
            }
        >
            <MathSlotEditingContext.Provider value={slotEditing}>
                <InMathSlotContext.Provider value={true}>
                    {children}
                </InMathSlotContext.Provider>
            </MathSlotEditingContext.Provider>
            <span
                ref={baselineRef}
                aria-hidden="true"
                style={{ display: "inline-block", width: 0, height: 0 }}
            />
        </span>
    );
}
