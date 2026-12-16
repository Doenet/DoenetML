import React from "react";
import { BasicComponent } from "../types";
import { useClickTarget } from "./_click-target";
import type { TextPropsInText } from "@doenet/doenetml-worker";

type TextData = { props: TextPropsInText & { clickTarget?: boolean } };

export const Text: BasicComponent<TextData> = ({ node, htmlId }) => {
    const click = useClickTarget(
        "text",
        node.data.id,
        node.data.props.clickTarget,
    );
    return (
        <span id={htmlId} {...click}>
            {node.data.props.value}
        </span>
    );
};
