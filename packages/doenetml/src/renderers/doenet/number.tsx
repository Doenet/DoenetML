import React from "react";
import { BasicComponent } from "../types";
import { ClickTarget } from "./_click-target";
import { Blank, BLANK_TEXT } from "./_blank";
import type { NumberPropsInText } from "@doenet/doenetml-worker";
import { ResolvedStyleDefinition } from "@doenet/utils";
import { useTextRendererStyle } from "../../utils/use-renderer-style";
import { _ServerSafeMath } from "./_server-safe-math";

type NumberData = {
    props: NumberPropsInText & {
        clickTarget?: boolean;
        selectedStyle?: ResolvedStyleDefinition;
        renderAsMath?: boolean;
        latex?: string;
    };
};

/**
 * A number in text, drawn as the JS viewer draws it: its text in an inline
 * span (the JS viewer's `DynamicMath` wrapper) inside the span with its id,
 * in its text color when the core sends its style. A number whose value
 * is missing is drawn as the JS viewer's blank. With `renderAsMath` it is
 * typeset, as the JS viewer's `\(text\)`, from the LaTeX the core sends
 * beside its text (#5812).
 */
export const Number: BasicComponent<NumberData> = ({ node, htmlId }) => {
    const style = useTextRendererStyle(node.data.props.selectedStyle);
    if (node.data.props.text === BLANK_TEXT) {
        return <Blank id={htmlId} />;
    }
    return (
        <ClickTarget
            type="number"
            id={node.data.id}
            clickTarget={node.data.props.clickTarget}
        >
            <span id={htmlId} style={style}>
                {node.data.props.renderAsMath ? (
                    <_ServerSafeMath
                        latex={node.data.props.latex ?? node.data.props.text}
                    />
                ) : (
                    <span style={{ display: "inline" }}>
                        {node.data.props.text}
                    </span>
                )}
            </span>
        </ClickTarget>
    );
};
