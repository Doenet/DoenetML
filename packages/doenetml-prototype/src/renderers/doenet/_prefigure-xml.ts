import type {
    FlatDastElement,
    FlatDastRootWithErrors,
} from "@doenet/doenetml-worker";
import { graphToPrefigure } from "@doenet/utils/prefigure";

/**
 * What the PreFigure renderer asks of the converter: the diagram XML of a
 * `<graph renderer="prefigure">` or a `<chart>`, from the core's view of
 * it and its descendants, as the JavaScript core's `prefigureXML` is.
 */
export type PrefigureXmlRequest = {
    /** The graph or chart, as the core's view sends it. */
    node: FlatDastElement;
    /** Every element of the view, by id, for its descendants. */
    elements: FlatDastRootWithErrors["elements"];
    /** The page's theme: PreFigure draws in the page's text color. */
    darkMode: boolean;
};

/** The converter's answer: the XML, or null for nothing to draw (a chart
 * with no type); and whether the author wrote `<annotations>`, which is
 * when diagcess is run over what the build returns. */
export type PrefigureXml = {
    xml: string | null;
    hasAuthorAnnotations: boolean;
};

/**
 * The view-to-XML converter (#2925), the one the PreTeXt export and the
 * JavaScript core share (`@doenet/utils/prefigure`). Its warnings are the
 * cells core's diagnostics to raise, so the renderer shows none of them.
 */
export function prefigureXmlOf({
    node,
    elements,
    darkMode,
}: PrefigureXmlRequest): PrefigureXml {
    const result: { xml: string | null; hasAuthorAnnotations?: boolean } =
        graphToPrefigure({
            elements: elements as unknown as Parameters<
                typeof graphToPrefigure
            >[0]["elements"],
            graphId: node.data.id,
            darkMode,
        });
    if (typeof result.hasAuthorAnnotations === "boolean") {
        return {
            xml: result.xml,
            hasAuthorAnnotations: result.hasAuthorAnnotations,
        };
    }
    return fallbackXmlOf({ node, elements, darkMode });
}

/**
 * Until the converter tells a graph's and a chart's annotations apart
 * (`hasAuthorAnnotations`, with the chart dispatch), it answers for no
 * graph, so this gives the smallest diagram PreFigure builds: everything
 * after the XML (the build, its debounce, sanitizing, diagcess, the frame)
 * is then exercised against a build endpoint that a spec intercepts.
 */
function fallbackXmlOf({
    node,
    elements,
    darkMode,
}: PrefigureXmlRequest): PrefigureXml {
    const hasAuthorAnnotations = node.children.some(
        (child) =>
            typeof child === "object" &&
            "id" in child &&
            (elements[child.id] as FlatDastElement | undefined)?.name ===
                "annotations",
    );
    if (node.name === "chart") {
        // A chart's annotations are made from the marks it draws, so it
        // always has some (the JavaScript core's `Chart.js`).
        if (!(node.data.props as any).chartType) {
            return { xml: null, hasAuthorAnnotations: false };
        }
        return { xml: stubXml(darkMode), hasAuthorAnnotations: true };
    }
    return { xml: stubXml(darkMode), hasAuthorAnnotations };
}

function stubXml(darkMode: boolean) {
    const stroke = darkMode ? ` stroke="#ffffff"` : "";
    return `<diagram dimensions="(300,300)" margins="5"><coordinates bbox="(-10,-10,10,10)"><axes axes="all"${stroke} /></coordinates><annotations></annotations></diagram>`;
}
