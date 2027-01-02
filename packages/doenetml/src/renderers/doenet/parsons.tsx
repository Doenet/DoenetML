import React, { useEffect, useLayoutEffect, useRef, useState } from "react";
import { EdgeScroll } from "./_edge-scroll";
import { BasicComponent } from "../types";
import { Element } from "../element";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { ownLabel } from "./_labeled-input";
import {
    Arrangement,
    ParsonsOptions,
    arrangementAfterKey,
    placeInSolution,
    removeFromSolution,
    removeRow,
    trimEmptyRows,
} from "./_parsons-arrangement";
import { Button as UiButton } from "@doenet/ui-components";
import "./parsons.css";
import { useT } from "../../i18n";
import { useElementId } from "../utils";
import { useCoreAction } from "./_core-action";
import { asArray, asText } from "./_view-values";

const INDENT_PX = 32;
const DRAG_THRESHOLD_PX = 4;
const COLUMN_PADDING_PX = 8;
// Height of an empty row in the solution (`.parsons-blank` plus the gap
// between rows), which turns a drop below the last block into empty rows.
const BLANK_ROW_PX = 42;
// The core's limit on rows (blocks plus empty rows) per block.
const MAX_ROWS_PER_BLOCK = 3;

type ParsonsData = {
    props: {
        label: string;
        labelHasLatex: boolean;
        /** Its `<label>` as an element, drawn with its markup. */
        labelElementId?: number;
        shortDescription?: string;
        /** The element ids of its blocks, in the order the author wrote
         * them; a block's index below is its place here, from 1. */
        blocks: number[];
        /** Each block's text, its math as written out (`x⁷/x³`), for the
         * announcement of a move: the math as drawn has no text to read. */
        blockTexts?: string[];
        /** The blocks in the order the source column shows them. */
        initialOrder: number[];
        /** The solution column's rows: a block's index, or 0 for a row the
         * student left empty. */
        allSolutionOrder: number[];
        /** The indent of each row of the solution column. */
        allSolutionIndents: number[];
        indentationGraded: boolean;
        maxIndent: number;
        layout: "vertical" | "horizontal";
        horizontalAlign: "left" | "center" | "right";
        disabled: boolean;
    };
};

type DragInfo = {
    blockIdx: number;
    pointerId: number;
    startX: number;
    startY: number;
    /** Where the pointer is now. */
    x: number;
    y: number;
    startLeft: number;
    moved: boolean;
    /** Scrolls the page at its edges while it drags. */
    edgeScroll: EdgeScroll;
};

type Size = { width: number; height: number };

/**
 * A `<parsons>` problem: a column of blocks to drag from, and a solution
 * column the student drags them into, in order and (when graded) indented.
 * A block moves between the columns with Enter or Space, and in the
 * solution the arrow keys reorder and indent it. A port of the current
 * viewer's renderer.
 *
 * Sample code
 * -----------
 * ```xml
 <parsons name="p">
   <block><c>for i in range(3):</c></block>
   <block indent="1"><c>print(i)</c></block>
   <block distractor><c>print(j)</c></block>
 </parsons>
 <answer><award><when>$p.correct</when></award></answer>
 * ```
 */
