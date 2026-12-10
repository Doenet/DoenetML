import {
    makeCollectionSettingsOwn,
    numItemsDefinition,
} from "../utils/numItems";
import CompositeComponent from "./abstract/CompositeComponent";
import { postProcessCopy } from "../utils/copy";
import { convertUnresolvedAttributesForComponentType } from "../utils/dast/convertNormalizedDast";
import { createNewComponentIndices } from "../utils/componentIndices";
import { codedDiagnostic } from "../utils/diagnostics";
import { levelFromSource } from "../utils/decidedByDoenetML";
import { listEntryReplacement } from "./Sort";
import {
    authoredComponentTypes,
    nameDifferingOnlyInCase,
    suggestionArgs,
} from "../utils/dast/nameCase";

/**
 * What names a collected item (`collectedComponents`): its component, or,
 * for an entry of a list component, the list and the entry's index.
 */
function collectedKey(collected) {
    return collected.listInd === undefined
        ? collected.componentIdx
        : `${collected.componentIdx}|${collected.listInd}`;
}

export default class Collect extends CompositeComponent {
    static componentType = "collect";

    // A collection: its attributes are not properties (D41 decision 2).
    static attributesAreProperties = false;

    static componentDocs = {
        summary:
            "Collects descendants of a component matching a specified component type",
    };
    static takesIndex = true;

    static allowInSchemaAnywhere = true;

    static acceptAnyAttribute = true;

    static stateVariableToEvaluateAfterReplacements =
        "needsReplacementsUpdatedWhenStale";

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        // delete off attributes from base component that should apply to replacements instead
        // (using acceptAnyAttribute)
        delete attributes.disabled;
        delete attributes.fixed;
        delete attributes.styleNumber;
        delete attributes.isResponse;
        delete attributes.isPotentialResponse;
        delete attributes.hide;

        attributes.maxNumber = {
            description: "Maximum number of descendants to collect.",
            createComponentOfType: "number",
            createStateVariable: "maxNumber",
            // no limit, which has no value: `$c.maxNumber` is missing
            defaultValue: null,
            nullIsMissing: true,
            public: true,
        };

        attributes.from = {
            createReferences: true,
            description: "Component subtree(s) to collect descendants from.",
        };

        attributes.componentType = {
            createComponentOfType: "text",
            description: "Component type of descendants to collect.",
            // A tag name, matched exactly (NAMES-1.1, D62); one written in
            // another case is corrected at load, with `doenet-w0197`, for
            // now (`correctAttributeNameCase` in `convertNormalizedDast.ts`).
            valueNamesComponentType: true,
        };

        attributes.asList = {
            createPrimitiveOfType: "boolean",
            createStateVariable: "asList",
            defaultValue: true,
            description:
                "Whether to render the items separated by commas (true) or with no separator (false).",
        };

