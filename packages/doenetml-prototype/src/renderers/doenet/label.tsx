import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { ResolvedStyleDefinition } from "@doenet/utils";
import { useTextRendererStyle } from "../../utils/use-renderer-style";
import { useElementHtmlId } from "./ref";
import { ClickTarget } from "./_click-target";

type LabelData = {
    props: {
        selectedStyle?: ResolvedStyleDefinition;
        /** What a `<label for>` labels: the input, or an answer's input. */
        forTargetElementId?: number;
        /** Whether that is a group of fields, labeled by a span. */
        forTargetIsGroup?: boolean;
        /** Whether an action waits on a click on it. */
        clickTarget?: boolean;
    } & Record<string, unknown>;
};

/**
 * A `<label>` outside a graph, as `DoenetViewer`'s label renderer draws one:
 * a span with its id, in its style, holding its text and markup. An input's
 * or an answer's own label (`labelElementId`) is drawn this way inside its
 * `<label for>`. A `<label for>` written apart (`forTargetElementId`) is a
 * `<label>` for its target's field. In a graph a label is a text at its
 * anchor (`ValueInGraph`).
 */
export const Label: BasicComponentWithPassthroughChildren<LabelData> = ({
    node,
    htmlId,
    children,
}) => {
    const { selectedStyle, forTargetElementId, forTargetIsGroup } =
        node.data.props;
    const style = useTextRendererStyle(selectedStyle);
    const targetHtmlId = useElementHtmlId(forTargetElementId);
    // A `<label for>` an input's field, as `DoenetViewer` draws it.
    if (targetHtmlId != null && !forTargetIsGroup) {
        return (
            <label id={htmlId} style={style} htmlFor={`${targetHtmlId}_input`}>
                {children}
            </label>
        );
    }
    // A click target, as `DoenetViewer`'s label is, when an action waits
    // on a click on it.
    return (
        <ClickTarget
            type="label"
            id={node.data.id}
            clickTarget={node.data.props.clickTarget}
        >
            <span id={htmlId} style={style}>
                {children}
            </span>
        </ClickTarget>
    );
};
