import React, { useEffect, useRef, useState, ReactNode } from "react";
import { EdgeScroll } from "./_edge-scroll";
import { FontAwesomeIcon } from "@fortawesome/react-fontawesome";
import {
    faCircleExclamation,
    faGripVertical,
    faRotateLeft,
    faXmark,
} from "@fortawesome/free-solid-svg-icons";
import { BasicComponent } from "../types";
import { Element } from "../element";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { extendAncestorChain, suffixedId, useElementId } from "../utils";
import { AnswerResponseButton } from "./_answer-responses";
import {
    CheckWorkButton,
    defaultSubmitLabel,
    useSubmitWithPending,
    validationState,
} from "./_check-work";
import { processLabelWithMath } from "./_labeled-input";
import { childDescription } from "./_description";
import {
    cardTextOf,
    type MatchingSVs,
    numCardsInPool,
    openMoveMessage,
    type PendingMove,
    type PileInfo,
    pileNameOf,
    pileOfSlots,
    submitMessage,
} from "./_matching-open-sort";
import { withValidationState } from "./_input-credit";
import { useContentT, useT } from "../../i18n";
import "./matching.css";
import { useCoreAction } from "./_core-action";
import { asArray } from "./_view-values";

/** What a dragged item would be dropped on. */
type DropTarget =
    /** A response (matching). */
    | { kind: "response"; slot: number }
    /** Another card, in the pool or in a pile (open mode). */
    | { kind: "card"; slot: number }
    /** A pile (open mode). */
    | { kind: "pile"; pile: number }
    /** The "New pile" zone (open mode). */
    | { kind: "new" }
    /** The pool of cards not in a pile (open mode). */
    | { kind: "pool" };

/** A move of a card in open mode. */
type OpenMove =
    | { kind: "pile"; pile: number }
    | { kind: "new" }
    | { kind: "pool" }
    | { kind: "card"; onto: number };

