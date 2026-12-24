import type {
    FlatDastElement,
    FlatDastRootWithErrors,
} from "@doenet/doenetml-worker";
import type { Translator } from "@doenet/i18n";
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
    /** The content translator for the document's language: a chart names
     * an unlabeled series, and a box's or a bin's annotation, with it. */
    translate: Translator;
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
    translate,
}: PrefigureXmlRequest): PrefigureXml {
    const { xml, hasAuthorAnnotations } = graphToPrefigure(
        {
            elements: elements as unknown as Parameters<
                typeof graphToPrefigure
            >[0]["elements"],
            graphId: node.data.id,
            darkMode,
        },
        { translate },
    );
    return { xml, hasAuthorAnnotations };
}
