import { lettersToNumber } from "@doenet/utils";

// Convert letter string or number index starting with 1)
// to number index starting with 0
// (Author can index tables with the letter/1-based number system
// while the internals of the code use a 0-based number system)
export function normalizeIndex(numberOrLetter) {
    if (numberOrLetter === null) {
        return undefined;
    }

    if (numberOrLetter === "") {
        return undefined;
    }

    if (Number.isFinite(Number(numberOrLetter))) {
        return Number(numberOrLetter) - 1;
    }

    if (typeof numberOrLetter !== "string") {
        return undefined;
    }

    return lettersToNumber(numberOrLetter) - 1;
}

/**
 * The 0-based column each `<column>` in `columnChildren` lands at, in the
 * same order: its `colNum` if it has one, and otherwise one past the previous
 * `<column>` (the first at column 1). This is the rule `determineCellMapping`
 * in `Spreadsheet.js` places a spreadsheet's `<column>` cells by, so a
 * column's settings land where its cells do.
 *
 * A `colNum` that names no column (zero, negative, fractional or not a
 * number) gives `null`, and the `<column>` after it is still placed one past
 * it, as its cells would be.
 *
 * Each entry of `columnChildren` needs `stateValues.colNum`.
 */
export function placeColumns(columnChildren) {
    const colIndices = [];
    let nextColIndex = 0;
    for (const column of columnChildren) {
        let colIndex = normalizeIndex(column.stateValues.colNum);
        if (colIndex === undefined) {
            colIndex = nextColIndex;
        }
        nextColIndex = colIndex + 1;
        colIndices.push(
            Number.isInteger(colIndex) && colIndex >= 0 ? colIndex : null,
        );
    }
    return colIndices;
}
