import {
    FlatFragment,
    IndexResolution,
    NormalizedNode,
} from "@doenet/doenetml-worker";
import { ComponentInfoObjects } from "../componentInfoObjects";
import {
    UnflattenedAttribute,
    UnflattenedComponent,
    UnflattenedIndex,
    UnflattenedPathPart,
    UnflattenedRefResolution,
} from "./intermediateTypes";
import {
    addSource,
    isCopySource,
    primitiveAttributeErrorOfCopy,
    unwrapSource,
    variantControlMadeFrom,
} from "./convertNormalizedDast";
import type { DiagnosticRecord } from "@doenet/utils";
import { codedDiagnostic } from "../diagnostics";
import { nameDifferingOnlyInCase, suggestionArgs } from "./nameCase";
import { readComponentSizesAtLoad } from "./componentSizesAtLoad";
import { attributesIgnoredInModeDiagnostics } from "./attributesIgnoredInModeAtLoad";
import { getSelfReferentialFallbackPropName } from "../copy";
import {
    findChildGroup,
    findChildGroupForListEntries,
    findChildGroupNamingListType,
} from "../../core/ChildMatcher";

/**
 * The settings of the `_copy` an unlinked copy is made into: `_link` false,
 * and, for `copyWithState`, `_copyWithState`, so the copy carries its
 * source's reader state and random choices (D33). A `copy` carries neither:
 * it is the source's DoenetML pasted (CPY-1).
 */
function unlinkedCopyAttributes(
    extending: Parameters<typeof isCopySource>[0],
): Record<string, UnflattenedAttribute> {
    const attributes: Record<string, UnflattenedAttribute> = {
        _link: { name: "_link", children: ["false"] },
    };
    if ("CopyWithStateAttribute" in extending) {
        attributes._copyWithState = {
            name: "_copyWithState",
            children: ["true"],
        };
    }
    return attributes;
}

/**
 * Report each attribute written on a tag with `copy`, `copyWithState` or
 * `extend` that the tag does not have, and drop it. It is the error
 * `doenet-e0004`, as on a tag written without one (D76, DIAG-1): it can do
 * nothing as written. It is marked at the attribute, and the rest of the tag
 * is made as written (DIAG-5): the component is still shown, as what it
 * copies. It is decided here, from the tag the author wrote, so that it is
 * the same for every kind of component: one made from its replacement
 * (`convertUnresolvedAttributesForComponentType`, which would otherwise drop
 * it silently), a list, which keeps the attributes on the list itself, and a
 * tag whose `extend` or `copy` names nothing, which is missing (`missingTag`
 * in `convertNormalizedDast.ts`). An attribute is the tag's when its class
 * declares it, or the `_copy`'s, as `asList`. A class that accepts any
 * attribute (`<module>`, whose `<moduleAttributes>` say which it has,
 * `ModuleAttributes.js`) and a namespaced attribute (`xmlns:…`) are left
 * alone. Until #2675 this was the warning `doenet-w0187`, now retired.
 */
export function reportAttributesTheTagDoesNotHave({
    component,
    attributes,
    componentInfoObjects,
    diagnostics,
}: {
    component: Pick<
        UnflattenedComponent,
        "componentType" | "position" | "sourceDoc" | "authoredComponentType"
    >;
    attributes: Record<string, UnflattenedAttribute>;
    componentInfoObjects: ComponentInfoObjects;
    diagnostics: DiagnosticRecord[];
}) {
    const componentType = component.componentType;
    const componentClass =
        componentInfoObjects.allComponentClasses[componentType];
    if (!componentClass || componentClass.acceptAnyAttribute) {
        return;
    }
    // Matched exactly (D51), as everywhere.
    const known = new Set([
        ...Object.keys(componentClass.createAttributesObject()),
        ...Object.keys(
            componentInfoObjects.allComponentClasses._copy.createAttributesObject(),
        ),
    ]);
    for (const attrName of Object.keys(attributes)) {
        if (known.has(attrName) || attrName.includes(":")) {
            continue;
        }
        const attribute = attributes[attrName];
        diagnostics.push(
            codedDiagnostic({
                type: "error",
                code: "doenet-e0004",
                args: {
                    attribute: attrName,
                    // as the author wrote it (a `<row>` in a `<matrix>`)
                    componentType:
                        component.authoredComponentType ?? componentType,
                    ...suggestionArgs(nameDifferingOnlyInCase(attrName, known)),
                },
                position: attribute.position ?? component.position,
                sourceDoc: attribute.sourceDoc ?? component.sourceDoc,
            }),
        );
        delete attributes[attrName];
    }
}

