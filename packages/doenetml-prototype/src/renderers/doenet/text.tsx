import React from "react";
import { BasicComponent } from "../types";
import { ClickTarget } from "./_click-target";
import type { TextPropsInText } from "@doenet/doenetml-worker";
import { ResolvedStyleDefinition } from "@doenet/utils";
import { useTextRendererStyle } from "../../utils/use-renderer-style";
import { LoremParagraphContext } from "./lorem";
import { Blank } from "./_blank";

type TextData = {
    props: TextPropsInText & {
        clickTarget?: boolean;
        /** The value stands for a missing one (a bare `$ci.selectedValue` before a choice). */
        blank?: boolean;
        selectedStyle?: ResolvedStyleDefinition;
    };
};

/**
 * A text in text, drawn as the JS viewer draws it: a span with its id, in
 * its text color when the core sends its style. A blank text is no click
 * target, since it would make a button with no name. A value the view flags
 * as missing is the blank announced as one, inside the text's span, as the
 * JS viewer's `_blank` child draws it.
 */
export const Text: BasicComponent<TextData> = ({ node, htmlId }) => {
    const style = useTextRendererStyle(node.data.props.selectedStyle);
    const value = node.data.props.value;
    // One of a lorem's paragraphs: a paragraph with the text's id.
    if (React.useContext(LoremParagraphContext)) {
        return (
            <div className="para" role="paragraph" id={htmlId} style={style}>
                {value}
            </div>
        );
    }
    return (
        <ClickTarget
            type="text"
            id={node.data.id}
            clickTarget={
                node.data.props.clickTarget && String(value).trim() !== ""
            }
        >
            <span id={htmlId} style={style}>
                {node.data.props.blank ? <Blank /> : value}
            </span>
        </ClickTarget>
    );
};
