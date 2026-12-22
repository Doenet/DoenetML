import React from "react";
import { BasicComponent } from "../types";
import { useClickTarget } from "./_click-target";
import type { NumberPropsInText } from "@doenet/doenetml-worker";

type NumberData = { props: NumberPropsInText & { clickTarget?: boolean } };

export const Number: BasicComponent<NumberData> = ({ node, htmlId }) => {
    const click = useClickTarget(
        "number",
        node.data.id,
        node.data.props.clickTarget,
    );
    return (
        <span id={htmlId} {...click}>
            {node.data.props.text}
        </span>
    );
};
