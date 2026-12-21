import React from "react";
import { SubmitAllButton } from "./_check-work";
import { BasicComponentWithPassthroughChildren } from "../types";
import type { OlPropsInText } from "@doenet/doenetml-worker";
import "./ol.css";
import { listStyleType, type ListMarkerProps } from "./_list-marker";

export const Ol: BasicComponentWithPassthroughChildren<{
    props: OlPropsInText & ListMarkerProps;
}> = ({ children, node, htmlId }) => {
    return (
        <>
            <ol
                id={htmlId}
                style={{
                    listStyleType: listStyleType(
                        true,
                        node.data.props.marker,
                        node.data.props.level,
                    ),
                }}
            >
                {children}
            </ol>
            <SubmitAllButton node={node as any} htmlId={htmlId} />
        </>
    );
};
