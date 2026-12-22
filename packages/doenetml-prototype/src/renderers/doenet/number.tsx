import React from "react";
import { BasicComponent } from "../types";
import { ClickTarget } from "./_click-target";
import type { NumberPropsInText } from "@doenet/doenetml-worker";
import { ResolvedStyleDefinition } from "@doenet/utils";
import { useTextRendererStyle } from "../../utils/use-renderer-style";

type NumberData = {
    props: NumberPropsInText & {
        clickTarget?: boolean;
        selectedStyle?: ResolvedStyleDefinition;
    };
};

/**
 * A number in text, drawn as the JS viewer draws it: its text in an inline
 * span (the JS viewer's `DynamicMath` wrapper) inside the span with its id,
 * in its text color when the core sends its style.
 */
export const Number: BasicComponent<NumberData> = ({ node, htmlId }) => {
    const style = useTextRendererStyle(node.data.props.selectedStyle);
    return (
        <ClickTarget
            type="number"
            id={node.data.id}
            clickTarget={node.data.props.clickTarget}
        >
            <span id={htmlId} style={style}>
                <span style={{ display: "inline" }}>
                    {node.data.props.text}
                </span>
            </span>
        </ClickTarget>
    );
};
