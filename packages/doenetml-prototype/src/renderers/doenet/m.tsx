import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { _ServerSafeMath } from "./_server-safe-math";
import { ResolvedStyleDefinition } from "@doenet/utils";
import { useTextRendererStyle } from "../../utils/use-renderer-style";
import "../../../../doenetml/src/Viewer/renderers/math.css";

/**
 * `<m>` and the math-valued types: the LaTeX the core sends in `latex`,
 * typeset. A type the cells bridge has no contract for is sent with its
 * children and no props, so without `latex` the children are typeset.
 */
type MData = {
    props: {
        latex?: string;
        selectedStyle: ResolvedStyleDefinition;
        renderMode?: "inline" | "display" | "numbered" | "align";
        equationTag?: string;
    };
};

export const M: BasicComponentWithPassthroughChildren<MData> = ({
    node,
    children,
    htmlId,
}) => {
    const style = useTextRendererStyle(node.data.props.selectedStyle);

    // Construct a suitable `renderMode` prop for `_ServerSafeMath`
    const renderMode =
        node.data.props.renderMode === "numbered"
            ? { numbered: node.data.props.equationTag ?? "" }
            : node.data.props.renderMode;

    return (
        <span id={htmlId} style={style}>
            <_ServerSafeMath
                latex={node.data.props.latex}
                renderMode={renderMode}
            >
                {children}
            </_ServerSafeMath>
        </span>
    );
};
