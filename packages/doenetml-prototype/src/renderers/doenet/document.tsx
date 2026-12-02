import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { SubmitAllButton } from "./_check-work";

export const Document: BasicComponentWithPassthroughChildren = ({
    children,
    node,
}) => {
    return (
        <article className="doenet-document">
            {children}
            <SubmitAllButton node={node as any} />
        </article>
    );
};
