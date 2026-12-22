import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { SubmitAllButton } from "./_check-work";
import type { PPropsInText } from "@doenet/doenetml-worker";

export const P: BasicComponentWithPassthroughChildren<{
    props: PPropsInText;
}> = ({ children, node, htmlId }) => {
    const ref = React.useRef<HTMLDivElement>(null);
    const leads = useLeadsListItem(ref);
    return (
        <div
            className="para"
            id={htmlId}
            ref={ref}
            // A `<div>` is an anonymous `generic` node, so a paragraph has
            // its role written out, as in `DoenetViewer` (#2927). The one that
            // leads a list item is presentational instead, to keep the item's
            // marker in its text run;
            role={leads ? "presentation" : "paragraph"}
            // and, as there, its top margin is dropped, so it sits on the
            // marker's line.
            style={leads ? { marginTop: 0 } : undefined}
        >
            {children}
            <SubmitAllButton node={node as any} htmlId={htmlId} />
        </div>
    );
};

/**
 * Whether the element `ref` holds is what its `<li>` draws first, past the
 * whitespace an author indents with: as `DoenetViewer`'s `list.tsx` marks
 * the leading paragraph of a list item. A paragraph that isn't drawn (a
 * hidden one) isn't in the page, so the next one leads. Looked at again as
 * the item's children change.
 */
function useLeadsListItem(ref: React.RefObject<HTMLElement | null>) {
    const [leads, setLeads] = React.useState(false);
    React.useLayoutEffect(() => {
        const el = ref.current;
        const item = el?.parentElement;
        if (!el || item?.tagName !== "LI") {
            setLeads(false);
            return;
        }
        const check = () => {
            const first = Array.from(item.childNodes).find(
                (child) =>
                    !(
                        child.nodeType === Node.TEXT_NODE &&
                        (child.textContent ?? "").trim() === ""
                    ) && child.nodeType !== Node.COMMENT_NODE,
            );
            setLeads(first === el);
        };
        check();
        const observer = new MutationObserver(check);
        observer.observe(item, { childList: true });
        return () => observer.disconnect();
    }, [ref]);
    return leads;
}
