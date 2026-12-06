import React, {
    useContext,
    useEffect,
    useRef,
    useState,
    ReactNode,
} from "react";
import { FontAwesomeIcon } from "@fortawesome/react-fontawesome";
import { IconProp } from "@fortawesome/fontawesome-svg-core";
import {
    faGripVertical,
    faRotateLeft,
    faXmark,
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
import "./matching.css";

interface MatchingSVs {
    [key: string]: any;
    hidden: boolean;
    disabled: boolean;
    fixed: boolean;
    label: string;
    labelHasLatex: boolean;
    shortDescription: string;
    descriptionChildInd: number;
    /*
     * Items are known by display slot only: premise slot `s` is the premise
     * shown at position `s` of the shuffled left column, and likewise for
     * responses. The renderer is never told the order the items were written
     * in, which pairs them (a `<match>` holds its premise and response
     * together). Each list below is indexed by slot (at `slot - 1`).
     */
    premiseSlotChildIndices: number[];
    responseSlotChildIndices: number[];
    /** The slots of the items not hidden, in display order. */
    activePremiseSlots: number[];
    activeResponseSlots: number[];
    premiseSlotTexts: string[];
    responseSlotTexts: string[];
    /** For each premise slot, the response slots it is matched to. */
    matchedResponseSlots: number[][];
    allowMultipleMatches: boolean;
    premisesLabel: string;
    responsesLabel: string;
    justSubmitted: boolean;
    colorCorrectness: boolean;
}

type DragState = {
    premise: number;
    dx: number;
    dy: number;
    /** The response (slot) under the pointer, if any. */
    target: number | null;
};

/** Where focus should go once the change it waits for has rendered. */
type PendingFocus = {
    find: () => HTMLElement | null;
    /** The element that had focus when the change was made. */
    from: Element | null;
    expires: number;
};

type PointerTracking = {
    premise: number;
    pointerId: number;
    startX: number;
    startY: number;
    dragging: boolean;
};

/** Elements inside a card that own their pointer interaction. */
const INTERACTIVE_SELECTOR =
    "a, button, input, textarea, select, summary, [contenteditable='true'], .jxgbox, .mq-editable-field";

/** A, B, …, Z, AA, AB, … for the response at display position `n` (from 1). */
export function letterFor(n: number): string {
    let s = "";
    let k = n;
    while (k > 0) {
        const r = (k - 1) % 26;
        s = String.fromCharCode(65 + r) + s;
        k = Math.floor((k - 1) / 26);
    }
    return s;
}

/**
 * A matching problem: the reader matches each premise (left column) to one
 * or more responses (right column).
 *
 * Every change goes through the worker's `setMatch` / `clearMatches`
 * actions, whether it came from a select, a checkbox, a remove button or a
 * pointer drop. The select (or checkboxes) on each premise is the complete
 * keyboard and single-pointer path on its own; dragging is a convenience.
 */
export default React.memo(function Matching(props: UseDoenetRendererProps) {
    const {
        componentIdx,
        id,
        SVs,
        docId,
        activityId,
        children,
        actions,
        callAction,
        flags,
    } = useDoenetRenderer<MatchingSVs>(props);

    const t = useT();
    const tContent = useContentT();

    const ref = useRef<HTMLDivElement | null>(null);
    const responseListRef = useRef<HTMLUListElement | null>(null);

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

    // The nonce gives the live region a fresh node each time, so a message
    // repeated verbatim is still announced.
    const [announcement, setAnnouncement] = useState({ text: "", nonce: 0 });

    // Which premises have their checkbox menu open (multiple mode).
    const [openMenus, setOpenMenus] = useState<Set<number>>(new Set());

    // A select only stores a pending choice; its button applies it. Arrow
    // keys on a closed select fire `change` on every press (Windows,
    // ChromeOS, Linux), and applying on `change` would move an item away
    // before the reader has chosen. Keyed by premise slot.
    const [pendingChoices, setPendingChoices] = useState<Map<number, string>>(
        new Map(),
    );

    // Set when Check Work was refused because of pending choices; the
    // message stays while any choice is still pending.
    const [checkBlocked, setCheckBlocked] = useState(false);

    const pointerRef = useRef<PointerTracking | null>(null);
    const [drag, setDrag] = useState<DragState | null>(null);

    const interactive = !SVs.disabled && !SVs.fixed;

    // In single-match mode a matched premise leaves the left column, so the
    // control that had focus may unmount. Focus is moved once the target
    // exists, unless the reader has moved it somewhere else meanwhile.
    const pendingFocusRef = useRef<PendingFocus | null>(null);
    useEffect(() => {
        const pending = pendingFocusRef.current;
        if (!pending) {
            return;
        }
        const active = document.activeElement;
        if (
            Date.now() > pending.expires ||
            (active && active !== document.body && active !== pending.from)
        ) {
            pendingFocusRef.current = null;
            return;
        }
        const target = pending.find();
        if (target) {
            pendingFocusRef.current = null;
            if (target !== active) {
                target.focus();
            }
        }
    });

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

    // The Check Work refusal ends once no choice is pending, so a later
    // pending choice does not bring the message back by itself.
    useEffect(() => {
        if (!checkBlocked) {
            return;
        }
        const anyPending =
            !SVs.allowMultipleMatches &&
            [...pendingChoices].some(([premise, value]) => {
                const current = SVs.matchedResponseSlots?.[premise - 1]?.[0];
                return value !== (current === undefined ? "" : String(current));
            });
        if (!anyPending) {
            setCheckBlocked(false);
        }
    }, [
        checkBlocked,
        pendingChoices,
        SVs.matchedResponseSlots,
        SVs.allowMultipleMatches,
    ]);

    // A drag cannot outlive interactivity.
    useEffect(() => {
        if (drag && !interactive) {
            cancelDrag();
        }
    }, [drag, interactive]);

    if (SVs.hidden) {
        return null;
    }

    const multiple = SVs.allowMultipleMatches;
    // Slots count in display order, so the slots shown, in order.
    const premiseOrder = SVs.activePremiseSlots;
    const responseOrder = SVs.activeResponseSlots;

    // Display labels: premises are numbered and responses lettered by their
    // display position, so a select option ("B: 1863") points at a visible
    // badge.
    const premiseNumber = new Map(premiseOrder.map((p, i) => [p, i + 1]));
    const responseLetter = new Map(
        responseOrder.map((r, i) => [r, letterFor(i + 1)]),
    );

    const premiseText = (p: number) =>
        SVs.premiseSlotTexts[p - 1]?.trim() || String(premiseNumber.get(p));
    // A response with no text (an image, a graph) is named by its letter.
    const responseHasText = (r: number) =>
        Boolean(SVs.responseSlotTexts[r - 1]?.trim());
    const responseText = (r: number) =>
        SVs.responseSlotTexts[r - 1]?.trim() || responseLetter.get(r) || "";
    /** The option label: "B: 1863", or just "B" for a response with no text. */
    const optionLabel = (r: number) => {
        const args = {
            letter: responseLetter.get(r) ?? "",
            response: responseText(r),
        };
        return responseHasText(r)
            ? t("matching-option", args, `${args.letter}: ${args.response}`)
            : args.letter;
    };
    const matchedOf = (p: number) => SVs.matchedResponseSlots[p - 1] ?? [];

    // Single mode: a matched premise is "used up" and shows only as the chip
    // under its response. Multiple mode keeps every premise on the left.
    const leftPremises = multiple
        ? premiseOrder
        : premiseOrder.filter((p) => matchedOf(p).length === 0);

    /**
     * Single mode: whether `premise`'s list shows a choice that is not its
     * applied state (its Match or Move button has not been pressed).
     */
    function hasPendingChoice(premise: number) {
        if (multiple) {
            return false;
        }
        const pending = pendingChoices.get(premise);
        const current = matchedOf(premise)[0];
        return (
            pending !== undefined &&
            pending !== (current === undefined ? "" : String(current))
        );
    }
    const pendingPremises = premiseOrder.filter(hasPendingChoice);

    const find = (selector: string) => () =>
        ref.current?.querySelector<HTMLElement>(selector) ?? null;
    const leftPremiseSelector = (p: number) =>
        `[data-test="matching-premises"] [data-premise-slot="${p}"]`;
    const chipSelector = (p: number, r: number) =>
        `[data-test="matching-responses"] [data-response-slot="${r}"] [data-chip-premise-slot="${p}"]`;

    function focusLater(findTarget: () => HTMLElement | null) {
        pendingFocusRef.current = {
            find: findTarget,
            from: document.activeElement,
            expires: Date.now() + 5000,
        };
    }

    /**
     * Where focus goes when `premise` leaves the left column: the next
     * unmatched premise's select (or the previous one), else the premise's
     * new chip under `response`.
     */
    function focusAfterPlacing(premise: number, response: number) {
        const others = leftPremises.filter((p) => p !== premise);
        const position = premiseOrder.indexOf(premise);
        const next =
            others.find((p) => premiseOrder.indexOf(p) > position) ??
            others[others.length - 1];
        if (next !== undefined) {
            focusLater(
                find(
                    `${leftPremiseSelector(next)} [data-test="matching-select"]`,
                ),
            );
        } else {
            focusLater(
                find(
                    `${chipSelector(premise, response)} [data-test="matching-chip-select"]`,
                ),
            );
        }
    }

    /** Where focus goes when a chip of `premise` is removed. */
    function focusAfterRemoving(premise: number) {
        focusLater(
            find(
                `${leftPremiseSelector(premise)} ${
                    multiple
                        ? '[data-test="matching-menu-button"]'
                        : '[data-test="matching-select"]'
                }`,
            ),
        );
    }

    function announce(text: string) {
        setAnnouncement((previous) => ({ text, nonce: previous.nonce + 1 }));
    }

    function cancelDrag() {
        pointerRef.current = null;
        setDrag(null);
    }

    function setMatch(
        premise: number,
        response: number,
        matched: boolean,
    ): boolean {
        if (!interactive) {
            return false;
        }
        const current = matchedOf(premise);
        if (matched === current.includes(response)) {
            return false;
        }
        callAction({
            action: actions.setMatch,
            args: { premiseSlot: premise, responseSlot: response, matched },
        });
        clearPendingChoice(premise);
        const args = {
            premise: premiseText(premise),
            response: responseText(response),
            letter: responseLetter.get(response) ?? "",
            list: SVs.premisesLabel,
        };
        let message: string;
        if (matched) {
            message = responseHasText(response)
                ? t(
                      "matching-announce-matched",
                      args,
                      `${args.premise} matched to ${args.letter}, ${args.response}.`,
                  )
                : t(
                      "matching-announce-matched-letter",
                      args,
                      `${args.premise} matched to ${args.letter}.`,
                  );
        } else if (!multiple) {
            message = t(
                "matching-announce-returned",
                args,
                `${args.premise} removed from ${args.letter} and returned to ${args.list}.`,
            );
        } else {
            message = t(
                "matching-announce-unmatched",
                args,
                `${args.premise} removed from ${args.letter}.`,
            );
        }
        announce(message);
        return true;
    }

    /** Matches `premise` to `response`, keeping focus in a sensible place. */
    function place(premise: number, response: number) {
        const wasOnLeft = matchedOf(premise).length === 0;
        const focusInPremise = Boolean(
            ref.current
                ?.querySelector(leftPremiseSelector(premise))
                ?.contains(document.activeElement),
        );
        const focusInChip = Boolean(
            ref.current
                ?.querySelector(`[data-chip-premise-slot="${premise}"]`)
                ?.contains(document.activeElement),
        );
        if (!setMatch(premise, response, true) || multiple) {
            return;
        }
        if (wasOnLeft && focusInPremise) {
            focusAfterPlacing(premise, response);
        } else if (focusInChip) {
            // The chip moves to another response; follow it.
            focusLater(
                find(
                    `${chipSelector(premise, response)} [data-test="matching-chip-select"]`,
                ),
            );
        }
    }

    /** Removes every match of `premise`; focus follows it back. */
    function unplace(premise: number) {
        let changed = false;
        for (const r of matchedOf(premise)) {
            changed = setMatch(premise, r, false) || changed;
        }
        if (changed) {
            focusAfterRemoving(premise);
        }
    }

    function clearPendingChoice(premise: number) {
        setPendingChoices((previous) => {
            if (!previous.has(premise)) {
                return previous;
            }
            const next = new Map(previous);
            next.delete(premise);
            return next;
        });
    }

    function setPendingChoice(premise: number, value: string) {
        setPendingChoices((previous) => new Map(previous).set(premise, value));
    }

    function applyChoice(premise: number, value: string) {
        if (value === "") {
            unplace(premise);
        } else {
            place(premise, Number(value));
        }
    }

    function reset() {
        if (!interactive) {
            return;
        }
        callAction({ action: actions.clearMatches });
        setPendingChoices(new Map());
        announce(
            t("matching-announce-reset", undefined, "All matches cleared."),
        );
        // The reset button stays where it is, so focus is not disturbed.
    }

    function toggleMenu(premise: number) {
        setOpenMenus((previous) => {
            const next = new Set(previous);
            if (next.has(premise)) {
                next.delete(premise);
            } else {
                next.add(premise);
            }
            return next;
        });
    }

    /** The response under `(x, y)`, by geometry (the dragged card is ignored). */
    function responseAt(x: number, y: number): number | null {
        const items =
            responseListRef.current?.querySelectorAll<HTMLElement>(
                "li[data-response-slot]",
            ) ?? [];
        for (const li of Array.from(items)) {
            const r = li.getBoundingClientRect();
            if (x >= r.left && x <= r.right && y >= r.top && y <= r.bottom) {
                return Number(li.dataset.responseSlot);
            }
        }
        return null;
    }

    function onPointerDown(
        e: React.PointerEvent<HTMLElement>,
        premise: number,
    ) {
        if (!interactive || !e.isPrimary || pointerRef.current) {
            return;
        }
        if (e.pointerType === "mouse" && e.button !== 0) {
            return;
        }
        if ((e.target as HTMLElement).closest(INTERACTIVE_SELECTOR)) {
            return;
        }
        pointerRef.current = {
            premise,
            pointerId: e.pointerId,
            startX: e.clientX,
            startY: e.clientY,
            dragging: false,
        };
        // A mouse or pen keeps sending moves to the card even when one lands
        // past its edge, so a quick drag is not lost. A touch is captured
        // only once it drags (from the handle), so elsewhere it can scroll.
        if (e.pointerType !== "touch") {
            try {
                e.currentTarget.setPointerCapture(e.pointerId);
            } catch {
                // Synthetic events or an already-released pointer.
            }
        }
    }

    function onPointerMove(
        e: React.PointerEvent<HTMLElement>,
        premise: number,
    ) {
        const tracking = pointerRef.current;
        if (
            !tracking ||
            tracking.premise !== premise ||
            e.pointerId !== tracking.pointerId
        ) {
            return;
        }
        const dx = e.clientX - tracking.startX;
        const dy = e.clientY - tracking.startY;
        if (!tracking.dragging) {
            if (
                Math.abs(dx) <= POINTER_DRAG_THRESHOLD &&
                Math.abs(dy) <= POINTER_DRAG_THRESHOLD
            ) {
                return;
            }
            tracking.dragging = true;
            if (!e.currentTarget.hasPointerCapture?.(e.pointerId)) {
                try {
                    e.currentTarget.setPointerCapture(e.pointerId);
                } catch {
                    // Synthetic events or an already-released pointer.
                }
            }
        }
        e.preventDefault();
        setDrag({ premise, dx, dy, target: responseAt(e.clientX, e.clientY) });
    }

    function onPointerUp(e: React.PointerEvent<HTMLElement>) {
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
        setDrag(null);
        const target = responseAt(e.clientX, e.clientY);
        if (target !== null) {
            place(tracking.premise, target);
        }
    }

    function onPointerCancel(e: React.PointerEvent<HTMLElement>) {
        if (
            pointerRef.current &&
            e.pointerId === pointerRef.current.pointerId
        ) {
            cancelDrag();
        }
    }

    function renderPremiseControl(premise: number) {
        const text = premiseText(premise);
        const matched = matchedOf(premise);
        if (!multiple) {
            return (
                <div className="matching-control">
                    {renderChoice(premise, matched[0], "match")}
                </div>
            );
        }

        const open = openMenus.has(premise);
        const menuId = `${id}-premise-${premise}-menu`;
        return (
            <div className="matching-control">
                <button
                    type="button"
                    className="matching-button"
                    data-test="matching-menu-button"
                    aria-expanded={open}
                    aria-controls={menuId}
                    disabled={!interactive}
                    onClick={() => toggleMenu(premise)}
                >
                    {t(
                        "matching-choose-matches",
                        { premise: text },
                        `Choose matches for ${text}`,
                    )}
                </button>
                {open && (
                    <fieldset
                        id={menuId}
                        className="matching-menu"
                        data-test="matching-menu"
                    >
                        <legend className="visually-hidden">
                            {t(
                                "matching-match-group-label",
                                { premise: text },
                                `Matches for ${text}`,
                            )}
                        </legend>
                        {responseOrder.map((r) => {
                            const checkboxId = `${id}-premise-${premise}-response-${r}`;
                            return (
                                <div key={r} className="matching-menu-item">
                                    <input
                                        type="checkbox"
                                        id={checkboxId}
                                        checked={matched.includes(r)}
                                        disabled={!interactive}
                                        onChange={(e) =>
                                            setMatch(
                                                premise,
                                                r,
                                                e.target.checked,
                                            )
                                        }
                                    />
                                    <label htmlFor={checkboxId}>
                                        {optionLabel(r)}
                                    </label>
                                </div>
                            );
                        })}
                    </fieldset>
                )}
            </div>
        );
    }

    function renderPremise(premise: number) {
        const number = premiseNumber.get(premise);
        const dragging = drag?.premise === premise;
        const matched = matchedOf(premise);
        const letters = responseOrder
            .filter((r) => matched.includes(r))
            .map((r) => responseLetter.get(r))
            .join(", ");
        const classNames = ["matching-card", "matching-premise"];
        if (interactive) {
            classNames.push("matching-card-interactive");
        }
        if (dragging) {
            classNames.push("matching-card-dragging");
        }
        const style: React.CSSProperties = {};
        if (dragging && drag) {
            style.transform = `translate(${drag.dx}px, ${drag.dy}px)`;
        }
        return (
            <li
                key={premise}
                className={classNames.join(" ")}
                data-test="matching-premise"
                data-premise-slot={premise}
                style={style}
                onPointerDown={(e) => onPointerDown(e, premise)}
                onPointerMove={(e) => onPointerMove(e, premise)}
                onPointerUp={onPointerUp}
                onPointerCancel={onPointerCancel}
                onLostPointerCapture={onPointerCancel}
                onDragStart={(e) => e.preventDefault()}
            >
                <div className="matching-card-row">
                    {interactive && (
                        <span className="matching-handle" aria-hidden={true}>
                            <FontAwesomeIcon
                                icon={faGripVertical as IconProp}
                            />
                        </span>
                    )}
                    <span className="matching-badge" aria-hidden={true}>
                        {number}
                    </span>
                    <div className="matching-card-content">
                        {children[SVs.premiseSlotChildIndices[premise - 1]]}
                    </div>
                </div>
                <div className="matching-card-row matching-card-footer">
                    {/* In single mode every premise on the left is
                        unmatched, so the line would only repeat that. */}
                    {multiple && (
                        <span
                            className="matching-matched-to"
                            data-test="matching-matched-to"
                        >
                            {t(
                                "matching-matched-to",
                                {
                                    letters:
                                        letters ||
                                        t(
                                            "matching-not-matched",
                                            undefined,
                                            "Not matched",
                                        ),
                                },
                                `Matched to: ${letters || "Not matched"}`,
                            )}
                        </span>
                    )}
                    {renderPremiseControl(premise)}
                </div>
            </li>
        );
    }

    /**
     * Single mode: a select that stores a pending choice and the button that
     * applies it. "match" sits on a premise in the left column; "move" sits on
     * a placed chip, where "Not matched" returns the premise to the left.
     */
    function renderChoice(
        premise: number,
        current: number | undefined,
        kind: "match" | "move",
    ) {
        const text = premiseText(premise);
        const currentValue = current === undefined ? "" : String(current);
        const value = pendingChoices.get(premise) ?? currentValue;
        const canApply = interactive && value !== currentValue;
        const selectId =
            kind === "match"
                ? `${id}-premise-${premise}-select`
                : `${id}-premise-${premise}-chip-select`;
        // A choice not applied yet: the button is highlighted and a short
        // note says so, which the select and the button are described by
        // (read when focused, not announced on every change).
        const pending = canApply;
        const noteId = `${selectId}-pending`;
        return (
            <span className="matching-choice">
                <label htmlFor={selectId} className="visually-hidden">
                    {kind === "match"
                        ? t(
                              "matching-match-select-label",
                              { premise: text },
                              `Match ${text} to`,
                          )
                        : t(
                              "matching-move-select-label",
                              { premise: text },
                              `Move ${text} to`,
                          )}
                </label>
                <select
                    id={selectId}
                    className="matching-select"
                    data-test={
                        kind === "match"
                            ? "matching-select"
                            : "matching-chip-select"
                    }
                    value={value}
                    disabled={!interactive}
                    aria-describedby={pending ? noteId : undefined}
                    onChange={(e) => setPendingChoice(premise, e.target.value)}
                >
                    <option value="">
                        {t("matching-not-matched", undefined, "Not matched")}
                    </option>
                    {responseOrder.map((r) => (
                        <option key={r} value={r}>
                            {optionLabel(r)}
                        </option>
                    ))}
                </select>
                <button
                    type="button"
                    className={
                        pending
                            ? "matching-button matching-button-pending"
                            : "matching-button"
                    }
                    data-test={
                        kind === "match"
                            ? "matching-apply"
                            : "matching-chip-apply"
                    }
                    aria-describedby={pending ? noteId : undefined}
                    // aria-disabled keeps the button focusable, so it is
                    // found while tabbing before a choice is made.
                    aria-disabled={!canApply}
                    aria-label={
                        kind === "match"
                            ? t(
                                  "matching-apply-match-label",
                                  { premise: text },
                                  `Match ${text}`,
                              )
                            : t(
                                  "matching-apply-move-label",
                                  { premise: text },
                                  `Move ${text}`,
                              )
                    }
                    disabled={!interactive}
                    onClick={() => {
                        if (canApply) {
                            applyChoice(premise, value);
                        }
                    }}
                >
                    {kind === "match"
                        ? t("matching-apply-match", undefined, "Match")
                        : t("matching-apply-move", undefined, "Move")}
                </button>
                {pending && (
                    <span
                        id={noteId}
                        className="matching-pending-note"
                        data-test="matching-pending-note"
                    >
                        {kind === "match"
                            ? t(
                                  "matching-pending-match",
                                  undefined,
                                  "Not matched yet: press Match",
                              )
                            : t(
                                  "matching-pending-move",
                                  undefined,
                                  "Not moved yet: press Move",
                              )}
                    </span>
                )}
            </span>
        );
    }

    function renderResponse(response: number) {
        const letter = responseLetter.get(response) ?? "";
        const isTarget = drag?.target === response;
        const placed = premiseOrder.filter((p) =>
            matchedOf(p).includes(response),
        );
        const classNames = ["matching-card", "matching-response"];
        if (isTarget) {
            classNames.push("matching-drop-target");
        }
        return (
            <li
                key={response}
                className={classNames.join(" ")}
                data-test="matching-response"
                data-response-slot={response}
            >
                <div className="matching-card-row">
                    <span className="matching-badge matching-letter">
                        {letter}
                    </span>
                    <div className="matching-card-content">
                        {children[SVs.responseSlotChildIndices[response - 1]]}
                    </div>
                </div>
                {placed.length > 0 && (
                    <ul
                        className="matching-placed"
                        aria-label={t(
                            "matching-placed-list-label",
                            { letter },
                            `Items matched to ${letter}`,
                        )}
                    >
                        {placed.map((p) => {
                            const text = premiseText(p);
                            const removeLabel = t(
                                "matching-remove",
                                { premise: text, letter },
                                `Remove ${text} from ${letter}`,
                            );
                            return (
                                <li
                                    key={p}
                                    className="matching-chip"
                                    data-test="matching-chip"
                                    data-chip-premise-slot={p}
                                >
                                    <span
                                        className="matching-badge"
                                        aria-hidden={true}
                                    >
                                        {premiseNumber.get(p)}
                                    </span>
                                    {/* Single mode shows the premise only
                                        here, so render it in full (math,
                                        images). A child renders once, so a
                                        second match (only from an odd saved
                                        state) falls back to text. */}
                                    {multiple ||
                                    matchedOf(p)[0] !== response ? (
                                        <span className="matching-chip-text">
                                            {text}
                                        </span>
                                    ) : (
                                        <div className="matching-chip-text matching-card-content">
                                            {
                                                children[
                                                    SVs.premiseSlotChildIndices[
                                                        p - 1
                                                    ]
                                                ]
                                            }
                                        </div>
                                    )}
                                    <span className="matching-chip-controls">
                                        {!multiple &&
                                            renderChoice(p, response, "move")}
                                        <button
                                            type="button"
                                            className="matching-button matching-icon-button"
                                            data-test="matching-remove"
                                            aria-label={removeLabel}
                                            title={removeLabel}
                                            disabled={!interactive}
                                            onClick={() => {
                                                if (
                                                    setMatch(p, response, false)
                                                ) {
                                                    focusAfterRemoving(p);
                                                }
                                            }}
                                        >
                                            <FontAwesomeIcon
                                                icon={faXmark as IconProp}
                                            />
                                        </button>
                                    </span>
                                </li>
                            );
                        })}
                    </ul>
                )}
            </li>
        );
    }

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

    const baseName =
        SVs.shortDescription ||
        t("matching-default-name", undefined, "Match the items");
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
            <AnswerResponseButton
                answerId={id}
                answerComponentIdx={componentIdx}
                docId={docId}
                activityId={activityId}
                numResponses={answerResponseCounts?.[id]}
                flags={flags}
            />
        );
    }

    /**
     * Check Work refuses while a choice is pending: it is never applied for
     * the reader. The refusal is shown and announced, and focus goes to the
     * first item with a pending choice.
     */
    function checkWork() {
        if (pendingPremises.length === 0) {
            setCheckBlocked(false);
            submitActionWithPending();
            return;
        }
        setCheckBlocked(true);
        announce(pendingMessage(pendingPremises.length));
        const first = pendingPremises[0];
        const select =
            matchedOf(first).length === 0
                ? find(
                      `${leftPremiseSelector(first)} [data-test="matching-select"]`,
                  )()
                : ref.current?.querySelector<HTMLElement>(
                      `[data-chip-premise-slot="${first}"] [data-test="matching-chip-select"]`,
                  );
        select?.focus();
    }

    function pendingMessage(count: number) {
        return t(
            "matching-pending-check-blocked",
            { count },
            count === 1
                ? "1 item has a choice that isn't applied yet. Press Match or clear the choice."
                : `${count} items have a choice that isn't applied yet. Press Match or clear the choice.`,
        );
    }

    const checkWorkComponent = createCheckWorkComponent(
        SVs,
        id,
        validationState,
        checkWork,
        wantsFullCheckWorkButton(SVs, true),
        isPending,
        tContent,
    );

    const columnsClassNames = ["matching-columns"];
    if (SVs.colorCorrectness && validationState !== "unvalidated") {
        columnsClassNames.push(`matching-${validationState}`);
    }

    const premisesLabelId = `${id}-premises-label`;
    const responsesLabelId = `${id}-responses-label`;
    const instructionsId = `${id}-instructions`;

    return (
        <div
            id={id}
            ref={ref}
            className="matching-root"
            data-test="matching-root"
            role="group"
            aria-labelledby={hasLabel ? labelId : undefined}
            aria-label={hasLabel ? undefined : describedName}
            aria-description={hasLabel ? describedName : undefined}
            aria-describedby={instructionsId}
            aria-details={descriptionId}
        >
            {hasLabel && (
                <div id={labelId} className="matching-label">
                    {label}
                </div>
            )}
            <p id={instructionsId} className="matching-instructions">
                {multiple
                    ? t(
                          "matching-instructions-multiple",
                          undefined,
                          "Drag an item onto a match, or use the control on each item to choose its matches. An item can have more than one match.",
                      )
                    : t(
                          "matching-instructions",
                          undefined,
                          "Drag an item onto a match, or choose its match in the list on the item and press Match. A matched item moves under its match, where you can move or remove it.",
                      )}
            </p>
            <div className={columnsClassNames.join(" ")}>
                <div className="matching-column" data-test="matching-premises">
                    <div id={premisesLabelId} className="matching-column-label">
                        {SVs.premisesLabel}
                    </div>
                    {leftPremises.length > 0 || premiseOrder.length === 0 ? (
                        <ul
                            className="matching-list"
                            aria-labelledby={premisesLabelId}
                        >
                            {leftPremises.map(renderPremise)}
                        </ul>
                    ) : (
                        <p
                            className="matching-all-placed"
                            data-test="matching-all-placed"
                        >
                            {t(
                                "matching-all-placed",
                                undefined,
                                "All items are matched. Use the controls under each match to move or remove an item.",
                            )}
                        </p>
                    )}
                </div>
                <div className="matching-column" data-test="matching-responses">
                    <div
                        id={responsesLabelId}
                        className="matching-column-label"
                    >
                        {SVs.responsesLabel}
                    </div>
                    <ul
                        ref={responseListRef}
                        className="matching-list"
                        aria-labelledby={responsesLabelId}
                    >
                        {responseOrder.map(renderResponse)}
                    </ul>
                </div>
            </div>
            <div
                className="visually-hidden"
                aria-live="polite"
                aria-atomic={true}
                data-test="matching-live"
            >
                <span key={announcement.nonce}>{announcement.text}</span>
            </div>
            {description}
            {checkBlocked && pendingPremises.length > 0 && (
                <p
                    className="matching-check-blocked"
                    data-test="matching-check-blocked"
                >
                    {pendingMessage(pendingPremises.length)}
                </p>
            )}
            <div className="matching-actions">
                <button
                    type="button"
                    className="matching-button"
                    data-test="matching-reset"
                    disabled={!interactive}
                    onClick={reset}
                >
                    <FontAwesomeIcon icon={faRotateLeft as IconProp} />{" "}
                    {t("matching-reset", undefined, "Reset")}
                </button>
                {checkWorkComponent}
            </div>
            {answerResponseButton}
        </div>
    );
});
