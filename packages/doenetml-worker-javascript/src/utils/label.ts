import { ComponentInfoObjects } from "./componentInfoObjects";
import { SerializedAttribute, SerializedComponent } from "./dast/types";

export function returnLabelAttributes() {
    return {
        labelIsName: {
            createComponentOfType: "boolean",
            createStateVariable: "labelIsName",
            defaultValue: false,
            public: true,
            groupName: "labels",
            description:
                "Whether to use this component's name as its rendered label.",
        },
    };
}

export function returnWrapNonLabelsDescriptionsSugarFunction({
    wrappingComponentType,
    createAttributeOfType,
    onlyStringOrMacros = false,
    customWrappingFunction,
    wrapSingleIfNotWrappingComponentType = false,
}: {
    wrappingComponentType: string;
    createAttributeOfType: string;
    onlyStringOrMacros?: boolean;
    customWrappingFunction: (
        arg: (SerializedComponent | string)[],
        nComponents: number,
        stateIdInfo?: { prefix: string; num: number },
    ) => { newChildren: (SerializedComponent | string)[]; nComponents: number };
    wrapSingleIfNotWrappingComponentType?: boolean;
}) {
    const sugarFunction = function ({
        matchedChildren,
        componentInfoObjects,
        nComponents,
        stateIdInfo,
    }: {
        matchedChildren: (string | SerializedComponent)[];
        componentInfoObjects: ComponentInfoObjects;
        nComponents: number;
        stateIdInfo?: { prefix: string; num: number };
    }):
        | { success: false }
        | {
              success: true;
              newAttributes?: Record<string, SerializedAttribute>;
              newChildren?: (string | SerializedComponent)[];
              nComponents: number;
          } {
        if (matchedChildren.length === 0) {
            return { success: false as const };
        }

        const componentIsLabelOrDescription = (
            x: SerializedComponent | string,
        ) =>
            typeof x !== "string" &&
            (componentInfoObjects.componentIsSpecifiedType(x, "label") ||
                componentInfoObjects.componentIsSpecifiedType(
                    x,
                    "description",
                ) ||
                componentInfoObjects.componentIsSpecifiedType(
                    x,
                    "shortDescription",
                ));
        if (
            onlyStringOrMacros &&
            !matchedChildren.every(
                (child) =>
                    typeof child === "string" ||
                    (child.extending && "Ref" in child.extending) ||
                    componentIsLabelOrDescription(child),
            )
        ) {
            return { success: false as const };
        }

        // wrap first group of non-label/description children in wrappingComponentType

        let childIsLabelDescription = matchedChildren.map(
            componentIsLabelOrDescription,
        );

        let childrenToWrap: (string | SerializedComponent)[] = [];
        let childrenToNotWrapBegin: (string | SerializedComponent)[] = [];
        let childrenToNotWrapEnd: (string | SerializedComponent)[] = [];

        if (childIsLabelDescription.filter((x) => x).length === 0) {
            childrenToWrap = matchedChildren;
        } else {
            if (childIsLabelDescription[0]) {
                // started with label/description, find first non-label/description child
                const firstNonLabelDescriptionInd =
                    childIsLabelDescription.indexOf(false);
                if (firstNonLabelDescriptionInd !== -1) {
                    childrenToNotWrapBegin = matchedChildren.slice(
                        0,
                        firstNonLabelDescriptionInd,
                    );
                    matchedChildren = matchedChildren.slice(
                        firstNonLabelDescriptionInd,
                    );
                    childIsLabelDescription = childIsLabelDescription.slice(
                        firstNonLabelDescriptionInd,
                    );
                }
            }

            // now we don't have label/description at the beginning
            // find first label/description ind
            const firstLabelDescriptionInd =
                childIsLabelDescription.indexOf(true);
            if (firstLabelDescriptionInd === -1) {
                childrenToWrap = matchedChildren;
            } else {
                childrenToWrap = matchedChildren.slice(
                    0,
                    firstLabelDescriptionInd,
                );
                childrenToNotWrapEnd = matchedChildren.slice(
                    firstLabelDescriptionInd,
                );
            }
        }

        if (childrenToWrap.length === 0) {
            return { success: false as const };
        }

        if (createAttributeOfType) {
            return {
                success: true as const,
                newAttributes: {
                    [createAttributeOfType]: {
                        type: "component",
                        name: createAttributeOfType,
                        component: {
                            type: "serialized",
                            componentType: wrappingComponentType,
                            componentIdx: nComponents++,
                            stateId: stateIdInfo
                                ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                                : undefined,
                            children: childrenToWrap,
                            attributes: {},
                            state: {},
                            doenetAttributes: {},
                        },
                    },
                },
                newChildren: [
                    ...childrenToNotWrapBegin,
                    ...childrenToNotWrapEnd,
                ],
                nComponents,
            };
        } else {
            // apply only if have a single string/composite or multiple children to wrap
            if (
                (childrenToWrap.length === 1 &&
                    typeof childrenToWrap[0] !== "string" &&
                    (!wrapSingleIfNotWrappingComponentType ||
                        componentInfoObjects.componentIsSpecifiedType(
                            childrenToWrap[0],
                            wrappingComponentType,
                        ))) ||
                childrenToWrap.length === 0
            ) {
                return { success: false as const };
            }

            let wrappedChildren: (string | SerializedComponent)[];
            if (customWrappingFunction) {
                const wrapResult = customWrappingFunction(
                    childrenToWrap,
                    nComponents,
                    stateIdInfo,
                );

                wrappedChildren = wrapResult.newChildren;
                nComponents = wrapResult.nComponents;
            } else {
                wrappedChildren = [
                    {
                        type: "serialized",
                        componentType: wrappingComponentType,
                        componentIdx: nComponents++,
                        stateId: stateIdInfo
                            ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                            : undefined,
                        children: childrenToWrap,
                        attributes: {},
                        state: {},
                        doenetAttributes: {},
                    },
                ];
            }

            return {
                success: true as const,
                newChildren: [
                    ...childrenToNotWrapBegin,
                    ...wrappedChildren,
                    ...childrenToNotWrapEnd,
                ],
                nComponents,
            };
        }
    };
    // The type every child but a label or description is read as, made an
    // attribute or a child of the tag (a `<line>`'s children are the math of
    // its `equation`, a `<textInput>`'s a text), which a `copy` given
    // children reads (`Copy.js`, `isNotTakenByCopy`)
    return Object.assign(sugarFunction, {
        wrapsContentAs:
            (createAttributeOfType || wrapSingleIfNotWrappingComponentType) &&
            !onlyStringOrMacros &&
            !customWrappingFunction
                ? wrappingComponentType
                : undefined,
    });
}

