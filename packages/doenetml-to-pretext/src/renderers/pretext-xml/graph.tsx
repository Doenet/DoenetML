import React from "react";
import { BasicComponent } from "../types";
import { generateHtmlId } from "../utils";
import { graphToPrefigure } from "@doenet/utils/prefigure";
import { useAppSelector } from "../../state/hooks";
import { elementsArraySelector } from "../../state/redux-slices/dast";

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
        graphToPrefigure({
            elements: elements as unknown as Parameters<
                typeof graphToPrefigure
            >[0]["elements"],
            graphId: node.data.id,
            darkMode: false,
        }).xml;
    if (!prefigureXML) {
        // A graph the converter draws none of either: a visible
        // placeholder, named by the graph's short description where it has
        // one (#2952).
        const description = node.data.props.shortDescription?.trim();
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
            <prefigure
                // Without a label attribute, the pretext compiler may fail to find the generated image file
                label={`prefigure-${id}`}
                xmlns="https://prefigure.org"
                dangerouslySetInnerHTML={{ __html: prefigureXML }}
            />
        </image>
    );
};
