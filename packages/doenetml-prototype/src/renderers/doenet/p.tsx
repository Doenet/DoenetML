import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { SubmitAllButton } from "./_check-work";
import type { PPropsInText } from "@doenet/doenetml-worker";

export const P: BasicComponentWithPassthroughChildren<{
    props: PPropsInText;
}> = ({ children, node, htmlId }) => {
    return (
        <div className="para" id={htmlId}>
            {children}
            <SubmitAllButton node={node as any} htmlId={htmlId} />
        </div>
    );
};
