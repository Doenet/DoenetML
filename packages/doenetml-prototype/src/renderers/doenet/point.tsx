import React from "react";
import { MathJaxWhenReady } from "./_mathjax-when-ready";
import { BasicComponent } from "../types";
import { useAppSelector } from "../../state/hooks";
import { renderingOnServerSelector } from "../../state/redux-slices/global";
import { PointPropsInText } from "@doenet/doenetml-worker";

type PointData = { props: PointPropsInText };

export const PointInText: BasicComponent<PointData> = ({ node, htmlId }) => {
    const onServer = useAppSelector(renderingOnServerSelector);
    if (onServer) {
        return (
            <span className="process-math" id={htmlId}>
                {node.data.props.coordsLatex}
            </span>
        );
    }
    // better-react-mathjax cannot handle multiple children (it will not update when they change)
    // so create a single string.
    const latexString = `\\(${node.data.props.coordsLatex}\\)`;
    return (
        <span id={htmlId}>
            <MathJaxWhenReady>{latexString}</MathJaxWhenReady>
        </span>
    );
};