type DragState = {
    premise: number;
    dx: number;
    dy: number;
    /** What is under the pointer, if it would take the item. */
    target: DropTarget | null;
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
    /** Where it is now. */
    x: number;
    y: number;
    dragging: boolean;
    /** Once it drags: what scrolls the page at its edges. */
    edgeScroll?: EdgeScroll;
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

/** How far a pointer moves before a press is a drag, as the current
 * viewer's `POINTER_DRAG_THRESHOLD`. */
const POINTER_DRAG_THRESHOLD = 1;

type MatchingData = { props: MatchingSVs };

/**
 * Matching and card sort: the reader matches each premise (left column) to
 * one or more responses (right column), or, for a `<cardSort>` (open mode),
 * sorts the cards into piles of their own making. The current viewer's
 * `matching.tsx`, with its markup, classes and keyboard paths.
 *
 * Every change goes through the core's `setMatch`, `setMatchWith` and
 * `clearMatches` actions, whether it came from a select, a checkbox, a
 * remove button or a pointer drop; Check Work is `submitAnswer`. The
 * select (or checkboxes) on each premise is the complete keyboard and
 * single-pointer path on its own; dragging is a convenience.
 *
 * Items are drawn from the element's children by index (the props'
 * `premiseSlotChildIndices`, `responseSlotChildIndices` and
 * `descriptionChildInd`), as the current core sends them.
 */
/** The slots 1 to `n`: the order of items shown when none is sent. */
function naturalSlots(n: number) {
    return Array.from({ length: n }, (_, i) => i + 1);
}

/**
 * The props as sent, with the lists the core may leave out (a matching
 * whose order is not sent) as the current viewer takes them: items in their
 * natural order, nothing matched.
 */
function withDefaults(props: MatchingData["props"]): MatchingData["props"] {
    const p = props as Partial<MatchingData["props"]>;
    // A list that is not one is left out too, and so is a count that is
    // not a count.
    const list = <T,>(value: T[] | undefined, otherwise: T[]) =>
        Array.isArray(value) ? value : otherwise;
    const count = (value: number | undefined, otherwise: number) =>
        Number.isSafeInteger(value) && value! >= 0 ? value! : otherwise;
    const premiseIndices = list(p.premiseSlotChildIndices, []);
    const responseIndices = list(p.responseSlotChildIndices, []);
    const numPremises = count(p.numPremises, premiseIndices.length);
    const numResponses = count(p.numResponses, responseIndices.length);
    const activePremiseSlots = list(
        p.activePremiseSlots,
        naturalSlots(numPremises),
    );
    return {
        ...props,
        numPremises,
        numResponses,
        premiseSlotChildIndices: premiseIndices,
        responseSlotChildIndices: responseIndices,
        activePremiseSlots,
        activeResponseSlots: list(
            p.activeResponseSlots,
            naturalSlots(numResponses),
        ),
        premiseSlotTexts: list(p.premiseSlotTexts, []),
        responseSlotTexts: list(p.responseSlotTexts, []),
        matchedResponseSlots: list(
            p.matchedResponseSlots,
            activePremiseSlots.map(() => []),
        ),
    };
}

export const Matching: BasicComponent<MatchingData> = ({
    node,
    htmlId,
    ancestors,
    annotation,
}) => {
    const SVs = withDefaults(node.data.props);
    const t = useT();
    // A verdict is the document's word, as `DoenetViewer`'s (`tContent`).
    const tContent = useContentT();
    const onServer = useAppSelector(renderingOnServerSelector);
    const id = useElementId(htmlId);
    const inner = extendAncestorChain(ancestors, node.data.id, annotation);

    const callAction = useCoreAction(node.name, node.data.id);

    /** The child at `index` of the element's children, drawn. */
    function child(index: number | undefined): ReactNode {
        if (index === undefined || index < 0) return null;
        const c = node.children[index];
        if (c == null) return null;
        if (typeof c === "string") return c;
        return (
            <Element id={c.id} ancestors={inner} annotation={c.annotation} />
        );
    }

    const ref = useRef<HTMLDivElement | null>(null);
    const responseListRef = useRef<HTMLUListElement | null>(null);

    const checkState = validationState({
        justSubmitted: SVs.justSubmitted,
        numAttemptsLeft: SVs.numAttemptsLeft,
        creditAchieved: SVs.creditAchieved,
    });
    const submit = React.useCallback(
        () => callAction("submitAnswer"),
        [callAction],
    );
    const { pending: isPending, submitWithPending: submitActionWithPending } =
        useSubmitWithPending(submit);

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

    // A drag scrolls the page no more once this is gone.
    useEffect(() => () => pointerRef.current?.edgeScroll?.stop(), []);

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

    // Open mode announces a move once the worker has made it: only then is
    // the number of a new pile known (a pile whose cards are all hidden keeps
    // its number, so the renderer cannot work it out).
    const pendingMoveRef = useRef<PendingMove | null>(null);
    useEffect(() => {
        const pending = pendingMoveRef.current;
        if (!pending) {
            return;
        }
        if (!SVs.openSort || Date.now() > pending.expires) {
            pendingMoveRef.current = null;
            return;
        }
        const message = openMoveMessage(SVs, pending, t);
        if (message !== null) {
            pendingMoveRef.current = null;
            setAnnouncement((previous) => ({
                text: message,
                nonce: previous.nonce + 1,
            }));
        }
    });

    // After Check Work, announce the cards left in the pool (open mode) and
    // the number of items marked for another look. Not on load: a restored
    // submission is not news.
    const submitAnnouncementRef = useRef({
        armed: !SVs.justSubmitted,
        said: "",
    });
    useEffect(() => {
        const state = submitAnnouncementRef.current;
        if (!SVs.justSubmitted) {
            state.armed = true;
            state.said = "";
            return;
        }
        if (!state.armed) {
            return;
        }
        const message = submitMessage(SVs, t);
        if (message && message !== state.said) {
            state.said = message;
            setAnnouncement((previous) => ({
                text: message,
                nonce: previous.nonce + 1,
            }));
        }
    });

    if (SVs.hidden) {
        return null;
    }

    const multiple = SVs.allowMultipleMatches;
    const openSort = Boolean(SVs.openSort);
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
        openSort
            ? cardTextOf(SVs, p, t)
            : SVs.premiseSlotTexts[p - 1]?.trim() ||
              String(premiseNumber.get(p));
    // A response with no text (an image, a graph) is named by its letter.
    const responseHasText = (r: number) =>
        Boolean(SVs.responseSlotTexts[r - 1]?.trim());
    const responseText = (r: number) =>
        SVs.responseSlotTexts[r - 1]?.trim() || responseLetter.get(r) || "";
    /** The option label: "B: 1863", or just "B" for a response with no text. */
    const optionLabel = (r: number) => {
        const letter = responseLetter.get(r) ?? "";
        return responseHasText(r) ? `${letter}: ${responseText(r)}` : letter;
    };
    const matchedOf = (p: number) => SVs.matchedResponseSlots[p - 1] ?? [];

    // Open mode: the reader's piles stand where the responses would be.
    const piles = openSort ? (SVs.piles ?? []) : [];
    const pileOf = pileOfSlots(piles);
    const pileByNumber = new Map(piles.map((info) => [info.pile, info]));

    // Item feedback: the premises (cards) marked for another look.
    const marked = new Set(asArray(SVs.itemFeedback));
    const markText = openSort
        ? t("cardsort-feedback-check-card", undefined, "Check this card")
        : t("matching-feedback-check-item", undefined, "Check this item");
    /** A premise's name on its controls, with its mark if it has one. */
    function controlName(p: number) {
        const item = premiseText(p);
        if (!marked.has(p)) {
            return item;
        }
        return openSort
            ? t(
                  "cardsort-feedback-card-name",
                  { card: item },
                  `${item} (Check this card)`,
              )
            : t(
                  "matching-feedback-item-name",
                  { item },
                  `${item} (Check this item)`,
              );
    }

    // Single mode: a matched premise is "used up" and shows only as the chip
    // under its response. Multiple mode keeps every premise on the left. Open
    // mode: a card in a pile shows only as a chip in its pile.
    const leftPremises = openSort
        ? premiseOrder.filter((p) => !pileOf.has(p))
        : multiple
          ? premiseOrder
          : premiseOrder.filter((p) => matchedOf(p).length === 0);

    /**
     * Single mode: whether `premise`'s list shows a choice that is not its
     * applied state (its Match or Move button has not been pressed). Open
     * mode (`<cardSort>`) has no pending cue and Check Work does not refuse
     * there: a card's applied state is its pile, not a matched response.
     */
    function hasPendingChoice(premise: number) {
        if (multiple || openSort) {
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
        pointerRef.current?.edgeScroll?.stop();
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
        callAction("setMatch", {
            premiseSlot: premise,
            responseSlot: response,
            matched,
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
        callAction("clearMatches");
        setPendingChoices(new Map());
        pendingMoveRef.current = null;
        const list = SVs.premisesLabel;
        announce(
            openSort
                ? t(
                      "cardsort-announce-reset",
                      { list },
                      `All cards returned to ${list}.`,
                  )
                : t(
                      "matching-announce-reset",
                      undefined,
                      "All matches cleared.",
                  ),
        );
        // The reset button stays where it is, so focus is not disturbed.
    }

    /** Open mode: whether the worker would ignore `move` of `card`. */
    function isNoopMove(card: number, move: OpenMove): boolean {
        const from = pileOf.get(card) ?? 0;
        switch (move.kind) {
            case "pool":
                return from === 0;
            case "pile":
                return move.pile === from || !pileByNumber.has(move.pile);
            case "new":
                // A card alone in its pile is already in a pile of its own.
                return (
                    from !== 0 &&
                    (pileByNumber.get(from)?.cardSlots.length ?? 0) <= 1
                );
            case "card": {
                if (move.onto === card || !premiseNumber.has(move.onto)) {
                    return true;
                }
                const ontoPile = pileOf.get(move.onto) ?? 0;
                return ontoPile !== 0 && ontoPile === from;
            }
        }
    }

    /** Open mode: the move a select's value stands for. */
    function moveFromChoice(value: string): OpenMove {
        if (value === "") {
            return { kind: "pool" };
        }
        if (value === "new") {
            return { kind: "new" };
        }
        return { kind: "pile", pile: Number(value) };
    }

    /** Open mode: the select of `card`'s chip, once it is in another pile. */
    function chipSelectAwayFrom(card: number, from: number) {
        return () => {
            const chip = ref.current?.querySelector<HTMLElement>(
                `[data-test="matching-responses"] [data-chip-premise-slot="${card}"]`,
            );
            if (
                !chip ||
                chip.closest("[data-pile]")?.getAttribute("data-pile") ===
                    String(from)
            ) {
                return null;
            }
            return chip.querySelector<HTMLElement>(
                '[data-test="matching-chip-select"]',
            );
        };
    }

    /**
     * Open mode: moves `card`, and if focus was on the card, keeps it in a
     * sensible place. The move is announced once the worker has made it.
     */
    function moveCard(card: number, move: OpenMove): boolean {
        if (!interactive || isNoopMove(card, move)) {
            return false;
        }
        const from = pileOf.get(card) ?? 0;
        const cardElement = ref.current?.querySelector(
            from === 0
                ? leftPremiseSelector(card)
                : `[data-test="matching-responses"] [data-chip-premise-slot="${card}"]`,
        );
        const hadFocus = Boolean(cardElement?.contains(document.activeElement));

        let onto: number | undefined = undefined;
        if (move.kind === "card") {
            onto = move.onto;
            callAction("setMatchWith", {
                premiseSlot: card,
                ontoPremiseSlot: move.onto,
            });
        } else if (move.kind === "pool") {
            callAction("setMatch", { premiseSlot: card, matched: false });
        } else {
            callAction("setMatch", {
                premiseSlot: card,
                pile: move.kind === "pile" ? move.pile : "new",
                matched: true,
            });
        }
        clearPendingChoice(card);
        pendingMoveRef.current = {
            card,
            from,
            onto,
            ontoFrom: onto === undefined ? undefined : (pileOf.get(onto) ?? 0),
            pilesBefore: piles.map((info) => info.pile),
            expires: Date.now() + 5000,
        };

        if (hadFocus) {
            if (from === 0) {
                // The card leaves the pool: on to the next card there (or
                // the previous one), else to the card in its pile.
                const others = leftPremises.filter(
                    (p) => p !== card && p !== onto,
                );
                const position = premiseOrder.indexOf(card);
                const next =
                    others.find((p) => premiseOrder.indexOf(p) > position) ??
                    others[others.length - 1];
                focusLater(
                    next !== undefined
                        ? find(
                              `${leftPremiseSelector(next)} [data-test="matching-select"]`,
                          )
                        : chipSelectAwayFrom(card, from),
                );
            } else if (move.kind === "pool") {
                focusAfterRemoving(card);
            } else {
                focusLater(chipSelectAwayFrom(card, from));
            }
        }
        return true;
    }

    /** Applies a drop of `premise` on `target`. */
    function dropOn(premise: number, target: DropTarget) {
        switch (target.kind) {
            case "response":
                place(premise, target.slot);
                break;
            case "card":
                moveCard(premise, { kind: "card", onto: target.slot });
                break;
            case "pile":
                moveCard(premise, { kind: "pile", pile: target.pile });
                break;
            case "new":
                moveCard(premise, { kind: "new" });
                break;
            case "pool":
                moveCard(premise, { kind: "pool" });
                break;
        }
    }

    /** Whether `target` is what the dragged item is over. */
    function isDropTarget(target: DropTarget): boolean {
        const current = drag?.target;
        if (!current || current.kind !== target.kind) {
            return false;
        }
        if ("slot" in target && "slot" in current) {
            return current.slot === target.slot;
        }
        if ("pile" in target && "pile" in current) {
            return current.pile === target.pile;
        }
        return true;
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

    /**
     * What a drop of `dragged` at `(x, y)` would land on, by geometry (the
     * dragged card is ignored): a response, or in open mode another card, a
     * pile, the "New pile" zone or the pool. `null` if nothing there, or if
     * the drop would change nothing.
     */
    function dropTargetAt(
        x: number,
        y: number,
        dragged: number,
    ): DropTarget | null {
        function hit(element: Element) {
            const r = element.getBoundingClientRect();
            return x >= r.left && x <= r.right && y >= r.top && y <= r.bottom;
        }
        if (!openSort) {
            const items =
                responseListRef.current?.querySelectorAll<HTMLElement>(
                    "li[data-response-slot]",
                ) ?? [];
            for (const li of Array.from(items)) {
                if (hit(li)) {
                    return {
                        kind: "response",
                        slot: Number(li.dataset.responseSlot),
                    };
                }
            }
            return null;
        }

        const root = ref.current;
        if (!root) {
            return null;
        }
        let target: DropTarget | null = null;
        const cards = root.querySelectorAll<HTMLElement>(
            '[data-test="matching-premises"] li[data-premise-slot], [data-test="matching-responses"] li[data-chip-premise-slot]',
        );
        for (const li of Array.from(cards)) {
            const slot = Number(
                li.dataset.premiseSlot ?? li.dataset.chipPremiseSlot,
            );
            if (slot !== dragged && hit(li)) {
                target = { kind: "card", slot };
                break;
            }
        }
        if (!target) {
            for (const li of Array.from(
                root.querySelectorAll<HTMLElement>("li[data-pile]"),
            )) {
                if (hit(li)) {
                    target = { kind: "pile", pile: Number(li.dataset.pile) };
                    break;
                }
            }
        }
        if (!target) {
            const zone = root.querySelector('[data-test="cardsort-new-pile"]');
            if (zone && hit(zone)) {
                target = { kind: "new" };
            }
        }
        if (!target) {
            const pool = root.querySelector('[data-test="matching-premises"]');
            if (pool && hit(pool)) {
                target = { kind: "pool" };
            }
        }
        if (!target) {
            return null;
        }
        const move: OpenMove =
            target.kind === "card"
                ? { kind: "card", onto: target.slot }
                : target.kind === "pile"
                  ? { kind: "pile", pile: target.pile }
                  : target.kind === "new"
                    ? { kind: "new" }
                    : { kind: "pool" };
        return isNoopMove(dragged, move) ? null : target;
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
            x: e.clientX,
            y: e.clientY,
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
        tracking.x = e.clientX;
        tracking.y = e.clientY;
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
            tracking.edgeScroll = new EdgeScroll(
                e.currentTarget,
                tracking.startY,
                () => showDrag(tracking),
            );
            if (!e.currentTarget.hasPointerCapture?.(e.pointerId)) {
                try {
                    e.currentTarget.setPointerCapture(e.pointerId);
                } catch {
                    // Synthetic events or an already-released pointer.
                }
            }
        }
        e.preventDefault();
        showDrag(tracking);
        tracking.edgeScroll?.moveTo(e.clientY);
    }

    /** Draws the dragged item under the pointer, and what it is over. */
    function showDrag({
        premise,
        x,
        y,
        startX,
        startY,
        edgeScroll,
    }: PointerTracking) {
        setDrag({
            premise,
            dx: x - startX,
            // Its place in the page went up as the page scrolled down.
            dy: y - startY + (edgeScroll?.scrolled ?? 0),
            target: dropTargetAt(x, y, premise),
        });
    }

    function onPointerUp(e: React.PointerEvent<HTMLElement>) {
        const tracking = pointerRef.current;
        if (!tracking || e.pointerId !== tracking.pointerId) {
            return;
        }
        pointerRef.current = null;
        tracking.edgeScroll?.stop();
        if (!tracking.dragging) {
            return;
        }
        try {
            e.currentTarget.releasePointerCapture(tracking.pointerId);
        } catch {
            // Already released.
        }
        setDrag(null);
        const target = dropTargetAt(e.clientX, e.clientY, tracking.premise);
        if (target !== null) {
            dropOn(tracking.premise, target);
        }
    }

    /** The card lost the pointer it had captured. A touch starts captured by
     * what it lands on, the handle in the card, which loses it as the card
     * captures it for the drag: that is no end of the drag. */
    function onLostPointerCapture(e: React.PointerEvent<HTMLElement>) {
        if (e.target === e.currentTarget) {
            onPointerCancel(e);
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
        const text = controlName(premise);
        const matched = matchedOf(premise);
        if (openSort) {
            return (
                <div className="matching-control">
                    {renderOpenChoice(premise, "pool")}
                </div>
            );
        }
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
        const isTarget = isDropTarget({ kind: "card", slot: premise });
        const classNames = ["matching-card", "matching-premise"];
        if (interactive) {
            classNames.push("matching-card-interactive");
        }
        if (dragging) {
            classNames.push("matching-card-dragging");
        }
        if (isTarget) {
            classNames.push("matching-drop-target");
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
                onLostPointerCapture={onLostPointerCapture}
                onDragStart={(e) => e.preventDefault()}
            >
                <div className="matching-card-row">
                    {interactive && (
                        <span className="matching-handle" aria-hidden={true}>
                            <FontAwesomeIcon icon={faGripVertical} />
                        </span>
                    )}
                    <span className="matching-badge" aria-hidden={true}>
                        {number}
                    </span>
                    <div className="matching-card-content">
                        {child(SVs.premiseSlotChildIndices[premise - 1])}
                    </div>
                    {marked.has(premise) && renderMark()}
                    {isTarget && renderDropHint()}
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
        const text = controlName(premise);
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

    /** The "Check this item/card" mark, shown inside the item. */
    function renderMark() {
        return (
            <span className="matching-feedback" data-test="matching-feedback">
                <FontAwesomeIcon
                    icon={faCircleExclamation}
                    aria-hidden={true}
                />{" "}
                {markText}
            </span>
        );
    }

    /** The text cue inside what a dragged card would be dropped on. */
    function renderDropHint() {
        return (
            <span className="matching-drop-hint" data-test="cardsort-drop-hint">
                {t("cardsort-drop-hint", undefined, "Drop here")}
            </span>
        );
    }

    /**
     * Open mode: a card's select (the pool, each pile, "New pile") and the
     * Move button that applies its choice. "pool" sits on a card in the pool,
     * "chip" on a card in a pile.
     */
    function renderOpenChoice(card: number, kind: "pool" | "chip") {
        const name = controlName(card);
        const from = pileOf.get(card) ?? 0;
        const currentValue = from === 0 ? "" : String(from);
        let value = pendingChoices.get(card) ?? currentValue;
        if (
            value !== "" &&
            value !== "new" &&
            !pileByNumber.has(Number(value))
        ) {
            // The pile chosen has gone meanwhile.
            value = currentValue;
        }
        // A card alone in its pile is already in a pile of its own.
        const offerNewPile = !isNoopMove(card, { kind: "new" });
        if (value === "new" && !offerNewPile) {
            value = currentValue;
        }
        const canApply =
            interactive &&
            value !== currentValue &&
            !isNoopMove(card, moveFromChoice(value));
        const selectId =
            kind === "pool"
                ? `${id}-premise-${card}-select`
                : `${id}-premise-${card}-chip-select`;
        const list = SVs.premisesLabel;
        return (
            <span className="matching-choice">
                <label htmlFor={selectId} className="visually-hidden">
                    {t(
                        "matching-move-select-label",
                        { premise: name },
                        `Move ${name} to`,
                    )}
                </label>
                <select
                    id={selectId}
                    className="matching-select"
                    data-test={
                        kind === "pool"
                            ? "matching-select"
                            : "matching-chip-select"
                    }
                    value={value}
                    disabled={!interactive}
                    onChange={(e) => setPendingChoice(card, e.target.value)}
                >
                    <option value="">
                        {t(
                            "cardsort-option-pool",
                            { list },
                            `${list} (no pile)`,
                        )}
                    </option>
                    {piles.map((info) => (
                        <option key={info.pile} value={info.pile}>
                            {pileNameOf(SVs, info, t)}
                        </option>
                    ))}
                    {offerNewPile && (
                        <option value="new">
                            {t(
                                "cardsort-option-new-pile",
                                undefined,
                                "New pile",
                            )}
                        </option>
                    )}
                </select>
                <button
                    type="button"
                    className="matching-button"
                    data-test={
                        kind === "pool"
                            ? "matching-apply"
                            : "matching-chip-apply"
                    }
                    aria-disabled={!canApply}
                    aria-label={t(
                        "matching-apply-move-label",
                        { premise: name },
                        `Move ${name}`,
                    )}
                    disabled={!interactive}
                    onClick={() => {
                        if (canApply) {
                            moveCard(card, moveFromChoice(value));
                        }
                    }}
                >
                    {t("matching-apply-move", undefined, "Move")}
                </button>
            </span>
        );
    }

    /** Open mode: a card in a pile, which can be dragged on from there. */
    function renderOpenChip(card: number) {
        const name = controlName(card);
        const dragging = drag?.premise === card;
        const isTarget = isDropTarget({ kind: "card", slot: card });
        const classNames = ["matching-chip"];
        if (interactive) {
            classNames.push("matching-card-interactive");
        }
        if (dragging) {
            classNames.push("matching-card-dragging");
        }
        if (isTarget) {
            classNames.push("matching-drop-target");
        }
        const style: React.CSSProperties = {};
        if (dragging && drag) {
            style.transform = `translate(${drag.dx}px, ${drag.dy}px)`;
        }
        const list = SVs.premisesLabel;
        const removeLabel = t(
            "cardsort-remove",
            { card: name, list },
            `Put ${name} back in ${list}`,
        );
        return (
            <li
                key={card}
                className={classNames.join(" ")}
                data-test="matching-chip"
                data-chip-premise-slot={card}
                style={style}
                onPointerDown={(e) => onPointerDown(e, card)}
                onPointerMove={(e) => onPointerMove(e, card)}
                onPointerUp={onPointerUp}
                onPointerCancel={onPointerCancel}
                onLostPointerCapture={onLostPointerCapture}
                onDragStart={(e) => e.preventDefault()}
            >
                {interactive && (
                    <span className="matching-handle" aria-hidden={true}>
                        <FontAwesomeIcon icon={faGripVertical} />
                    </span>
                )}
                <span className="matching-badge" aria-hidden={true}>
                    {premiseNumber.get(card)}
                </span>
                <div className="matching-chip-text matching-card-content">
                    {child(SVs.premiseSlotChildIndices[card - 1])}
                </div>
                {marked.has(card) && renderMark()}
                {isTarget && renderDropHint()}
                <span className="matching-chip-controls">
                    {renderOpenChoice(card, "chip")}
                    <button
                        type="button"
                        className="matching-button matching-icon-button"
                        data-test="matching-remove"
                        aria-label={removeLabel}
                        title={removeLabel}
                        disabled={!interactive}
                        onClick={() => moveCard(card, { kind: "pool" })}
                    >
                        <FontAwesomeIcon icon={faXmark} />
                    </button>
                </span>
            </li>
        );
    }

    /** Open mode: one of the reader's piles, named by number and first card. */
    function renderPile(info: PileInfo) {
        const nameId = `${id}-pile-${info.pile}-name`;
        const isTarget = isDropTarget({ kind: "pile", pile: info.pile });
        const classNames = ["matching-card", "matching-pile"];
        if (isTarget) {
            classNames.push("matching-drop-target");
        }
        return (
            <li
                key={info.pile}
                className={classNames.join(" ")}
                data-test="cardsort-pile"
                data-pile={info.pile}
            >
                <div className="matching-card-row">
                    <span
                        id={nameId}
                        className="matching-pile-name"
                        data-test="cardsort-pile-name"
                    >
                        {pileNameOf(SVs, info, t)}
                    </span>
                    {isTarget && renderDropHint()}
                </div>
                <ul className="matching-placed" aria-labelledby={nameId}>
                    {info.cardSlots.map(renderOpenChip)}
                </ul>
            </li>
        );
    }

    /** Open mode: the drop zone that starts a new pile, always last. */
    function renderNewPile() {
        const isTarget = isDropTarget({ kind: "new" });
        const classNames = ["matching-card", "matching-new-pile"];
        if (isTarget) {
            classNames.push("matching-drop-target");
        }
        return (
            <li
                key="new"
                className={classNames.join(" ")}
                data-test="cardsort-new-pile"
            >
                <span>
                    {t("cardsort-new-pile-zone", undefined, "New pile")}
                </span>
                {isTarget && renderDropHint()}
            </li>
        );
    }

    function renderResponse(response: number) {
        const letter = responseLetter.get(response) ?? "";
        const isTarget = isDropTarget({ kind: "response", slot: response });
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
                        {child(SVs.responseSlotChildIndices[response - 1])}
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
                            const text = controlName(p);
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
                                            {child(
                                                SVs.premiseSlotChildIndices[
                                                    p - 1
                                                ],
                                            )}
                                        </div>
                                    )}
                                    {!multiple && marked.has(p) && renderMark()}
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
                                            <FontAwesomeIcon icon={faXmark} />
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
    const label: ReactNode = processLabelWithMath(SVs.label, SVs.labelHasLatex);

    const baseName =
        SVs.shortDescription ||
        (openSort
            ? t("cardsort-default-name", undefined, "Sort the cards")
            : t("matching-default-name", undefined, "Match the items"));
    const describedName = withValidationState(
        hasLabel ? SVs.shortDescription || undefined : baseName,
        // Said only where it shows how it did (answer.show-correctness).
        (SVs.showCorrectness ?? true) ? checkState : undefined,
        tContent,
    );

    const descriptionChild =
        SVs.descriptionChildInd !== -1 && child(SVs.descriptionChildInd);
    const { descriptionId, description } = childDescription(
        descriptionChild,
        id,
        true,
    );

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
            `Items with a choice that isn't applied yet: ${count}. Press Match or clear the choice.`,
        );
    }

    const showCorrectness = SVs.showCorrectness ?? true;
    const checkWorkComponent =
        SVs.showCheckWork && !onServer ? (
            <CheckWorkButton
                id={suffixedId(htmlId, "_button")}
                state={checkState}
                creditAchieved={SVs.creditAchieved}
                showCorrectness={showCorrectness}
                label={
                    (showCorrectness
                        ? SVs.submitLabel
                        : SVs.submitLabelNoCorrectness) ??
                    defaultSubmitLabel(tContent, showCorrectness)
                }
                showText={
                    Boolean(SVs.forceFullCheckWorkButton) ||
                    !SVs.forceSmallCheckWorkButton
                }
                disabled={SVs.disabled}
                numAttemptsLeft={SVs.numAttemptsLeft}
                pending={isPending}
                onSubmit={checkWork}
            />
        ) : null;

    const columnsClassNames = ["matching-columns"];
    if (SVs.colorCorrectness && checkState !== "unvalidated") {
        columnsClassNames.push(`matching-${checkState}`);
    }

    const premisesLabelId = `${id}-premises-label`;
    const responsesLabelId = `${id}-responses-label`;
    const instructionsId = `${id}-instructions`;
    const hintId = `${id}-num-piles-hint`;
    const showNumPilesHint = openSort && typeof SVs.numPilesHint === "number";
    const numNotPlaced =
        openSort && SVs.justSubmitted ? numCardsInPool(SVs) : 0;
    const poolIsTarget = openSort && isDropTarget({ kind: "pool" });
    const poolColumnClassNames = ["matching-column"];
    if (poolIsTarget) {
        poolColumnClassNames.push("matching-drop-target");
    }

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
            aria-describedby={
                showNumPilesHint
                    ? `${instructionsId} ${hintId}`
                    : instructionsId
            }
            aria-details={descriptionId}
        >
            {hasLabel && (
                <div id={labelId} className="matching-label">
                    {label}
                </div>
            )}
            <p id={instructionsId} className="matching-instructions">
                {openSort
                    ? t(
                          "cardsort-instructions",
                          undefined,
                          "Every card must go in a pile. A card that goes with no other gets a pile of its own. Drag a card onto another card, onto a pile or onto New pile, or choose a pile in the list on the card and press Move.",
                      )
                    : multiple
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
            {showNumPilesHint && (
                <p
                    id={hintId}
                    className="matching-instructions"
                    data-test="cardsort-num-piles-hint"
                >
                    {t(
                        "cardsort-num-piles-hint",
                        { count: SVs.numPilesHint ?? 0 },
                        `Number of piles to make: ${SVs.numPilesHint ?? 0}.`,
                    )}
                </p>
            )}
            <div className={columnsClassNames.join(" ")}>
                <div
                    className={poolColumnClassNames.join(" ")}
                    data-test="matching-premises"
                >
                    <div id={premisesLabelId} className="matching-column-label">
                        {SVs.premisesLabel}
                    </div>
                    {poolIsTarget && renderDropHint()}
                    {numNotPlaced > 0 && (
                        <p
                            className="matching-not-placed"
                            data-test="cardsort-not-placed"
                        >
                            {t(
                                "cardsort-not-placed",
                                { count: numNotPlaced },
                                `Cards not in a pile: ${numNotPlaced}.`,
                            )}
                        </p>
                    )}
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
                            {openSort
                                ? t(
                                      "cardsort-pool-empty",
                                      undefined,
                                      "All cards are in piles.",
                                  )
                                : t(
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
                        {openSort
                            ? [
                                  ...piles.map(renderPile),
                                  interactive ? renderNewPile() : null,
                              ]
                            : responseOrder.map(renderResponse)}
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
                    <FontAwesomeIcon icon={faRotateLeft} />{" "}
                    {t("matching-reset", undefined, "Reset")}
                </button>
                {checkWorkComponent}
            </div>
            {/* The host's button for the responses to it, as an answer's
                and as DoenetViewer's matching's: after its controls. */}
            <AnswerResponseButton htmlId={htmlId} componentIdx={node.data.id} />
        </div>
    );
};
