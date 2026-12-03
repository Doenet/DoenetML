import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { SubmitAllButton } from "./_check-work";
import type { PPropsInText } from "@doenet/doenetml-worker";

export const P: BasicComponentWithPassthroughChildren<{
    props: PPropsInText;
}> = ({ children, node }) => {
    return (
        <div className="para">
            {children}
            <SubmitAllButton node={node as any} />
        </div>
    );
};
