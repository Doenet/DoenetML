import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppSelector } from "../../state/hooks";
import { elementsArraySelector } from "../../state/redux-slices/dast";
import { IdPrefixContext } from "../utils";
import "./_button.css";

type RefData = {
    props: {
        /** The web address it links to; null when it links to none. */
        url: string | null;
        /** The element it names (`to="$sec"`), resolved from where the
         * ref is written, so a ref in a repeat names its own iteration's
         * section (#2947); null when it names none. */
        targetId?: number | null;
        /** Drawn as a button rather than a link (#3350). */
        createButton?: boolean;
    };
};

/** The HTML id of the element `id`, as `generateHtmlId` writes it: its
 * `htmlId` from the flat DAST (the author's name, #3352), else
 * `doenet-id-<id>`, after the document's id prefix. */
export function useElementHtmlId(id: number | null | undefined) {
    const prefix = React.useContext(IdPrefixContext);
    const htmlId = useAppSelector((state) =>
        id == null
            ? undefined
            : (
                  elementsArraySelector(state)[id] as
                      { data?: { htmlId?: string } } | undefined
              )?.data?.htmlId,
    );
    return id == null ? null : prefix + (htmlId ?? `doenet-id-${id}`);
}

/** Scroll the element `target` names into view, without changing the
 * page's address, which a host may own; false when there is none. */
function scrollTo(target: string): boolean {
    const element = document.getElementById(target);
    if (!element) return false;
    element.scrollIntoView({ block: "start" });
    return true;
}

/**
 * Ref renders its children as a link: to a web address, or to the element
 * it names, which a click scrolls into view. With `createButton` it is a
 * button that goes there, as `DoenetViewer`'s: a web address opens in a
 * new tab.
 */
export const Ref: BasicComponentWithPassthroughChildren<RefData> = ({
    node,
    children,
    htmlId,
}) => {
    const { url, targetId, createButton } = node.data.props;
    const target = useElementHtmlId(targetId);
    if (createButton) {
        return (
            <span id={htmlId}>
                <button
                    type="button"
                    className="button ref-button"
                    id={`${htmlId}_button`}
                    onClick={() => {
                        if (target != null) {
                            scrollTo(target);
                        } else if (url) {
                            window.open(url, "_blank");
                        }
                    }}
                >
                    {children}
                </button>
            </span>
        );
    }
    if (target != null) {
        return (
            <a
                className="ref"
                id={htmlId}
                href={`#${target}`}
                onClick={(e) => {
                    if (scrollTo(target)) e.preventDefault();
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
