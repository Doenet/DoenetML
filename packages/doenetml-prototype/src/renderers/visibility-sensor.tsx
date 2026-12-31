import React from "react";
import { useAppDispatch } from "../state/hooks";
import { coreActions } from "../state/redux-slices/core";

/**
 * The components whose renderers tell the core when they come on screen or
 * leave it (`recordVisibilityChange`), as `DoenetViewer`'s do: each type
 * whose current-core class has the action
 * (`doenetml-worker-javascript/src/components`, `P.js` and the rest) and
 * whose `DoenetViewer` renderer calls `useRecordVisibilityChanges`
 * (`doenetml-legacy/src/Viewer/renderers`), 65 types; `division` is how the cells
 * core sends a sectioning component other than `section`. The core passes
 * over a type it does not measure (CORE-REQUESTS row 136).
 */
export const RECORDS_VISIBILITY: ReadonlySet<string> = new Set([
    "DiscreteSimulationResultList",
    "_matchingItem",
    "activity",
    "aside",
    "blockQuote",
    "card",
    "cardSort",
    "cascade",
    "cascadeMessage",
    "chart",
    "codeEditor",
    "conclusion",
    "definition",
    "description",
    "div",
    "division",
    "document",
    "embed",
    "example",
    "exercise",
    "exercises",
    "externalContent",
    "feedback",
    "figure",
    "givenAnswer",
    "graph",
    "hint",
    "image",
    "introduction",
    "li",
    "matching",
    "note",
    "objectives",
    "ol",
    "orbitalDiagram",
    "orbitalDiagramInput",
    "p",
    "paginator",
    "paragraphs",
    "part",
    "pre",
    "premise",
    "pretzel",
    "problem",
    "problems",
    "proof",
    "question",
    "response",
    "sbsGroup",
    "section",
    "sideBySide",
    "solution",
    "spreadsheet",
    "stack",
    "standinForFutureLayoutTag",
    "statement",
    "subsection",
    "subsetOfRealsInput",
    "subsubsection",
    "summaryStatistics",
    "table",
    "tabular",
    "task",
    "theorem",
    "ul",
    "video",
]);

/**
 * How far beyond the viewport a block still counts as near it, as
 * `DoenetViewer`'s (`doenetml-editor/src/utils/visibility.ts`).
 */
const NEAR_VIEWPORT_MARGIN = "50% 0px";

type EntryListener = (entry: IntersectionObserverEntry) => void;

/** One observer per root margin, shared by every element observed with it,
 * as `DoenetViewer`'s. */
const sharedObservers = new Map<
    string,
    {
        observer: IntersectionObserver;
        listeners: Map<Element, Set<EntryListener>>;
    }
>();

/** Call `listener` with each intersection change of `element` against the
 * viewport grown by `rootMargin`; returns a function that stops it. */
function observeIntersection(
    element: Element,
    rootMargin: string,
    listener: EntryListener,
): () => void {
    let shared = sharedObservers.get(rootMargin);
    if (!shared) {
        const listeners = new Map<Element, Set<EntryListener>>();
        const observer = new IntersectionObserver(
            (entries) => {
                for (const entry of entries) {
                    for (const callback of listeners.get(entry.target) ?? []) {
                        callback(entry);
                    }
                }
            },
            { rootMargin },
        );
        shared = { observer, listeners };
        sharedObservers.set(rootMargin, shared);
    }
    const { observer, listeners } = shared;
    let forElement = listeners.get(element);
    if (!forElement) {
        forElement = new Set();
        listeners.set(element, forElement);
        observer.observe(element);
    }
    forElement.add(listener);
    return () => {
        forElement.delete(listener);
        if (forElement.size === 0) {
            listeners.delete(element);
            observer.unobserve(element);
        }
    };
}

/**
 * A renderer that tells the core whether its block is on screen
 * (`isVisible`, any part of it in the viewport) or near it (`isNear`), each
 * time either changes, as `DoenetViewer`'s `useRecordVisibilityChanges`:
 * the core measures how long it is on screen and sends that as the current
 * core's `isVisible` events. The block is the element the renderer gives
 * `visibilityRef`, else the one with its html id; when it goes away, or the
 * renderer unmounts, it is reported as neither.
 */
export function VisibilitySensor({
    component,
    id,
    node,
    htmlId,
    ...props
}: {
    component: React.FunctionComponent<any>;
    id: number;
    node: { name: string };
    htmlId?: string;
    [key: string]: any;
}) {
    const dispatch = useAppDispatch();
    const visibilityRef = React.useRef<HTMLElement | null>(null);
    const Component: React.FunctionComponent<any> = component;
    const observed = React.useRef<{
        element: Element;
        stop: () => void;
    } | null>(null);

    const report = React.useCallback(
        (args: { isVisible: boolean; isNear: boolean }) => {
            dispatch(
                coreActions.dispatchAction({
                    component: node.name,
                    componentIdx: id,
                    actionName: "recordVisibilityChange",
                    args,
                }),
            );
        },
        [dispatch, node.name, id],
    );

    // After each render, follow whichever element is the block now.
    React.useEffect(() => {
        const element =
            visibilityRef.current ??
            (htmlId ? document.getElementById(htmlId) : null);
        if (element === (observed.current?.element ?? null)) {
            return;
        }
        if (observed.current) {
            observed.current.stop();
            observed.current = null;
            if (!element) {
                report({ isVisible: false, isNear: false });
                return;
            }
        }
        // No viewport to be on (a DOM without layout, as in tests).
        if (!element || typeof IntersectionObserver === "undefined") {
            return;
        }
        // Each observer reports once on its own when observing starts; as
        // `DoenetViewer`'s, the first report waits for both.
        let isVisible: boolean | undefined;
        let isNear: boolean | undefined;
        const changed = () => {
            if (isVisible !== undefined && isNear !== undefined) {
                report({ isVisible, isNear });
            }
        };
        const stopVisible = observeIntersection(element, "0px", (entry) => {
            isVisible = entry.isIntersecting;
            changed();
        });
        const stopNear = observeIntersection(
            element,
            NEAR_VIEWPORT_MARGIN,
            (entry) => {
                isNear = entry.isIntersecting;
                changed();
            },
        );
        observed.current = {
            element,
            stop: () => {
                stopVisible();
                stopNear();
            },
        };
    });

    React.useEffect(
        () => () => {
            if (observed.current) {
                observed.current.stop();
                observed.current = null;
                report({ isVisible: false, isNear: false });
            }
        },
        // Once, on unmount: `report` keeps its identity while the
        // component does.
        // eslint-disable-next-line react-hooks/exhaustive-deps
        [],
    );

    return (
        <Component
            visibilityRef={visibilityRef}
            node={node}
            htmlId={htmlId}
            {...props}
        />
    );
}