export const Parsons: BasicComponent<ParsonsData> = ({
    node,
    htmlId,
    ancestors,
}) => {
    const t = useT();
    const onServer = useAppSelector(renderingOnServerSelector);
    const send = useCoreAction("parsons", node.data.id);
    const props = node.data.props;
    const blocks = asArray<number>(props.blocks);
    const initialOrder = asArray<number>(props.initialOrder);
    const id = useElementId(htmlId);

    // The arrangement shown, ahead of the core's (optimistic); replaced
    // whenever the core sends a new one.
    const fromCore = JSON.stringify([
        props.allSolutionOrder,
        props.allSolutionIndents,
    ]);
    const [arrangement, setArrangement] = useState<Arrangement>({
        order: props.allSolutionOrder,
        indents: props.allSolutionIndents,
    });
    useEffect(() => {
        setArrangement({
            order: props.allSolutionOrder,
            indents: props.allSolutionIndents,
        });
    }, [fromCore]);

    const [dragOffset, setDragOffset] = useState<{
        blockIdx: number;
        dx: number;
        dy: number;
    } | null>(null);
    const [announcement, setAnnouncement] = useState("");
    // The last size of each block in the source column, so the gap a
    // placed block leaves there keeps its size.
    const [sizes, setSizes] = useState<Record<number, Size>>({});

    const dragInfo = useRef<DragInfo | null>(null);
    // A drag scrolls the page no more once this is gone.
    useEffect(() => () => dragInfo.current?.edgeScroll.stop(), []);
    const blockElements = useRef<Record<number, HTMLLIElement | null>>({});
    const sourceColumn = useRef<HTMLUListElement>(null);
    const solutionColumn = useRef<HTMLUListElement>(null);
    const pendingFocus = useRef<number | null>(null);

    useEffect(() => {
        if (pendingFocus.current !== null) {
            blockElements.current[pendingFocus.current]?.focus();
            pendingFocus.current = null;
        }
    });

    useLayoutEffect(() => {
        if (dragOffset) {
            return;
        }
        let changed = false;
        const newSizes = { ...sizes };
        for (const [key, el] of Object.entries(blockElements.current)) {
            const old = sizes[Number(key)];
            // A placed block (perhaps indented, so wrapped differently)
            // keeps the size it had in the source column.
            if (!el || (old && arrangement.order.includes(Number(key)))) {
                continue;
            }
            const size = { width: el.offsetWidth, height: el.offsetHeight };
            if (
                !old ||
                old.width !== size.width ||
                old.height !== size.height
            ) {
                newSizes[Number(key)] = size;
                changed = true;
            }
        }
        if (changed) {
            setSizes(newSizes);
        }
    });

    const numBlocks = blocks.length;
    const disabled = props.disabled;
    const horizontal = props.layout === "horizontal";
    const { order, indents } = arrangement;
    const maxRows = MAX_ROWS_PER_BLOCK * numBlocks;
    const options: ParsonsOptions = {
        horizontal,
        indentationGraded: props.indentationGraded,
        maxIndent: props.maxIndent,
        maxRows,
    };

    function block(blockIdx: number) {
        const elementId = blocks[blockIdx - 1];
        return elementId === undefined ? null : (
            <Element id={elementId} ancestors={ancestors} />
        );
    }

    if (onServer) {
        // What it shows without a script: the blocks as the source column
        // starts, in a list.
        return (
            <ul className="parsons-column" id={id}>
                {initialOrder.map((blockIdx) => (
                    <li key={blockIdx} className="parsons-block">
                        {block(blockIdx)}
                    </li>
                ))}
            </ul>
        );
    }

    /** A block's name in an announcement: its text, else its place. */
    function blockText(blockIdx: number) {
        const text = props.blockTexts?.[blockIdx - 1];
        return text || `block ${blockIdx}`;
    }

    function commit(newArrangement: Arrangement, message: string) {
        setArrangement(newArrangement);
        setAnnouncement(message);
        send("updateArrangement", {
            order: newArrangement.order,
            indents: newArrangement.indents,
        });
    }

    function movedToSolutionMessage(
        blockIdx: number,
        position: number,
        indent: number,
    ) {
        const text = blockText(blockIdx);
        return props.indentationGraded
            ? t(
                  "parsons-moved-to-solution-indent",
                  { block: text, position: position + 1, indent },
                  `Moved ${text} to solution position ${position + 1}, indent ${indent}`,
              )
            : t(
                  "parsons-moved-to-solution",
                  { block: text, position: position + 1 },
                  `Moved ${text} to solution position ${position + 1}`,
              );
    }

    function movedToSourceMessage(blockIdx: number) {
        const block = blockText(blockIdx);
        return t(
            "parsons-moved-to-source",
            { block },
            `Moved ${block} back to the unused blocks`,
        );
    }

    function removeEmptyRow(row: number) {
        if (disabled) {
            return;
        }
        commit(
            trimEmptyRows(removeRow(arrangement, row)),
            t("parsons-empty-row-removed", undefined, "Empty row removed"),
        );
    }

    function reset() {
        commit(
            { order: [], indents: [] },
            t(
                "parsons-reset-done",
                undefined,
                "All blocks returned to the unused blocks",
            ),
        );
    }

    // Pointer dragging

    function onPointerDown(
        e: React.PointerEvent<HTMLLIElement>,
        blockIdx: number,
    ) {
        if (disabled || e.button !== 0) {
            return;
        }
        e.currentTarget.setPointerCapture(e.pointerId);
        const info: DragInfo = {
            blockIdx,
            pointerId: e.pointerId,
            startX: e.clientX,
            startY: e.clientY,
            x: e.clientX,
            y: e.clientY,
            startLeft: e.currentTarget.getBoundingClientRect().left,
            moved: false,
            edgeScroll: new EdgeScroll(e.currentTarget, e.clientY, () =>
                showDrag(info),
            ),
        };
        dragInfo.current?.edgeScroll.stop();
        dragInfo.current = info;
    }

    /** Draws the dragged block under the pointer. */
    function showDrag({
        blockIdx,
        x,
        y,
        startX,
        startY,
        edgeScroll,
    }: DragInfo) {
        setDragOffset({
            blockIdx,
            dx: x - startX,
            // Its place in the page went up as the page scrolled down.
            dy: y - startY + edgeScroll.scrolled,
        });
    }

    function onPointerMove(e: React.PointerEvent<HTMLLIElement>) {
        const info = dragInfo.current;
        if (!info || info.pointerId !== e.pointerId) {
            return;
        }
        info.x = e.clientX;
        info.y = e.clientY;
        const dx = e.clientX - info.startX;
        const dy = e.clientY - info.startY;
        if (!info.moved && Math.hypot(dx, dy) < DRAG_THRESHOLD_PX) {
            return;
        }
        info.moved = true;
        showDrag(info);
        info.edgeScroll.moveTo(e.clientY);
    }

    function onPointerUp(e: React.PointerEvent<HTMLLIElement>) {
        const info = dragInfo.current;
        dragInfo.current = null;
        info?.edgeScroll.stop();
        setDragOffset(null);
        if (!info || !info.moved || info.pointerId !== e.pointerId) {
            return;
        }

        const { clientX: x, clientY: y } = e;
        const contains = (el: HTMLElement | null) => {
            const r = el?.getBoundingClientRect();
            return (
                r !== undefined &&
                x >= r.left &&
                x <= r.right &&
                y >= r.top &&
                y <= r.bottom
            );
        };

        const blockIdx = info.blockIdx;
        if (contains(solutionColumn.current)) {
            // Before the first other row the pointer comes before: above
            // its middle (vertical), or earlier in reading order
            // (horizontal). An empty row under the pointer is taken over;
            // a drop below every row leaves an empty row above the block
            // per row-height of distance (vertical only).
            const colRect = solutionColumn.current!.getBoundingClientRect();
            const rowElements = Array.from(solutionColumn.current!.children);
            const others = order
                .map((rowBlock, i) => ({
                    rowBlock,
                    r: rowElements[i].getBoundingClientRect(),
                }))
                .filter(({ rowBlock }) => rowBlock !== blockIdx);
            let position = others.findIndex(({ rowBlock, r }) => {
                if (horizontal) {
                    return (
                        y < r.top || (y <= r.bottom && x < r.left + r.width / 2)
                    );
                }
                return rowBlock === 0
                    ? y <= r.bottom
                    : y < r.top + r.height / 2;
            });
            let replaceEmptyRow = false;
            let emptyRowsBefore = 0;
            if (position !== -1) {
                const { rowBlock, r } = others[position];
                replaceEmptyRow = rowBlock === 0 && y >= r.top;
            } else {
                position = others.length;
                if (!horizontal) {
                    const lastBottom =
                        others.length > 0
                            ? others[others.length - 1].r.bottom
                            : colRect.top + COLUMN_PADDING_PX;
                    emptyRowsBefore = Math.min(
                        Math.max(
                            0,
                            Math.floor((y - lastBottom) / BLANK_ROW_PX),
                        ),
                        Math.max(0, maxRows - others.length - 1),
                    );
                }
            }
            const colLeft = colRect.left + COLUMN_PADDING_PX;
            const blockLeft = info.startLeft + (x - info.startX);
            const indent = Math.round((blockLeft - colLeft) / INDENT_PX);
            const result = placeInSolution(
                arrangement,
                blockIdx,
                position,
                indent,
                options,
                { replaceEmptyRow, emptyRowsBefore },
            );
            const row = result.order.indexOf(blockIdx);
            commit(
                result,
                movedToSolutionMessage(blockIdx, row, result.indents[row]),
            );
        } else if (contains(sourceColumn.current) && order.includes(blockIdx)) {
            commit(
                removeFromSolution(arrangement, blockIdx),
                movedToSourceMessage(blockIdx),
            );
        }
    }

    // Keyboard: the rules are `arrangementAfterKey`'s.

    function onKeyDown(
        e: React.KeyboardEvent<HTMLLIElement>,
        blockIdx: number,
    ) {
        if (disabled) {
            return;
        }
        const result = arrangementAfterKey({
            key: e.key,
            blockIdx,
            arrangement,
            initialOrder,
            options,
        });
        if (!result.handled) {
            return;
        }
        e.preventDefault();

        if (result.arrangement) {
            // The block may move to the other column, so focus follows
            // after the render.
            pendingFocus.current = result.focus ?? null;
            const row = result.arrangement.order.indexOf(blockIdx);
            let message: string;
            if (result.move === "toSource") {
                message = movedToSourceMessage(blockIdx);
            } else if (result.move === "indent") {
                message = `${blockText(blockIdx)} indent ${result.arrangement.indents[row]}`;
            } else {
                message = movedToSolutionMessage(
                    blockIdx,
                    row,
                    result.arrangement.indents[row],
                );
            }
            commit(result.arrangement, message);
        } else if (result.focus !== undefined) {
            blockElements.current[result.focus]?.focus();
        }
    }

    // Rendering

    const instructionsId = `${id}-instructions`;
    // Named by its label, if it has one, else by its short description;
    // with both, the short description describes it.
    const hasLabel = !!asText(props.label)?.trim();
    const labelId = `${id}-label`;
    const shortDescription = props.shortDescription || undefined;

    function renderBlock(blockIdx: number, indent: number) {
        const dragging =
            dragOffset !== null && dragOffset.blockIdx === blockIdx;
        const style: React.CSSProperties = {
            marginLeft: horizontal ? undefined : indent * INDENT_PX,
            textAlign: props.horizontalAlign,
        };
        if (dragging) {
            style.transform = `translate(${dragOffset.dx}px, ${dragOffset.dy}px)`;
        }
        return (
            <li
                key={blockIdx}
                ref={(el) => {
                    blockElements.current[blockIdx] = el;
                }}
                className={
                    "parsons-block" + (dragging ? " parsons-dragging" : "")
                }
                style={style}
                tabIndex={disabled ? -1 : 0}
                aria-describedby={instructionsId}
                aria-disabled={disabled || undefined}
                onPointerDown={(e) => onPointerDown(e, blockIdx)}
                onPointerMove={onPointerMove}
                onPointerUp={onPointerUp}
                onPointerCancel={onPointerUp}
                onKeyDown={(e) => onKeyDown(e, blockIdx)}
            >
                {block(blockIdx)}
            </li>
        );
    }

    /** A row the student left empty; a click removes it. */
    function renderEmptyRow(row: number) {
        return (
            <li
                key={`empty-${row}`}
                className="parsons-blank"
                title={t(
                    "parsons-remove-empty-row",
                    undefined,
                    "Empty row (click to remove)",
                )}
                onClick={() => removeEmptyRow(row)}
            />
        );
    }

    /** The gap a placed block leaves in the source column. */
    function renderGap(blockIdx: number) {
        const size = sizes[blockIdx];
        return (
            <li
                key={`gap-${blockIdx}`}
                className="parsons-gap"
                aria-hidden="true"
                style={{
                    height: size?.height,
                    width: horizontal ? size?.width : undefined,
                }}
            />
        );
    }

    const solutionStyle = {
        "--parsons-indent": `${INDENT_PX}px`,
        "--parsons-max-indent": props.maxIndent,
    } as React.CSSProperties;

    return (
        <div
            id={id}
            className="parsons-container"
            role="group"
            aria-labelledby={hasLabel ? labelId : undefined}
            aria-label={!hasLabel ? shortDescription : undefined}
            aria-description={hasLabel ? shortDescription : undefined}
        >
            {hasLabel ? (
                <p id={labelId} className="parsons-heading">
                    {ownLabel(props)}
                </p>
            ) : null}
            <p id={instructionsId} className="parsons-sr-only">
                {t(
                    "parsons-instructions",
                    undefined,
                    "Drag blocks into the solution, or press Enter or Space to move a block between the lists. Use the arrow keys to reorder.",
                )}
                {props.indentationGraded
                    ? " " +
                      t(
                          "parsons-instructions-indent",
                          undefined,
                          "Use the Left and Right arrow keys to change indentation.",
                      )
                    : ""}
            </p>
            <div
                className={
                    "parsons" +
                    (horizontal ? " parsons-horizontal" : "") +
                    (disabled ? " parsons-disabled" : "")
                }
            >
                <div className="parsons-column-wrapper">
                    <p className="parsons-heading" id={`${id}-source-heading`}>
                        {t(
                            "parsons-source-heading",
                            undefined,
                            "Drag from here",
                        )}
                    </p>
                    <ul
                        ref={sourceColumn}
                        className="parsons-column"
                        aria-labelledby={`${id}-source-heading`}
                    >
                        {initialOrder.map((blockIdx) =>
                            order.includes(blockIdx)
                                ? renderGap(blockIdx)
                                : renderBlock(blockIdx, 0),
                        )}
                    </ul>
                </div>
                <div className="parsons-column-wrapper">
                    <p
                        className="parsons-heading"
                        id={`${id}-solution-heading`}
                    >
                        {t(
                            "parsons-solution-heading",
                            undefined,
                            "Your solution",
                        )}
                    </p>
                    <ul
                        ref={solutionColumn}
                        className={
                            "parsons-column parsons-solution" +
                            (props.indentationGraded
                                ? ""
                                : " parsons-no-indent")
                        }
                        aria-labelledby={`${id}-solution-heading`}
                        style={solutionStyle}
                    >
                        {order.map((blockIdx, i) =>
                            blockIdx === 0
                                ? renderEmptyRow(i)
                                : renderBlock(blockIdx, indents[i]),
                        )}
                    </ul>
                </div>
            </div>
            <div className="parsons-controls">
                <span className="parsons-reset">
                    <UiButton
                        id={`${id}_reset`}
                        onClick={reset}
                        disabled={disabled || order.length === 0}
                        value={t("parsons-reset", undefined, "Reset")}
                    />
                </span>
            </div>
            <div className="parsons-sr-only" aria-live="polite">
                {announcement}
            </div>
        </div>
    );
};
