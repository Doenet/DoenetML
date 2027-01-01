import React from "react";
import { BasicComponentWithPassthroughChildren } from "../types";
import { SubmitAllButton } from "./_check-work";
import { Element } from "../element";
import { useAppSelector, useAppStore } from "../../state/hooks";
import { darkModeSelector } from "../../state/redux-slices/global";
import { flatDastSelector } from "../../state/redux-slices/dast";
import {
    NestedDocumentI18nProvider,
    directionOf,
    useContentLocale,
    useT,
    useUiLocale,
} from "../../i18n";
import { StateLoadNotice } from "../../viewer/state-load-notice";
import {
    DrawnDisabledContext,
    useHeldForSavedWork,
    WaitingForSavedWorkContext,
} from "../../viewer/waiting-for-saved-work";

type DocumentData = {
    props: {
        /** The id of its title element, drawn as its heading; none when
         * it has no title. */
        title?: number | null;
        /** Whether it is inside another document. */
        nested?: boolean;
        /** Its language, where that isn't the one around it. */
        renderedLang?: string | null;
    };
};

/** Whether the document is drawn inside another's component (the viewer
 * a `<codeEditor showResults>` draws). DoenetViewer's editor draws it with
 * `DocViewer` alone, without `DoenetViewer`'s outer frame: no
 * `div[data-theme]` around it, since the page's names the theme, and no
 * `div.before-keyboard` after it. */
export const EmbeddedDocumentContext = React.createContext(false);

/** A document: the outermost with the viewer's frame around it, one inside
 * another as a block of its own. */
export const Document: BasicComponentWithPassthroughChildren<DocumentData> = (
    props,
) =>
    props.node.data.props?.nested ? (
        <NestedDocument {...props} />
    ) : (
        <OutermostDocument {...props} />
    );

/** A document inside another (#5574): its content, marked as in its own
 * language, with that language's direction, where that isn't the one around
 * it. */
const NestedDocument: BasicComponentWithPassthroughChildren<DocumentData> = ({
    children,
    node,
    ancestors,
    htmlId,
}) => {
    const { title, renderedLang } = node.data.props;
    const block = (
        <div
            id={htmlId}
            lang={renderedLang ?? undefined}
            dir={renderedLang ? directionOf(renderedLang) : undefined}
        >
            {title != null ? (
                <h1 id={htmlId ? `${htmlId}_title` : undefined}>
                    <Element id={title} ancestors={ancestors} />
                </h1>
            ) : null}
            {children}
            <SubmitAllButton node={node as any} htmlId={htmlId} />
        </div>
    );
    return renderedLang ? (
        <NestedDocumentI18nProvider lang={renderedLang}>
            {block}
        </NestedDocumentI18nProvider>
    ) : (
        block
    );
};

/** The outermost document: its title as the top-level heading (`<h1>`, as
 * `DoenetViewer` draws a document's title), then its content. */
const OutermostDocument: BasicComponentWithPassthroughChildren<
    DocumentData
> = ({ children, node, ancestors, htmlId }) => {
    // The host's `onInit`, as `DoenetViewer` calls it: with the root
    // element, here the document, once it is mounted.
    const store = useAppStore();
    const ref = React.useRef<HTMLElement>(null);
    const onMount = React.useCallback(
        (element: HTMLElement | null) => {
            ref.current = element;
            if (element) store.instance?.host.onInit?.(element);
        },
        [store],
    );
    // The frame, as `DoenetViewer` draws it: a `div[data-theme]` naming
    // the theme (so the document's colors follow the `darkMode` setting),
    // holding `div.doenet-viewer` (whose styles the old renderers' CSS is
    // scoped to) and then `div.before-keyboard`. Inside the viewer, first
    // the `role="status"` region where `DoenetViewer` reports saved work it
    // could not load (`StateLoadNotice`), then the document.
    const theme = useAppSelector(darkModeSelector) ? "dark" : "light";
    const titleId = node.data.props?.title;
    // `DoenetViewer`'s banner over a document whose source has an error.
    const hasError = useAppSelector(
        (state) =>
            flatDastSelector(state).diagnostics?.some(
                (d) => d.type === "error",
            ) ?? false,
    );
    const t = useT();
    // The language the content is rendered in, and its direction, as
    // `DocViewer` writes them: a screen reader then pronounces it as the
    // core wrote it, and a right-to-left document lays out right to left.
    const content = useContentLocale();
    // The frame around it is the chrome's, in the reader's language, as
    // `DoenetViewer`'s outer wrapper.
    const chrome = useUiLocale();
    const embedded = React.useContext(EmbeddedDocumentContext);
    const disabled = useHeldForSavedWork(ref);
    const told = React.useContext(WaitingForSavedWorkContext).message !== null;
    const viewer = (
        <div
            className="doenet-viewer"
            lang={content.locale}
            dir={content.dir}
            // Its own `auto` would keep the message from staying in view as
            // the page is scrolled (`StateLoadNotice`).
            style={told ? { overflow: "visible" } : undefined}
        >
            <StateLoadNotice />
            {hasError ? (
                <div
                    style={{
                        backgroundColor: "var(--lightRed)",
                        color: "var(--canvasText)",
                        textAlign: "center",
                        borderWidth: 3,
                        borderStyle: "solid",
                        borderColor: "var(--mainRed)",
                    }}
                >
                    <b>
                        {t(
                            "document-contains-errors",
                            undefined,
                            "This document contains errors!",
                        )}
                    </b>
                </div>
            ) : null}
            <div className="doenet-document" id={htmlId} ref={onMount}>
                {titleId != null ? (
                    <h1 id={htmlId ? `${htmlId}_title` : undefined}>
                        <Element id={titleId} ancestors={ancestors} />
                    </h1>
                ) : null}
                <DrawnDisabledContext.Provider value={disabled}>
                    {children}
                    <SubmitAllButton node={node as any} htmlId={htmlId} />
                </DrawnDisabledContext.Provider>
            </div>
        </div>
    );
    if (embedded) return viewer;
    return (
        <div data-theme={theme} lang={chrome.locale} dir={chrome.dir}>
            {viewer}
            <div className="before-keyboard" />
        </div>
    );
};
