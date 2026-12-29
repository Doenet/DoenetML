import React from "react";
import { BasicComponent } from "../types";

/** The operator: the current core's `value`, the core API's `text`. */
type ExtractMathOperatorData = { props: { value?: string; text?: string } };

export const ExtractMathOperator: BasicComponent<ExtractMathOperatorData> = ({
    node,
}) => {
    return (
        <React.Fragment>
            {node.data.props.value ?? node.data.props.text}
        </React.Fragment>
    );
};
