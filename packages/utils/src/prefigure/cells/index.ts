/**
 * A `<graph>` of the cells core's view converted to PreFigure (#2925): the
 * same XML, and the same warnings, as the JS core's `prefigureXML`.
 *
 * `cellsGraphToPrefigureInput` reads the view into the core-independent
 * input the converters take (what the JS core's `stateVariable.ts` gathers
 * from its dependencies), and `prefigureFromInput` runs them.
 */
import { createPrefigureXML } from "../graph";
import type {
    AnnotationNode,
    Descendant,
    GraphDependencyValues,
} from "../types";
import type { DiagnosticRecord } from "../../diagnostics/types";
import type { CellsAdapterTable } from "./adapters";
import { FUNCTION_TYPES, GEOMETRY_ADAPTERS } from "./geometry";
import { FIELD_ADAPTERS } from "./fields";
import { GRAPHICAL_TYPES } from "./jsTypes";
import { chartToPrefigure, type CellsChartOptions } from "./charts";
import {
    viewChildIds,
    viewElement,
    type CellsFlatDastElement,
    type CellsGraphView,
} from "./view";

export * from "./view";
export * from "./adapters";
export {
    chartToPrefigure,
    type CellsChartOptions,
    type ChartPrefigureResult,
} from "./charts";

/** Every element adapter, by flat-DAST element name. */
export const CELLS_ADAPTERS: CellsAdapterTable = {
    ...GEOMETRY_ADAPTERS,
    ...FIELD_ADAPTERS,
};

/**
 * Elements drawn in a graph that are not graphical in the JS core's sense
 * and so are neither drawn nor reported unsupported there: the graph's
 * controls and its descriptions.
 */
const NOT_GRAPHICAL = new Set([
    "description",
    "shortDescription",
    "annotations",
    "annotation",
    "xLabel",
    "yLabel",
]);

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
    /**
     * The `<diagram>`, or `null` for a graph that draws none: one inside a
     * graph, which draws into the graph it is in.
     */
    xml: string | null;
    /**
     * Its diagnostics, as the JS core's `prefigureXML` raises them: data
     * for the oracle to compare, not for a renderer to show. A document's
     * diagnostics come from the core.
     */
    warnings: DiagnosticRecord[];
    /**
     * Whether the author wrote an `<annotations>` child, even an empty one
     * (the JS core's `hasAuthorAnnotations`). Always true for a chart,
     * whose annotations come from its marks.
     */
    hasAuthorAnnotations: boolean;
}

/** Whether `id` is inside a graph other than itself. */
function insideGraph(view: CellsGraphView, id: number): boolean {
    // The flat DAST names children, not parents: search from each graph.
    for (const el of Object.values(view.elements)) {
        if (el.type !== "element" || el.name !== "graph" || el.data.id === id) {
            continue;
        }
        const stack = viewChildIds(el);
        while (stack.length > 0) {
            const next = stack.pop()!;
            if (next === id) return true;
            const child = viewElement(view, next);
            if (child) stack.push(...viewChildIds(child));
        }
    }
    return false;
}

/** The graph's own props as the JS core's graph dependencies name them. */
function graphDependencyValues(
    graph: CellsFlatDastElement,
): GraphDependencyValues {
    const p = graph.data.props;
    return {
        xMin: p.xMin,
        xMax: p.xMax,
        yMin: p.yMin,
        yMax: p.yMax,
        width: (p.width as { size?: unknown } | undefined) ?? null,
        aspectRatio: p.aspectRatio,
        grid: p.grid,
        displayXAxis: p.displayXAxis,
        displayYAxis: p.displayYAxis,
        xAxisPortion: p.xAxisPortion,
        yAxisPortion: p.yAxisPortion,
        xLabel: p.xLabel ?? "",
        xLabelHasLatex: p.xLabelHasLatex ?? false,
        xLabelPosition: p.xLabelPosition ?? "right",
        yLabel: p.yLabel ?? "",
        yLabelHasLatex: p.yLabelHasLatex ?? false,
        yLabelPosition: p.yLabelPosition ?? "top",
    };
}

