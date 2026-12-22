import React from "react";
import { useAppSelector } from "../state/hooks";
import { elementsArraySelector } from "../state/redux-slices/dast";
import { DastErrorComponent } from "./error";
import { ComponentConstraint, getComponent } from "./get-component";
import { VisibilitySensor } from "./visibility-sensor";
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
import { renderModeSelector } from "../state/redux-slices/global";
import {
    PRETEXT_GRAPH_MODE_COMPONENTS,
    PRETEXT_TEXT_MODE_COMPONENTS,
} from "./renderers";

const NO_ELEMENTS = Symbol("NO_ELEMENTS");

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
        const value = useAppSelector((state) => {
            const elementsArray = elementsArraySelector(state);
            if (elementsArray.length === 0) {
                return NO_ELEMENTS;
            }
            return elementsArray[id];
        });
        const renderMode = useAppSelector(renderModeSelector);
        const idPrefix = React.useContext(IdPrefixContext);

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
            return (
                // @ts-ignore
                <DastErrorComponent errorNode={value}>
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
        }

        if (ancestors == null) {
            ancestors = "";
        }

        const Component =
            renderMode === "doenet"
                ? getComponent(value, constraint)
                : getComponent(value, constraint, {
                      textMode: PRETEXT_TEXT_MODE_COMPONENTS,
                      graphMode: PRETEXT_GRAPH_MODE_COMPONENTS,
                  });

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

        if (Component.monitorVisibility) {
            return (
                <VisibilitySensor
                    component={Component.component}
                    id={id}
                    node={value}
                    children={children}
                    annotation={annotation}
                    ancestors={ancestors}
                    htmlId={htmlId}
                />
            );
        }

        // If we make it here, the component will handle the rendering of its own children.
        return (
            <Component.component
                node={value}
                children={children}
                annotation={annotation}
                ancestors={ancestors}
                htmlId={htmlId}
            />
        );
    },
);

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
