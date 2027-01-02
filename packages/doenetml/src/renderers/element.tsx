import type { DastError } from "@doenet/parser";
import { SourceNodesContext, recordSourceNode } from "../source-navigation";
import React from "react";
import { useAppStore } from "../state/hooks";
import { elementSubscriptions } from "../state/element-subscriptions";
import {
    elementsArraySelector,
    flatDastSelector,
} from "../state/redux-slices/dast";
import { createPortal } from "react-dom";
import { DastErrorComponent } from "./error";
import { GraphErrorsContext } from "./doenet/_graph-errors";
import { ComponentConstraint, getComponent } from "./get-component";
import { RECORDS_VISIBILITY, VisibilitySensor } from "./visibility-sensor";
import { RendererErrorBoundary } from "./renderer-error-boundary";
import { RefusalNote } from "./refusal-note";
import {
    DrawnDisabledContext,
    drawnDisabled,
} from "../viewer/waiting-for-saved-work";
import type {
    ElementRefAnnotation,
    FlatDastElementContent,
} from "@doenet/doenetml-worker";
import {
    AncestorChain,
    IdPrefixContext,
    extendAncestorChain,
    generateHtmlId,
} from "./utils";

const NO_ELEMENTS = Symbol("NO_ELEMENTS");

/** What draws its own children in a graph: a graph, and the controls. */
const DRAWS_CHILDREN_IN_GRAPH = new Set([
    "graph",
    "booleanInput",
    "callAction",
    "choiceInput",
    "mathInput",
    "numberInput",
    "paginatorControls",
    "slider",
    "textInput",
    "triggerSet",
    "updateValue",
]);

/**
 * Render a DoenetML element by id. This assumes that the element exists in the Redux store.
 */
export const Element = React.memo(
    ({
        id,
        constraint,
        annotation,
        ancestors,
    }: {
        id: number;
        constraint?: ComponentConstraint;
        annotation?: ElementRefAnnotation;
        ancestors?: AncestorChain;
    }) => {
        // Woken only when this element, or what it reads below, changed
        // (`elementSubscriptions`), not on every update of the store.
        const store = useAppStore();
        const subscriptions = elementSubscriptions(store);
        const subscribe = React.useCallback(
            (wake: () => void) => subscriptions.subscribe(id, wake),
            [subscriptions, id],
        );
        const version = React.useCallback(
            () => subscriptions.version(id),
            [subscriptions, id],
        );
        React.useSyncExternalStore(subscribe, version, version);
        const state = store.getState();
        const elementsArray = elementsArraySelector(state);
        const stored =
            elementsArray.length === 0 ? NO_ELEMENTS : elementsArray[id];
        // Until the saved work is in, drawn as what can't be worked.
        const disabled = React.useContext(DrawnDisabledContext);
        const value = React.useMemo(
            () =>
                disabled && typeof stored === "object"
                    ? drawnDisabled(stored)
                    : stored,
            [disabled, stored],
        );
        // Where an error box's error was found, for its "Found on line N."
        // line: the view sends the box its message only, and the
        // document's diagnostics, which carry positions, name no element.
        // Taken only when exactly one error has the box's message, so the
        // line is never another error's.
        const errorPosition = (() => {
            const element = value as any;
            if (element?.type !== "error" || element.position) {
                return undefined;
            }
            // The view sends the position of the diagnostic the box shows.
            if (element.data?.position) {
                return element.data.position;
            }
            // Else, by its message, when only one error diagnostic has it.
            const found = (flatDastSelector(state).diagnostics ?? []).filter(
                (d: any) => d.type === "error" && d.message === element.message,
            );
            return found.length === 1 ? (found[0] as any).position : undefined;
        })();
        const idPrefix = React.useContext(IdPrefixContext);
        const sourceNodes = React.useContext(SourceNodesContext);
        const graphErrors = React.useContext(GraphErrorsContext);
        // An error in a graph is drawn after it, in a box the graph makes
        // while it has one.
        const isError = (value as any)?.type === "error";
        const registerGraphError = graphErrors?.register;
        React.useEffect(() => {
            if (isError && registerGraphError) return registerGraphError();
        }, [isError, registerGraphError]);

        if (value === NO_ELEMENTS) {
            // If there are no elements at all, we silently do nothing (we're probably waiting for
            // the worker to start)
            return null;
        }

        if (value == null) {
            console.warn(`No element with id ${id}`);
            return null;
        }

        // XXX: Is this behavior still correct? Do we need to fix the types?
        // @ts-ignore
        if (value.type === "error") {
            // A box the cells core made for a parser error keeps its
            // children, which it shows after its message (its ADR 0096).
            // @ts-ignore
            const kept: FlatDastElementContent[] | undefined = value.children;
            const box = (
                // @ts-ignore
                <DastErrorComponent
                    htmlId={(() => {
                        const unprefixed = generateHtmlId(
                            value as any,
                            annotation,
                            ancestors,
                        );
                        return unprefixed == null
                            ? undefined
                            : idPrefix + unprefixed;
                    })()}
                    // The flat DAST types a diagnostic's code as any string.
                    errorNode={
                        (errorPosition
                            ? { ...value, position: errorPosition }
                            : value) as DastError
                    }
                >
                    {kept && kept.length > 0
                        ? flatDastChildrenToReactChildren(
                              kept,
                              constraint,
                              extendAncestorChain(
                                  ancestors ?? "",
                                  id,
                                  annotation,
                              ),
                          )
                        : null}
                </DastErrorComponent>
            );
            // One written in a graph is drawn after the graph.
            return graphErrors?.box ? createPortal(box, graphErrors.box) : box;
        }

        if (ancestors == null) {
            ancestors = "";
        }

        const Component = getComponent(value, constraint);

        // We should render the children and pass them into the component
        const children = Component.passthroughChildren
            ? flatDastChildrenToReactChildren(
                  value.children,
                  constraint,
                  extendAncestorChain(ancestors ?? "", id, annotation),
              )
            : undefined;

        const unprefixedId = generateHtmlId(value, annotation, ancestors);
        const htmlId =
            unprefixedId == null ? undefined : idPrefix + unprefixedId;
        // For the editor's click-to-navigate (`source-navigation.ts`).
        recordSourceNode(sourceNodes, htmlId, value);

        // What JSXGraph draws (a shape, a value at its anchor) draws no
        // children: an error among them is drawn after the graph, as one
        // written in the graph itself is.
        const errorsWithin =
            constraint === "graph" &&
            !DRAWS_CHILDREN_IN_GRAPH.has(value.name) ? (
                <ErrorsWithin
                    content={value.children}
                    ancestors={extendAncestorChain(ancestors, id, annotation)}
                />
            ) : null;

        if (Component.monitorVisibility || RECORDS_VISIBILITY.has(value.name)) {
            return (
                <>
                    <RendererErrorBoundary node={value}>
                        <VisibilitySensor
                            component={Component.component}
                            id={id}
                            node={value}
                            children={children}
                            annotation={annotation}
                            ancestors={ancestors}
                            htmlId={htmlId}
                        />
                    </RendererErrorBoundary>
                    {errorsWithin}
                    <RefusalNote id={id} />
                </>
            );
        }

        // If we make it here, the component will handle the rendering of its own children.
        // A renderer that throws is shown as an error box in its place;
        // the rest of the page is still drawn.
        // What the document refused of the reader's action here is told
        // after it, for a moment (`RefusalNote`).
        return (
            <>
                <RendererErrorBoundary node={value}>
                    <Component.component
                        node={value}
                        children={children}
                        annotation={annotation}
                        ancestors={ancestors}
                        htmlId={htmlId}
                    />
                </RendererErrorBoundary>
                {errorsWithin}
                <RefusalNote id={id} />
            </>
        );
    },
);

