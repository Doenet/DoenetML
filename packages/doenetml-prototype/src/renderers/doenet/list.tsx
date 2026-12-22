import React from "react";
import { SubmitAllButton } from "./_check-work";
import { BasicComponentWithPassthroughChildren } from "../types";
import type { OlPropsInText, UlPropsInText } from "@doenet/doenetml-worker";
import { listStyleType, type ListMarkerProps } from "./_list-marker";

/** A list, numbered (`<ol>`) or bulleted (`<ul>`): its items marked by
 * its `marker` and nesting `level`, then its section-wide check work. */
function list<P>(ordered: boolean): BasicComponentWithPassthroughChildren<{
    props: P & ListMarkerProps;
}> {
    const Tag = ordered ? "ol" : "ul";
    return ({ children, node, htmlId }) => (
        <>
            <Tag
                id={htmlId}
                style={{
                    listStyleType: listStyleType(
                        ordered,
                        node.data.props.marker,
                        node.data.props.level,
                    ),
                }}
            >
                {children}
            </Tag>
            <SubmitAllButton node={node as any} htmlId={htmlId} unwrapped />
        </>
    );
}

export const Ol = list<OlPropsInText>(true);
export const Ul = list<UlPropsInText>(false);
