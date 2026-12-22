import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { ResolvedStyleDefinition } from "@doenet/utils";
import { useTextRendererStyle } from "../../utils/use-renderer-style";
import { useElementHtmlId } from "./ref";
import { suffixedId } from "../utils";

type LabelData = {
    props: {
        selectedStyle?: ResolvedStyleDefinition;
        /** What a `<label for>` names (#2927): the input, or the one an
         * answer makes, whose field is `<its id>_input`. */
        forTargetElementId?: number;
        /** Its target is a group of fields (a matrix or fraction input, a
         * choice input that isn't inline): no one field to name. */
        forTargetIsGroup?: boolean;
    } & Record<string, unknown>;
};

/**
 * A `<label>` outside a graph, as `DoenetViewer`'s label renderer draws one:
 * a span with its id, in its style, holding its text and markup; a
 * `<label for>` a `<label>` whose `htmlFor` is the field of the input it
 * names, or a span when that input is a group of fields. An input's or an answer's own label (`labelElementId`) is drawn
 * this way inside its `<label for>`. In a graph a label is a text at its
 * anchor (`ValueInGraph`).
 */
export const Label: BasicComponentWithPassthroughChildren<LabelData> = ({
    node,
    htmlId,
    children,
}) => {
    const style = useTextRendererStyle(node.data.props.selectedStyle);
    const target = useElementHtmlId(node.data.props.forTargetElementId);
    if (target && !node.data.props.forTargetIsGroup) {
        return (
            <label
                style={style}
                id={htmlId}
                htmlFor={suffixedId(target, "_input")}
            >
                {children}
            </label>
        );
    }
    return (
        <span id={htmlId} style={style}>
            {children}
        </span>
    );
};