/**
 * The errors in `content`, what a graph or a shape in it holds, at any
 * depth, of which nothing else is drawn here.
 */
export function ErrorsWithin({
    content,
    ancestors = "",
}: {
    content: FlatDastElementContent[];
    ancestors?: AncestorChain;
}): React.ReactNode {
    return content.map((child) =>
        typeof child === "string" ? null : (
            <ErrorWithin
                key={child.id}
                id={child.id}
                annotation={child.annotation}
                ancestors={ancestors}
            />
        ),
    );
}

/** The element `id` if it is an error, else the errors in it; woken when
 * it changes. */
function ErrorWithin({
    id,
    annotation,
    ancestors,
}: {
    id: number;
    annotation: ElementRefAnnotation;
    ancestors: AncestorChain;
}) {
    const store = useAppStore();
    const subscriptions = elementSubscriptions(store);
    const version = () => subscriptions.version(id);
    React.useSyncExternalStore(
        React.useCallback(
            (wake: () => void) => subscriptions.subscribe(id, wake),
            [subscriptions, id],
        ),
        version,
        version,
    );
    const element = elementsArraySelector(store.getState())[id];
    // @ts-ignore
    if (element?.type === "error") {
        return (
            <Element
                id={id}
                constraint="graph"
                annotation={annotation}
                ancestors={ancestors}
            />
        );
    }
    if (!element?.children) return null;
    return (
        <ErrorsWithin
            content={element.children}
            ancestors={extendAncestorChain(ancestors, id, annotation)}
        />
    );
}

/**
 * Return `React.ReactNode`'s created from a `FlatDastElement`'s children.
 */
export function flatDastChildrenToReactChildren(
    children: FlatDastElementContent[],
    constraint?: ComponentConstraint | undefined,
    ancestors?: AncestorChain | undefined,
): React.ReactNode {
    return children.map((child) => {
        if (typeof child === "string") {
            return child;
        } else {
            ancestors = ancestors ?? "";
            return (
                <Element
                    key={ancestors + child.id}
                    id={child.id}
                    constraint={constraint}
                    annotation={child.annotation}
                    ancestors={ancestors}
                />
            );
        }
    });
}
