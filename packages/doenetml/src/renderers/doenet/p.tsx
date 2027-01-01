import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { SubmitAllButton } from "./_check-work";
import type { PPropsInText } from "@doenet/doenetml-worker";
import { useAppSelector } from "../../state/hooks";
import { elementsArraySelector } from "../../state/redux-slices/dast";
import { useTextRendererStyle } from "../../utils/use-renderer-style";
import type { ResolvedStyleDefinition } from "@doenet/utils";

export const P: BasicComponentWithPassthroughChildren<{
    props: PPropsInText & {
        /** It leads a list item, so it is drawn without its top margin. */
        renderInlineForListItem?: boolean;
        /** Its own style (`styleNumber`), which colors its words, as
         * `DoenetViewer`'s `p.tsx`. */
        selectedStyle?: ResolvedStyleDefinition;
    };
}> = ({ children, node, ancestors, htmlId }) => {
    const textStyle = useTextRendererStyle(node.data.props.selectedStyle);
    const leadsListItem = useAppSelector((state) =>
        leadsItsListItem(node.data.id, ancestors, elementsArraySelector(state)),
    );
    // As `DoenetViewer`'s: a `<div>` with the paragraph role, which a
    // `<div>` lacks. The paragraph that leads a list item is presentational
    // instead, so the item's marker stays part of its text for a screen
    // reader, and sits level with the marker. One that leads it through a
    // wrapper or a side-by-side's panel (the view's
    // `renderInlineForListItem`) also loses its top margin, as
    // `DoenetViewer`'s does.
    return (
        <div
            className="para"
            id={htmlId}
            role={leadsListItem ? "presentation" : "paragraph"}
            style={
                leadsListItem || node.data.props.renderInlineForListItem
                    ? { ...textStyle, marginTop: 0 }
                    : textStyle
            }
        >
            {children}
            <SubmitAllButton node={node as any} htmlId={htmlId} unwrapped />
        </div>
    );
};

/**
 * Whether the paragraph `id` is the first thing in its parent, a list item
 * (text that is only white space aside). The parent is the closest ancestor
 * in the chain (`<id>(<annotation>)-…`).
 */
function leadsItsListItem(
    id: number,
    ancestors: string,
    elements: readonly any[],
): boolean {
    const parentId = Number(ancestors.match(/^(\d+)\(/)?.[1]);
    const parent = Number.isNaN(parentId) ? undefined : elements[parentId];
    if (parent?.name !== "li") return false;
    const first = (parent.children ?? []).find(
        (child: unknown) => !(typeof child === "string" && child.trim() === ""),
    );
    return typeof first === "object" && first != null && first.id === id;
}
