import { writtenComponentType } from "../listTypes";
import { deepClone, DiagnosticRecord } from "@doenet/utils";
import { ComponentInfoObjects } from "../componentInfoObjects";
import {
    isSerializedAttribute,
    isSerializedComponent,
    PrimitiveAttributeValue,
    SerializedComponent,
} from "./types";
import {
    isUnflattenedAttribute,
    isUnflattenedComponent,
} from "./intermediateTypes";
import {
    expandAllUnflattenedAttributes,
    expandUnflattenedToSerializedComponents,
    unwrapSource,
} from "./convertNormalizedDast";
import { convertToErrorComponent } from "./errors";
import { diagnosticCodeFrom } from "../diagnostics";

/**
 * If a component class has specified sugar instructions,
 * then apply those instructors to the children,
 * potentially creating new children and attributes.
 */
export function applySugar({
    serializedComponents,
    parentParametersFromSugar = {},
    parentAttributes = {},
    parentComponentType,
    componentInfoObjects,
    isAttributeComponent = false,
    nComponents,
    stateIdInfo,
    childrenFromSource,
    writtenAttributeNames,
}: {
    serializedComponents: (string | SerializedComponent)[];
    parentParametersFromSugar?: Record<string, any>;
    parentAttributes?: Record<string, any>;
    /**
     * The component type `parentAttributes` came from, so a sugar function
     * reading an inherited attribute can check it against what that component
     * actually accepts. `ComponentWithSelectableType` needs this: it reads
     * `parentAttributes.type`, which is the raw authored string -- sugar runs
     * before any state variable exists, so the validated value is not there to
     * read (#1870).
     */
    parentComponentType?: string;
    componentInfoObjects: ComponentInfoObjects;
    isAttributeComponent?: boolean;
    nComponents: number;
    stateIdInfo?: { prefix: string; num: number };
    /**
     * For the children written on a copy (`addChildrenFromComposite` in
     * `Copy.js`), the children its replacement has from its source, which
     * their own sugar has read, so that the sugar of the replacement's type
     * can see them beside the copy's (an `<answer copy>` with an `<award>`
     * of its own adds no input when its source has one, #2657 item 9). Only
     * for the components in `serializedComponents`, not what they hold.
     */
    childrenFromSource?: (string | SerializedComponent)[];
    /**
     * For the replacement of a copy with children written on it
     * (`addChildrenFromComposite` in `Copy.js`), the attributes written on
     * the copy, which its attributes from its source are not: those children
     * replace the source's content (D78 decision 2), and a source's `xs` or
     * `coords` with it, so only an attribute written on the copy overrides
     * them (VALUES-2.6, D67). Only for the components in `serializedComponents`,
     * not what they hold.
     */
    writtenAttributeNames?: string[];
}): {
    components: (string | SerializedComponent)[];
    diagnostics: DiagnosticRecord[];
    nComponents: number;
} {
    let diagnostics: DiagnosticRecord[] = [];

    const newComponents: (string | SerializedComponent)[] = [];

    for (let component of serializedComponents) {
        if (typeof component === "string" || component.sugarApplied) {
            newComponents.push(component);
            continue;
        }

        try {
            let componentType = component.componentType;
            let componentClass =
                componentInfoObjects.allComponentClasses[componentType];
            if (!componentClass) {
                throw Error(`Unrecognized component type ${componentType}.`);
            }

            let componentAttributes: Record<string, PrimitiveAttributeValue> =
                {};
            // add primitive attributes to componentAttributes
            for (let attrName in component.attributes) {
                let attribute = component.attributes[attrName];
                if (attribute.type === "primitive") {
                    componentAttributes[attrName] = attribute.primitive;
                }
            }

            let newParentParametersFromSugar = {};

            let newComponent = component;

            if (!component.skipSugar) {
                for (let sugarInstruction of componentClass.returnSugarInstructions()) {
                    let childTypes = component.children
                        .map((x) => (typeof x === "string" ? "s" : "n"))
                        .join("");

                    if (sugarInstruction.childrenRegex) {
                        let match = childTypes.match(
                            sugarInstruction.childrenRegex,
                        );

                        if (
                            !match ||
                            match[0].length !== component.children.length
                        ) {
                            // sugar pattern didn't match all children
                            // so don't apply sugar

                            continue;
                        }
                    }

                    let matchedChildren: (string | SerializedComponent)[] =
                        deepClone(component.children, undefined, undefined);

                    let nNonStrings = 0;
                    for (let child of matchedChildren) {
                        if (typeof child !== "string") {
                            child.preSugarInd = nNonStrings;
                            nNonStrings++;
                        }
                    }

                    let sugarResults = sugarInstruction.replacementFunction({
                        matchedChildren,
                        parentParametersFromSugar,
                        parentAttributes,
                        parentComponentType,
                        componentAttributes,
                        // every attribute written, primitive or not: a
                        // `<point>` whose `coords` is written uses none of
                        // its content (VALUES-2.6)
                        writtenAttributeNames:
                            writtenAttributeNames ??
                            Object.keys(component.attributes ?? {}),
                        // the tag the author wrote, for a message: `list`
                        // for a typed list made from a `<list>`
                        writtenComponentType: writtenComponentType(component),
                        componentInfoObjects,
                        isAttributeComponent,
                        nComponents,
                        stateIdInfo,
                        childrenFromSource,
                    });

                    if (sugarResults.diagnostics) {
                        for (const d of sugarResults.diagnostics) {
                            diagnostics.push({
                                ...d,
                                position: component.position,
                                sourceDoc: component.sourceDoc,
                            });
                        }
                    }

                    if (sugarResults.success) {
                        if (!Number.isInteger(sugarResults.nComponents)) {
                            console.error(
                                `Invalid sugar from ${componentClass.componentType}: did not return integer nComponents`,
                            );
                            throw Error(
                                `Invalid sugar from ${componentClass.componentType}: did not return integer nComponents`,
                            );
                        }
                        nComponents = sugarResults.nComponents;
                        let newChildren = sugarResults.newChildren;
                        let newAttributes = sugarResults.newAttributes;

                        let preSugarIndsFoundInChildren: number[] = [];
                        let preSugarIndsFoundInAttributes: number[] = [];

                        if (newChildren) {
                            preSugarIndsFoundInChildren =
                                findPreSugarIndsAndMarkFromSugar(newChildren);
                        }
                        if (newAttributes) {
                            for (let attrName in newAttributes) {
                                let comp = newAttributes[attrName].component;
                                if (comp) {
                                    preSugarIndsFoundInAttributes.push(
                                        ...findPreSugarIndsAndMarkFromSugar(
                                            comp.children,
                                        ),
                                    );
                                }
                            }
                        }

                        let preSugarIndsFound = [
                            ...preSugarIndsFoundInChildren,
                            ...preSugarIndsFoundInAttributes,
                        ];

                        if (
                            preSugarIndsFound.length !== nNonStrings ||
                            !preSugarIndsFound
                                .sort((a, b) => a - b)
                                .every((v, i) => v === i)
                        ) {
                            throw Error(
                                `Invalid sugar for ${componentType} as didn't return set of original components`,
                            );
                        }

                        if (sugarResults.parametersForChildrenSugar) {
                            Object.assign(
                                newParentParametersFromSugar,
                                sugarResults.parametersForChildrenSugar,
                            );
                        }

                        newComponent = { ...newComponent };

                        if (newChildren && component.position) {
                            // an entry the list's sugar wrote out of its text
                            // (`[3,4]` in `<pointList>[3,4] (1,2)</pointList>`)
                            // is where the list is, so a message about it is
                            // there, also inside a composite, which otherwise
                            // gives its own place to what has none (DIAGNOSTICS-2.4,
                            // #2778)
                            for (const child of newChildren) {
                                if (
                                    typeof child !== "string" &&
                                    child.doenetAttributes?.entryOfList &&
                                    !child.position
                                ) {
                                    child.position = component.position;
                                    child.sourceDoc = component.sourceDoc;
                                }
                            }
                        }

                        if (newChildren) {
                            // Currently, we accept either serialized or unflattened children from the sugar.
                            // TODO: determine which type is the one to use in sugar and standardize on that.
                            if (
                                newChildren.every(
                                    (child: unknown) =>
                                        isSerializedComponent(child) ||
                                        typeof child === "string",
                                )
                            ) {
                                newComponent.children = newChildren;
                            } else if (
                                newChildren.every(
                                    (child: unknown) =>
                                        isUnflattenedComponent(child) ||
                                        typeof child === "string",
                                )
                            ) {
                                const expandResult =
                                    expandUnflattenedToSerializedComponents({
                                        serializedComponents: newChildren,
                                        componentInfoObjects,
                                        nComponents,
                                        stateIdInfo,
                                    });
                                newComponent.children = expandResult.components;
                                diagnostics.push(...expandResult.diagnostics);
                                nComponents = expandResult.nComponents;
                            } else {
                                console.log(
                                    `Invalid newChildren returned from sugar by ${componentClass.componentType}`,
                                    newChildren,
                                );
                                throw Error(
                                    `Invalid newChildren returned from sugar by ${componentClass.componentType}`,
                                );
                            }
                        } else {
                            newComponent.children = [];
                        }

                        if (newAttributes) {
                            newComponent.attributes = {
                                ...newComponent.attributes,
                            };
                            // What the sugar made of the children (a
                            // point's `coords`), which children written on a
                            // copy of it replace (D78 decision 2, `Copy.js`).
                            // Not on an attribute component, which is not
                            // copied with children of its own.
                            if (!isAttributeComponent) {
                                newComponent.doenetAttributes = {
                                    ...newComponent.doenetAttributes,
                                    attributesFromSugar: [
                                        ...new Set([
                                            ...(newComponent.doenetAttributes
                                                ?.attributesFromSugar ?? []),
                                            ...Object.keys(newAttributes),
                                        ]),
                                    ],
                                };
                            }
                            // Currently, we accept either serialized or unflattened attributes from the sugar.
                            // TODO: determine which type is the one to use in sugar and standardize on that.
                            if (
                                Object.values(newAttributes).every((attr) =>
                                    isSerializedAttribute(attr),
                                )
                            ) {
                                Object.assign(
                                    newComponent.attributes,
                                    newAttributes,
                                );
                            } else if (
                                Object.values(newAttributes).every((attr) =>
                                    isUnflattenedAttribute(attr),
                                )
                            ) {
                                const expandResult =
                                    expandAllUnflattenedAttributes({
                                        unflattenedAttributes: newAttributes,
                                        componentClass,
                                        componentInfoObjects,
                                        nComponents,
                                        stateIdInfo,
                                    });
                                Object.assign(
                                    newComponent.attributes,
                                    expandResult.attributes,
                                );
                                diagnostics.push(...expandResult.diagnostics);
                                nComponents = expandResult.nComponents;
                            } else {
                                console.log(
                                    `Invalid newAttributes returned from sugar by ${componentClass.componentType}`,
                                    newAttributes,
                                );
                                throw Error(
                                    `Invalid newAttributes returned from sugar by ${componentClass.componentType}`,
                                );
                            }
                        }
                    }
                }
            }

            if (componentClass.removeBlankStringChildrenPostSugar) {
                newComponent.children = newComponent.children.filter(
                    (x) => typeof x !== "string" || /\S/.test(x),
                );
            }

            // Note: don't pass in isAttributeComponent
            // as that flag should be set just for the top level attribute component

            let res = applySugar({
                serializedComponents: newComponent.children,
                parentParametersFromSugar: newParentParametersFromSugar,
                parentAttributes: componentAttributes,
                parentComponentType: componentType,
                componentInfoObjects,
                nComponents,
                stateIdInfo,
            });
            newComponent.children = res.components;
            diagnostics.push(...res.diagnostics);
            nComponents = res.nComponents;

            for (const attrName in newComponent.attributes) {
                const attribute = newComponent.attributes[attrName];

                if (attribute.type === "component") {
                    const res = applySugar({
                        serializedComponents: [attribute.component],
                        parentAttributes: componentAttributes,
                        parentComponentType: componentType,
                        componentInfoObjects,
                        isAttributeComponent: true,
                        nComponents,
                        stateIdInfo,
                    });
                    attribute.component = res
                        .components[0] as SerializedComponent;
                    diagnostics.push(...res.diagnostics);
                    nComponents = res.nComponents;
                }
            }

            // What is written between a reference's index brackets. These are
            // not children of the reference, so nothing above reaches them, but
            // an element can be written there — `$myList[<indexOf …/>]` (#1909)
            // — and an `<indexOf>` that never gets its sugar never reads its
            // own `target`.
            //
            // `originalPath` only: `unresolvedPath` is overwritten from the
            // resolver's own output before anything instantiates it, so sugaring
            // it would spend component indices on components that never exist.
            //
            // `parentAttributes` is deliberately not passed down. An index
            // component is not a child of the reference, and
            // `ComponentWithSelectableType`'s sugar reads `parentAttributes.type`.
            if (newComponent.extending) {
                for (const pathPart of unwrapSource(newComponent.extending)
                    .originalPath) {
                    for (const indexPiece of pathPart.index) {
                        const res = applySugar({
                            serializedComponents: indexPiece.value,
                            componentInfoObjects,
                            nComponents,
                            stateIdInfo,
                        });
                        indexPiece.value = res.components;
                        diagnostics.push(...res.diagnostics);
                        nComponents = res.nComponents;
                    }
                }
            }

            newComponents.push(newComponent);
        } catch (e) {
            console.error(e);
            const convertResult = convertToErrorComponent(component, e);
            newComponents.push(convertResult.component);

            diagnostics.push({
                type: "error",
                message: convertResult.message,
                // Empty unless the caught error named its diagnostic by code.
                ...diagnosticCodeFrom(convertResult),
                position: component.position,
                sourceDoc: component.sourceDoc,
            });
        }
    }

    return { diagnostics, components: newComponents, nComponents };
}

/**
 * Aggregate all `preSugarInd`s from `components` and return the result.
 * Also mark all components as `createdFromSugar`
 *
 */
export function findPreSugarIndsAndMarkFromSugar(
    components: (SerializedComponent | string)[],
) {
    const preSugarIndsFound: number[] = [];
    for (const component of components) {
        if (typeof component !== "object") {
            continue;
        }
        if (component.preSugarInd !== undefined) {
            preSugarIndsFound.push(component.preSugarInd);
        } else {
            if (!component.doenetAttributes) {
                component.doenetAttributes = {};
            }
            component.doenetAttributes.createdFromSugar = true;
            if (component.children) {
                const inds = findPreSugarIndsAndMarkFromSugar(
                    component.children,
                );
                preSugarIndsFound.push(...inds);
            }
        }
    }

    return preSugarIndsFound;
}
