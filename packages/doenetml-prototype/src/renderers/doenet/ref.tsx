import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";

type RefData = {
    props: {
        /** The web address it links to; null when it links to none. */
        url: string | null;
        /** The element it names (`to="$sec"`), resolved from where the
         * ref is written, so a ref in a repeat names its own iteration's
         * section (#2947); null when it names none. */
        targetId?: number | null;
    };
};

/** The HTML id of the element `id`, as `generateHtmlId` writes it. */
export function elementHtmlId(id: number): string {
    return `doenet-id-${id}`;
}

/**
 * Ref renders its children as a link: to a web address, or to the element
 * it names, which a click scrolls into view.
 */
export const Ref: BasicComponentWithPassthroughChildren<RefData> = ({
    node,
    children,
    htmlId,
}) => {
    const { url, targetId } = node.data.props;
    if (targetId != null) {
        const target = elementHtmlId(targetId);
        return (
            <a
                className="ref"
                id={htmlId}
                href={`#${target}`}
                onClick={(e) => {
                    const element = document.getElementById(target);
                    if (!element) return;
                    // Scroll the element into view without changing the
                    // page's address, which a host may own.
                    e.preventDefault();
                    element.scrollIntoView({ block: "start" });
                }}
            >
                {children}
            </a>
        );
    }
    return (
        <a className="ref" id={htmlId} href={url ?? undefined}>
            {children}
        </a>
    );
};