/**
 * The checks a tag's attributes have at load, on a tag written with `copy`,
 * `copyWithState` or `extend` (#2738 item 6): a size it can't read as
 * written (`doenet-w0218`–`w0220`, `componentSizesAtLoad.ts`), left out so
 * the size is that of what it is made from, and an attribute its mode
 * doesn't read (`doenet-w0217`, `attributesIgnoredInModeAtLoad.ts`), reading
 * the mode as the copy will have it: written on it, else written on what it
 * is made from, when that is a tag of the same kind written in the
 * DoenetML. `attributes` is changed in place.
 */
function checkAttributesOfCopyAtLoad({
    component,
    attributes,
    refResolution,
    componentInfoObjects,
    allNodes,
    diagnostics,
}: {
    component: UnflattenedComponent;
    attributes: Record<string, UnflattenedAttribute>;
    refResolution: UnflattenedRefResolution;
    componentInfoObjects: ComponentInfoObjects;
    allNodes: NormalizedNode[];
    diagnostics: DiagnosticRecord[];
}) {
    const componentClass =
        componentInfoObjects.allComponentClasses[component.componentType];
    if (!componentClass || componentClass.acceptAnyAttribute) {
        return;
    }
    const classAttributes = componentClass.createAttributesObject();

    const sizesRead = readComponentSizesAtLoad({
        unflattenedAttributes: attributes,
        classAttributes,
        onCopy: true,
    });
    diagnostics.push(...sizesRead.diagnostics);
    for (const name of Object.keys(attributes)) {
        if (!Object.hasOwn(sizesRead.attributes, name)) {
            delete attributes[name];
        }
    }
    Object.assign(attributes, sizesRead.attributes);

    const sourceNode: any =
        (refResolution.unresolvedPath ?? []).length === 0
            ? allNodes[refResolution.nodeIdx]
            : undefined;
    const source =
        sourceNode?.type === "element" &&
        sourceNode.name === component.componentType
            ? {
                  attributes: Object.fromEntries(
                      (sourceNode.attributes ?? []).map((attribute: any) => [
                          attribute.name,
                          { children: attribute.children },
                      ]),
                  ),
                  madeFromAnother: Boolean(sourceNode.extending),
              }
            : null;
    diagnostics.push(
        ...attributesIgnoredInModeDiagnostics({
            unflattenedAttributes: attributes,
            classAttributes,
            componentType:
                component.authoredComponentType ?? component.componentType,
            source,
        }),
    );
}

