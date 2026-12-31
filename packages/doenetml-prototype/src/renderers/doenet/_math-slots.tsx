import React from "react";
import { MATH_INPUT_SLOT_PATTERN } from "@doenet/utils";
import me from "math-expressions";
import { mathAssets } from "@doenet/static-assets/math-assets";
import { asText } from "./_view-values";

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
    /** Each slot's input described by the expression it is a gap in. */
    descriptions: ReadonlyMap<number, string>;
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

const SlotDescriptionContext = React.createContext<string | undefined>(
    undefined,
);

/**
 * An input described by where it is drawn, as `DoenetViewer`'s core
 * describes an input that nothing else names.
 *
 * Computed here, in the renderer, only until the cells core provides it:
 * it is a resolved value and belongs in the core's view, as the input's
 * `shortDescription` (DoenetViewer's Input.js `describeAsMathBlank`). It is computed here because
 * reading the expression as text needs math-expressions, which the Rust
 * view can't call (#3960).
 *
 * Where it is drawn: in an expression's slot, by the expression it is a
 * gap in ("x = blank + 3", `describeAsMathBlank`). Undefined elsewhere. An input
 * uses it as its short description when it has no label, no
 * `<label for>` and no short description of its own.
 */
export function usePlacementDescription() {
    return React.useContext(SlotDescriptionContext);
}

/** An input's short description: its own, else, when nothing else names
 * it (no label, no `<label for>`), where it is drawn
 * (`usePlacementDescription`); undefined when it has neither. */
export function useShortDescriptionOrPlacement(labelProps: {
    shortDescription?: string;
    label?: string;
    externalLabel?: string;
    externalLabelElementId?: number | null;
}): string | undefined {
    const placement = usePlacementDescription();
    const own = asText(labelProps.shortDescription)?.trim();
    if (own) return own;
    const named =
        !!asText(labelProps.label)?.trim() ||
        !!asText(labelProps.externalLabel)?.trim() ||
        labelProps.externalLabelElementId != null;
    return named ? undefined : placement || undefined;
}

/** The placeholder math-expressions reads and writes for a missing
 * operand, so a blank survives being parsed in its place. */
const BLANK_PLACEHOLDER = "\uFF3F";

/** A row's alignment markers (`&`, `\amp`) dropped, as `DoenetViewer`'s
 * `stripAlignmentMarkers`; a row break and an escaped `&` stay. */
function stripAlignmentMarkers(latex: string) {
    return latex.replace(/\\\\|\\&|\\amp(?![a-zA-Z])|&/g, (match) =>
        match === "\\\\" || match === "\\&" ? match : "",
    );
}

const SUBSCRIPT: Record<string, string> = {
    0: "\u2080",
    1: "\u2081",
    2: "\u2082",
    3: "\u2083",
    4: "\u2084",
    5: "\u2085",
    6: "\u2086",
    7: "\u2087",
    8: "\u2088",
    9: "\u2089",
    "+": "\u208A",
    "-": "\u208B",
    " ": "",
};
const SUPERSCRIPT: Record<string, string> = {
    0: "\u2070",
    1: "\u00B9",
    2: "\u00B2",
    3: "\u00B3",
    4: "\u2074",
    5: "\u2075",
    6: "\u2076",
    7: "\u2077",
    8: "\u2078",
    9: "\u2079",
    "+": "\u207A",
    "-": "\u207B",
    " ": "",
};

/** Digit sub- and superscripts as Unicode characters, as `DoenetViewer`'s
 * `superSubscriptsToUnicode`. */
function superSubscriptsToUnicode(text: string) {
    const sub = (_: string, p1: string) =>
        [...p1].map((c) => SUBSCRIPT[c] ?? c).join("");
    const sup = (_: string, p1: string) =>
        [...p1].map((c) => SUPERSCRIPT[c] ?? c).join("");
    return text
        .replace(/_(\d+)(?!\.)/g, sub)
        .replace(/_\(([\d +-]+)\)/g, sub)
        .replace(/\^(\d+)(?!\.)/g, sup)
        .replace(/\^\(([\d +-]+)\)/g, sup);
}

/** `DoenetViewer`'s core's LaTeX parser: its applied functions (`\sum`,
 * `\prod`, `\lim`, ...) and LaTeX symbols, from the shared math assets. */
const latexToAst = new me.converters.latexToAstObj({
    appliedFunctionSymbols: mathAssets.appliedFunctionSymbolsDefaultLatex,
    allowedLatexSymbols: mathAssets.allowedLatexSymbols,
});

