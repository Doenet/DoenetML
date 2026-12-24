import React from "react";
import { BasicComponent } from "../types";
import { generateHtmlId } from "../utils";

export const Graph: BasicComponent<{
    props: { prefigureXML?: string | null; shortDescription?: string };
}> = ({ node, annotation, ancestors }) => {
    const prefigureXML = node.data.props.prefigureXML;
    if (!prefigureXML) {
        // A core that computes no PreFigure XML (the cells core, until
        // PreFigure output exists, #2925): a visible placeholder, named by
        // the graph's short description where it has one (#2952).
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