export function convertRefsToCopies({
    serializedComponents,
    nComponents,
    componentInfoObjects,
    allNodes,
    addNodesToResolver,
    diagnostics = [],
}: {
    serializedComponents: (UnflattenedComponent | string)[];
    nComponents: number;
    componentInfoObjects: ComponentInfoObjects;
    allNodes: NormalizedNode[];
    addNodesToResolver?: (
        flat_fragment: FlatFragment,
        index_resolution: IndexResolution,
    ) => void;
    /** Where the warnings for attributes the tag does not have go. */
    diagnostics?: DiagnosticRecord[];
}) {
    const newComponents: (UnflattenedComponent | string)[] = [];

    for (const component of serializedComponents) {
        if (typeof component === "string") {
            newComponents.push(component);
            continue;
        }

        let newComponent = { ...component };

        // first recurse to children and attributes
        // (so we don't recurse to any attributes added, below)
        let res = convertRefsToCopies({
            serializedComponents: newComponent.children,
            nComponents,
            componentInfoObjects,
            allNodes,
            addNodesToResolver,
            diagnostics,
        });
        newComponent.children = res.components;
        nComponents = res.nComponents;

        const newAttributes: Record<string, UnflattenedAttribute> = {};
        for (const attrName in newComponent.attributes) {
            const attribute = { ...newComponent.attributes[attrName] };
            res = convertRefsToCopies({
                serializedComponents: attribute.children,
                nComponents,
                componentInfoObjects,
                allNodes,
                addNodesToResolver,
                diagnostics,
            });
            attribute.children = res.components;
            nComponents = res.nComponents;
            newAttributes[attrName] = attribute;
        }

        newComponent.attributes = newAttributes;

        if (
            !newComponent.extending ||
            // left as written, to be an error (`doenet-e0088`)
            variantControlMadeFrom(newComponent)
        ) {
            newComponents.push(newComponent);
            continue;
        }

        const extending = newComponent.extending;

        // A tag written with `extend`, `copy` or `copyWithState` is matched
        // exactly, as the tag written alone is (D51): one that is not a
        // component type as written is the same error (`doenet-e0002`), so
        // that `<Award copy="$aw"/>` in an `<answer>` is not read as an award
        // by its sugar, nor `<MATH extend="$m"/>` as a math. What it is made
        // from is dropped, so that it is exactly the tag written alone. (A
        // bare reference, `$a`, is a `Ref` source with its referent's tag,
        // which is left to copy the referent, an error or not.)
        if (
            ("ExtendAttribute" in extending || isCopySource(extending)) &&
            !Object.hasOwn(
                componentInfoObjects.allComponentClasses,
                newComponent.componentType,
            )
        ) {
            delete newComponent.extending;
            newComponents.push(newComponent);
            continue;
        }

        const refResolution = unwrapSource(extending);

        if (
            newComponent.componentType === "evaluate" &&
            newComponent.children.length === 1 &&
            (newComponent.children[0] as UnflattenedComponent).componentType ===
                "ol"
        ) {
            const evalResult = convertEvaluate({
                evaluateComponent: newComponent,
                refResolution,
                nComponents,
                componentInfoObjects,
                allNodes,
                addNodesToResolver,
                diagnostics,
            });

            nComponents = evalResult.nComponents;
            newComponents.push(evalResult.newComponent);
            continue;
        }

        const outerAttributes = { ...newComponent.attributes };
        newComponent.attributes = {};

        let wrappingComponent: UnflattenedComponent | null = null;

        // If the reference is an ExtendAttribute, CopyAttribute or
        // CopyWithStateAttribute, then we know the resulting componentType
        // and we make the name and componentIdx the component be assigned to the eventual replacement

        if ("ExtendAttribute" in extending || isCopySource(extending)) {
            reportAttributesTheTagDoesNotHave({
                component: newComponent,
                attributes: outerAttributes,
                componentInfoObjects,
                diagnostics,
            });
            checkAttributesOfCopyAtLoad({
                component: newComponent,
                attributes: outerAttributes,
                refResolution,
                componentInfoObjects,
                allNodes,
                diagnostics,
            });
            if (
                primitiveAttributeErrorOfCopy({
                    componentType: newComponent.componentType,
                    attributes: outerAttributes,
                    componentInfoObjects,
                })
            ) {
                // An attribute the tag reads as a primitive (text, a
                // number, a boolean) that it cannot read, as one written
                // with a reference (`<sort extend="$s" sortByProp="$t"/>`,
                // `doenet-e0090`, at the attribute) or with no value
                // (`doenet-e0072`), is the error it is on the tag written
                // alone: left as written, without what it is made from, it
                // becomes an `_error` there. Made into a copy,
                // the error was thrown when the copy made its replacement,
                // and stopped the whole document (DIAG-5).
                newComponent.attributes = outerAttributes;
                delete newComponent.extending;
                newComponents.push(newComponent);
                continue;
            }
            if (
                // a `<list>`, whose entry type is decided later
                // (`listTypesAtLoad.ts`), is kept as one too
                newComponent.componentType === "list" ||
                (newComponent.componentType.endsWith("List") &&
                    !["asList", "convertSetToList"].includes(
                        newComponent.componentType,
                    ))
            ) {
                wrappingComponent = newComponent;
                wrappingComponent.attributes = outerAttributes;
                newComponent = {
                    type: "unflattened",
                    componentType: "_copy",
                    componentIdx: nComponents++,
                    attributes: {},
                    doenetAttributes: {
                        forList: wrappingComponent.componentIdx,
                    },
                    state: {},
                    children: [],
                    extending: wrappingComponent.extending,
                    // where the list is written, so that a diagnostic of
                    // what it is made from (`typeChangeAtLoad.ts`) is marked
                    // there
                    position: wrappingComponent.position,
                    sourceDoc: wrappingComponent.sourceDoc,
                };

                if (!wrappingComponent.doenetAttributes) {
                    wrappingComponent.doenetAttributes = {};
                }

                if (addNodesToResolver) {
                    const flatFragment: FlatFragment = {
                        type: "flatFragment",
                        children: [newComponent.componentIdx],
                        nodes: [
                            {
                                type: "element",
                                name: newComponent.componentType,
                                parent: wrappingComponent.componentIdx,
                                children: [],
                                attributes: [],
                                idx: newComponent.componentIdx,
                                sourceDoc: wrappingComponent.sourceDoc,
                            },
                        ],
                        parentIdx: wrappingComponent.componentIdx,
                        parentSourceSequence: null,
                        idxMap: { [newComponent.componentIdx]: 0 },
                    };

                    addNodesToResolver(flatFragment, "None");
                }

                if (isCopySource(extending)) {
                    Object.assign(
                        newComponent.attributes,
                        unlinkedCopyAttributes(extending),
                    );

                    wrappingComponent.doenetAttributes.copyListViaComposite =
                        newComponent.componentIdx;
                } else {
                    wrappingComponent.doenetAttributes.extendListViaComposite =
                        newComponent.componentIdx;

                    // The list it extends, when the reference names it with
                    // nothing left to resolve, whose attributes it takes as
                    // an extend takes its source's
                    // (`AttributeComponentDependency`, `utils/contextAttribute.js`).
                    if (
                        refResolution.unresolvedPath === null ||
                        refResolution.unresolvedPath.length === 0
                    ) {
                        wrappingComponent.doenetAttributes.extendsList =
                            refResolution.nodeIdx;
                    }
                }

                // The "removeEmptyArrayEntries" attribute needs to be on the copy component, not the list component
                if (wrappingComponent.attributes.removeEmptyArrayEntries) {
                    newComponent.attributes.removeEmptyArrayEntries =
                        wrappingComponent.attributes.removeEmptyArrayEntries;
                    delete wrappingComponent.attributes.removeEmptyArrayEntries;
                }

                delete wrappingComponent.extending;
            } else {
                outerAttributes._createComponentOfType = {
                    name: "_createComponentOfType",
                    children: [newComponent.componentType],
                };
                outerAttributes._createComponentIdx = {
                    name: "_createComponentIdx",
                    children: [newComponent.componentIdx.toString()],
                };
                const originalIdx = newComponent.componentIdx;
                newComponent.componentIdx = nComponents++;

                if (addNodesToResolver) {
                    const flatFragment: FlatFragment = {
                        type: "flatFragment",
                        children: [newComponent.componentIdx],
                        nodes: [
                            {
                                type: "element",
                                name: newComponent.componentType,
                                parent: originalIdx,
                                children: [],
                                attributes: [],
                                idx: newComponent.componentIdx,
                                sourceDoc: newComponent.sourceDoc,
                            },
                        ],
                        parentIdx: originalIdx,
                        parentSourceSequence: null,
                        idxMap: { [newComponent.componentIdx]: 0 },
                    };

                    addNodesToResolver(flatFragment, "None");
                }

                if (outerAttributes.name) {
                    outerAttributes._createComponentName = {
                        name: "_createComponentName",
                        children: outerAttributes.name.children,
                    };
                    delete outerAttributes.name;
                }
                outerAttributes._copyInChildren = {
                    name: "_copyInChildren",
                    children: ["true"],
                };

                if (isCopySource(extending)) {
                    Object.assign(
                        outerAttributes,
                        unlinkedCopyAttributes(extending),
                    );
                }
            }
        }

        newComponent.componentType = "_copy";

        const convertPath = (path_part: UnflattenedPathPart) => {
            const new_index: UnflattenedIndex[] = path_part.index.map(
                (index) => {
                    const res = convertRefsToCopies({
                        serializedComponents: index.value,
                        nComponents,
                        componentInfoObjects,
                        allNodes,
                        addNodesToResolver,
                        diagnostics,
                    });
                    nComponents = res.nComponents;

                    if (res.components.length === 1) {
                        // if have a single component that can be turned into an integer
                        // set the value to that component
                        const comp = res.components[0];

                        if (typeof comp === "string") {
                            return {
                                value: [comp],
                                position: index.position,
                                sourceDoc: index.sourceDoc,
                            };
                        } else if (
                            comp.componentType === "number" ||
                            comp.componentType === "integer"
                        ) {
                            // round value
                            // Remember what was written first. Now that an
                            // element can be written between the brackets
                            // (#1909), a `<number>` retyped here is markup the
                            // author typed, and an attribute error naming
                            // `<integer>` would name a component that appears
                            // nowhere in their document (#1919).
                            comp.authoredComponentType = comp.componentType;
                            comp.componentType = "integer";
                            return {
                                value: [comp],
                                position: index.position,
                                sourceDoc: index.sourceDoc,
                            };
                        } else if (
                            comp.componentType === "_copy" &&
                            !comp.attributes._createComponentOfType
                        ) {
                            comp.attributes._createComponentOfType = {
                                name: "_createComponentOfType",
                                children: ["integer"],
                            };
                            // An index of a component in error stays the
                            // error, not a blank (`missingInPlaceOfCopiedError`
                            // in `Copy.js`), so the reference says its index
                            // cannot be worked out (`doenet-w0163`).
                            comp.doenetAttributes = {
                                ...comp.doenetAttributes,
                                isIndex: true,
                            };
                            return {
                                value: [comp],
                                position: index.position,
                                sourceDoc: index.sourceDoc,
                            };
                        }
                    }

                    // otherwise, wrap the components in an integer component
                    return {
                        value: [
                            {
                                type: "unflattened",
                                componentType: "integer",
                                componentIdx: nComponents++,
                                // This wrapper is not something an author wrote,
                                // so it does not get an author's sugar. Without
                                // this, now that `applySugar` reaches an index's
                                // contents (#1909), `<number>`'s operator sugar
                                // fires on the pieces of an ordinary `$a[$i+1]`
                                // and builds a `<math>` that nothing needs —
                                // two extra components per index, and per
                                // iteration inside a `<repeat>`. The components
                                // written between the brackets still get their
                                // own sugar: `skipSugar` stops only this
                                // component's instructions, not the recursion
                                // into its children.
                                skipSugar: true,
                                attributes: {},
                                doenetAttributes: {},
                                children: res.components,
                                state: {},
                                position: index.position,
                                sourceDoc: index.sourceDoc,
                            },
                        ],
                        position: index.position,
                        sourceDoc: index.sourceDoc,
                    };
                },
            );

            return {
                index: new_index,
                name: path_part.name,
                position: path_part.position,
                sourceDoc: path_part.sourceDoc,
            };
        };

        // For all the indices in the original and unresolved path,
        // convert any references to copies
        // and make sure that each index piece is a single integer component
        // or a single string
        const converted_originalPath: UnflattenedPathPart[] =
            refResolution.originalPath.map(convertPath);

        refResolution.originalPath = converted_originalPath;

        if (refResolution.unresolvedPath) {
            const converted_unresolvedPath: UnflattenedPathPart[] =
                refResolution.unresolvedPath.map(convertPath);

            refResolution.unresolvedPath = converted_unresolvedPath;
        }

        if (wrappingComponent) {
            if (
                wrappingComponent.doenetAttributes?.copyListViaComposite !==
                undefined
            ) {
                markListCopyContentReplaced({
                    list: wrappingComponent,
                    copy: newComponent,
                    componentInfoObjects,
                    allNodes,
                    diagnostics,
                });
            }
            wrappingComponent.children.unshift(newComponent);
            newComponents.push(wrappingComponent);
        } else {
            newComponent.attributes = {
                ...newComponent.attributes,
                ...outerAttributes,
            };
            newComponents.push(newComponent);
        }
    }

    return { components: newComponents, nComponents };
}

