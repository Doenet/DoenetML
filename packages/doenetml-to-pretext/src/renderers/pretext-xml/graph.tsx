import React from "react";
import { createTranslator } from "@doenet/i18n";
import { BasicComponent } from "../types";
import { generateHtmlId } from "../utils";
import { graphToPrefigure } from "@doenet/utils/prefigure";
import { useAppSelector } from "../../state/hooks";
import { elementsArraySelector } from "../../state/redux-slices/dast";

/** The English content catalogs, which name a chart's unlabeled series and
 * its boxes' and bins' annotations. */
const ENGLISH = createTranslator([], {});

/**
 * A `<graph>` or a `<chart>`, exported as a PreFigure `<image>`, with the
 * author's short description as the image's `<shortdescription>`, PreTeXt's
 * place for an image's alternative text.
 */
export const Graph: BasicComponent<{
    props: { prefigureXML?: string | null; shortDescription?: string };
}> = ({ node, annotation, ancestors }) => {
    const elements = useAppSelector(elementsArraySelector);
    // The JS core sends the graph's PreFigure XML; for the cells core, which
    // sends none, it is made here from the graph's elements by the converter
    // the JS core and the viewers share (#2925), in the light theme a page
    // prints in. Its warnings are the core's diagnostics, so none show here.
    const prefigureXML =
        node.data.props.prefigureXML ||
        graphToPrefigure(
            {
                elements: elements as unknown as Parameters<
                    typeof graphToPrefigure
                >[0]["elements"],
                graphId: node.data.id,
                darkMode: false,
            },
            { translate: ENGLISH },
        ).xml;
    const description = node.data.props.shortDescription?.trim();
    if (!prefigureXML) {
        if (node.name === "chart") {
            // A chart with no type, or one the converter doesn't draw: as in
            // the viewer, nothing. The core has already warned.
            return null;
        }
        // A graph the converter draws none of either: a visible
        // placeholder, named by the graph's short description where it has
        // one (#2952).
        return (
            <p>
                {description
                    ? `[Graph: ${description}]`
                    : "[Graph not exported]"}
            </p>
        );
    }

    const id = generateHtmlId(node, annotation, ancestors);

    return (
        <image>
            {description && <shortdescription>{description}</shortdescription>}
            <prefigure
                // Without a label attribute, the pretext compiler may fail to find the generated image file
                label={`prefigure-${id}`}
                xmlns="https://prefigure.org"
                dangerouslySetInnerHTML={{ __html: prefigureXML }}
            />
        </image>
    );
};