/**
 * Return the definition of `labelChildInd`: the index, among all children,
 * of the `<label>` child whose value becomes the component's `label`, or -1
 * if there is none. A component whose renderer shows its label outside a
 * graph includes this child in `childIndicesToRender`, so the renderer can
 * show the label's markup (e.g., `<em>` or `<delete>`), which the `label`
 * string drops.
 */
export function returnLabelChildIndDefinition() {
    return {
        labelChildInd: {
            forRenderer: true,
            returnDependencies: () => ({
                allChildren: {
                    dependencyType: "child",
                    includeAllChildren: true,
                },
            }),
            definition({
                dependencyValues,
            }: {
                dependencyValues: { allChildren: { componentType: string }[] };
            }) {
                const labelChildInd = dependencyValues.allChildren
                    .map((child) => child.componentType)
                    .lastIndexOf("label");
                return { setValue: { labelChildInd } };
            },
        },
    };
}

/**
 * For a component (with `renderChildren` set) whose only child to render is
 * its `<label>`: return the definitions of `labelChildInd` and of
 * `childIndicesToRender`, which renders just that child.
 */
export function returnRenderOnlyLabelChildDefinitions() {
    return {
        ...returnLabelChildIndDefinition(),
        childIndicesToRender: {
            returnDependencies: () => ({
                labelChildInd: {
                    dependencyType: "stateVariable",
                    variableName: "labelChildInd",
                },
            }),
            definition({
                dependencyValues,
            }: {
                dependencyValues: { labelChildInd: number };
            }) {
                return {
                    setValue: {
                        childIndicesToRender:
                            dependencyValues.labelChildInd === -1
                                ? []
                                : [dependencyValues.labelChildInd],
                    },
                };
            },
            markStale: () => ({ updateRenderedChildren: true }),
        },
    };
}

// TODO: lots of work if want to convert state variable definitions to Typescript
/**
 * `labelWrittenAt`: where what gives a component its label is written, its
 * last `<label>` or else its `labelIsName`, for a warning about the label;
 * null for a label from elsewhere. It isn't sent to renderers, and only a
 * graph drawn with PreFigure asks for it (`doenet-w0086`).
 */
