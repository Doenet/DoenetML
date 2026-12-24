import type { Descendant } from "../types";
import type { CellsFlatDastElement, CellsGraphView } from "./view";

/** What an adapter may read besides its element. */
export interface CellsAdapterContext {
    view: CellsGraphView;
    /** The graph being converted. */
    graph: CellsFlatDastElement;
    /** Its position among the drawn elements, in document order. */
    order: number;
}

/**
 * Turns one element of the cells view into the converter input
 * (`Descendant`: a `componentType` and `PrefigureStateValues` named as the
 * JS core names them). Several descendants for one element: a list's
 * entries. `null`: nothing to draw and nothing to report (an element the JS
 * core does not count as graphical). `undefined`, as for an element with no
 * adapter: reported unsupported (`doenet-w0084`).
 */
export type CellsAdapter = (
    el: CellsFlatDastElement,
    ctx: CellsAdapterContext,
) => Descendant | Descendant[] | null | undefined;

/** Adapters by flat-DAST element name. */
export type CellsAdapterTable = Record<string, CellsAdapter>;
