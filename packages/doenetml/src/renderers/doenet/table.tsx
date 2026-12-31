import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { XrefLabel } from "@doenet/doenetml-worker";
import { Element } from "../element";

type TableData = {
    props: {
        /**
         * The id of the title element.
         */
        title: number | null;
        /** "Table 2: " before a title, "Table 2" without one, as the core
         * composes it in the document's language; empty when the name is
         * suppressed. */
        titlePrefix: string;
        codeNumber: string;
        divisionDepth: number;
        xrefLabel: XrefLabel;
    };
};

/**
 * Renders a `<table>` as the JavaScript viewer does (`table.tsx` in
 * `@doenet/doenetml-legacy`): a block with the usual 12px margins, its name in bold
 * and its title on a line of their own (`#<id>_title`) above the rest of its
 * children.
 */
export const Table: BasicComponentWithPassthroughChildren<TableData> = ({
    node,
    children,
    htmlId,
    ancestors,
    visibilityRef,
}) => {
    const titleElmId = node.data.props.title;
    // `titlePrefix` already ends in whatever separates it from the title,
    // in the document's language, so nothing is added here (#1582).
    const name = node.data.props.titlePrefix;

    return (
        <div id={htmlId} style={{ margin: "12px 0" }} ref={visibilityRef}>
            <div id={htmlId ? `${htmlId}_title` : undefined}>
                {name ? <strong>{name}</strong> : null}
                {titleElmId != null ? (
                    <Element id={titleElmId} ancestors={ancestors} />
                ) : null}
            </div>
            {children}
        </div>
    );
};
