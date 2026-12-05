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
    premiseChildIndices: number[];
    responseChildIndices: number[];
    descriptionChildInd: number;
    premiseOrder: number[];
    responseOrder: number[];
    activePremiseIndices: number[];
    activeResponseIndices: number[];
    premiseTexts: string[];
    responseTexts: string[];
    matchedResponses: number[][];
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
    /** The response (authored index) under the pointer, if any. */
    target: number | null;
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

    const pointerRef = useRef<PointerTracking | null>(null);
    const [drag, setDrag] = useState<DragState | null>(null);

    const interactive = !SVs.disabled && !SVs.fixed;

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
    const premiseOrder = SVs.premiseOrder.filter((p) =>
        SVs.activePremiseIndices.includes(p),
    );
    const responseOrder = SVs.responseOrder.filter((r) =>
        SVs.activeResponseIndices.includes(r),
    );

    // Display labels: premises are numbered and responses lettered by their
    // display position, so a select option ("B: 1863") points at a visible
    // badge.
    const premiseNumber = new Map(premiseOrder.map((p, i) => [p, i + 1]));
    const responseLetter = new Map(
        responseOrder.map((r, i) => [r, letterFor(i + 1)]),
    );

    const premiseText = (p: number) =>
        SVs.premiseTexts[p - 1]?.trim() || String(premiseNumber.get(p));
    const responseText = (r: number) =>
        SVs.responseTexts[r - 1]?.trim() || responseLetter.get(r) || "";
    const matchedOf = (p: number) => SVs.matchedResponses[p - 1] ?? [];

    function announce(text: string) {
        setAnnouncement((previous) => ({ text, nonce: previous.nonce + 1 }));
    }

    function cancelDrag() {
        pointerRef.current = null;
        setDrag(null);
    }

    function setMatch(premise: number, response: number, matched: boolean) {
        if (!interactive) {
            return;
        }
        const current = matchedOf(premise);
        if (matched === current.includes(response)) {
            return;
        }
        callAction({
            action: actions.setMatch,
            args: { premise, response, matched },
        });
        const args = {
            premise: premiseText(premise),
            response: responseText(response),
            letter: responseLetter.get(response) ?? "",
        };
        announce(
            matched
                ? t(
                      "matching-announce-matched",
                      args,
                      `${args.premise} matched to ${args.letter}, ${args.response}.`,
                  )
                : t(
                      "matching-announce-unmatched",
                      args,
                      `${args.premise} removed from ${args.letter}.`,
                  ),
        );
    }

    function onSelectChange(premise: number, value: string) {
        const current = matchedOf(premise);
        if (value === "") {
            for (const r of current) {
                setMatch(premise, r, false);
            }
        } else {
            setMatch(premise, Number(value), true);
        }
    }

    function reset() {
        if (!interactive) {
            return;
        }
        callAction({ action: actions.clearMatches });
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
                "li[data-response-index]",
            ) ?? [];
        for (const li of Array.from(items)) {
            const r = li.getBoundingClientRect();
            if (x >= r.left && x <= r.right && y >= r.top && y <= r.bottom) {
                return Number(li.dataset.responseIndex);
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
            try {
                e.currentTarget.setPointerCapture(e.pointerId);
            } catch {
                // Synthetic events or an already-released pointer.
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
            setMatch(tracking.premise, target, true);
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
            const selectId = `${id}-premise-${premise}-select`;
            return (
                <div className="matching-control">
                    <label htmlFor={selectId} className="visually-hidden">
                        {t(
                            "matching-match-select-label",
                            { premise: text },
                            `Match ${text} to`,
                        )}
                    </label>
                    <select
                        id={selectId}
                        className="matching-select"
                        data-test="matching-select"
                        value={matched[0] ?? ""}
                        disabled={!interactive}
                        onChange={(e) =>
                            onSelectChange(premise, e.target.value)
                        }
                    >
                        <option value="">
                            {t(
                                "matching-not-matched",
                                undefined,
                                "Not matched",
                            )}
                        </option>
                        {responseOrder.map((r) => {
                            const args = {
                                letter: responseLetter.get(r) ?? "",
                                response: responseText(r),
                            };
                            return (
                                <option key={r} value={r}>
                                    {t(
                                        "matching-option",
                                        args,
                                        `${args.letter}: ${args.response}`,
                                    )}
                                </option>
                            );
                        })}
                    </select>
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
                            const args = {
                                letter: responseLetter.get(r) ?? "",
                                response: responseText(r),
                            };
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
                                        {t(
                                            "matching-option",
                                            args,
                                            `${args.letter}: ${args.response}`,
                                        )}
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
                data-premise-index={premise}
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
                        {children[SVs.premiseChildIndices[premise - 1]]}
                    </div>
                </div>
                <div className="matching-card-row matching-card-footer">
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
                    {renderPremiseControl(premise)}
                </div>
            </li>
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
                data-response-index={response}
            >
                <div className="matching-card-row">
                    <span className="matching-badge matching-letter">
                        {letter}
                    </span>
                    <div className="matching-card-content">
                        {children[SVs.responseChildIndices[response - 1]]}
                    </div>
                </div>
                {placed.length > 0 && (
                    <ul
                        className="matching-placed"
                        aria-label={t(
                            "matching-match-group-label",
                            { premise: letter },
                            `Matches for ${letter}`,
                        )}
                    >
                        {placed.map((p) => {
                            const text = premiseText(p);
                            return (
                                <li
                                    key={p}
                                    className="matching-chip"
                                    data-test="matching-chip"
                                >
                                    <span
                                        className="matching-badge"
                                        aria-hidden={true}
                                    >
                                        {premiseNumber.get(p)}
                                    </span>
                                    <span className="matching-chip-text">
                                        {text}
                                    </span>
                                    <button
                                        type="button"
                                        className="matching-button matching-icon-button"
                                        data-test="matching-remove"
                                        aria-label={t(
                                            "matching-remove",
                                            { premise: text, letter },
                                            `Remove ${text} from ${letter}`,
                                        )}
                                        title={t(
                                            "matching-remove",
                                            { premise: text, letter },
                                            `Remove ${text} from ${letter}`,
                                        )}
                                        disabled={!interactive}
                                        onClick={() =>
                                            setMatch(p, response, false)
                                        }
                                    >
                                        <FontAwesomeIcon
                                            icon={faXmark as IconProp}
                                        />
                                    </button>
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

    const checkWorkComponent = createCheckWorkComponent(
        SVs,
        id,
        validationState,
        submitActionWithPending,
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
                          "Drag an item onto a match, or use the control on each item to choose its match.",
                      )}
            </p>
            <div className={columnsClassNames.join(" ")}>
                <div className="matching-column" data-test="matching-premises">
                    <div id={premisesLabelId} className="matching-column-label">
                        {SVs.premisesLabel}
                    </div>
                    <ul
                        className="matching-list"
                        aria-labelledby={premisesLabelId}
                    >
                        {premiseOrder.map(renderPremise)}
                    </ul>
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