        return attributes;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        // A collection's settings are its own (LISTS-2.3). The `hide`, `fixed`
        // and `disabled` written on a `<collect>` go to what it collects, so
        // its own are those it takes from where it is, and its own `hide`
        // (`$c.hide`, which a list form has) is not set.
        makeCollectionSettingsOwn(stateVariableDefinitions);
        stateVariableDefinitions.hide = {
            public: true,
            description:
                "Whether the collect itself is hidden; a `hide` written on it hides what it collects.",
            shadowingInstructions: { createComponentOfType: "boolean" },
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { hide: false } }),
        };

        stateVariableDefinitions.link = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { link: true } }),
        };

        stateVariableDefinitions.sourceComponentIdx = {
            // `partlyResolvedSourceIdx`: the component `from` names part of
            // the way, when the rest of its path names nothing now
            // (`$cc.S` while the case holding `S` is not active)
            additionalStateVariablesDefined: ["partlyResolvedSourceIdx"],
            returnDependencies: () => ({
                from: {
                    dependencyType: "attributeRefResolutions",
                    attributeName: "from",
                },
            }),
            definition({ dependencyValues }) {
                if (
                    dependencyValues.from?.length === 1 &&
                    dependencyValues.from[0].unresolvedPath === null
                ) {
                    return {
                        setValue: {
                            sourceComponentIdx:
                                dependencyValues.from[0].componentIdx,
                            partlyResolvedSourceIdx: null,
                        },
                    };
                } else {
                    const partlyResolvedSourceIdx =
                        dependencyValues.from?.length === 1 &&
                        dependencyValues.from[0].componentIdx != null &&
                        dependencyValues.from[0].componentIdx !== -1
                            ? dependencyValues.from[0].componentIdx
                            : null;
                    return {
                        setValue: {
                            sourceComponentIdx: null,
                            partlyResolvedSourceIdx,
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.sourceComponent = {
            stateVariablesDeterminingDependencies: ["sourceComponentIdx"],
            returnDependencies({ stateValues }) {
                if (stateValues.sourceComponentIdx != null) {
                    return {
                        sourceComponent: {
                            dependencyType: "componentIdentity",
                            componentIdx: stateValues.sourceComponentIdx,
                        },
                    };
                } else {
                    return {};
                }
            },
            definition: function ({ dependencyValues }) {
                let sourceComponent = null;
                if (dependencyValues.sourceComponent) {
                    sourceComponent = dependencyValues.sourceComponent;
                }

                return {
                    setValue: { sourceComponent },
                };
            },
        };

        stateVariableDefinitions.sourceInactive = {
            stateVariablesDeterminingDependencies: ["sourceComponent"],
            returnDependencies({ stateValues }) {
                if (stateValues.sourceComponent) {
                    return {
                        sourceIsInactiveCompositeReplacement: {
                            dependencyType: "stateVariable",
                            componentIdx:
                                stateValues.sourceComponent.componentIdx,
                            variableName: "isInactiveCompositeReplacement",
                        },
                    };
                } else {
                    return {};
                }
            },
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        sourceInactive: Boolean(
                            dependencyValues.sourceIsInactiveCompositeReplacement,
                        ),
                    },
                };
            },
        };

        stateVariableDefinitions.sourceName = {
            stateVariablesDeterminingDependencies: ["partlyResolvedSourceIdx"],
            returnDependencies: ({ stateValues }) => ({
                sourceComponent: {
                    dependencyType: "stateVariable",
                    variableName: "sourceComponent",
                },
                sourceInactive: {
                    dependencyType: "stateVariable",
                    variableName: "sourceInactive",
                },
                ...(stateValues.partlyResolvedSourceIdx != null
                    ? {
                          partlyResolvedSource: {
                              dependencyType: "componentIdentity",
                              componentIdx: stateValues.partlyResolvedSourceIdx,
                          },
                          // whether the composite's choice of what it
                          // makes, and an index in `from`, cannot change
                          contentDecidedByDoenetML: {
                              dependencyType: "contentDecidedByDoenetML",
                              componentIdx: stateValues.partlyResolvedSourceIdx,
                              pathOfAttribute: "from",
                          },
                      }
                    : {}),
            }),
            definition: function ({ dependencyValues, componentInfoObjects }) {
                if (dependencyValues.sourceInactive) {
                    // The source was made, and is now withheld, as the
                    // content of a case no longer active: what the composite
                    // makes changed, so it is missing by a value, an info,
                    // and collects nothing, as on a reload, which doesn't
                    // make it (DIAGNOSTICS-2.2, DIAGNOSTICS-2.6, #2506).
                    return {
                        setValue: { sourceName: "" },
                        conditionDiagnostics: [
                            codedDiagnostic({
                                type: "info",
                                code: "doenet-w0072",
                            }),
                        ],
                    };
                }
                if (dependencyValues.sourceComponent === null) {
                    // No source, or one `from` names nothing in, is what the
                    // DoenetML says, a warning. A source `from` names inside
                    // a composite, missing now because what the composite
                    // makes depends on values that can change (`$cc.S` while
                    // the case holding `S` is not active, with a condition
                    // from an input), is an info (DIAGNOSTICS-2.2). When what the
                    // composite makes cannot change (a case whose condition
                    // is `false`), it is decided by the DoenetML, a warning,
                    // whatever the values in it, or a reader's writes to
                    // them, do.
                    const partlyResolvedSource =
                        dependencyValues.partlyResolvedSource;
                    const missingFromValues =
                        partlyResolvedSource != null &&
                        componentInfoObjects.isCompositeComponent({
                            componentType: partlyResolvedSource.componentType,
                            includeNonStandard: false,
                        }) &&
                        dependencyValues.contentDecidedByDoenetML === false;
                    let diagnostic = codedDiagnostic({
                        type: levelFromSource(!missingFromValues),
                        code: "doenet-w0072",
                    });
                    return {
                        setValue: { sourceName: "" },
                        // gone when the source is found (B33)
                        conditionDiagnostics: [diagnostic],
                    };
                }
                return {
                    setValue: {
                        sourceName:
                            dependencyValues.sourceComponent.componentIdx,
                    },
                    conditionDiagnostics: [],
                };
            },
        };

        stateVariableDefinitions.componentTypeToCollect = {
            shadowVariable: true,
            returnDependencies: () => ({
                componentTypeAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "componentType",
                    variableNames: ["value"],
                },
                // whether `componentType` is written in the DoenetML: a
                // warning then, and an info when it comes from a value that
                // can change (DIAGNOSTICS-2.2)
                componentTypeDecidedByDoenetML: {
                    dependencyType: "decidedByDoenetML",
                    attributeNames: ["componentType"],
                },
            }),
            definition: function ({ dependencyValues, componentInfoObjects }) {
                let componentTypeToCollect = null;
                let diagnostics = [];

                if (dependencyValues.componentTypeAttr !== null) {
                    const cType =
                        dependencyValues.componentTypeAttr.stateValues.value;
                    // Matched exactly, as a tag is (NAMES-1.1, D62). One written
                    // in another case was corrected at load, with a warning;
                    // one that comes from a value that can change is not, and
                    // gets the suggestion.
                    const componentType =
                        componentInfoObjects.componentTypeAsWritten(cType);

                    if (componentType !== undefined) {
                        componentTypeToCollect = componentType;
                    } else {
                        const position =
                            dependencyValues.componentTypeAttr.position;
                        diagnostics.push(
                            codedDiagnostic({
                                type: levelFromSource(
                                    dependencyValues.componentTypeDecidedByDoenetML,
                                ),
                                code: "doenet-w0073",
                                args: {
                                    component: cType,
                                    ...suggestionArgs(
                                        nameDifferingOnlyInCase(
                                            cType,
                                            authoredComponentTypes(
                                                componentInfoObjects,
                                            ),
                                        ),
                                    ),
                                },
                                ...(position ? { position } : {}),
                            }),
                        );
                    }
                }

                return {
                    setValue: {
                        componentTypeToCollect,
                    },
                    // gone when the type is one (B33)
                    conditionDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.collectedComponents = {
            stateVariablesDeterminingDependencies: [
                "componentTypeToCollect",
                "sourceName",
            ],
            returnDependencies: function ({ stateValues }) {
                if (!stateValues.sourceName) {
                    return {};
                }

                let descendants = {
                    dependencyType: "descendant",
                    ancestorIdx: stateValues.sourceName,
                    componentTypes: [stateValues.componentTypeToCollect],
                    useReplacementsForComposites: true,
                    includeNonActiveChildren: true,
                    recurseToMatchedChildren: false,
                    // A list of maths is collected by `componentType="math"`,
                    // as the maths of the composite it replaced were.
                    matchListsByEntryType: true,
                    // A value reference drawn with nothing to read
                    // (`$l[$i]` with `i` past the end) is not collected:
                    // the copy made for it made no component. A list is
                    // collected as its entries, one item each.
                    variableNames: [
                        "valueMissing",
                        "numEntries",
                        "listEntryVariablePrefix",
                    ],
                    variablesOptional: true,
                };

                return {
                    descendants,
                    maxNumber: {
                        dependencyType: "stateVariable",
                        variableName: "maxNumber",
                    },
                    componentTypeToCollect: {
                        dependencyType: "stateVariable",
                        variableName: "componentTypeToCollect",
                    },
                };
            },
            definition: function ({ dependencyValues, componentInfoObjects }) {
                // console.log(`definition of collectedComponents for ${componentIdx}`)
                // console.log(dependencyValues)

                let collectedComponents = [];
                for (const {
                    componentIdx,
                    componentType,
                    stateValues = {},
                } of dependencyValues.descendants ?? []) {
                    if (stateValues.valueMissing) {
                        continue;
                    }
                    // A list collected by the type of its entries, not by
                    // its own type.
                    const byEntries =
                        stateValues.listEntryVariablePrefix !== undefined &&
                        !componentInfoObjects.isInheritedComponentType({
                            inheritedComponentType: componentType,
                            baseComponentType:
                                dependencyValues.componentTypeToCollect,
                        });
                    if (!byEntries) {
                        collectedComponents.push({
                            componentIdx,
                            componentType,
                        });
                        continue;
                    }
                    for (
                        let listInd = 0;
                        listInd < (stateValues.numEntries ?? 0);
                        listInd++
                    ) {
                        collectedComponents.push({
                            componentIdx,
                            componentType,
                            listInd,
                        });
                    }
                }

                if (
                    dependencyValues.maxNumber !== null &&
                    collectedComponents.length > dependencyValues.maxNumber
                ) {
                    let maxnum = Math.max(
                        0,
                        Math.floor(dependencyValues.maxNumber),
                    );
                    collectedComponents = collectedComponents.slice(0, maxnum);
                }

                return { setValue: { collectedComponents } };
            },
        };

        stateVariableDefinitions.readyToExpandWhenResolved = {
            returnDependencies: () => ({
                collectedComponents: {
                    dependencyType: "stateVariable",
                    variableName: "collectedComponents",
                },
                needsReplacementsUpdatedWhenStale: {
                    dependencyType: "stateVariable",
                    variableName: "needsReplacementsUpdatedWhenStale",
                },
            }),
            definition: () => ({
                setValue: { readyToExpandWhenResolved: true },
            }),
        };

        stateVariableDefinitions.needsReplacementsUpdatedWhenStale = {
            returnDependencies() {
                return {
                    collectedComponents: {
                        dependencyType: "stateVariable",
                        variableName: "collectedComponents",
                    },
                };
            },
            // the whole point of this state variable is to return updateReplacements
            // on mark stale
            markStale() {
                return { updateReplacements: true };
            },
            definition() {
                return {
                    setValue: { needsReplacementsUpdatedWhenStale: true },
                };
            },
        };

        // The number of items, what it collects (LISTS-2.3, D41 decision 2).
        stateVariableDefinitions.numItems = numItemsDefinition({
            variableName: "collectedComponents",
        });

        return stateVariableDefinitions;
    }

    static async createSerializedReplacements({
        component,
        components,
        workspace,
        componentInfoObjects,
        numComponentsForSource,
        publicAliasSubstitutions,
        nComponents,
    }) {
        // console.log(`create serialized replacements for ${component.componentIdx}`)
        // console.log(await component.stateValues.collectedComponents)

        let diagnostics = [];

        workspace.numReplacementsByCollected = [];
        workspace.collectedNames = [];
        workspace.replacementNamesByCollected = [];

        if (!(await component.stateValues.sourceComponent)) {
            return { replacements: [], diagnostics, nComponents };
        }

        let replacements = [];

        if (workspace.replacementsCreated === undefined) {
            workspace.replacementsCreated = 0;
        }

        // See the note in `Sort.js`: without a `stateIdInfo` these replacements
        // are keyed by `componentIdx`, a position in the build, which moves
        // whenever anything ahead of this `<collect>` does, so saved reader
        // state can land on the wrong one (Doenet/DoenetML#1944).
        const stateIdInfo = {
            prefix: `${component.stateId}|`,
            num: workspace.replacementsCreated,
        };

        let numReplacementsByCollected = [];
        let numReplacementsSoFar = 0;
        let replacementNamesByCollected = [];

        let compositeAttributesObj = this.createAttributesObject();

        let collectedComponents =
            await component.stateValues.collectedComponents;
        for (
            let collectedNum = 0;
            collectedNum < collectedComponents.length;
            collectedNum++
        ) {
            if (collectedComponents[collectedNum]) {
                let results = await this.createReplacementForCollected({
                    component,
                    collectedNum,
                    components,
                    numReplacementsSoFar,
                    componentInfoObjects,
                    compositeAttributesObj,
                    numComponentsForSource,
                    publicAliasSubstitutions,
                    nComponents,
                    stateIdInfo,
                });
                diagnostics.push(...results.diagnostics);
                nComponents = results.nComponents;

                let collectedReplacements = results.serializedReplacements;
                numReplacementsByCollected[collectedNum] =
                    collectedReplacements.length;
                numReplacementsSoFar += collectedReplacements.length;
                replacements.push(...collectedReplacements);
                replacementNamesByCollected[collectedNum] =
                    collectedReplacements.map((x) => x.componentIdx);
            } else {
                numReplacementsByCollected[collectedNum] = 0;
                replacementNamesByCollected[collectedNum] = [];
            }
        }

        workspace.numReplacementsByCollected = numReplacementsByCollected;
        workspace.collectedNames = collectedComponents.map(collectedKey);
        workspace.replacementNamesByCollected = replacementNamesByCollected;
        workspace.replacementsCreated = stateIdInfo.num;
        return { replacements, diagnostics, nComponents };
    }

    static async createReplacementForCollected({
        component,
        components,
        collectedNum,
        numReplacementsSoFar,
        componentInfoObjects,
        compositeAttributesObj,
        numComponentsForSource,
        publicAliasSubstitutions,
        stateIdInfo,
        nComponents,
    }) {
        // console.log(`create replacement for collected ${collectedNum}, ${numReplacementsSoFar}`)

        let diagnostics = [];

        let collectedObj = (await component.stateValues.collectedComponents)[
            collectedNum
        ];
        let collectedName = collectedObj.componentIdx;
        let collectedComponent = components[collectedName];

        let serializedReplacements = [];

        // since we delayed recalculating descendants,
        // it's possible that a collectedComponent no longer exists
        // but hasn't been removed from the state variable
        // In this case, skip
        if (!collectedComponent) {
            return {
                serializedReplacements,
                diagnostics,
            };
        }

        if (collectedObj.listInd !== undefined) {
            // An entry of a list component is referenced, as `$l[2]`.
            const res = listEntryReplacement({
                list: collectedComponent,
                listInd: collectedObj.listInd,
                nComponents,
                stateIdInfo,
            });
            serializedReplacements = [res.serializedComponent];
            nComponents = res.nComponents;
        } else {
            // a value reference drawn in what is searched is collected as a
            // component of its type (`ValueRef.serialize`)
            serializedReplacements = [
                await collectedComponent.serialize({
                    valueReferenceAsComponent: true,
                }),
            ];

            let res = createNewComponentIndices(
                serializedReplacements,
                nComponents,
                stateIdInfo,
            );
            serializedReplacements = res.components;
            nComponents = res.nComponents;
        }

        serializedReplacements = postProcessCopy({
            serializedComponents: serializedReplacements,
            componentIdx: component.componentIdx,
        });

        // The `<collect>`'s `styleNumber` fills in for a component that
        // sets none; it does not override one the component sets
        // (D29's container model, INHERITANCE-1.5).
        const collectedAttributes =
            component.attributes.styleNumber &&
            (await collectedSetsStyle(
                collectedComponent,
                collectedObj,
                components,
            ))
                ? Object.fromEntries(
                      Object.entries(component.attributes).filter(
                          ([name]) => name !== "styleNumber",
                      ),
                  )
                : component.attributes;

        for (let repl of serializedReplacements) {
            // add attributes
            if (!repl.attributes) {
                repl.attributes = {};
            }
            // A reference to an entry (`_copy`) takes any attribute, so it is
            // given only those the `<collect>` passes on, which its copy of
            // the entry then takes.
            const attributes =
                repl.componentType === "_copy"
                    ? Object.fromEntries(
                          Object.entries(collectedAttributes).filter(
                              ([, attribute]) =>
                                  attribute.type === "unresolved",
                          ),
                      )
                    : collectedAttributes;
            const res = convertUnresolvedAttributesForComponentType({
                attributes,
                componentType: repl.componentType,
                componentInfoObjects,
                compositeAttributesObj,
                nComponents,
                stateIdInfo,
            });

            const attributesFromComposite = res.attributes;
            nComponents = res.nComponents;
            Object.assign(repl.attributes, attributesFromComposite);
        }

        return {
            serializedReplacements,
            diagnostics,
            nComponents,
        };
    }

    static async calculateReplacementChanges({
        component,
        componentChanges,
        components,
        nComponents,
        workspace,
        componentInfoObjects,
        numComponentsForSource,
        publicAliasSubstitutions,
    }) {
        // console.log("Calculating replacement changes for " + component.componentIdx);
        // console.log((await component.stateValues.collectedComponents).map(x => x.componentIdx))
        // console.log(deepClone(workspace));
        // console.log(component.replacements.map(x => x.componentIdx))

        let diagnostics = [];

        let numReplacementsFoundSoFar = 0;

        if (workspace.replacementsCreated === undefined) {
            workspace.replacementsCreated = 0;
        }

        // Continues the counter `createSerializedReplacements` left behind, so
        // a replacement recreated here cannot be minted the id of one that is
        // still alive.
        const stateIdInfo = {
            prefix: `${component.stateId}|`,
            num: workspace.replacementsCreated,
        };

        workspace.numReplacementsByCollected = [
            ...workspace.numReplacementsByCollected,
        ];

        // adjust workspace variables by any replacements that were deleted
        for (
            let collectedNum = 0;
            collectedNum < workspace.numReplacementsByCollected.length;
            collectedNum++
        ) {
            let indsDeleted = [];
            for (let [ind, repName] of workspace.replacementNamesByCollected[
                collectedNum
            ].entries()) {
                if (
                    !component.replacements[numReplacementsFoundSoFar] ||
                    component.replacements[numReplacementsFoundSoFar]
                        .componentIdx !== repName
                ) {
                    indsDeleted.push(ind);
                } else {
                    numReplacementsFoundSoFar++;
                }
            }

            for (let ind of indsDeleted.reverse()) {
                workspace.replacementNamesByCollected[collectedNum].splice(
                    ind,
                    1,
                );
            }
            workspace.numReplacementsByCollected[collectedNum] -=
                indsDeleted.length;
        }

        let replacementChanges = [];

        let numReplacementsSoFar = 0;

        let numReplacementsByCollected = [];
        let replacementNamesByCollected = [];

        let collectedComponents =
            await component.stateValues.collectedComponents;
        let maxCollectedLength = Math.max(
            collectedComponents.length,
            workspace.numReplacementsByCollected.length,
        );

        let recreateRemaining = false;

        let compositeAttributesObj = this.createAttributesObject();

        for (
            let collectedNum = 0;
            collectedNum < maxCollectedLength;
            collectedNum++
        ) {
            let collected = collectedComponents[collectedNum];
            if (collected === undefined) {
                if (workspace.numReplacementsByCollected[collectedNum] > 0) {
                    if (!recreateRemaining) {
                        // since deleting replacement will shift the remaining replacements
                        // and change resulting names,
                        // delete all remaining and mark to be recreated

                        let numberReplacementsLeft =
                            workspace.numReplacementsByCollected
                                .slice(collectedNum)
                                .reduce((a, c) => a + c, 0);

                        if (numberReplacementsLeft > 0) {
                            let replacementInstruction = {
                                changeType: "delete",
                                changeTopLevelReplacements: true,
                                firstReplacementInd: numReplacementsSoFar,
                                numberReplacementsToDelete:
                                    numberReplacementsLeft,
                            };
                            replacementChanges.push(replacementInstruction);
                        }

                        recreateRemaining = true;

                        // since deleted remaining, change in workspace
                        // so that don't attempt to delete again
                        workspace.numReplacementsByCollected
                            .slice(collectedNum)
                            .forEach(
                                (v, i) =>
                                    (workspace.numReplacementsByCollected[i] =
                                        0),
                            );
                    }
                }

                numReplacementsByCollected[collectedNum] = 0;
                replacementNamesByCollected.push([]);

                continue;
            }

            let prevCollectedName = workspace.collectedNames[collectedNum];

            // check if collected has changed
            if (
                prevCollectedName === undefined ||
                collectedKey(collected) !== prevCollectedName ||
                recreateRemaining
            ) {
                let prevNumReplacements = 0;
                if (prevCollectedName !== undefined) {
                    prevNumReplacements =
                        workspace.numReplacementsByCollected[collectedNum];
                }

                let numReplacementsToDelete = prevNumReplacements;
                if (recreateRemaining) {
                    // already deleted old replacements
                    numReplacementsToDelete = 0;
                }

                let results = await this.recreateReplacements({
                    component,
                    collectedNum,
                    numReplacementsSoFar,
                    numReplacementsToDelete,
                    components,
                    nComponents,
                    componentInfoObjects,
                    compositeAttributesObj,
                    numComponentsForSource,
                    publicAliasSubstitutions,
                    stateIdInfo,
                });
                diagnostics.push(...results.diagnostics);
                nComponents = results.nComponents;

                numReplacementsSoFar += results.numReplacements;

                numReplacementsByCollected[collectedNum] =
                    results.numReplacements;

                let replacementInstruction = results.replacementInstruction;

                replacementNamesByCollected[collectedNum] =
                    replacementInstruction.serializedReplacements.map(
                        (x) => x.componentIdx,
                    );

                if (!recreateRemaining) {
                    if (results.numReplacements !== prevNumReplacements) {
                        // we changed the number of replacements which shifts remaining ones
                        // since names won't match, we need to delete
                        // all the remaining replacements and recreate them

                        let numberReplacementsLeft =
                            workspace.numReplacementsByCollected
                                .slice(collectedNum)
                                .reduce((a, c) => a + c, 0);

                        replacementInstruction.numberReplacementsToReplace =
                            numberReplacementsLeft;

                        recreateRemaining = true;

                        // since deleted remaining, change in workspace
                        // so that don't attempt to delete again
                        workspace.numReplacementsByCollected
                            .slice(collectedNum)
                            .forEach(
                                (v, i) =>
                                    (workspace.numReplacementsByCollected[i] =
                                        0),
                            );
                    }
                }

                replacementChanges.push(replacementInstruction);

                continue;
            }

            numReplacementsSoFar +=
                workspace.numReplacementsByCollected[collectedNum];
            numReplacementsByCollected[collectedNum] =
                workspace.numReplacementsByCollected[collectedNum];
            replacementNamesByCollected[collectedNum] =
                workspace.replacementNamesByCollected[collectedNum];
        }

        workspace.numReplacementsByCollected = numReplacementsByCollected;
        workspace.collectedNames = collectedComponents.map(collectedKey);
        workspace.replacementNamesByCollected = replacementNamesByCollected;
        workspace.replacementsCreated = stateIdInfo.num;

        return { replacementChanges, diagnostics, nComponents };
    }

    static async recreateReplacements({
        component,
        collectedNum,
        numReplacementsSoFar,
        numReplacementsToDelete,
        components,
        componentInfoObjects,
        compositeAttributesObj,
        numComponentsForSource,
        publicAliasSubstitutions,
        nComponents,
        stateIdInfo,
    }) {
        let diagnostics = [];

        let results = await this.createReplacementForCollected({
            component,
            collectedNum,
            components,
            numReplacementsSoFar,
            componentInfoObjects,
            compositeAttributesObj,
            numComponentsForSource,
            publicAliasSubstitutions,
            nComponents,
            stateIdInfo,
        });
        diagnostics.push(...results.diagnostics);
        nComponents = results.nComponents;

        let newSerializedChildren = results.serializedReplacements;

        let replacementInstruction = {
            changeType: "add",
            changeTopLevelReplacements: true,
            firstReplacementInd: numReplacementsSoFar,
            numberReplacementsToReplace: numReplacementsToDelete,
            serializedReplacements: newSerializedChildren,
        };

        return {
            numReplacements: newSerializedChildren.length,
            replacementInstruction,
            diagnostics,
            nComponents,
        };
    }
}

/**
 * Whether what a `<collect>` collects sets its own style, which the
 * collect's `styleNumber` then does not override (D29's container model,
 * INHERITANCE-1.5).
 *
 * An entry of a list (`listInd`) sets one when its source or its list does
 * (`entryPresentation`, the list's `styleNumber`). Its source's style counts
 * even when the source has it from where it sits, since the entry carries
 * it wherever it is copied (`$pl[1]`). Any other component sets one when
 * it, or the component it shadows (`$A`, `<point extend="$A"/>`),
 * has a `styleNumber` attribute whose value is not a default: that is the
 * style its copy takes. A style it has only from where it sits
 * (`<graph styleNumber="4">`) is not one: its copy, made elsewhere, would not
 * have it, so the collect's fills in. It is read when the replacement is
 * made.
 */
async function collectedSetsStyle(
    collectedComponent,
    collectedObj,
    components,
) {
    if (collectedObj.listInd !== undefined) {
        const entryPresentation =
            await collectedComponent.stateValues.entryPresentation;
        if (
            entryPresentation?.[collectedObj.listInd]?.styleNumber !== undefined
        ) {
            return true;
        }
    }
    const visited = new Set();
    let comp = collectedComponent;
    while (comp && !visited.has(comp.componentIdx)) {
        visited.add(comp.componentIdx);
        const attribute = comp.attributes?.styleNumber;
        // The attribute's value is read from its component, or from the
        // variable it references (`variableRef`), as the style of an entry
        // of a list does (`<point extend="$l[1]"/>`). A default there, as
        // for an entry neither the list nor its source sets a style for,
        // sets none.
        if (attribute?.component) {
            const variable =
                attribute.component.state[
                    attribute.component.constructor.stateVariableToBeShadowed ??
                        "value"
                ];
            return !(variable && (await variableUsedDefault(variable)));
        }
        if (attribute?.type === "variableRef") {
            return !(await referencedVariableUsedDefault(
                components[attribute.componentIdx],
                attribute.stateVariable,
            ));
        }
        if (attribute && attribute.type !== "unresolved") {
            return true;
        }
        if (!comp.shadows || comp.shadows.propVariable) {
            return false;
        }
        comp = components[comp.shadows.componentIdx];
    }
    return false;
}

async function variableUsedDefault(variable) {
    await variable.value;
    return Boolean(variable.usedDefault);
}

/**
 * Whether `stateVariable` of `component` holds a default. An entry of an
 * array not read yet (`entryStyleNumber2`) has no variable of its own, so
 * it is read from the array (`usedDefaultByArrayKey`).
 */
async function referencedVariableUsedDefault(component, stateVariable) {
    if (!component) {
        return false;
    }
    const variable = component.state[stateVariable];
    if (variable) {
        return variableUsedDefault(variable);
    }
    const arrayEntryPrefix = Object.keys(component.arrayEntryPrefixes ?? {})
        .sort((a, b) => b.length - a.length)
        .find((prefix) => stateVariable.startsWith(prefix));
    if (arrayEntryPrefix === undefined) {
        return false;
    }
    const array =
        component.state[component.arrayEntryPrefixes[arrayEntryPrefix]];
    await array.value;
    const arrayKeys = array.getArrayKeysFromVarName({
        arrayEntryPrefix,
        varEnding: stateVariable.slice(arrayEntryPrefix.length),
        numDimensions: array.numDimensions,
    });
    return (
        arrayKeys.length > 0 &&
        arrayKeys.every((arrayKey) => array.usedDefaultByArrayKey?.[arrayKey])
    );
}
