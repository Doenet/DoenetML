import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { useAppSelector } from "../../state/hooks";
import { elementsArraySelector } from "../../state/redux-slices/dast";
import { activityUrl, useHostUrls } from "../../viewer/host-urls";
import { defaultHtmlId, IdPrefixContext } from "../utils";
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
        /** A button that can't be pressed; a link stays one. */
        disabled?: boolean;
        /** What it shows when it has no content. */
        linkText?: string;
        /** The activity a `doenet:` address names, and what follows it
         * (`doenet:abc?x` is `abc` and `?x`); empty or absent for none.
         * The cells core's view sends them (#3996). */
        activityId?: string;
        activityUrlPostfix?: string;
    };
};

/** A link's look, as `DoenetViewer`'s ref draws it: no class, its color
 * and the rounded corners of its focus ring inline. */
const LINK_STYLE: React.CSSProperties = {
    color: "var(--linkText)",
    borderRadius: "5px",
};

/** Whether what is drawn is in a ref's link or button. */
const InRefContext = React.createContext(false);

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
    return id == null ? null : prefix + (htmlId ?? defaultHtmlId(id));
}

/** Scroll the element `target` names into view; false when there is
 * none. A host that scrolls for the document (`requestScrollTo`, as the
 * editor's viewer pane, or a page around an iframe) is asked to, with the
 * element's offset, as `DoenetViewer`'s ref does. */
function scrollTo(
    target: string,
    requestScrollTo?: (offset: number) => void,
): boolean {
    const element = document.getElementById(target);
    if (!element) return false;
    if (requestScrollTo) {
        requestScrollTo(element.offsetTop);
    } else {
        element.scrollIntoView({ block: "start" });
    }
    return true;
}

/**
 * Ref renders its children as a link: to a web address, or to the element
 * it names, which a click scrolls into view. With `createButton` it is a
 * button that goes there. An address outside the page opens in a new tab,
 * as `DoenetViewer`'s. In another ref it is only its text, in a span: HTML allows no
 * link or button in one, and a click goes where the outer ref does.
 */
export const Ref: BasicComponentWithPassthroughChildren<RefData> = ({
    node,
    children,
    htmlId,
}) => {
    const inRef = React.useContext(InRefContext);
    const {
        url: webUrl,
        targetId,
        createButton,
        disabled,
        activityId,
        activityUrlPostfix,
        linkText,
    } = node.data.props;
    const target = useElementHtmlId(targetId);
    const { doenetViewerUrl, requestScrollTo } = useHostUrls();
    // Another activity's link goes to the host's viewer, in a new tab, as
    // in `DoenetViewer`.
    const url = activityId
        ? activityUrl(doenetViewerUrl, activityId, activityUrlPostfix)
        : webUrl;
    // With no content it shows its link text, as DoenetViewer's does, and
    // with none of that, the address it goes to: `<ref to="https://…"/>`
    // shows the address.
    if (React.Children.count(children) === 0) {
        children =
            (typeof linkText === "string" && linkText) ||
            (typeof webUrl === "string" ? webUrl : "");
    }
    if (inRef) {
        return <span id={htmlId}>{children}</span>;
    }
    children = (
        <InRefContext.Provider value={true}>{children}</InRefContext.Provider>
    );
    if (createButton) {
        return (
            <span id={htmlId}>
                <button
                    type="button"
                    className="button ref-button"
                    id={`${htmlId}_button`}
                    disabled={disabled}
                    onClick={() => {
                        if (target != null) {
                            scrollTo(target, requestScrollTo);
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
                style={LINK_STYLE}
                id={htmlId}
                href={`#${target}`}
                onClick={(e) => {
                    // As DoenetViewer's: the link goes to its target, setting
                    // the page's hash, unless a host scrolls for the document.
                    if (requestScrollTo && scrollTo(target, requestScrollTo)) {
                        e.preventDefault();
                    }
                }}
            >
                {children}
            </a>
        );
    }
    // What leads nowhere, its target not shown now, is its text: a link to
    // `#` would take the reader to the page's top (ref.link, #5973).
    if (!url) {
        return <span id={htmlId}>{children}</span>;
    }
    return (
        <a
            style={LINK_STYLE}
            id={htmlId}
            href={url}
            // In a new tab, as DoenetViewer's: in this one it would take
            // the reader away from their work.
            target={!url.startsWith("#") ? "_blank" : undefined}
        >
            {children}
        </a>
    );
};
