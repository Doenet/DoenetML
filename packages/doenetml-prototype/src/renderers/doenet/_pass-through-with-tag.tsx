import React from "react";
import { SubmitAllButton } from "./_check-work";
import { BasicComponentWithPassthroughChildren } from "../types";
import type { ResolvedStyleDefinition } from "@doenet/utils";
import { useTextRendererStyle } from "../../utils/use-renderer-style";

/**
 * A _PassThroughWithTag component is a special component that cannot be directly authored.
 * It renders `node` as an HTML element with the same tag name (e.g. if `node.name` is "em",
 * it renders `<em>`).
 */
export const _PassThroughWithTag: BasicComponentWithPassthroughChildren<{}> = ({
    children,
    node,
    htmlId,
}) => {
    const props = (
        node.data as {
            props?: {
                createSubmitAllButton?: boolean;
                renderInlineForListItem?: boolean;
                /** Its own style (`styleNumber`): an alert, an emphasis,
                 * a span or a div colors its words with it, as
                 * `DoenetViewer`'s `alert.tsx`, `em.tsx` and
                 * `containerInline`/`containerBlock` do. */
                selectedStyle?: ResolvedStyleDefinition;
            };
        }
    ).props;
    const textStyle = useTextRendererStyle(props?.selectedStyle);
    const block = blockStyle(node.name, props?.renderInlineForListItem);
    const style =
        block || props?.selectedStyle ? { ...block, ...textStyle } : undefined;
    // A `<div>` or `<span>` with section-wide check work (ADR 0097) ends
    // with its button; an element that can hold nothing (`<br>`) gets no
    // children at all.
    const checkWork = props?.createSubmitAllButton;
    if (!checkWork) {
        return React.createElement(node.name, { id: htmlId, style }, children);
    }
    return React.createElement(
        node.name,
        { id: htmlId, style },
        children,
        <SubmitAllButton key="submit-all" node={node as any} htmlId={htmlId} />,
    );
};

/**
 * The margins `DoenetViewer` gives a block drawn as a plain element: a
 * `<pre>` 12px above and below (its `pre.tsx`), and a block that leads a
 * list item (`renderInlineForListItem`) none above, beside the item's
 * number (its `pre.tsx` and `containerBlock.tsx`).
 */
function blockStyle(
    tag: string,
    leadsListItem: boolean | undefined,
): React.CSSProperties | undefined {
    if (tag === "pre") {
        return { margin: leadsListItem ? "0 0 12px 0" : "12px 0 12px 0" };
    }
    return leadsListItem ? { marginTop: 0 } : undefined;
}
