import React, {
    useContext,
    useEffect,
    useLayoutEffect,
    useRef,
    useState,
    ReactNode,
} from "react";
import { FontAwesomeIcon } from "@fortawesome/react-fontawesome";
import { IconProp } from "@fortawesome/fontawesome-svg-core";
import {
    faArrowDown,
    faArrowUp,
    faChevronDown,
    faChevronRight,
    faGripVertical,
    faIndent,
    faMinus,
    faOutdent,
    faPlus,
} from "@fortawesome/free-solid-svg-icons";
import useDoenetRenderer, {
    UseDoenetRendererProps,
} from "../useDoenetRenderer";
import { useRecordVisibilityChanges } from "../../utils/visibility";
import { DocContext } from "../DocViewer";
import { AnswerResponseButton } from "./utils/AnswerResponseButton";
import {
    calculateValidationState,
    createCheckWorkComponent,
    wantsFullCheckWorkButton,
} from "./utils/checkWork";
import { useSubmitActionWithDelay } from "./utils/useSubmitActionWithDelay";
import { addValidationStateToShortDescription } from "./utils/validationState";
import { DynamicMath } from "./utils/DynamicMath";
import { DescriptionPopover } from "./utils/Description";
import { POINTER_DRAG_THRESHOLD } from "./utils/graph";
import { useContentT, useT } from "../../utils/i18n";
import { isMacPlatform } from "@doenet/utils";
import "./parsons.css";

interface ParsonsSVs {
    [key: string]: any;
    hidden: boolean;
    disabled: boolean;
    fixed: boolean;
    label: string;
    labelHasLatex: boolean;
    shortDescription: string;
    statementChildInd: number;
    descriptionChildInd: number;
    /**
     * Blocks are known by pile slot only: slot `s` is the block shown at
     * position `s` of the shuffled unused pile. The renderer is never told a
     * block's authored index, which in single-order mode is the answer.
     */
    solutionSlots: number[];
    unusedSlots: number[];
    /** Where among `children` the block in each slot is (at `slot - 1`). */
    slotChildIndices: number[];
    solutionLabel: string;
    unusedLabel: string;
    justSubmitted: boolean;
    colorCorrectness: boolean;
    /** Whether the reader also indents the blocks in the solution. */
    indentation: boolean;
    /** The deepest level a block can be indented to. */
    maxIndent: number;
    /**
     * The level of each block in the solution, top to bottom (aligned with
     * `solutionSlots`). Every block arrives at level 0, so a level says only
     * what the reader did.
     */
    solutionLevels: number[];
}

type Area = "solution" | "unused";

type DropTarget = {
    area: Area;
    /** Insertion position in the solution, counting from 1. */
    position: number | null;
    /**
     * With indentation, the level the pointer's horizontal position asks
     * for in the solution; `null` otherwise.
     */
    level: number | null;
};

type DragState = {
    slot: number;
    /** The translation that keeps the block under the pointer. */
    dx: number;
    dy: number;
    target: DropTarget | null;
};

type PointerTracking = {
    slot: number;
    pointerId: number;
    startX: number;
    startY: number;
    /** Where the block's box sat in the layout when the pointer went down. */
    originLeft: number;
    /** Its right edge then: the start edge in a right-to-left problem. */
    originRight: number;
    /** The block's level when the pointer went down (0 in the pile). */
    originLevel: number;
    originTop: number;
    /** The translation currently rendered, to undo when measuring. */
    appliedDx: number;
    appliedDy: number;
    dragging: boolean;
};

/**
 * Whether `el` is laid out right to left, as in a document in Arabic or
 * Hebrew, where a block's indentation is on its right.
 */
function isRightToLeft(el: Element) {
    return getComputedStyle(el).direction === "rtl";
}

/**
 * Elements inside a block that own their own pointer interaction, so a press
 * on them is theirs and never starts a drag.
 */
const INTERACTIVE_SELECTOR =
    "a, button, input, textarea, select, [contenteditable='true'], .jxgbox, .mq-editable-field, .parsons-block-controls";

/**
 * Whether the reader is on an Apple platform (Mac, iPhone, iPad, including
 * an iPad that reports itself as a Mac), where the modifier key is labeled
 * Option, not Alt. `isMacPlatform` reads `navigator.userAgentData.platform`
 * and then `navigator.platform`; when a browser gives neither, the user
 * agent decides.
 */
function onApplePlatform(): boolean {
    if (typeof navigator === "undefined") {
        return false;
    }
    if (isMacPlatform()) {
        return true;
    }
    const nav = navigator as Navigator & {
        userAgentData?: { platform?: string };
    };
    if (nav.userAgentData?.platform || nav.platform) {
        return false;
    }
    return /mac|iphone|ipad|ipod/i.test(nav.userAgent ?? "");
}

/**
 * A block's content. Content that cannot wrap (a `<pre>` line, wide math)
 * scrolls sideways inside it rather than running under the buttons or out of
 * the block; while it does, the content is a tab stop of its own, so it can
 * be scrolled from the keyboard (WCAG 2.1.1; axe's scrollable-region rule),
 * and a named group, so a screen reader can say what that stop is
 * (`label`).
 */
