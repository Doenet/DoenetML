import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { ResolvedStyleDefinition } from "@doenet/utils";
import { useTextRendererStyle } from "../../utils/use-renderer-style";

type LabelData = {
    props: { selectedStyle?: ResolvedStyleDefinition } & Record<
        string,
        unknown
    >;
};

/**
 * A `<label>` outside a graph, as `DoenetViewer`'s label renderer draws one:
 * a span with its id, in its style, holding its text and markup. An input's
 * or an answer's own label (`labelElementId`) is drawn this way inside its
 * `<label for>`. In a graph a label is a text at its anchor (`ValueInGraph`).
 */
export const Label: BasicComponentWithPassthroughChildren<LabelData> = ({
    node,
    htmlId,
    children,
}) => {
    const style = useTextRendererStyle(node.data.props.selectedStyle);
    return (
        <span id={htmlId} style={style}>
            {children}
        </span>
    );
};