/**
 * The entries written on a `copy` of a list are its entries in place of the
 * source's (D78 decision 2): the copy (`copy`, the `_copy` the list `list`
 * is made with) is marked `contentReplaced`, and gives the list only what
 * it takes from its source, not the source's entries (`Copy.js`), when an
 * entry is written. A constraint (a `<pointList>`'s) is not an entry. A
 * child the list written alone takes no entry from (`listTakesAsEntry`: a
 * `<circle>` in a `<mathList>`, a `<point>` in a `<numberList>`) is left
 * out, with the warning for an invalid child (`doenet-w0107`), as on a copy
 * of a value (`Copy.js`), and replaces nothing.
 */
function markListCopyContentReplaced({
    list,
    copy,
    componentInfoObjects,
    allNodes,
    diagnostics,
}: {
    list: UnflattenedComponent;
    copy: UnflattenedComponent;
    componentInfoObjects: ComponentInfoObjects;
    allNodes: NormalizedNode[];
    diagnostics: DiagnosticRecord[];
}) {
    const notTaken: { child: UnflattenedComponent; type: string }[] = [];
    let entryWritten = false;
    for (const child of list.children) {
        if (typeof child === "string") {
            entryWritten ||= child.trim() !== "";
            continue;
        }
        // a reference as what it names (`$P` of a `<point>`)
        const isReference = child.componentType === "_copy";
        const type = isReference
            ? referencedTagAtLoad(child, allNodes)
            : child.componentType;
        if (type === undefined) {
            entryWritten = true;
            continue;
        }
        if (
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: type,
                baseComponentType: "_constraint",
            })
        ) {
            continue;
        }
        if (
            listTakesAsEntry({
                listType: list.componentType,
                childType: type,
                isReference,
                componentInfoObjects,
            })
        ) {
            entryWritten = true;
        } else {
            notTaken.push({ child, type });
        }
    }
    if (notTaken.length > 0) {
        list.children = list.children.filter(
            (child) => !notTaken.some((x) => x.child === child),
        );
        diagnostics.push(
            codedDiagnostic({
                type: "warning",
                code: "doenet-w0107",
                args: {
                    componentType: list.componentType,
                    children: [
                        ...new Set(
                            notTaken.map(({ type }) => "`<" + type + ">`"),
                        ),
                    ].join(", "),
                },
                position: notTaken[0].child.position,
                sourceDoc: notTaken[0].child.sourceDoc,
            }),
        );
    }
    if (entryWritten) {
        copy.doenetAttributes = {
            ...copy.doenetAttributes,
            contentReplaced: true,
        };
    }
}

