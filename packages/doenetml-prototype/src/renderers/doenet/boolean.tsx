import React from "react";
import { BasicComponent } from "../types";
import type { BooleanPropsInText } from "@doenet/doenetml-worker";

type BooleanData = { props: BooleanPropsInText };

export const Boolean: BasicComponent<BooleanData> = ({ node, htmlId }) => {
    return (
        <span id={htmlId}>
            {node.data.props.value == null
                ? null
                : String(node.data.props.value)}
        </span>
    );
};
