import React from "react";
import { BasicComponent } from "../types";
import type { BooleanPropsInText } from "@doenet/doenetml-worker";
import type { ResolvedStyleDefinition } from "@doenet/utils";
import { useTextRendererStyle } from "../../utils/use-renderer-style";

type BooleanData = {
    props: BooleanPropsInText & {
        /** Its style (`styleNumber`), as `DoenetViewer`'s `boolean.tsx`. */
        selectedStyle?: ResolvedStyleDefinition;
    };
};

export const Boolean: BasicComponent<BooleanData> = ({ node, htmlId }) => {
    const style = useTextRendererStyle(node.data.props.selectedStyle);
    return (
        <span id={htmlId} style={style}>
            {node.data.props.value == null
                ? null
                : String(node.data.props.value)}
        </span>
    );
};