/**
 * The tags of the inputs that are not built on `_input` (as `ChildMatcher`
 * lists them).
 */
const INPUTS_NOT_ON_INPUT = [
    "slider",
    "codeEditor",
    "subsetOfRealsInput",
    "orbitalDiagramInput",
];

/**
 * Whether a list of `listType` written alone takes a child of `childType`,
 * written in it (or, when `isReference`, a reference to one, `$P`), as an
 * entry or as a blank entry, so that a `copy` of a list given only children
 * it doesn't take keeps its source's entries (D78 decision 2). It is decided
 * by the code that matches the list's children when the document runs
 * (`ChildMatcher`: `findChildGroup`, `findChildGroupForListEntries`), and
 * by the steps before and around it that make an entry of a child the
 * matching alone would not:
 *
 * - a list (a `<sequence>`, a `$nl` of a `<numberList>`) stands for its
 *   entries, and is judged by their type;
 * - an input written in the list is an error there (`doenet-e0100`,
 *   `inputsWrittenWhereNotShownAtLoad`), which it is left to;
 * - a reference to an input stands for its value (REF-1a,
 *   `substituteValueOfReferencedInput`), a blank where its type is not
 *   known from the document (a `<choiceInput>`'s);
 * - a boolean where the entries are numbers, maths, points or vectors, and
 *   a number, a math or a text (or a list of them) where they are booleans,
 *   is a blank with `doenet-w0203` (`booleanNumberMixAtLoad.ts`);
 * - a reference to a graphical component with a math or a text value, in
 *   a list of maths, numbers, texts or booleans, reads that value
 *   (`valueInPlaceOfCopy` in `Copy.js`, VAL-10), which the list matches
 *   (`$P` of a `<point>` in a `<textList>`, its coordinates as text).
 *
 * The one exception: a point or a vector in a list of numbers is matched
 * as its coordinates, which make a blank number with no message, though no
 * number is made from a point (`typeChangeRule`'s `unrelated`, as on a copy
 * of a `<number>`); it is not taken. A composite, whose content is not read
 * here, or a type not known, is taken.
 */
