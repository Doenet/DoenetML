/**
 * The cells core's view of a document, as the prototype renderers receive it
 * (`getFlatDast()` and its diffs applied), typed structurally so this
 * package does not depend on the core's binding.
 */

/** A child in the flat DAST: text, or an element by its id. */
export type CellsFlatDastContent = string | { id: number; annotation?: string };

/** An element of the flat DAST, with its resolved props. */
export interface CellsFlatDastElement {
    type: "element";
    name: string;
    children: CellsFlatDastContent[];
    data: {
        id: number;
        htmlId?: string;
        /** The DAST node it was built from (`Diagnostic.node`). */
        node?: number;
        props: Record<string, unknown>;
        [key: string]: unknown;
    };
}

/** An error box (ADR 0096). */
export interface CellsFlatDastError {
    type: "error";
    message: string;
    children?: CellsFlatDastContent[];
    data: { id: number; [key: string]: unknown };
}

/** A graph, as the cells core's view gives it. */
export interface CellsGraphView {
    /** Every element of the flat DAST, by id. */
    elements: Record<
        number | string,
        CellsFlatDastElement | CellsFlatDastError
    >;
    /** The `<graph>` to convert. */
    graphId: number;
    /** Whether the document is drawn in its dark theme. */
    darkMode?: boolean;
}

/** The element `id` names, when it is an element. */
export function viewElement(
    view: Pick<CellsGraphView, "elements">,
    id: number,
): CellsFlatDastElement | null {
    const el = view.elements[id];
    return el && el.type === "element" ? el : null;
}

/** The element children of `el`, by id, in order. */
export function viewChildIds(el: {
    children?: CellsFlatDastContent[];
}): number[] {
    return (el.children ?? []).flatMap((c) =>
        typeof c === "object" && c !== null && Number.isFinite(c.id)
            ? [c.id]
            : [],
    );
}