function BlockContent({
    children,
    label,
}: {
    children: ReactNode;
    label: string;
}) {
    const contentRef = useRef<HTMLDivElement | null>(null);
    const [scrolls, setScrolls] = useState(false);

    useLayoutEffect(() => {
        const el = contentRef.current;
        if (!el) {
            return;
        }
        const check = () => setScrolls(el.scrollWidth > el.clientWidth + 1);
        check();
        if (typeof ResizeObserver === "undefined") {
            return;
        }
        // The content's own size changes when the block narrows; its
        // children's when math is typeset or a graph is drawn.
        const observer = new ResizeObserver(check);
        observer.observe(el);
        for (const child of Array.from(el.children)) {
            observer.observe(child);
        }
        return () => observer.disconnect();
    }, [children]);

    return (
        <div
            ref={contentRef}
            className="parsons-block-content"
            tabIndex={scrolls ? 0 : undefined}
            role={scrolls ? "group" : undefined}
            aria-label={scrolls ? label : undefined}
        >
            {children}
        </div>
    );
}

/**
 * A Parsons problem: the reader moves blocks from the unused area into the
 * solution area and orders them there.
 *
 * Every change goes through the worker's `moveBlock` action, whether it came
 * from a button, a key, or a pointer drop, so the three paths cannot drift
 * apart. The buttons are the complete keyboard path on their own; the
 * shortcuts on a focused block and dragging are conveniences. With
 * `indentation`, levels change the same way through `setIndent`, which takes
 * an absolute level: Indent and Outdent buttons, Alt with the left or right
 * arrow, and the horizontal position of a drag.
 */
