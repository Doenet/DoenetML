import React from "react";
import { SubmitAllButton } from "./_check-work";
import { BasicComponentWithPassthroughChildren } from "../types";
import type { OlPropsInText } from "@doenet/doenetml-worker";
import "./ol.css";

export const Ol: BasicComponentWithPassthroughChildren<{
    props: OlPropsInText;
}> = ({ children, node, htmlId }) => {
    return (
        <>
            <ol id={htmlId}>{children}</ol>
            <SubmitAllButton node={node as any} htmlId={htmlId} />
        </>
    );
};
