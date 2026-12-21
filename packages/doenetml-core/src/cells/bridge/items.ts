/**
 * What a renderer action and the core API's document need to know of a
 * component's items, read from the component table: the cells of a
 * shape's vertices, a Parsons problem's blocks and the order its display
 * shuffles them in, and a Bézier control's directions.
 */
import { CellsTable } from "./table";

/** Component types that stand as their children. */
const TRANSPARENT = new Set([
    "repeat",
    "repeatForSequence",
    "collect",
    "group",
    // A component's label, drawn as a group's children (ADR 0075).
    "label",
    "pointList",
    "stickyGroup",
    "conditionalContent",
    "select",
    "case",
    "_postponeRenderContainer",
    "asList",
    // A list whose entries are its own (ADR 0041, decision 4) stands as
    // its rows, each drawn by its own type's contract: a number, a text, a
    // boolean, a math value or a point.
    "numberList",
    "textList",
    "booleanList",
    "mathList",
    "cumulativeSum",
    "cumulativeProduct",
    "cumulativeMin",
    "cumulativeMax",
    "differences",
    "sort",
    "shuffle",
    "sequence",
    "selectRandomNumbers",
    "sampleRandomNumbers",
    "selectPrimeNumbers",
    "samplePrimeNumbers",
    "intervalList",
    "selectFromSequence",
    // A capped list (ADR 0041, decision 2): its rows past its live
    // length are hidden.
    "intersection",
    // A multivariate sample, one number per category (ADR 0067).
    "sampleMultivariateRandomNumber",
    // The positions of a sort's operands, and counts (ADR 0078): numbers.
    "sortIndices",
    "tally",
    "binCounts",
    // markup-text group
    // A block of a spreadsheet's rows, drawn as the rows.
    "cellBlock",
    // math-operators group: a text's pieces, each a text.
    "split",
    // structure viewer group
    // A module is a group, looked through as one (ADR 0117).
    "module",
]);

/** The points under `c`, through components that stand as their children
 * (a shape's vertices over a repeat's points, ADR 0075). */
function pointsUnder(table: CellsTable, c: number): number[] {
    return table.children(c).flatMap((child) => {
        if (!("component" in child)) return [];
        const type = table.componentType(child.component);
        if (type === "point") return [child.component];
        return TRANSPARENT.has(type) ? pointsUnder(table, child.component) : [];
    });
}

/** The cells of a shape's vertices, `[xCell, yCell]` each: its list's
 * (ADR 0016), or, for one over a repeat's points (ADR 0075), the points
 * of its iterations. */
export function vertexCells(table: CellsTable, c: number): [number, number][] {
    const cells = table.listCells(c);
    if (cells.length > 0) {
        const out: [number, number][] = [];
        for (let i = 0; i + 1 < cells.length; i += 2) {
            out.push([cells[i], cells[i + 1]]);
        }
        return out;
    }
    return pointsUnder(table, c).flatMap((p) => {
        const x = table.cell(p, "x");
        const y = table.cell(p, "y");
        return x === undefined || y === undefined ? [] : [[x, y]];
    }) as [number, number][];
}

/** A Bézier control's direction, by the code the core holds it as (ADR
 * 0091). */
export const CONTROL_DIRECTIONS = [
    "none",
    "both",
    "previous",
    "next",
    "symmetric",
];

/** A cobweb's vertex cells, `[xCell, yCell]` each, every one it holds
 * (its list's capacity; ADR 0041 decision 2). */
export function cobwebVertexCells(
    table: CellsTable,
    c: number,
): [number, number][] {
    const cells = Array.from(table.core.prop_cells(c, "vertices"));
    const out: [number, number][] = [];
    for (let i = 0; i + 1 < cells.length; i += 2) {
        out.push([cells[i], cells[i + 1]]);
    }
    return out;
}

/** The `<block>`s of a `<parsons>`, in the order the author wrote them: its
 * children's and its `<anyOrder>`s', as the core's `blocks_of`. */
export function parsonsBlocks(table: CellsTable, c: number): number[] {
    return table.children(c).flatMap((child) => {
        if (!("component" in child)) return [];
        const type = table.componentType(child.component);
        if (type === "block") return [child.component];
        if (type === "anyOrder") return parsonsBlocks(table, child.component);
        return [];
    });
}

/**
 * The items of `c` whose order the display shuffles, as they are shown: a
 * choice input's choices by its `choiceOrder`, a Parsons problem's blocks
 * by its `initialOrder` (the first of its named sequences, one cell an
 * item each, the authored position of the item shown at each place). Null
 * for anything else. They are sent in this order, with their ids assigned
 * in it, so what is sent does not tell the order the author wrote them in
 * (#3307). `read` reads a cell.
 */
export function shownItems(
    table: CellsTable,
    c: number,
    read: (cell: number) => number,
): number[] | null {
    const type = table.componentType(c);
    const items =
        type === "choiceInput"
            ? table
                  .children(c)
                  .flatMap((child) =>
                      "component" in child &&
                      table.componentType(child.component) === "choice"
                          ? [child.component]
                          : [],
                  )
            : type === "parsons"
              ? parsonsBlocks(table, c)
              : null;
    if (items === null) return null;
    const n = items.length;
    const cells = table.listCells(c);
    if (n === 0 || cells.length !== 3 * n) return items;
    const shown = cells.slice(0, n).map((cell) => items[read(cell) - 1]);
    return shown.every((item) => item !== undefined) ? shown : items;
}

/** For a Parsons problem `c`, the authored place of the block shown at
 * each place (1-based): what maps a renderer's block index back to the
 * core's. */
export function parsonsAuthoredPlace(
    table: CellsTable,
    c: number,
): (shownPlace: number) => number {
    const blocks = parsonsBlocks(table, c);
    const shown = shownItems(table, c, (cell) => table.value(cell)) ?? blocks;
    const authored = new Map(blocks.map((b, i) => [b, i + 1]));
    return (p) => (p >= 1 ? (authored.get(shown[p - 1]) ?? 0) : 0);
}