/** Adapts the cells view of a graph to the converter input. */
export function cellsGraphToPrefigureInput(
    view: CellsGraphView,
    adapters: CellsAdapterTable = CELLS_ADAPTERS,
): PrefigureGraphInput | null {
    const graph = viewElement(view, view.graphId);
    if (!graph || graph.name !== "graph" || insideGraph(view, graph.data.id)) {
        return null;
    }

    // The JS core draws its descendants in the order of their component
    // indices: what is written, then what references made (numbered as
    // they are expanded), then the curves functions adapt to (made later
    // still), each in document order. The view sends `madeByReference`.
    // It names what is drawn by its place among them; they are painted in
    // document order (`paintOrder`).
    const ranked: { rank: number; descendant: Descendant }[] = [];
    const unsupported: Descendant[] = [];
    const allDescendants: Descendant[] = [];

    // What is drawn, in document order: a graph inside the graph draws
    // into it, so its children are walked as the graph's own.
    let order = 0;
    const walk = (el: CellsFlatDastElement) => {
        for (const id of viewChildIds(el)) {
            const child = viewElement(view, id);
            if (!child) continue;
            allDescendants.push({
                componentType: child.name,
                componentIdx: id,
            });
            // A wrapper with no props of its own (the JS core's `asList`
            // around a reference to several points): its children are the
            // graph's, in its place. So are a `<lorem>`'s words.
            if (
                child.name === "graph" ||
                child.name === "lorem" ||
                child.data.props === undefined
            ) {
                walk(child);
                continue;
            }
            if (NOT_GRAPHICAL.has(child.name)) continue;
            const adapter = adapters[child.name];
            const adapted = adapter
                ? adapter(child, { view, graph, order: order++ })
                : undefined;
            // Its own type, where the view names it otherwise (a function
            // is named `polyline` in a graph).
            const componentType =
                typeof child.data.props.componentType === "string"
                    ? child.data.props.componentType
                    : child.name;
            if (adapted === undefined) {
                // Reported as the JS core reports it: a graphical type it
                // does not convert. Anything else (an input, an image) is
                // left out silently.
                if (GRAPHICAL_TYPES.has(componentType)) {
                    unsupported.push({ componentType, componentIdx: id });
                }
            } else if (adapted !== null) {
                const rank =
                    (FUNCTION_TYPES.has(componentType) ? 2 : 0) +
                    (child.data.props.madeByReference === true ? 1 : 0);
                for (const descendant of Array.isArray(adapted)
                    ? adapted
                    : [adapted]) {
                    ranked.push({
                        rank,
                        descendant: {
                            ...descendant,
                            paintOrder: ranked.length,
                            stateValues: {
                                layer: child.data.props.layer,
                                ...descendant.stateValues,
                            },
                        },
                    });
                }
            }
        }
    };
    walk(graph);
    // A stable sort: document order within each rank.
    const descendants = ranked
        .sort((a, b) => a.rank - b.rank)
        .map((x) => x.descendant);

    return {
        dependencyValues: { ...graphDependencyValues(graph), allDescendants },
        descendants,
        unsupported,
        // The author's `<annotations>`, as the view sends them (the JS
        // core's `annotationSubtrees`: text, speech, sonify, circular, the
        // ref's resolutions and the children).
        annotations: Array.isArray(graph.data.props.annotations)
            ? (graph.data.props.annotations as AnnotationNode[])
            : null,
        graphComponentIdx: graph.data.id,
        functionToCurveComponentIdx: {},
        darkMode: view.darkMode ?? false,
    };
}

/** Converts a core-independent input to PreFigure. */
export function prefigureFromInput(
    input: PrefigureGraphInput,
    hasAuthorAnnotations = false,
): PrefigureResult {
    const { xml, diagnostics } = createPrefigureXML(input);
    return { xml, warnings: diagnostics, hasAuthorAnnotations };
}

/** Whether the author wrote an `<annotations>` child of `graph`. */
function authorAnnotations(
    view: CellsGraphView,
    graph: CellsFlatDastElement,
): boolean {
    // The view sends `annotations` exactly where one is written, even an
    // empty one, and no longer lists the `<annotations>` child itself.
    return (
        Array.isArray(graph.data.props.annotations) ||
        viewChildIds(graph).some(
            (id) => viewElement(view, id)?.name === "annotations",
        )
    );
}

/**
 * Converts a `<graph>` or a `<chart>` of the cells view to PreFigure: the
 * one entry a renderer calls. A chart goes to `chartToPrefigure`.
 */
export function graphToPrefigure(
    view: CellsGraphView,
    options: CellsChartOptions = {},
): PrefigureResult {
    const el = viewElement(view, view.graphId);
    if (el?.name === "chart") {
        return chartToPrefigure(view, view.graphId, options);
    }
    const input = cellsGraphToPrefigureInput(view);
    if (input === null || el === null) {
        return { xml: null, warnings: [], hasAuthorAnnotations: false };
    }
    return prefigureFromInput(input, authorAnnotations(view, el));
}
