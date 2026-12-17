import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { SubmitAllButton } from "./_check-work";

export const Document: BasicComponentWithPassthroughChildren = ({
    children,
    node,
    htmlId,
}) => {
    return (
        <article className="doenet-document" id={htmlId}>
            {children}
            <SubmitAllButton node={node as any} htmlId={htmlId} />
        </article>
    );
};
