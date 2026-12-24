/**
 * A `<graph>` of the cells core's view converted to PreFigure (#2925): the
 * same XML, and the same warnings, as the JS core's `prefigureXML`.
 */
import { createPrefigureXML } from "../graph";
import type {
    AnnotationNode,
    Descendant,
    GraphDependencyValues,
} from "../types";
import type { DiagnosticRecord } from "../../diagnostics/types";
import type { CellsAdapterTable } from "./adapters";
import { GEOMETRY_ADAPTERS } from "./geometry";
import { FIELD_ADAPTERS } from "./fields";
import type { CellsGraphView } from "./view";

export * from "./view";
export * from "./adapters";

/** Every element adapter, by flat-DAST element name. */
export const CELLS_ADAPTERS: CellsAdapterTable = {
    ...GEOMETRY_ADAPTERS,
    ...FIELD_ADAPTERS,
};

/** The core-independent input `createPrefigureXML` takes. */
export interface PrefigureGraphInput {
    dependencyValues: GraphDependencyValues;
    descendants: Descendant[];
    unsupported: Descendant[];
    annotations: AnnotationNode[] | null;
    graphComponentIdx: number;
    functionToCurveComponentIdx?: Record<number, number>;
    darkMode?: boolean;
}

/** The output of a conversion. */
export interface PrefigureResult {
    /** The `<diagram>`, or `null` for a graph that draws none (one inside a graph). */
    xml: string | null;
    /** Its diagnostics, as the JS core's `prefigureXML` raises them. */
    warnings: DiagnosticRecord[];
}

/** Adapts the cells view of a graph to the converter input. */
export function cellsGraphToPrefigureInput(
    view: CellsGraphView,
): PrefigureGraphInput | null {
    // Skeleton (PF1): filled in by the graph-assembly port.
    void view;
    return null;
}

/** Converts a core-independent input to PreFigure. */
export function prefigureFromInput(
    input: PrefigureGraphInput,
): PrefigureResult {
    const { xml, diagnostics } = createPrefigureXML(input);
    return { xml, warnings: diagnostics };
}

/** Converts a `<graph>` of the cells view to PreFigure. */
export function graphToPrefigure(view: CellsGraphView): PrefigureResult {
    const input = cellsGraphToPrefigureInput(view);
    if (input === null) {
        return { xml: null, warnings: [] };
    }
    return prefigureFromInput(input);
}
