import React from "react";
import { BasicComponent } from "../types";
import { ClickTarget } from "./_click-target";
import type { TextPropsInText } from "@doenet/doenetml-worker";

type TextData = { props: TextPropsInText & { clickTarget?: boolean } };

export const Text: BasicComponent<TextData> = ({ node, htmlId }) => {
    return (
        <ClickTarget
            type="text"
            id={node.data.id}
            // Blank text would make a button with no name, as in
            // `DoenetViewer`.
            clickTarget={
                node.data.props.clickTarget &&
                node.data.props.value.trim() !== ""
            }
        >
            <span id={htmlId}>{node.data.props.value}</span>
        </ClickTarget>
    );
};
