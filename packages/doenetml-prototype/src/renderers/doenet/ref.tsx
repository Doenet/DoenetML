import React from "react";
import { NoClickTargetContext } from "./_click-target";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppSelector } from "../../state/hooks";
import { elementsArraySelector } from "../../state/redux-slices/dast";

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

/** The HTML id of the element `id`, as `generateHtmlId` writes it: its
 * `htmlId` from the flat DAST (the author's name, #3352), else
 * `doenet-id-<id>`. */
export function useElementHtmlId(id: number | null | undefined) {
    const htmlId = useAppSelector((state) =>
        id == null
            ? undefined
            : (
                  elementsArraySelector(state)[id] as
                      { data?: { htmlId?: string } } | undefined
              )?.data?.htmlId,
    );
    return id == null ? null : (htmlId ?? `doenet-id-${id}`);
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
    const target = useElementHtmlId(targetId);
    if (target != null) {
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
                <NoClickTargetContext.Provider value={true}>
                    {children}
                </NoClickTargetContext.Provider>
            </a>
        );
    }
    return (
        <a className="ref" id={htmlId} href={url ?? undefined}>
            <NoClickTargetContext.Provider value={true}>
                {children}
            </NoClickTargetContext.Provider>
        </a>
    );
};
