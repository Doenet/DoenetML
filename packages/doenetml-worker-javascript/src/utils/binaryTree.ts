/**
 * A binary tree stored in level order, as a heap is: the children of the node
 * at index `i` are at `2i + 1` and `2i + 2`. An empty string is an empty slot.
 */
export type LevelOrder = string[];

/** What an author or student writes for an empty slot. */
export const EMPTY_SYMBOLS = ["_", "x"];

export function parseLevelOrder(text: string): LevelOrder {
    return text
        .split(/\s+/)
        .filter((token) => token !== "")
        .map((token) => (EMPTY_SYMBOLS.includes(token) ? "" : token));
}

/** `values` with trailing empty slots removed. */
export function trimEmpty(values: LevelOrder): LevelOrder {
    let n = values.length;
    while (n > 0 && values[n - 1] === "") {
        n--;
    }
    return values.slice(0, n);
}

/** Number of levels needed to hold `values` (0 for an empty tree). */
export function height(values: LevelOrder): number {
    return Math.ceil(Math.log2(trimEmpty(values).length + 1));
}

/** Every node's parent is a node: no value hangs below an empty slot. */
export function isConnected(values: LevelOrder): boolean {
    return values.every(
        (value, i) => i === 0 || value === "" || values[(i - 1) >> 1] !== "",
    );
}

export function inorder(values: LevelOrder, i = 0): string[] {
    if (i >= values.length || values[i] === "") {
        return [];
    }
    return [
        ...inorder(values, 2 * i + 1),
        values[i],
        ...inorder(values, 2 * i + 2),
    ];
}

function asNumbers(values: string[]): number[] | null {
    const numbers = values.map(Number);
    return numbers.some(Number.isNaN) ? null : numbers;
}

/** A connected tree of numbers whose inorder traversal strictly increases. */
export function isBST(values: LevelOrder): boolean {
    const sorted = asNumbers(inorder(values));
    return (
        sorted !== null &&
        isConnected(values) &&
        sorted.every((x, i) => i === 0 || sorted[i - 1] < x)
    );
}

/** A complete tree of numbers where each parent is >= (max) or <= (min) its children. */
export function isHeap(values: LevelOrder, kind: "max" | "min"): boolean {
    const trimmed = trimEmpty(values);
    if (trimmed.includes("")) {
        return false; // a heap is complete: no gaps before the last node
    }
    const numbers = asNumbers(trimmed);
    if (numbers === null) {
        return false;
    }
    return numbers.every((x, i) => {
        if (i === 0) {
            return true;
        }
        const parent = numbers[(i - 1) >> 1];
        return kind === "max" ? parent >= x : parent <= x;
    });
}
