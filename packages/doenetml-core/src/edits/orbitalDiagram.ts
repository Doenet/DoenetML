/**
 * An orbital diagram's edits (`<orbitalDiagramInput>`), as whole values
 * (ADR 0120, Decision 4: "the renderer computes the edited value"). A
 * viewer calls `orbitalDiagramEdit` with the diagram it draws and the
 * button a reader pressed, and requests what it returns: the diagram
 * (`value`) and the selections (`selectedRowIndex`, `selectedBoxIndex`).
 * The core validates and normalizes the diagram.
 *
 * Each edit is the cells core's action of its name
 * (`orbital_diagram_input.rs`), itself the current core's
 * `OrbitalDiagramInput.js`: on the selected row (else the top one) and
 * the selected box (else the last one). They live in the API package,
 * beside the core, so no viewer keeps the rules.
 */

/** One row: its label and its boxes, each its arrows (`"U"`, `"UD"`,
 * `""` for none). */
export type OrbitalRow = { orbitalText: string; boxes: string[] };

/** A diagram: its rows, the first (the bottom one as drawn) first, and
 * its selections (each from 1; 0 for none). */
export type OrbitalDiagram = {
    rows: OrbitalRow[];
    selectedRowIndex: number;
    selectedBoxIndex: number;
};

/** An edit a reader makes: a button pressed, or the active row named. */
export type OrbitalDiagramEdit =
    | { kind: "addRow" }
    | { kind: "removeRow" }
    | { kind: "addBox" }
    | { kind: "removeBox" }
    | { kind: "addUpArrow" }
    | { kind: "addDownArrow" }
    | { kind: "removeArrow" }
    | { kind: "updateRowText"; text: string };

/** The most rows, boxes in a row and arrows in a box a diagram holds, as
 * the current core's. */
const MAX_ROWS = 20;
const MAX_BOXES = 17;
const MAX_ARROWS = 3;

/** The row an edit changes, by its place in `rows` from 0: the selected
 * one, else the last (the top one as drawn). */
function activeRow({ rows, selectedRowIndex }: OrbitalDiagram): number {
    return selectedRowIndex === 0
        ? rows.length - 1
        : Math.min(selectedRowIndex - 1, rows.length - 1);
}

/** The box an edit of the active row changes, from 0: the selected one,
 * else the last; none past the row's boxes. */
function activeBox(d: OrbitalDiagram): number | undefined {
    const n = d.rows[activeRow(d)].boxes.length;
    if (d.selectedBoxIndex === 0) return n > 0 ? n - 1 : undefined;
    return d.selectedBoxIndex <= n ? d.selectedBoxIndex - 1 : undefined;
}

/** A copy of the rows, deep enough to edit one. */
function copy(rows: OrbitalRow[]): OrbitalRow[] {
    return rows.map((r) => ({
        orbitalText: r.orbitalText,
        boxes: [...r.boxes],
    }));
}

/** The diagram after `edit`. A diagram with no rows is left as it is. */
export function orbitalDiagramEdit(
    d: OrbitalDiagram,
    edit: OrbitalDiagramEdit,
): OrbitalDiagram {
    if (d.rows.length === 0) return d;
    const rows = copy(d.rows);
    const k = activeRow(d);
    switch (edit.kind) {
        case "addRow":
            if (rows.length < MAX_ROWS) {
                rows.push({ orbitalText: "", boxes: [] });
            }
            return { rows, selectedRowIndex: 0, selectedBoxIndex: 0 };
        case "removeRow":
            if (rows.length > 1) rows.splice(k, 1);
            return { rows, selectedRowIndex: 0, selectedBoxIndex: 0 };
        case "addBox":
            if (rows[k].boxes.length < MAX_BOXES) rows[k].boxes.push("");
            return {
                rows,
                selectedRowIndex: d.selectedRowIndex,
                selectedBoxIndex:
                    d.selectedRowIndex !== 0 ? 0 : d.selectedBoxIndex,
            };
        case "removeBox": {
            const b = activeBox(d);
            if (b !== undefined) rows[k].boxes.splice(b, 1);
            return {
                rows,
                selectedRowIndex: d.selectedRowIndex,
                selectedBoxIndex: 0,
            };
        }
        case "updateRowText":
            rows[k].orbitalText = edit.text;
            return { ...d, rows };
        case "addUpArrow":
        case "addDownArrow":
        case "removeArrow": {
            const b = activeBox(d);
            if (b === undefined) return d;
            const arrows = rows[k].boxes[b];
            rows[k].boxes[b] =
                edit.kind === "removeArrow"
                    ? arrows.slice(0, -1)
                    : arrows.length < MAX_ARROWS
                      ? arrows + (edit.kind === "addUpArrow" ? "U" : "D")
                      : arrows;
            return { ...d, rows };
        }
    }
}