/** The LaTeX read as text, as `DoenetViewer`'s core `latexToText`; LaTeX
 * that doesn't parse comes back as it is. */
function latexAsText(latex: string) {
    try {
        return superSubscriptsToUnicode(
            me.fromAst(latexToAst.convert(latex)).toString(),
        );
    } catch {
        return latex;
    }
}

/**
 * Each slot's input described by the expression it is a gap in, as
 * `DoenetViewer`'s `describeAsMathBlank`: the expression read as text,
 * each gap spoken as a blank, the input's own gap numbered when there are
 * several ("blank 2 of 3"). The gaps go in as a placeholder the parser
 * keeps in place, and the words after, since the parser passes `\text`
 * through untouched.
 */
export function describeSlotsAsBlanks(
    template: string,
    ids: readonly number[],
    describeSlot: (ordinal: number, total: number) => string,
): Map<number, string> {
    const descriptions = new Map<number, string>();
    if (ids.length === 0) return descriptions;
    // A display's input is a gap in its row, as `DoenetViewer`'s, whose
    // input reads the template of its `<mrow>`: only that row is read, its
    // tag left out, and its blanks counted in it.
    for (const row of template.split("\\\\")) {
        const rowIds = slotIdsInTemplate(row).filter((id) => ids.includes(id));
        if (rowIds.length === 0) continue;
        const described = latexAsText(
            stripAlignmentMarkers(
                row.replace(/\\notag(?![a-zA-Z])|\\tag\{[^}]*\}/g, ""),
            ).replace(MATH_INPUT_SLOT_PATTERN, BLANK_PLACEHOLDER),
        ).trim();
        const plainBlank = describeSlot(1, 1);
        rowIds.forEach((id, index) => {
            const thisBlank =
                rowIds.length > 1
                    ? describeSlot(index + 1, rowIds.length)
                    : plainBlank;
            let position = 0;
            const named = described.replace(
                new RegExp(BLANK_PLACEHOLDER, "g"),
                () => (position++ === index ? thisBlank : plainBlank),
            );
            descriptions.set(id, named || thisBlank);
        });
    }
    return descriptions;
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

    /** What tells that the typeset expression changed size. */
    const moves = React.useRef<ResizeObserver | null>(null);

    /** Each reserved box's position, read off the typeset output. */
    const readPositions = React.useCallback(() => {
        const root = rootRef.current;
        const layer = layerRef.current;
        if (!root || !layer) {
            return;
        }
        // Each typesetting draws the expression anew.
        for (const math of root.querySelectorAll("mjx-math")) {
            moves.current?.observe(math);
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

    // The reserved boxes move when the line re-wraps, once MathJax's fonts
    // arrive, and when its spacing around an operator does, just after the
    // expression is drawn: read them again then.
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
        moves.current = observer;
        readPositions();
        return () => {
            live = false;
            moves.current = null;
            observer.disconnect();
        };
    }, [readPositions]);

    const descriptions = React.useMemo(
        () => describeSlotsAsBlanks(template, ids, describeSlot),
        [template, ids, describeSlot],
    );

    const contextValue = React.useMemo<MathSlotContextValue>(
        () => ({ reportSize, positions, setSlotEditing, descriptions }),
        [reportSize, positions, setSlotEditing, descriptions],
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
    // The height above its baseline each revision of its box had. The
    // expression is placed around the box it was typeset with, which lags
    // behind the field while the typeset is asynchronous: the field is set
    // on the baseline with that box's height, so it doesn't jump up a frame
    // while the expression catches up, as in `DoenetViewer`.
    const heightOfRevision = React.useRef(new Map<number, number>());

    const reportSize = context?.reportSize;
    const position = context?.positions.get(id);
    // Once the expression is typeset around a revision, the older ones are
    // done with.
    React.useEffect(() => {
        if (position === undefined) return;
        for (const kept of heightOfRevision.current.keys()) {
            if (kept < position.revision) heightOfRevision.current.delete(kept);
        }
    }, [position]);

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
        heightOfRevision.current.set(revision.current, box.height);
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
                          top:
                              position.baseline -
                              (heightOfRevision.current.get(
                                  position.revision,
                              ) ?? heightAboveBaseline),
                      }
                    : { left: 0, top: 0, visibility: "hidden" }
            }
        >
            <MathSlotEditingContext.Provider value={slotEditing}>
                <InMathSlotContext.Provider value={true}>
                    <SlotDescriptionContext.Provider
                        value={context?.descriptions.get(id)}
                    >
                        {children}
                    </SlotDescriptionContext.Provider>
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
