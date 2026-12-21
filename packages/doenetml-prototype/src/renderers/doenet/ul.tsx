import React from "react";
import { SubmitAllButton } from "./_check-work";
import { BasicComponentWithPassthroughChildren } from "../types";
import type { UlPropsInText } from "@doenet/doenetml-worker";
import "./ul.css";
import { listStyleType, type ListMarkerProps } from "./_list-marker";

export const Ul: BasicComponentWithPassthroughChildren<{
    props: UlPropsInText & ListMarkerProps;
}> = ({ children, node, htmlId }) => {
    return (
        <>
            <ul
                id={htmlId}
                style={{
                    listStyleType: listStyleType(
                        false,
                        node.data.props.marker,
                        node.data.props.level,
                    ),
                }}
            >
                {children}
            </ul>
            <SubmitAllButton node={node as any} htmlId={htmlId} />
        </>
    );
};
