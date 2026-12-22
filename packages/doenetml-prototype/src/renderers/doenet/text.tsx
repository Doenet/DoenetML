import React from "react";
import { BasicComponent } from "../types";
import { ClickTarget } from "./_click-target";
import type { TextPropsInText } from "@doenet/doenetml-worker";
import { ResolvedStyleDefinition } from "@doenet/utils";
import { useTextRendererStyle } from "../../utils/use-renderer-style";

type TextData = {
    props: TextPropsInText & {
        clickTarget?: boolean;
        selectedStyle?: ResolvedStyleDefinition;
    };
};

/**
 * A text in text, drawn as the JS viewer draws it: a span with its id, in
 * its text color when the core sends its style. A blank text is no click
 * target, since it would make a button with no name.
 */
export const Text: BasicComponent<TextData> = ({ node, htmlId }) => {
    const style = useTextRendererStyle(node.data.props.selectedStyle);
    const value = node.data.props.value;
    return (
        <ClickTarget
            type="text"
            id={node.data.id}
            clickTarget={
                node.data.props.clickTarget && String(value).trim() !== ""
            }
        >
            <span id={htmlId} style={style}>
                {value}
            </span>
        </ClickTarget>
    );
};
