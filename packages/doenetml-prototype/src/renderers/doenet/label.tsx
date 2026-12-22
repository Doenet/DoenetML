import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { ResolvedStyleDefinition } from "@doenet/utils";
import { useTextRendererStyle } from "../../utils/use-renderer-style";
import { GraphContext } from "./graph";
import { ValueInGraph } from "./graph-value";

type LabelData = {
    props: { selectedStyle?: ResolvedStyleDefinition } & Record<
        string,
        unknown
    >;
};

/**
 * A `<label>` the core sends. In a graph it is a text at its anchor
 * (`ValueInGraph`, #3344). Anywhere else it is `DoenetViewer`'s label
 * renderer's span, holding its text and math. An input's or a graph
 * object's label is drawn by its owner and isn't sent.
 */
export const Label: BasicComponentWithPassthroughChildren<LabelData> = (
    props,
) => {
    const { node, htmlId, children } = props;
    const board = React.useContext(GraphContext);
    const style = useTextRendererStyle(node.data.props.selectedStyle);
    if (board) {
        const { children: _drawnByTheBoard, ...rest } = props;
        return <ValueInGraph {...(rest as any)} />;
    }
    return (
        <span id={htmlId} style={style}>
            {children}
        </span>
    );
};