export function returnLabelWrittenAtStateVariableDefinition() {
    return {
        labelWrittenAt: {
            returnDependencies: () => ({
                labelChildren: {
                    dependencyType: "child",
                    childGroups: ["labels"],
                    dontRecurseToShadows: true,
                },
                labelIsName: {
                    dependencyType: "attributeComponent",
                    attributeName: "labelIsName",
                    dontRecurseToShadows: true,
                },
            }),
            definition({
                dependencyValues,
            }: {
                dependencyValues: Record<string, any>;
            }) {
                const giver =
                    dependencyValues.labelChildren.at(-1) ??
                    dependencyValues.labelIsName;
                return {
                    setValue: { labelWrittenAt: giver?.position ?? null },
                };
            },
        },
    };
}

export function returnLabelStateVariableDefinitions({
    getLabelFromParentIfSugared = false,
}: { getLabelFromParentIfSugared?: boolean } = {}) {
    let stateVariableDefinitions: Record<string, any> = {};

    stateVariableDefinitions.componentNameAndShadowSourceNames = {
        returnDependencies: () => ({
            shadowSource: {
                dependencyType: "shadowSource",
                variableNames: ["componentNameAndShadowSourceNames"],
            },
            unlinkedCopySource: {
                dependencyType: "unlinkedCopySource",
                variableNames: ["componentNameAndShadowSourceNames"],
            },
            name: {
                dependencyType: "attributePrimitive",
                attributeName: "name",
            },
        }),
        definition({
            dependencyValues,
        }: {
            dependencyValues: {
                shadowSource: any;
                unlinkedCopySource: any;
                name: string | null;
            };
        }) {
            const componentNameAndShadowSourceNames: string[] = [];

            if (dependencyValues.name != null) {
                componentNameAndShadowSourceNames.push(dependencyValues.name);
            }
            if (
                dependencyValues.shadowSource?.stateValues
                    .componentNameAndShadowSourceNames
            ) {
                componentNameAndShadowSourceNames.push(
                    ...dependencyValues.shadowSource.stateValues
                        .componentNameAndShadowSourceNames,
                );
            } else if (
                dependencyValues.unlinkedCopySource?.stateValues
                    .componentNameAndShadowSourceNames
            ) {
                componentNameAndShadowSourceNames.push(
                    ...dependencyValues.unlinkedCopySource.stateValues
                        .componentNameAndShadowSourceNames,
                );
            }
            return { setValue: { componentNameAndShadowSourceNames } };
        },
    };

    stateVariableDefinitions.label = {
        description: "The label rendered with this component.",
        forRenderer: true,
        public: true,
        groupName: "labels",
        shadowingInstructions: {
            createComponentOfType: "label",
            // A reference to `label` copies the `<label>` child it comes
            // from, keeping its markup, rather than making a label from the
            // string (`labelComponentToCopy`).
            componentToCopyVariable: "labelComponentToCopy",
            addStateVariablesShadowingStateVariables: {
                hasLatex: {
                    stateVariableToShadow: "labelHasLatex",
                },
            },
        },
        hasEssential: true,
        doNotShadowEssential: true,
        defaultValue: "",
        provideEssentialValuesInDefinition: true,
        additionalStateVariablesDefined: [
            {
                variableName: "labelHasLatex",
                forRenderer: true,
            },
            {
                // Whether `label` was taken from the parent that created this
                // component from sugar (e.g., an `<answer>` that created its
                // input). The parent holds the `<label>` child then, so it is
                // the one that can render the label's markup.
                variableName: "labelFromParent",
                forRenderer: true,
            },
            {
                // Whether `label` was taken from the shadow source (a copy of
                // an input with no `<label>` of its own), whose `<label>`
                // child a reference to `label` then copies
                // (`labelComponentToCopy`).
                variableName: "labelFromShadowSource",
            },
        ],
        returnDependencies: function (this: any) {
            const dependencies: Record<string, any> = {
                labelChild: {
                    dependencyType: "child",
                    childGroups: ["labels"],
                    variableNames: ["value", "hasLatex", "hide"],
                    dontRecurseToShadows: true,
                },
                // Note: assuming component has a labelIsName attribute
                // that creates an attribute component and state variable
                labelIsName: {
                    dependencyType: "stateVariable",
                    variableName: "labelIsName",
                },
                labelIsNameAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "labelIsName",
                    dontRecurseToShadows: true,
                },
                componentNameAndShadowSourceNames: {
                    dependencyType: "stateVariable",
                    variableName: "componentNameAndShadowSourceNames",
                },
                shadowSource: {
                    dependencyType: "shadowSource",
                    variableNames: ["label", "labelHasLatex"],
                },
                unlinkedCopySource: {
                    dependencyType: "unlinkedCopySource",
                    variableNames: ["label", "labelHasLatex"],
                },
                getLabelFromParentIfSugared: {
                    dependencyType: "value",
                    value: getLabelFromParentIfSugared,
                },
            };

            // A component made from an entry of a list of points or vectors
            // (`$c[1]` in a graph) is labeled as the entry's source is
            // (`listEntrySourceDoenetAttributes` in `Copy.js`).
            const listEntrySource =
                this.svComponent?.doenetAttributes?.listEntrySource;
            if (listEntrySource?.variables.label) {
                dependencies.listEntryLabel = {
                    dependencyType: "stateVariable",
                    componentIdx: listEntrySource.componentIdx,
                    variableName: listEntrySource.variables.label,
                    variablesOptional: true,
                };
                dependencies.listEntryLabelHasLatex = {
                    dependencyType: "stateVariable",
                    componentIdx: listEntrySource.componentIdx,
                    variableName: listEntrySource.variables.labelHasLatex,
                    variablesOptional: true,
                };
                dependencies.listEntryIndex = {
                    dependencyType: "value",
                    value: listEntrySource.index,
                };
            }

            if (getLabelFromParentIfSugared) {
                dependencies.createdFromSugar = {
                    dependencyType: "doenetAttribute",
                    attributeName: "createdFromSugar",
                };
                // An input written as the one input of an `<answer>` with a
                // `<label>`, and no label of its own, is labeled by the
                // answer's, as one the answer adds is (ANSWERS-1.7,
                // `answerTypesAtLoad.ts`).
                dependencies.labelFromAnswer = {
                    dependencyType: "doenetAttribute",
                    attributeName: "labelFromAnswer",
                };
                dependencies.parentLabel = {
                    dependencyType: "parentStateVariable",
                    variableName: "label",
                };
                dependencies.parentLabelHasLatex = {
                    dependencyType: "parentStateVariable",
                    variableName: "labelHasLatex",
                };
            }

            return dependencies;
        },
        definition({
            dependencyValues,
            essentialValues,
        }: {
            dependencyValues: Record<string, any>;
            essentialValues: Record<string, any>;
        }) {
            let labelChild =
                dependencyValues.labelChild[
                    dependencyValues.labelChild.length - 1
                ];

            if (labelChild) {
                // A `<label hide>` leaves the object unlabeled. The label's
                // own `hide` is read, not its `hidden`: a label hidden only
                // with the object it labels still labels it, so a reference
                // or a copy that shows the object shows the label (INHERITANCE-1.9,
                // #571). Reading `hidden` would also ask where the object is
                // drawn, a cycle while a `<section>` still wraps loose text
                // holding `$x.label` into a paragraph (#1463).
                if (labelChild.stateValues.hide) {
                    return {
                        setValue: {
                            label: "",
                            labelHasLatex: false,
                            labelFromParent: false,
                            labelFromShadowSource: false,
                        },
                    };
                } else if (labelChild.stateValues.hasLatex) {
                    if (labelChild.stateValues.value === "\\(\\)") {
                        return {
                            setValue: {
                                label: "",
                                labelHasLatex: false,
                                labelFromParent: false,
                                labelFromShadowSource: false,
                            },
                        };
                    } else {
                        return {
                            setValue: {
                                label: labelChild.stateValues.value,
                                labelHasLatex: true,
                                labelFromParent: false,
                                labelFromShadowSource: false,
                            },
                        };
                    }
                } else {
                    return {
                        setValue: {
                            label: labelChild.stateValues.value.trim(),
                            labelHasLatex: false,
                            labelFromParent: false,
                            labelFromShadowSource: false,
                        },
                    };
                }
            } else if (essentialValues.label !== undefined) {
                return {
                    useEssentialOrDefaultValue: {
                        label: true,
                    },
                    setValue: {
                        labelHasLatex: false,
                        labelFromParent: false,
                        labelFromShadowSource: false,
                    },
                };
            } else if (
                dependencyValues.labelIsName &&
                dependencyValues.labelIsNameAttr
            ) {
                // find a valid name for a label from the component name
                // or the name of one of its shadow targets,

                let label = "_";
                let cNames = dependencyValues.componentNameAndShadowSourceNames;

                for (let cN of cNames) {
                    label = cN;
                    if (label[0] !== "_") {
                        break;
                    }
                }
                if (label[0] === "_") {
                    // if label from componentIdx starts with two underscores,
                    // it is an automatically generated component name that has random characters in it
                    // Don't display name, as they are for internal use only (and the user cannot refer to them)
                    // (Nov 2024) Also now that are phasing out automatically generated names with single _,
                    // don't display those either.
                    return {
                        setValue: {
                            label: "",
                            labelHasLatex: false,
                            labelFromParent: false,
                            labelFromShadowSource: false,
                        },
                    };
                }

                // we have a user supplied name

                if (label.includes("_") || label.includes("-")) {
                    label = label.replace(/[_\-]/g, " ");
                } else if (label.match(/^[a-z]/)) {
                    if (label.match(/[A-Z]/)) {
                        // label starts with a lower case letter and has an upper case letter
                        // treat as camel case and add spaces and lowercase letters
                        label = label.replace(/([A-Z])/g, " $1").toLowerCase();
                    }
                } else if (label.match(/^[A-Z]/)) {
                    if (label.match(/[a-z]/)) {
                        // label starts with a upper case letter and has an lower case letter
                        // treat as pascal case and add spaces
                        label = label.replace(/([A-Z])/g, " $1");
                        label = label.slice(1); // delete extra space at beginning
                    }
                }

                return {
                    setValue: {
                        label,
                        labelHasLatex: false,
                        labelFromParent: false,
                        labelFromShadowSource: false,
                    },
                };
            } else if (
                typeof dependencyValues.listEntryLabel?.[
                    dependencyValues.listEntryIndex
                ] === "string"
            ) {
                return {
                    setValue: {
                        label: dependencyValues.listEntryLabel[
                            dependencyValues.listEntryIndex
                        ],
                        labelHasLatex: Boolean(
                            dependencyValues.listEntryLabelHasLatex?.[
                                dependencyValues.listEntryIndex
                            ],
                        ),
                        labelFromParent: false,
                        labelFromShadowSource: false,
                    },
                };
            } else if (
                // Before the shadow source: an input that an `<answer>` made
                // from sugar, or the answer's one written input with no label
                // of its own (`labelFromAnswer`), is labeled by the answer it
                // is in. In a copy or extend of the answer, the input is a
                // copy of the source answer's input, but the answer's label
                // can differ from the source's (a `<label>` of its own, where
                // the source's is hidden or different), and the renderer shows
                // the answer's `<label>` child only when `labelFromParent` is
                // set.
                dependencyValues.getLabelFromParentIfSugared &&
                (dependencyValues.createdFromSugar ||
                    dependencyValues.labelFromAnswer) &&
                dependencyValues.parentLabel
            ) {
                return {
                    setValue: {
                        label: dependencyValues.parentLabel,
                        labelHasLatex: dependencyValues.parentLabelHasLatex,
                        labelFromParent: true,
                        labelFromShadowSource: false,
                    },
                };
            } else if (
                typeof dependencyValues.shadowSource?.stateValues.label ===
                "string"
            ) {
                return {
                    setValue: {
                        label: dependencyValues.shadowSource.stateValues.label,
                        labelHasLatex: Boolean(
                            dependencyValues.shadowSource.stateValues
                                .labelHasLatex,
                        ),
                        labelFromParent: false,
                        labelFromShadowSource: true,
                    },
                };
            } else if (
                typeof dependencyValues.unlinkedCopySource?.stateValues
                    .label === "string"
            ) {
                return {
                    setValue: {
                        label: dependencyValues.unlinkedCopySource.stateValues
                            .label,
                        labelHasLatex: Boolean(
                            dependencyValues.unlinkedCopySource.stateValues
                                .labelHasLatex,
                        ),
                        labelFromParent: false,
                        labelFromShadowSource: false,
                    },
                };
            } else {
                return {
                    useEssentialOrDefaultValue: { label: true },
                    setValue: {
                        labelHasLatex: false,
                        labelFromParent: false,
                        labelFromShadowSource: false,
                    },
                };
            }
        },
        inverseDefinition({
            desiredStateVariableValues,
            dependencyValues,
        }: {
            desiredStateVariableValues: Record<string, any>;
            dependencyValues: Record<string, any>;
        }) {
            if (typeof desiredStateVariableValues.label !== "string") {
                return { success: false };
            }

            let lastLabelInd = dependencyValues.labelChild.length - 1;
            let labelChild = dependencyValues.labelChild[lastLabelInd];

            if (labelChild) {
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "labelChild",
                            desiredValue: desiredStateVariableValues.label,
                            childIndex: lastLabelInd,
                            variableIndex: 0,
                        },
                    ],
                };
            } else if (
                dependencyValues.labelIsName &&
                dependencyValues.labelIsNameAttr
            ) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "label",
                            value: desiredStateVariableValues.label,
                        },
                    ],
                };
            } else if (
                typeof dependencyValues.listEntryLabel?.[
                    dependencyValues.listEntryIndex
                ] === "string"
            ) {
                // the entry's label is not written; the component takes
                // the label as its own
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "label",
                            value: desiredStateVariableValues.label,
                        },
                    ],
                };
            } else if (
                typeof dependencyValues.shadowSource?.stateValues.label ===
                "string"
            ) {
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "shadowSource",
                            desiredValue: desiredStateVariableValues.label,
                            variableIndex: 0,
                        },
                    ],
                };
            } else {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "label",
                            value: desiredStateVariableValues.label,
                        },
                    ],
                };
            }
        },
    };

    /**
     * The `<label>` child that `label` is taken from, for a reference to
     * `label` to copy (`componentToCopyVariable`), so the reference keeps the
     * child's markup (`<em>`, `<delete>`, math), which the `label` string
     * drops. `null` when `label` is not the value of a `<label>` child: when
     * it comes from `labelIsName`, an essential value or the parent, or when
     * the child has a `hide` of its own or holds only an empty `\(\)` (where `label` is
     * `""`). A reference then makes a label from the string. When `label`
     * comes from the shadow source (`$ti2` of `$ti`, which has no `<label>`
     * child of its own), it is the source's `<label>` child, so `$ti2.label`
     * keeps the markup `$ti.label` does (#2537).
     */
    stateVariableDefinitions.labelComponentToCopy = {
        returnDependencies: () => ({
            labelChild: {
                dependencyType: "child",
                childGroups: ["labels"],
                variableNames: ["value", "hasLatex", "hide"],
                dontRecurseToShadows: true,
            },
            labelFromShadowSource: {
                dependencyType: "stateVariable",
                variableName: "labelFromShadowSource",
            },
            shadowSource: {
                dependencyType: "shadowSource",
                variableNames: ["labelComponentToCopy"],
                variablesOptional: true,
            },
        }),
        definition({
            dependencyValues,
        }: {
            dependencyValues: Record<string, any>;
        }) {
            if (dependencyValues.labelFromShadowSource) {
                return {
                    setValue: {
                        labelComponentToCopy:
                            dependencyValues.shadowSource?.stateValues
                                .labelComponentToCopy ?? null,
                    },
                };
            }
            const labelChild =
                dependencyValues.labelChild[
                    dependencyValues.labelChild.length - 1
                ];
            if (
                !labelChild ||
                labelChild.stateValues.hide ||
                (labelChild.stateValues.hasLatex &&
                    labelChild.stateValues.value === "\\(\\)")
            ) {
                return { setValue: { labelComponentToCopy: null } };
            }
            return {
                setValue: { labelComponentToCopy: labelChild.componentIdx },
            };
        },
    };

    stateVariableDefinitions.labelForGraph = {
        forRenderer: true,
        returnDependencies: () => ({
            label: {
                dependencyType: "stateVariable",
                variableName: "label",
            },
            labelHasLatex: {
                dependencyType: "stateVariable",
                variableName: "labelHasLatex",
            },
        }),
        definition({
            dependencyValues,
        }: {
            dependencyValues: Record<string, any>;
        }) {
            let labelForGraph;
            if (dependencyValues.labelHasLatex) {
                // when not inside parents
                // replace all _ with &UnderBar; and all ^ with &Hat;
                let nParens = 0;
                labelForGraph = "";
                for (let s of dependencyValues.label) {
                    if (s === "(") {
                        nParens++;
                    } else if (s === ")") {
                        nParens--;
                    } else if (nParens === 0) {
                        if (s === "_") {
                            s = "&UnderBar;";
                        } else if (s === "^") {
                            s = "&Hat;";
                        }
                    }
                    labelForGraph += s;
                }
            } else {
                labelForGraph = dependencyValues.label
                    .replaceAll("_", "&UnderBar;")
                    .replaceAll("^", "&Hat;");
            }

            return { setValue: { labelForGraph } };
        },
    };
    return stateVariableDefinitions;
}
