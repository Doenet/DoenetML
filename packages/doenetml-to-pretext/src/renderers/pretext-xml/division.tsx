import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { Element } from "../element";
import type { DivisionPropsInText } from "@doenet/doenetml-worker";
import { generateHtmlId } from "../utils";

/** The divisions PreTeXt writes as lists of their items. */
const LISTS = new Set(["problems", "exercises"]);

/**
 * The divisions the current core sends as elements of their own, which the
 * export writes as they are (through the fallback): no `xml:id`, and the
 * title first.
 */
const OWN_ELEMENTS = new Set(["paragraphs"]);

export const Division: BasicComponentWithPassthroughChildren<{
    props: DivisionPropsInText;
}> = ({ children, node, annotation, ancestors }) => {
    const htmlId = generateHtmlId(node, annotation, ancestors);
    const titleElmId = node.data.props.title;
    const divisionType = node.data.props.divisionType;

    // If the node had a name, we want to put an `xml:id` attribute on the element
    // We use `htmlId` as the value of the `xml:id` attribute because it will always be globally unique
    // as required by PreTeXt
    const xmlId = node.name && htmlId;

    const additionalAttrs = { "xml:id": xmlId };

    const title =
        titleElmId != null ? (
            // We put a newline before a title just to make the formatting of the document look a little better
            <React.Fragment>
                {"\n    "}
                <Element id={titleElmId} ancestors={ancestors} />
            </React.Fragment>
        ) : (
            ""
        );

    // A list of problems or exercises, as the current core sends it (its
    // own `<problems>` and `<exercises>` elements, through the fallback):
    // no `xml:id`, its title first, and none of the white space between
    // its items, which the core API sends as text.
    if (LISTS.has(divisionType)) {
        return React.createElement(
            divisionType,
            node.attributes,
            <React.Fragment>
                {titleElmId != null ? (
                    <Element id={titleElmId} ancestors={ancestors} />
                ) : null}
                {React.Children.toArray(children).filter(
                    (child) => typeof child !== "string" || child.trim() !== "",
                )}
            </React.Fragment>,
        );
    }

    if (OWN_ELEMENTS.has(divisionType)) {
        return React.createElement(
            divisionType,
            node.attributes,
            <React.Fragment>
                {titleElmId != null ? (
                    <Element id={titleElmId} ancestors={ancestors} />
                ) : null}
                {children}
            </React.Fragment>,
        );
    }

    return React.createElement(
        divisionType,
        { ...node.attributes, ...additionalAttrs },
        <React.Fragment>
            {title}
            {children}
        </React.Fragment>,
    );
};
