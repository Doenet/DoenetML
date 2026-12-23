import React from "react";
import { BasicComponent } from "../types";
import { ResolvedStyleDefinition } from "@doenet/utils";
import { useTextRendererStyle } from "../../utils/use-renderer-style";

type TextValueData = {
    props: { text: string; selectedStyle?: ResolvedStyleDefinition };
};

/**
 * A value the JS viewer draws with its text renderer (`<intComma>`,
 * `<latex>`, `<pluralize>`, `<extractMathOperator>`): its `text` in a span
 * with its id, in its text color when the core sends its style.
 */
export const TextValue: BasicComponent<TextValueData> = ({ node, htmlId }) => {
    const style = useTextRendererStyle(node.data.props.selectedStyle);
    return (
        <span id={htmlId} style={style}>
            {node.data.props.text}
        </span>
    );
};