function listTakesAsEntry({
    listType,
    childType,
    isReference,
    componentInfoObjects,
}: {
    listType: string;
    childType: string;
    isReference: boolean;
    componentInfoObjects: ComponentInfoObjects;
}): boolean {
    const listClass: any = componentInfoObjects.allComponentClasses[listType];
    const childClass: any = componentInfoObjects.allComponentClasses[childType];
    if (
        !listClass ||
        !childClass ||
        componentInfoObjects.isCompositeComponent({
            componentType: childType,
            includeNonStandard: true,
        })
    ) {
        return true;
    }
    const matcher = { componentInfoObjects };
    const inherits = (type: string, base: string) =>
        componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: type,
            baseComponentType: base,
        });
    const isOneOf = (type: string, bases: string[]) =>
        bases.some((base) => inherits(type, base));
    const entryType: string | undefined = listClass.listEntryComponentType;
    // a math itself, not one built on it (an `<interval>`, a `<matrix>`)
    const isNumberOrMath = (type: string) =>
        type === "math" || inherits(type, "number");
    const typeMixBlank = (type: string) =>
        entryType !== undefined &&
        ((isOneOf(type, ["boolean", "booleanInput"]) &&
            (isNumberOrMath(entryType) ||
                isOneOf(entryType, ["point", "vector"]))) ||
            ((isNumberOrMath(type) || inherits(type, "text")) &&
                inherits(entryType, "boolean")));

    const childEntryType: string | undefined =
        childClass.listEntryComponentType;
    if (childEntryType !== undefined) {
        return (
            findChildGroupNamingListType({
                core: matcher,
                componentType: childType,
                parentClass: listClass,
            }) !== undefined ||
            findChildGroupForListEntries({
                core: matcher,
                entryType: childEntryType,
                parentClass: listClass,
            }).success ||
            typeMixBlank(childEntryType)
        );
    }

    if (
        entryType !== undefined &&
        inherits(entryType, "number") &&
        isOneOf(childType, ["point", "vector"])
    ) {
        return false;
    }
    if (
        isReference &&
        inherits(childType, "_graphical") &&
        getSelfReferentialFallbackPropName({
            componentAncestors: [{ componentClass: listClass }],
            componentInfoObjects,
            replacementSourceComponentType: childType,
        }) !== undefined
    ) {
        const variables =
            componentInfoObjects.publicStateVariableInfo[childType];
        const valueType =
            variables?.stateVariableDescriptions?.value
                ?.createComponentOfType ??
            variables?.stateVariableDescriptions?.[
                variables?.aliases?.value?.target
            ]?.createComponentOfType;
        if (typeof valueType === "string") {
            return findChildGroup({
                core: matcher,
                childType: valueType,
                parentClass: listClass,
            }).success;
        }
    }
    if (
        findChildGroup({
            core: matcher,
            childType,
            parentClass: listClass,
        }).success
    ) {
        return true;
    }
    if (typeMixBlank(childType)) {
        return true;
    }
    const isInput =
        INPUTS_NOT_ON_INPUT.includes(childType) ||
        inherits(childType, "_input");
    if (!isReference) {
        return isInput;
    }
    if (isInput) {
        const variable = childClass.variableForImplicitProp;
        const description =
            typeof variable === "string"
                ? componentInfoObjects.publicStateVariableInfo[childType]
                      ?.stateVariableDescriptions[variable]
                : undefined;
        const valueType = description?.createComponentOfType;
        if (description?.isArray || typeof valueType !== "string") {
            return true;
        }
        return listTakesAsEntry({
            listType,
            childType: valueType,
            isReference: false,
            componentInfoObjects,
        });
    }
    return false;
}

