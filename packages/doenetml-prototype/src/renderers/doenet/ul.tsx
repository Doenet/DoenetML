import React from "react";
import { SubmitAllButton } from "./_check-work";
import { BasicComponentWithPassthroughChildren } from "../types";
import type { UlPropsInText } from "@doenet/doenetml-worker";
import "./ul.css";

export const Ul: BasicComponentWithPassthroughChildren<{
    props: UlPropsInText;
}> = ({ children, node, htmlId }) => {
    return (
        <>
            <ul id={htmlId}>{children}</ul>
            <SubmitAllButton node={node as any} htmlId={htmlId} />
        </>
    );
};