export default React.memo(function Parsons(props: UseDoenetRendererProps) {
    const {
        componentIdx,
        id,
        rootName,
        SVs,
        docId,
        activityId,
        children,
        actions,
        callAction,
        flags,
    } = useDoenetRenderer<ParsonsSVs>(props);

    const t = useT();

    // The key the shortcuts are held with, by the name printed on it.
    const modifier = onApplePlatform()
        ? t("parsons-modifier-option", undefined, "Option")
        : t("parsons-modifier-alt", undefined, "Alt");

    // The names of content that scrolls sideways (`BlockContent`).
    const scrollingBlockLabel = t(
        "parsons-scrolling-block",
        undefined,
        "Block content, scrolls sideways",
    );
    const scrollingStatementLabel = t(
        "parsons-scrolling-statement",
        undefined,
        "Statement, scrolls sideways",
    );

    // The check-work button and the validation suffix follow the document's
    // language, not the reader's — see `useContentT`.
    const tContent = useContentT();

    const ref = useRef<HTMLDivElement | null>(null);
    const solutionAreaRef = useRef<HTMLDivElement | null>(null);
    const unusedAreaRef = useRef<HTMLDivElement | null>(null);
    const solutionListRef = useRef<HTMLUListElement | null>(null);

    useRecordVisibilityChanges(ref, callAction, actions);

    const { showAnswerResponseButton, answerResponseCounts } =
        useContext(DocContext) || {};

    const validationState = calculateValidationState(SVs);

    const { isPending, submitActionWithPending } = useSubmitActionWithDelay({
        actionKey: "submitAnswer",
        actions,
        callAction,
        validationState,
        justSubmitted: SVs.justSubmitted,
    });

    // Whether the list of keyboard shortcuts is open: for this page only,
    // never saved.
    const [shortcutsOpen, setShortcutsOpen] = useState(false);

    // What a screen reader hears after a move. The nonce gives the live
    // region a fresh node each time, so a message repeated verbatim (two
    // removals in a row) is still announced.
    const [announcement, setAnnouncement] = useState({ text: "", nonce: 0 });

    // Where focus goes once the arrangement a move made has rendered: the
    // button that made the move (its `data-test`), if the block still has it
    // and it is enabled, or else the block itself.
    const focusAfterMoveRef = useRef<{
        slot: number;
        control: string | null;
    } | null>(null);
    // The block to focus if a level change took focus away from the reader
    // (the Indent or Outdent button pressed became disabled at a bound).
    const focusAfterIndentRef = useRef<number | null>(null);
    // The width of one indentation step (2.5ch) in pixels, measured, for a
    // drag's horizontal position.
    const levelStepRef = useRef<HTMLSpanElement | null>(null);

    const pointerRef = useRef<PointerTracking | null>(null);
    const [drag, setDrag] = useState<DragState | null>(null);

    const interactive = !SVs.disabled && !SVs.fixed;
    const solutionSlots = SVs.solutionSlots;
    const unusedSlots = SVs.unusedSlots;
    const solutionKey = solutionSlots.join(",");
    const unusedKey = unusedSlots.join(",");
    const indentation = Boolean(SVs.indentation);
    const maxIndent = Math.max(0, SVs.maxIndent ?? 0);
    const solutionLevels: number[] = indentation
        ? (SVs.solutionLevels ?? [])
        : [];
    const levelsKey = solutionLevels.join(",");

    /** The current level of the block in `slot` (0 when not in the solution). */
    function levelOf(slot: number) {
        const position = solutionSlots.indexOf(slot);
        return position === -1 ? 0 : (solutionLevels[position] ?? 0);
    }

    useEffect(() => {
        const target = focusAfterMoveRef.current;
        focusAfterMoveRef.current = null;
        if (target === null) {
            return;
        }
        // Keep focus in the parsons after a move: re-rendering moves or
        // replaces the block's list item, which drops focus to the page.
        // Never take it from somewhere outside the parsons the reader has
        // since gone.
        const active = document.activeElement;
        if (
            active &&
            active !== document.body &&
            !ref.current?.contains(active)
        ) {
            return;
        }
        const block = ref.current?.querySelector<HTMLElement>(
            `[data-slot="${target.slot}"]`,
        );
        if (!block) {
            return;
        }
        // Back to the button used, so pressing it again repeats the move
        // (Move up twice moves the block two places). When that button is
        // now disabled (Move up at the top, Move down at the bottom), to the
        // other arrow, so a key pressed once too often stays among the
        // reorder buttons and does nothing worse than move the block back.
        // Only when the button is gone (Move to solution, Remove from
        // solution), or both arrows are disabled, or the move came from a
        // key on the block or a drag, does focus go to the block.
        const enabledControl = (testId: string | null) => {
            const button = testId
                ? block.querySelector<HTMLButtonElement>(
                      `.parsons-block-controls [data-test="${testId}"]`,
                  )
                : null;
            return button && !button.disabled ? button : null;
        };
        const opposite: Record<string, string> = {
            "parsons-move-up": "parsons-move-down",
            "parsons-move-down": "parsons-move-up",
        };
        (
            enabledControl(target.control) ??
            enabledControl(
                target.control ? (opposite[target.control] ?? null) : null,
            ) ??
            block
        ).focus();
    }, [solutionKey]);

    useEffect(() => {
        const slot = focusAfterIndentRef.current;
        focusAfterIndentRef.current = null;
        if (slot === null) {
            return;
        }
        const active = document.activeElement as HTMLElement | null;
        if (
            active &&
            active !== document.body &&
            !(active as HTMLButtonElement).disabled
        ) {
            return;
        }
        ref.current
            ?.querySelector<HTMLElement>(`[data-slot="${slot}"]`)
            ?.focus();
    }, [levelsKey]);

    // A level change asked for while the problem stopped taking changes
    // (disabled, fixed, or indentation turned off before the request
    // arrived) is refused and changes no level, so the focus target it left
    // would otherwise move focus on some later, unrelated level change.
    useEffect(() => {
        if (!interactive || !indentation) {
            focusAfterIndentRef.current = null;
        }
    }, [interactive, indentation]);

    // A drag cannot outlive what it started in: end it when the blocks stop
    // being interactive or the dragged block is no longer shown.
    useEffect(() => {
        if (
            drag &&
            (!interactive ||
                !(
                    solutionSlots.includes(drag.slot) ||
                    unusedSlots.includes(drag.slot)
                ))
        ) {
            cancelDrag();
        }
    }, [drag, interactive, solutionKey, unusedKey]);

    // Escape abandons a drag wherever focus is.
    useEffect(() => {
        if (!drag) {
            return;
        }
        function onKeyDown(e: KeyboardEvent) {
            if (e.key === "Escape") {
                cancelDrag();
            }
        }
        window.addEventListener("keydown", onKeyDown);
        return () => window.removeEventListener("keydown", onKeyDown);
    }, [drag]);

    if (SVs.hidden) {
        return null;
    }

    function announce(text: string) {
        setAnnouncement((previous) => ({ text, nonce: previous.nonce + 1 }));
    }

    function cancelDrag() {
        pointerRef.current = null;
        setDrag(null);
    }

    /**
     * Ask the worker to move a block, unless the request would change
     * nothing (a move past the end of the solution, a drop where the block
     * already sits), in which case nothing is announced either.
     */
    function move({
        slot,
        toArea,
        toPosition,
        control = null,
    }: {
        slot: number;
        toArea: Area;
        toPosition?: number;
        /** The `data-test` of the button that asked for the move, if any. */
        control?: string | null;
    }): string | null {
        if (!interactive) {
            return null;
        }

        const others = solutionSlots.filter((ind) => ind !== slot);
        const wasInSolution = others.length < solutionSlots.length;

        if (toArea === "unused") {
            if (!wasInSolution) {
                return null;
            }
            focusAfterMoveRef.current = { slot, control };
            callAction({
                action: actions.moveBlock,
                args: { slot, toArea },
            });
            const text = t(
                "parsons-moved-to-unused",
                undefined,
                "Moved to the unused blocks.",
            );
            announce(text);
            return text;
        }

        const count = others.length + 1;
        const position =
            toPosition === undefined
                ? count
                : Math.max(1, Math.min(toPosition, count));
        if (wasInSolution && solutionSlots[position - 1] === slot) {
            return null;
        }

        focusAfterMoveRef.current = { slot, control };
        callAction({
            action: actions.moveBlock,
            args: { slot, toArea, toPosition: position },
        });
        const text = wasInSolution
            ? t(
                  "parsons-moved-within-solution",
                  { position, count },
                  `Moved to position ${position} of ${count}.`,
              )
            : t(
                  "parsons-moved-to-solution",
                  { position, count },
                  `Moved to the solution, position ${position} of ${count}.`,
              );
        announce(text);
        return text;
    }

    /**
     * Ask the worker to set the level of the solution block in `slot` to
     * `level`, clamped to 0 through `maxIndent`, unless it is there already.
     * The level is absolute, so a repeated key press cannot overshoot.
     */
    function setLevel(slot: number, level: number) {
        if (!interactive || !indentation || !solutionSlots.includes(slot)) {
            return false;
        }
        const target = Math.max(0, Math.min(level, maxIndent));
        if (target === levelOf(slot)) {
            return false;
        }
        focusAfterIndentRef.current = slot;
        callAction({
            action: actions.setIndent,
            args: { slot, indent: target },
        });
        announce(indentedTo(target));
        return true;
    }

    function indentedTo(level: number) {
        return t(
            "parsons-indented-to",
            { level },
            `Indented to level ${level}.`,
        );
    }

    function moveFocus(current: HTMLElement, direction: 1 | -1): boolean {
        const items = Array.from(
            current.parentElement?.querySelectorAll<HTMLElement>(
                "li[data-slot]",
            ) ?? [],
        );
        const next = items[items.indexOf(current) + direction];
        if (!next) {
            return false;
        }
        next.focus();
        return true;
    }

    function onBlockKeyDown(
        e: React.KeyboardEvent<HTMLLIElement>,
        slot: number,
        area: Area,
        position: number,
    ) {
        if (e.target !== e.currentTarget) {
            // A key pressed on a button inside the block is the button's.
            return;
        }

        if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
            // Alt with the arrow pointing the way levels go (right, or left
            // in a right-to-left problem) indents, the other outdents; the
            // root has already kept the browser from going back or forward.
            if (e.altKey && indentation && area === "solution" && !e.repeat) {
                const deeper = isRightToLeft(e.currentTarget)
                    ? "ArrowLeft"
                    : "ArrowRight";
                setLevel(slot, levelOf(slot) + (e.key === deeper ? 1 : -1));
            }
        } else if (e.key === "ArrowUp" || e.key === "ArrowDown") {
            const direction = e.key === "ArrowUp" ? -1 : 1;
            if (e.altKey) {
                if (area === "solution") {
                    e.preventDefault();
                    move({
                        slot,
                        toArea: "solution",
                        toPosition: position + direction,
                    });
                }
            } else if (moveFocus(e.currentTarget, direction)) {
                e.preventDefault();
            }
        } else if (e.key === "Enter" || e.key === " ") {
            e.preventDefault();
            // A held key repeats; a block should not ping-pong between areas.
            if (!e.repeat) {
                move({
                    slot,
                    toArea: area === "solution" ? "unused" : "solution",
                });
            }
        }
    }

    /**
     * Where a pointer at `(x, y)` would drop the block: which area, and for
     * the solution, the position among the other blocks there. Geometry
     * only, so the dragged block itself cannot get in the way.
     */
    function dropTargetAt(
        x: number,
        y: number,
        tracking: PointerTracking,
    ): DropTarget | null {
        const slot = tracking.slot;
        function inside(el: HTMLElement | null) {
            if (!el) {
                return false;
            }
            const r = el.getBoundingClientRect();
            return x >= r.left && x <= r.right && y >= r.top && y <= r.bottom;
        }

        if (inside(solutionAreaRef.current)) {
            let level: number | null = null;
            const list = solutionListRef.current;
            const step = levelStepRef.current?.getBoundingClientRect().width;
            if (indentation && list && step) {
                // How far the block's start edge would be from the list's,
                // in steps: its left edge, or its right edge in a
                // right-to-left problem, where levels indent to the left.
                const dx = x - tracking.startX;
                const listBox = list.getBoundingClientRect();
                const fromStart = isRightToLeft(list)
                    ? listBox.right - (tracking.originRight + dx)
                    : tracking.originLeft + dx - listBox.left;
                level = Math.max(
                    0,
                    Math.min(Math.round(fromStart / step), maxIndent),
                );
            }
            const items = Array.from(
                solutionListRef.current?.querySelectorAll<HTMLElement>(
                    "li[data-slot]",
                ) ?? [],
            ).filter((li) => Number(li.dataset.slot) !== slot);
            let position = 1;
            for (const li of items) {
                const r = li.getBoundingClientRect();
                if (y > r.top + r.height / 2) {
                    position++;
                }
            }
            return { area: "solution", position, level };
        }
        if (inside(unusedAreaRef.current)) {
            return { area: "unused", position: null, level: null };
        }
        return null;
    }

    function onPointerDown(e: React.PointerEvent<HTMLLIElement>, slot: number) {
        if (!interactive || !e.isPrimary || pointerRef.current) {
            return;
        }
        if (e.pointerType === "mouse" && e.button !== 0) {
            return;
        }
        if ((e.target as HTMLElement).closest(INTERACTIVE_SELECTOR)) {
            return;
        }
        // A press on the scroll bar of content that scrolls sideways is the
        // scroll bar's.
        const content = (e.target as HTMLElement).closest<HTMLElement>(
            ".parsons-block-content",
        );
        if (
            content &&
            e.clientY >
                content.getBoundingClientRect().top +
                    content.clientTop +
                    content.clientHeight
        ) {
            return;
        }
        const { left, right, top } = e.currentTarget.getBoundingClientRect();
        pointerRef.current = {
            slot,
            pointerId: e.pointerId,
            startX: e.clientX,
            startY: e.clientY,
            originLeft: left,
            originRight: right,
            originLevel: levelOf(slot),
            originTop: top,
            appliedDx: 0,
            appliedDy: 0,
            dragging: false,
        };
    }

    function onPointerMove(e: React.PointerEvent<HTMLLIElement>, slot: number) {
        const tracking = pointerRef.current;
        if (
            !tracking ||
            tracking.slot !== slot ||
            e.pointerId !== tracking.pointerId
        ) {
            return;
        }
        const movedX = e.clientX - tracking.startX;
        const movedY = e.clientY - tracking.startY;
        if (!tracking.dragging) {
            if (
                Math.abs(movedX) <= POINTER_DRAG_THRESHOLD &&
                Math.abs(movedY) <= POINTER_DRAG_THRESHOLD
            ) {
                return;
            }
            tracking.dragging = true;
            // Capture only once this is a drag, so a plain click still
            // reaches whatever inside the block was clicked.
            try {
                e.currentTarget.setPointerCapture(e.pointerId);
            } catch {
                // Pointer capture may fail in test environments (synthetic
                // events) or if the pointer has already been released.
            }
        }
        e.preventDefault();

        // The block stays in the flow, so the lists around it keep their
        // size; when the drop indicator shifts its layout box, the shift is
        // taken out of the translation and the block stays under the pointer.
        const box = e.currentTarget.getBoundingClientRect();
        const layoutLeft = box.left - tracking.appliedDx;
        const layoutTop = box.top - tracking.appliedDy;
        const dx = movedX - (layoutLeft - tracking.originLeft);
        const dy = movedY - (layoutTop - tracking.originTop);
        tracking.appliedDx = dx;
        tracking.appliedDy = dy;

        setDrag({
            slot,
            dx,
            dy,
            target: dropTargetAt(e.clientX, e.clientY, tracking),
        });
    }

    function onPointerUp(e: React.PointerEvent<HTMLLIElement>) {
        const tracking = pointerRef.current;
        if (!tracking || e.pointerId !== tracking.pointerId) {
            return;
        }
        pointerRef.current = null;
        if (!tracking.dragging) {
            return;
        }
        try {
            e.currentTarget.releasePointerCapture(tracking.pointerId);
        } catch {
            // Already released.
        }
        const target = dropTargetAt(e.clientX, e.clientY, tracking);
        setDrag(null);
        if (target) {
            const moved = move({
                slot: tracking.slot,
                toArea: target.area,
                toPosition: target.position ?? undefined,
            });
            // The level a drag asks for, a convenience on top of the move.
            // A block from the pile arrives at level 0.
            if (target.area === "solution" && target.level !== null) {
                const from = solutionSlots.includes(tracking.slot)
                    ? tracking.originLevel
                    : 0;
                if (target.level !== from) {
                    requestLevelAfterMove(tracking.slot, target.level, moved);
                }
            }
        }
    }

    /**
     * Set a level right after a move, before the move's arrangement has
     * rendered: `setLevel` checks against what is shown, so the request is
     * sent directly. The worker handles actions in order, so the block is in
     * the solution by then.
     */
    function requestLevelAfterMove(
        slot: number,
        level: number,
        movedText: string | null,
    ) {
        if (!interactive || !indentation) {
            return;
        }
        const target = Math.max(0, Math.min(level, maxIndent));
        callAction({
            action: actions.setIndent,
            args: { slot, indent: target },
        });
        announce(
            movedText
                ? `${movedText} ${indentedTo(target)}`
                : indentedTo(target),
        );
    }

    function onPointerCancel(e: React.PointerEvent<HTMLLIElement>) {
        if (
            pointerRef.current &&
            e.pointerId === pointerRef.current.pointerId
        ) {
            cancelDrag();
        }
    }

    function controlButton({
        key,
        label,
        icon,
        testId,
        onClick,
        disabled = false,
    }: {
        key: string;
        label: string;
        icon: IconProp;
        testId: string;
        /** Called with the button's `data-test`, to name it to `move`. */
        onClick: (control: string) => void;
        disabled?: boolean;
    }) {
        return (
            <button
                key={key}
                type="button"
                className="parsons-control"
                aria-label={label}
                title={label}
                data-test={testId}
                disabled={!interactive || disabled}
                onClick={() => onClick(testId)}
            >
                <FontAwesomeIcon icon={icon} />
            </button>
        );
    }

    function renderBlock(
        slot: number,
        area: Area,
        position: number,
        order?: number,
    ) {
        const dragging = drag?.slot === slot;
        const inSolution = area === "solution";
        const level = inSolution ? levelOf(slot) : 0;
        // While dragged within the solution, the block shows the level the
        // drag asks for.
        const shownLevel =
            dragging &&
            drag?.target?.area === "solution" &&
            drag.target.level !== null
                ? drag.target.level
                : level;
        const indented = indentation && inSolution;
        const classNames = ["parsons-block"];
        if (interactive) {
            classNames.push("parsons-block-interactive");
        }
        if (dragging) {
            classNames.push("parsons-block-dragging");
        }

        const controls =
            area === "unused"
                ? [
                      controlButton({
                          key: "to-solution",
                          label: t(
                              "parsons-move-to-solution",
                              undefined,
                              "Move to solution",
                          ),
                          icon: faPlus as IconProp,
                          testId: "parsons-move-to-solution",
                          onClick: (control) =>
                              move({ slot, toArea: "solution", control }),
                      }),
                  ]
                : [
                      controlButton({
                          key: "up",
                          label: t("parsons-move-up", undefined, "Move up"),
                          icon: faArrowUp as IconProp,
                          testId: "parsons-move-up",
                          disabled: position === 1,
                          onClick: (control) =>
                              move({
                                  slot,
                                  toArea: "solution",
                                  toPosition: position - 1,
                                  control,
                              }),
                      }),
                      controlButton({
                          key: "down",
                          label: t("parsons-move-down", undefined, "Move down"),
                          icon: faArrowDown as IconProp,
                          testId: "parsons-move-down",
                          disabled: position === solutionSlots.length,
                          onClick: (control) =>
                              move({
                                  slot,
                                  toArea: "solution",
                                  toPosition: position + 1,
                                  control,
                              }),
                      }),
                      ...(indentation
                          ? [
                                controlButton({
                                    key: "outdent",
                                    label: t(
                                        "parsons-outdent",
                                        undefined,
                                        "Outdent",
                                    ),
                                    icon: faOutdent as IconProp,
                                    testId: "parsons-outdent",
                                    disabled: level === 0,
                                    onClick: () => setLevel(slot, level - 1),
                                }),
                                controlButton({
                                    key: "indent",
                                    label: t(
                                        "parsons-indent",
                                        undefined,
                                        "Indent",
                                    ),
                                    icon: faIndent as IconProp,
                                    testId: "parsons-indent",
                                    disabled: level >= maxIndent,
                                    onClick: () => setLevel(slot, level + 1),
                                }),
                            ]
                          : []),
                      controlButton({
                          key: "to-unused",
                          label: t(
                              "parsons-move-to-unused",
                              undefined,
                              "Remove from solution",
                          ),
                          icon: faMinus as IconProp,
                          testId: "parsons-move-to-unused",
                          onClick: (control) =>
                              move({ slot, toArea: "unused", control }),
                      }),
                  ];

        const style: React.CSSProperties = { order };
        if (dragging && drag) {
            style.transform = `translate(${drag.dx}px, ${drag.dy}px)`;
        }
        if (indented) {
            (style as Record<string, unknown>)["--parsons-level"] = shownLevel;
            classNames.push("parsons-block-indented");
        }

        // With indentation, a solution block is described by its place and
        // its level, since a screen reader does not speak indentation.
        const positionId = `${id}-slot-${slot}-position`;
        // The keys only while the blocks can move; the place and level
        // always, as they say what the block is.
        const describedBy =
            [
                indented ? positionId : null,
                interactive ? `${id}-instructions` : null,
            ]
                .filter(Boolean)
                .join(" ") || undefined;

        return (
            <li
                key={slot}
                className={classNames.join(" ")}
                data-test="parsons-block"
                data-slot={slot}
                tabIndex={0}
                aria-describedby={describedBy}
                data-level={indented ? level : undefined}
                style={style}
                onKeyDown={(e) => onBlockKeyDown(e, slot, area, position)}
                onPointerDown={(e) => onPointerDown(e, slot)}
                onPointerMove={(e) => onPointerMove(e, slot)}
                onPointerUp={onPointerUp}
                onPointerCancel={onPointerCancel}
                onLostPointerCapture={onPointerCancel}
                onDragStart={(e) => e.preventDefault()}
            >
                {indented && shownLevel > 0 && (
                    <span className="parsons-guides" aria-hidden={true}>
                        {Array.from({ length: shownLevel }, (_, i) => (
                            <span key={i} className="parsons-guide" />
                        ))}
                    </span>
                )}
                {indented && (
                    <span id={positionId} className="visually-hidden">
                        {t(
                            "parsons-block-position-indent",
                            {
                                position,
                                count: solutionSlots.length,
                                level,
                            },
                            `Step ${position} of ${solutionSlots.length}, indent level ${level}.`,
                        )}
                    </span>
                )}
                {/* The grip and the content stay on one line; the buttons
                    wrap to a line of their own when content that cannot
                    wrap leaves them no room beside it (parsons.css). */}
                <div className="parsons-block-main">
                    {indented && shownLevel > 0 && (
                        <span
                            className="parsons-level-badge"
                            aria-hidden={true}
                            data-test="parsons-level-badge"
                        >
                            {`L${shownLevel}`}
                        </span>
                    )}
                    {interactive && (
                        <span
                            className="parsons-block-handle"
                            aria-hidden={true}
                        >
                            <FontAwesomeIcon
                                icon={faGripVertical as IconProp}
                            />
                        </span>
                    )}
                    <BlockContent label={scrollingBlockLabel}>
                        {children[SVs.slotChildIndices[slot - 1]]}
                    </BlockContent>
                </div>
                <div
                    className="parsons-block-controls"
                    role="group"
                    aria-label={
                        area === "solution"
                            ? t(
                                  "parsons-solution-block-controls",
                                  { position },
                                  `Controls for solution step ${position}`,
                              )
                            : t(
                                  "parsons-unused-block-controls",
                                  { position },
                                  `Controls for unused block ${position}`,
                              )
                    }
                >
                    {controls}
                </div>
            </li>
        );
    }

    // The solution's blocks keep their DOM order throughout a drag: moving a
    // captured element in the DOM releases its pointer capture and ends the
    // drag. So the drop indicator is always the last child, and flexbox
    // `order` puts it visually before the block that would follow the drop
    // (counting among the blocks other than the dragged one).
    const solutionItems: ReactNode[] = solutionSlots.map((slot, i) =>
        renderBlock(slot, "solution", i + 1, 2 * (i + 1)),
    );
    if (drag?.target?.area === "solution") {
        const others = solutionSlots.filter((ind) => ind !== drag.slot);
        const following = others[(drag.target.position ?? 1) - 1];
        const followingIndex =
            following === undefined
                ? solutionSlots.length
                : solutionSlots.indexOf(following);
        solutionItems.push(
            <li
                key="drop-indicator"
                className="parsons-drop-indicator"
                style={
                    {
                        order: 2 * followingIndex + 1,
                        "--parsons-level": drag.target.level ?? 0,
                    } as React.CSSProperties
                }
                aria-hidden={true}
                data-test="parsons-drop-indicator"
            />,
        );
    }

    const statement =
        SVs.statementChildInd !== -1 ? children[SVs.statementChildInd] : null;

    const hasLabel =
        typeof SVs.label === "string"
            ? SVs.label.trim() !== ""
            : Boolean(SVs.label);
    const labelId = `${id}-label`;
    const label: ReactNode = SVs.labelHasLatex ? (
        <DynamicMath latex={SVs.label} />
    ) : (
        SVs.label
    );

    // With no label, the short description (or a default) names the group
    // and the verdict is appended to it; with a label, the description holds
    // the verdict.
    const baseName =
        SVs.shortDescription ||
        t("parsons-default-name", undefined, "Arrange the blocks");
    const describedName = addValidationStateToShortDescription(
        validationState,
        hasLabel ? SVs.shortDescription || undefined : baseName,
        tContent,
    );

    const descriptionChild =
        SVs.descriptionChildInd !== -1 && children[SVs.descriptionChildInd];
    let descriptionId: string | undefined = undefined;
    let description: ReactNode = null;
    if (descriptionChild) {
        descriptionId = `${id}-description-content`;
        description = (
            <DescriptionPopover>
                <div id={descriptionId}>{descriptionChild}</div>
            </DescriptionPopover>
        );
    }

    let answerResponseButton = null;
    if (showAnswerResponseButton) {
        answerResponseButton = (
            // Named as the `submitted` event names it (`rootName`), as
            // `<answer>` does: an unnamed parsons's DOM `id` is its index.
            <AnswerResponseButton
                answerId={rootName}
                answerComponentIdx={componentIdx}
                docId={docId}
                activityId={activityId}
                numResponses={answerResponseCounts?.[rootName]}
                flags={flags}
            />
        );
    }

    const checkWorkComponent = createCheckWorkComponent(
        SVs,
        id,
        validationState,
        submitActionWithPending,
        // A parsons takes a block of its own, so the full labeled button is
        // the default, as for an `<answer>` with no input field.
        wantsFullCheckWorkButton(SVs, true),
        isPending,
        tContent,
    );

    /**
     * Alt with the left or right arrow is the browser's Back or Forward on
     * Windows and Linux. With indentation it is this problem's indent key,
     * so wherever focus is inside the problem (either area, a button, a
     * block at its bound, a disabled problem) it must not leave the page.
     * A text field inside a block keeps it, where it moves by word.
     */
    function onRootKeyDown(e: React.KeyboardEvent<HTMLDivElement>) {
        if (
            !indentation ||
            !e.altKey ||
            (e.key !== "ArrowLeft" && e.key !== "ArrowRight")
        ) {
            return;
        }
        const target = e.target as HTMLElement;
        if (
            target.closest(
                "input, textarea, select, [contenteditable='true'], .mq-editable-field",
            )
        ) {
            return;
        }
        e.preventDefault();
    }

    const areaClassNames = ["parsons-areas"];
    if (indentation) {
        areaClassNames.push("parsons-indentation");
    }
    if (SVs.colorCorrectness && validationState !== "unvalidated") {
        areaClassNames.push(`parsons-${validationState}`);
    }

    const solutionLabelId = `${id}-solution-label`;
    const unusedLabelId = `${id}-unused-label`;

    return (
        <div
            id={id}
            ref={ref}
            className="parsons-root"
            data-test="parsons-root"
            role="group"
            aria-labelledby={hasLabel ? labelId : undefined}
            aria-label={hasLabel ? undefined : describedName}
            aria-description={hasLabel ? describedName : undefined}
            aria-details={descriptionId}
            onKeyDown={onRootKeyDown}
        >
            {hasLabel && (
                <div id={labelId} className="parsons-label">
                    {label}
                </div>
            )}
            {/* How to move a focused block, read with each block; like the
                shortcuts list below, only while the blocks can move. */}
            {interactive && (
                <div id={`${id}-instructions`} className="visually-hidden">
                    {indentation
                        ? t(
                              "parsons-block-instructions-indent",
                              { modifier },
                              `Press Enter or Space to move this block between the solution and the unused blocks. Hold ${modifier} and press the up or down arrow to move it within the solution, or the left or right arrow to change its indentation.`,
                          )
                        : t(
                              "parsons-block-instructions",
                              { modifier },
                              `Press Enter or Space to move this block between the solution and the unused blocks. Hold ${modifier} and press the up or down arrow to move it within the solution.`,
                          )}
                </div>
            )}
            <div className={areaClassNames.join(" ")}>
                <div
                    ref={solutionAreaRef}
                    className={
                        "parsons-area parsons-solution" +
                        (drag?.target?.area === "solution"
                            ? " parsons-area-drop-target"
                            : "")
                    }
                    data-test="parsons-solution"
                >
                    <div id={solutionLabelId} className="parsons-area-label">
                        {SVs.solutionLabel}
                    </div>
                    {indentation && (
                        <span
                            ref={levelStepRef}
                            className="parsons-level-step"
                            aria-hidden={true}
                        />
                    )}
                    {statement && (
                        <div
                            className="parsons-block parsons-statement"
                            data-test="parsons-statement"
                        >
                            <BlockContent label={scrollingStatementLabel}>
                                {statement}
                            </BlockContent>
                        </div>
                    )}
                    <ul
                        ref={solutionListRef}
                        className="parsons-list"
                        aria-labelledby={solutionLabelId}
                    >
                        {solutionItems}
                    </ul>
                </div>
                <div
                    ref={unusedAreaRef}
                    className={
                        "parsons-area parsons-unused" +
                        (drag?.target?.area === "unused"
                            ? " parsons-area-drop-target"
                            : "")
                    }
                    data-test="parsons-unused"
                >
                    <div id={unusedLabelId} className="parsons-area-label">
                        {SVs.unusedLabel}
                    </div>
                    <ul
                        className="parsons-list"
                        aria-labelledby={unusedLabelId}
                    >
                        {unusedSlots.map((slot, i) =>
                            renderBlock(slot, "unused", i + 1),
                        )}
                    </ul>
                </div>
            </div>
            <div
                className="visually-hidden"
                aria-live="polite"
                aria-atomic={true}
                data-test="parsons-live"
            >
                <span key={announcement.nonce}>{announcement.text}</span>
            </div>
            {/* The keyboard shortcuts, for sighted keyboard users, behind a
                disclosure that starts closed. A screen reader hears them too
                once the list is opened; each block's description already
                gives them otherwise. */}
            {interactive && (
                <div className="parsons-shortcuts">
                    <button
                        type="button"
                        className="parsons-shortcuts-toggle"
                        aria-expanded={shortcutsOpen}
                        aria-controls={`${id}-shortcuts`}
                        data-test="parsons-shortcuts-toggle"
                        onClick={() => setShortcutsOpen((open) => !open)}
                    >
                        <FontAwesomeIcon
                            icon={
                                (shortcutsOpen
                                    ? faChevronDown
                                    : faChevronRight) as IconProp
                            }
                            aria-hidden={true}
                        />
                        {t(
                            "parsons-shortcuts-toggle",
                            undefined,
                            "Keyboard shortcuts",
                        )}
                    </button>
                    <ul
                        id={`${id}-shortcuts`}
                        className="parsons-shortcuts-list"
                        hidden={!shortcutsOpen}
                        data-test="parsons-shortcuts"
                    >
                        <li>
                            {t(
                                "parsons-shortcut-move",
                                undefined,
                                "Enter or Space: move a block between the solution and the unused blocks",
                            )}
                        </li>
                        <li>
                            {t(
                                "parsons-shortcut-reorder",
                                { modifier },
                                `${modifier}+Up or ${modifier}+Down: move a block within the solution`,
                            )}
                        </li>
                        {indentation && (
                            <li>
                                {t(
                                    "parsons-shortcut-indent",
                                    { modifier },
                                    `${modifier}+Left or ${modifier}+Right: change a block's indentation in the solution`,
                                )}
                            </li>
                        )}
                    </ul>
                </div>
            )}
            {description}
            {checkWorkComponent}
            {answerResponseButton}
        </div>
    );
});