/**
 * The tag a reference `copy` written as a child names, when it names a tag
 * written in the DoenetML, with nothing after the name (`$lab` of a
 * `<label name="lab">`), or `undefined`.
 */
function referencedTagAtLoad(
    copy: UnflattenedComponent,
    allNodes: NormalizedNode[],
): string | undefined {
    if (!copy.extending) {
        return undefined;
    }
    const ref = unwrapSource(copy.extending);
    if ((ref.unresolvedPath ?? []).length > 0 || !(ref.nodeIdx >= 0)) {
        return undefined;
    }
    const node: any = allNodes[ref.nodeIdx];
    return node?.type === "element" ? node.name : undefined;
}

/**
 * The same path with every index emptied.
 *
 * Used for the copy of a resolution that must not own the components sitting in
 * its indices. The path parts themselves are rebuilt rather than mutated, since
 * the original is still in use by whoever does own them.
 */
function dropIndexComponents(
    path: UnflattenedPathPart[],
): UnflattenedPathPart[] {
    return path.map((pathPart) => ({ ...pathPart, index: [] }));
}

/**
 * Convert evaluate component to the serialized component
 * format needed for the javascript core
 */
function convertEvaluate({
    evaluateComponent,
    refResolution,
    nComponents,
    componentInfoObjects,
    allNodes,
    addNodesToResolver,
    diagnostics,
}: {
    evaluateComponent: UnflattenedComponent;
    refResolution: UnflattenedRefResolution;
    nComponents: number;
    componentInfoObjects: ComponentInfoObjects;
    allNodes: NormalizedNode[];
    addNodesToResolver?: (
        flat_fragment: FlatFragment,
        index_resolution: IndexResolution,
    ) => void;
    diagnostics: DiagnosticRecord[];
}) {
    // The function to evaluate is an attribute

    const functionComponent: UnflattenedComponent = {
        type: "unflattened",
        componentType: "function",
        componentIdx: nComponents++,
        children: [],
        attributes: {},
        doenetAttributes: {},
        state: {},
        extending: evaluateComponent.extending,
        // This component is synthesized rather than written, but it is the one
        // that carries the reference — so anything that reports a problem with
        // the reference reports it from here. Without a position such a
        // diagnostic has no location to show the author, and two of them
        // covering different references look identical and are deduplicated
        // into one. The `<evaluate>`'s own span is where the author wrote it.
        position: evaluateComponent.position,
        sourceDoc: evaluateComponent.sourceDoc,
    };

    let res = convertRefsToCopies({
        serializedComponents: [functionComponent],
        nComponents,
        componentInfoObjects,
        allNodes,
        addNodesToResolver,
        diagnostics,
    });
    nComponents = res.nComponents;

    if (addNodesToResolver) {
        const flatFragment: FlatFragment = {
            type: "flatFragment",
            children: [functionComponent.componentIdx],
            nodes: [
                {
                    type: "element",
                    name: functionComponent.componentType,
                    parent: evaluateComponent.componentIdx,
                    children: [],
                    attributes: [],
                    idx: functionComponent.componentIdx,
                    sourceDoc: evaluateComponent.sourceDoc,
                },
            ],
            parentIdx: evaluateComponent.componentIdx,
            parentSourceSequence: null,
            idxMap: { [functionComponent.componentIdx]: 0 },
        };

        addNodesToResolver(flatFragment, "None");
    }

    evaluateComponent.attributes.function = {
        name: "function",
        children: res.components,
    };

    // Note: we don't delete the `extending` attribute of the `<evaluate>` even though it isn't directly used,
    // as it is used in sugar to determine whether or not the component is a reference
    // delete evaluateComponent.extending;

    // What it must *not* keep is the index. `functionComponent` was handed this
    // very object, and `convertRefsToCopies` rewrites a resolution's paths in
    // place, so the conversion just above left the `<evaluate>` pointing at the
    // same freshly built index components as the `function` it created. Both then
    // reach `createIsolatedComponents`, which instantiates each component in a
    // path index — and the second one throws `Found a duplicate componentIdx`,
    // blanking the document (#1917).
    //
    // The index belongs to the function: in `$$f[$k](3)` it picks which function
    // is called, not part of what the call returns. So the `<evaluate>` keeps the
    // path it was written with and gives up the components in it. Nothing reads
    // them from here — every other consumer of an `<evaluate>`'s `extending`
    // tests only that it is a reference, or compares `nodeIdx` and
    // `unresolvedPath`.
    evaluateComponent.extending = addSource(
        {
            ...refResolution,
            originalPath: dropIndexComponents(refResolution.originalPath),
            unresolvedPath:
                refResolution.unresolvedPath === null
                    ? null
                    : dropIndexComponents(refResolution.unresolvedPath),
        },
        evaluateComponent.extending!,
    );

    // The child of the evaluate is a list of the form `<ol><li></li><li></li></ol>""
    // The grandchildren become children of the input attribute,
    // after converting to math components.
    //
    // An argument that is only a reference (`$$f($l)`, `$$f($P.xs)`) is
    // marked `functionCallArgument`: when what it names is a list, its items
    // are the arguments (D81), which is decided once the types are known
    // (`listArgumentsAtLoad.ts`).
    let listChildren: UnflattenedComponent[] = [];

    if (evaluateComponent.children.length > 0) {
        listChildren = {
            ...(evaluateComponent.children[0] as UnflattenedComponent),
        }.children.map((child) => {
            const mathChild = child as UnflattenedComponent;
            mathChild.componentType = "math";
            if (isLoneReference(mathChild)) {
                mathChild.doenetAttributes = {
                    ...mathChild.doenetAttributes,
                    functionCallArgument: true,
                };
            }
            return mathChild;
        });
    }
    evaluateComponent.attributes.input = {
        name: "input",
        children: listChildren,
    };
    evaluateComponent.children = [];

    return { newComponent: evaluateComponent, nComponents };
}

/**
 * Whether `argument` (an `<li>` of a function call, `$$f(…)`) holds only a
 * reference, blanks aside.
 */
function isLoneReference(argument: UnflattenedComponent): boolean {
    const content = argument.children.filter(
        (child) => typeof child !== "string" || child.trim() !== "",
    );
    return (
        content.length === 1 &&
        typeof content[0] !== "string" &&
        content[0].componentType === "_copy" &&
        content[0].extending !== undefined &&
        "Ref" in content[0].extending
    );
}
