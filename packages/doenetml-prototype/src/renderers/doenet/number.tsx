import React from "react";
import { BasicComponent } from "../types";
import { ClickTarget } from "./_click-target";
import type { NumberPropsInText } from "@doenet/doenetml-worker";

type NumberData = { props: NumberPropsInText & { clickTarget?: boolean } };

export const Number: BasicComponent<NumberData> = ({ node, htmlId }) => {
    return (
        <ClickTarget
            type="number"
            id={node.data.id}
            clickTarget={node.data.props.clickTarget}
        >
            <span id={htmlId}>{node.data.props.text}</span>
        </ClickTarget>
    );
};
