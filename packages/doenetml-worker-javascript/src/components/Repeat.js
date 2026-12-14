import {
    makeCollectionSettingsOwn,
    numItemsDefinition,
} from "../utils/numItems";
import { iterationAliasNames, iterationDummies } from "../utils/repeatAliases";
import CompositeComponent from "./abstract/CompositeComponent";
import { instanceOfAttribute } from "../utils/indexInstances";
import { deepClone } from "@doenet/utils";
import {
    gatherVariantComponents,
    setUpVariantSeedAndRng,
    variantDescendantComponentTypes,
} from "../utils/variants";
import {
    addSource,
    convertUnresolvedAttributesForComponentType,
    unwrapSource,
} from "../utils/dast/convertNormalizedDast";
import { createNewComponentIndices } from "../utils/componentIndices";
import { isWrapperOfSeveral } from "../utils/wrappers";
import { reorderErrorReplacements } from "../utils/reorderErrors";
import { authoredOfLiteral, literalWithValue } from "../utils/literalAttribute";
import {
    holdAttributeComponentAt,
    listTypeAsWritten,
    holdUnresolvedAttributeAt,
    valueAsWritten,
    heldValueAsWritten,
} from "../utils/heldChoiceAttribute";
export default class Repeat extends CompositeComponent {
    static componentType = "repeat";

    // A collection: its attributes are not properties (LISTS-2.3).
    static attributesAreProperties = false;

    // Its replacements are a list, whatever its `asList`, which says only
    // how they are shown: in a `<math>` its iterations are separate entries
    // (LISTS-2.9, LISTS-1.1).
    static replacementsAreAList = true;

    static componentDocs = {
        summary: "Repeats template content for each item in a source",
    };
    static takesIndex = true;

    static allowInSchemaAnywhere = true;

    static createsVariants = true;

    static includeBlankStringChildren = true;

    static stateVariableToEvaluateAfterReplacements =
        "readyToExpandWhenResolved";

    // Since we add components with names into the `for` attribute
    // (which cannot be done with DoenetML)
    // we need to add the `for` attribute to the resolver
    static addAttributeToResolver = "for";

    static keepChildrenSerialized({ serializedComponent }) {
        return templateChildIndices(serializedComponent);
    }

    // since don't have child groups, tell schema about children here
    static additionalSchemaChildren = ["_base"];

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.valueName = {
            createPrimitiveOfType: "string",
            createStateVariable: "valueName",
            defaultValue: null,
            description:
                "Name to bind the current item to inside the repeat template.",
        };

        attributes.indexName = {
            createPrimitiveOfType: "string",
            createStateVariable: "indexName",
            defaultValue: null,
            description:
                "Name to bind the current 1-based index to inside the repeat template.",
        };

        attributes.for = {
            createComponentOfType: "group",
            description:
                "The items to iterate over, all of one type. A list is one item per entry; anything holding several components is one item.",
        };

        attributes.type = {
            createPrimitiveOfType: "string",
            description:
                "The type of the text written in `for`: math (the default), number, text or boolean. When written, every item of `for` must be of this type, with math, number and integer counting as one type.",
        };

        attributes.isResponse = {
            leaveRaw: true,
            description:
                "Whether the generated repeats should be treated as responses for assessment.",
        };
        attributes.isPotentialResponse = {
            leaveRaw: true,
            excludeFromSchema: true,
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

        // A collection's settings are its own (LISTS-2.3).
        makeCollectionSettingsOwn(stateVariableDefinitions);

        stateVariableDefinitions.sourcesComponentIdx = {
            returnDependencies: () => ({
                forAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "for",
                },
            }),
            definition({ dependencyValues }) {
                let sourcesComponentIdx = null;
                if (dependencyValues.forAttr) {
                    sourcesComponentIdx = dependencyValues.forAttr.componentIdx;
                }
                return { setValue: { sourcesComponentIdx } };
            },
        };

        stateVariableDefinitions.numIterates = {
            additionalStateVariablesDefined: ["sourcesChildIndices"],
            stateVariablesDeterminingDependencies: ["sourcesComponentIdx"],
            returnDependencies: ({ stateValues }) => {
                if (stateValues.sourcesComponentIdx != null) {
                    return {
                        sources: {
                            dependencyType: "replacement",
                            compositeIdx: stateValues.sourcesComponentIdx,
                            recursive: true,
                            recurseNonStandardComposites: true,
                            // A wrapper holding several components (a
                            // `<group>`, an iteration, a pick, a case) is one
                            // item; one holding one stands for it (REPEATS-2.1).
                            wrappersOfSeveralAsItems: true,
                            // how many entries a list component among the
                            // sources has (`ValueListComponent`)
                            variableNames: ["numEntries"],
                            variablesOptional: true,
                        },
                    };
                } else {
                    return {};
                }
            },
            definition: function ({ dependencyValues }) {
                if (dependencyValues.sources) {
                    const nonBlankSources = dependencyValues.sources.filter(
                        (s) => typeof s !== "string" || s.trim() !== "",
                    );

                    // A list component among the sources is one item per
                    // entry.
                    let sourcesChildIndices = nonBlankSources.flatMap((x) =>
                        x.stateValues?.numEntries !== undefined
                            ? [...Array(x.stateValues.numEntries).keys()].map(
                                  (entryInd) =>
                                      listEntrySource(x.componentIdx, entryInd),
                              )
                            : [x.componentIdx],
                    );
                    let numIterates = sourcesChildIndices.length;

                    return {
                        setValue: {
                            numIterates,
                            sourcesChildIndices,
                        },
                    };
                } else {
                    return {
                        setValue: { numIterates: 0, sourcesChildIndices: [] },
                    };
                }
            },
        };

        stateVariableDefinitions.serializedChildren = {
            additionalStateVariablesDefined: ["valueDummies", "indexDummies"],
            returnDependencies: () => ({
                serializedChildren: {
                    dependencyType: "serializedChildren",
                    doNotProxy: true,
                },
            }),
            definition: function ({ dependencyValues }) {
                // the placeholders of every `_repeatSetup`, the source's and a
                // copy's (#2211)
                const { valueDummies, indexDummies } = iterationDummies(
                    dependencyValues.serializedChildren,
                );

                const serializedChildren =
                    dependencyValues.serializedChildren.filter(
                        (child) => child.componentType !== "_repeatSetup",
                    );

                // Trim of leading whitespace
                if (serializedChildren.length > 0) {
                    if (typeof serializedChildren[0] === "string") {
                        const trimmed = serializedChildren[0].trimStart();
                        if (trimmed.length > 0) {
                            serializedChildren[0] = trimmed;
                        } else {
                            serializedChildren.splice(0, 1);
                        }
                    }
                }
                // Trim of trailing whitespace
                const n = serializedChildren.length;
                if (n > 0) {
                    if (typeof serializedChildren[n - 1] === "string") {
                        const trimmed = serializedChildren[n - 1].trimEnd();
                        if (trimmed.length > 0) {
                            serializedChildren[n - 1] = trimmed;
                        } else {
                            serializedChildren.pop();
                        }
                    }
                }

                return {
                    setValue: {
                        serializedChildren,
                        valueDummies,
                        indexDummies,
                    },
                };
            },
        };

        stateVariableDefinitions.readyToExpandWhenResolved = {
            returnDependencies: () => ({
                numIterates: {
                    dependencyType: "stateVariable",
                    variableName: "numIterates",
                },
            }),
            // when this state variable is marked stale
            // it indicates we should update replacement
            // For this to work, must get value in replacement functions
            // so that the variable is marked fresh
            markStale: () => ({ updateReplacements: true }),
            definition: function () {
                return { setValue: { readyToExpandWhenResolved: true } };
            },
        };

        stateVariableDefinitions.isVariantComponent = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { isVariantComponent: true } }),
        };

        stateVariableDefinitions.generatedVariantInfo = {
            returnDependencies: ({
                sharedParameters,
                componentInfoObjects,
            }) => ({
                variantSeed: {
                    dependencyType: "value",
                    value: sharedParameters.variantSeed,
                },
                variantDescendants: {
                    dependencyType: "descendant",
                    componentTypes:
                        variantDescendantComponentTypes(componentInfoObjects),
                    variableNames: [
                        "isVariantComponent",
                        "generatedVariantInfo",
                    ],
                    useReplacementsForComposites: true,
                    recurseToMatchedChildren: false,
                    variablesOptional: true,
                    includeNonActiveChildren: true,
                    ignoreReplacementsOfEncounteredComposites: true,
                },
            }),
            definition({ dependencyValues, componentIdx }) {
                let generatedVariantInfo = {
                    seed: dependencyValues.variantSeed,
                    meta: {
                        createdBy: componentIdx,
                    },
                };

                let subvariants = (generatedVariantInfo.subvariants = []);
                for (let descendant of dependencyValues.variantDescendants) {
                    if (descendant.stateValues.isVariantComponent) {
                        subvariants.push(
                            descendant.stateValues.generatedVariantInfo,
                        );
                    } else if (descendant.stateValues.generatedVariantInfo) {
                        subvariants.push(
                            ...descendant.stateValues.generatedVariantInfo
                                .subvariants,
                        );
                    }
                }

                return {
                    setValue: {
                        generatedVariantInfo,
                    },
                };
            },
        };

        // The number of items, its iterations (LISTS-2.3).
        stateVariableDefinitions.numItems = numItemsDefinition({
            variableName: "numIterates",
            count: (numIterates) => numIterates ?? 0,
        });

        return stateVariableDefinitions;
    }

    static async createSerializedReplacements({
        component,
        components,
        nComponents,
        workspace,
        componentInfoObjects,
        isUpdate = false,
    }) {
        // console.log(`create serialized replacements for ${component.componentIdx}`);

        let diagnostics = [];

        // A `for` not of one type, decided at load (REPEATS-2.1): the error, in
        // place of the iterations.
        const errorResult = reorderErrorReplacements({
            component,
            nComponents,
        });
        if (errorResult) {
            workspace.lastReplacementParameters = {
                sourcesChildIndices: [],
                sourcesOfReplacements: [],
                numIterates: 0,
                replacementsToWithhold: 0,
                withheldSubstitutionChildNames: [],
            };
            return errorResult;
        }

        if (workspace.replacementsCreated === undefined) {
            workspace.replacementsCreated = 0;
        }

        const numIterates = await component.stateValues.numIterates;
        const sourcesChildIndices =
            await component.stateValues.sourcesChildIndices;

        workspace.lastReplacementParameters = {
            sourcesChildIndices,
            sourcesOfReplacements: sourcesChildIndices.slice(0, numIterates),
            numIterates,
            replacementsToWithhold: 0,
            withheldSubstitutionChildNames: [],
        };

        let replacements = [];

        for (let iter = 0; iter < numIterates; iter++) {
            const res = await this.replacementForIter({
                component,
                iter,
                componentInfoObjects,
                components,
                nComponents,
                isUpdate,
                workspace,
            });
            replacements.push(...res.replacements);
            diagnostics.push(...res.diagnostics);
            nComponents = res.nComponents;
        }

        return { replacements, diagnostics, nComponents };
    }

    static async replacementForIter({
        component,
        iter,
        componentInfoObjects,
        components,
        isUpdate = false,
        nComponents,
        workspace,
    }) {
        let diagnostics = [];

        let replacements = [
            {
                type: "serialized",
                componentType: "group",
                componentIdx: 0, // will be replaced, below
                attributes: {},
                doenetAttributes: {},
                state: {},
                children: deepClone(
                    await component.stateValues.serializedChildren,
                ),
            },
        ];

        const stateIdInfo = {
            prefix: `${component.stateId}|`,
            num: workspace.replacementsCreated,
        };

        const idxResult = createNewComponentIndices(
            replacements,
            nComponents,
            stateIdInfo,
        );
        replacements = idxResult.components;
        nComponents = idxResult.nComponents;

        let compositeAttributesObj = this.createAttributesObject();

        // pass isResponse and isPotentialResponse to replacements
        // (only isResponse and isPotentialResponse will be copied, as they are only attributes with leaveRaw)

        const res = convertUnresolvedAttributesForComponentType({
            attributes: component.attributes,
            componentType: replacements[0].componentType,
            componentInfoObjects,
            compositeAttributesObj,
            nComponents,
            stateIdInfo,
        });

        const attributesFromComposite = res.attributes;
        nComponents = res.nComponents;

        Object.assign(replacements[0].attributes, attributesFromComposite);

        const aliasResult = await addAndLinkAliasComponents(
            replacements[0],
            component,
            iter,
            nComponents,
            stateIdInfo,
            components,
        );

        replacements[0] = aliasResult.replacement;

        // What made the iteration, for the warning of an index after it. An
        // index after the iteration passes to its content when that is one
        // component, and otherwise names nothing, as the resolver decides
        // from its children (NAMES-1.3, `IndexKind::of_content`).
        replacements[0].attributes._instanceOf = instanceOfAttribute(
            component.componentType,
        );
        nComponents = aliasResult.nComponents;

        // only for a `copyWithState`: a `copy` makes its iterations as
        // written, with its own random choices (COPIES-1.1)
        if (
            component.unlinkedCopySource &&
            !component.unlinkedCopyWithoutReaderState &&
            !isUpdate
        ) {
            await copyStateFromUnlinkedSource({
                components,
                component,
                iterateNumber: iter,
                replacement: replacements[0],
                componentInfoObjects,
            });
        }

        workspace.replacementsCreated = stateIdInfo.num;

        return { replacements, diagnostics, nComponents };
    }

    static async calculateReplacementChanges({
        component,
        components,
        workspace,
        componentInfoObjects,
        nComponents,
    }) {
        // console.log(`calculate replacement changes for ${component.componentIdx}`)

        let diagnostics = [];

        if (component.doenetAttributes?.reorderErrorAtLoad) {
            // the error, which does not change
            return { replacementChanges: [], diagnostics, nComponents };
        }

        let replacementChanges = [];

        let lrp = workspace.lastReplacementParameters;
        let recreateReplacements = false;

        let numIterates = await component.stateValues.numIterates;
        let sourcesChildIndices =
            await component.stateValues.sourcesChildIndices;

        let allSameChildSubstitutionNames = true;

        if (lrp.numIterates === undefined) {
            recreateReplacements = true;
        } else {
            let currentNIters = numIterates;
            let prevNIters = lrp.numIterates;
            if (currentNIters !== prevNIters) {
                allSameChildSubstitutionNames = false;
            }
            // Each replacement's `valueName` points at the source it was
            // created for, so compare every replacement that will be shown,
            // including withheld ones about to be shown again.
            let numToCompare = Math.min(
                currentNIters,
                lrp.sourcesOfReplacements.length,
            );
            for (let ind = 0; ind < numToCompare; ind++) {
                if (
                    sourcesChildIndices[ind] != lrp.sourcesOfReplacements[ind]
                ) {
                    recreateReplacements = true;
                    allSameChildSubstitutionNames = false;
                    break;
                }
            }
        }

        if (allSameChildSubstitutionNames) {
            // if all childSubstitutionNames are unchanged, don't do anything
            return { replacementChanges: [], diagnostics, nComponents };
        }

        if (recreateReplacements) {
            let replacementResults = await this.createSerializedReplacements({
                component,
                components,
                workspace,
                componentInfoObjects,
                nComponents,
                isUpdate: true,
            });

            let newSerializedReplacements = replacementResults.replacements;
            diagnostics.push(...replacementResults.diagnostics);
            nComponents = replacementResults.nComponents;

            let replacementInstruction = {
                changeType: "add",
                changeTopLevelReplacements: true,
                firstReplacementInd: 0,
                numberReplacementsToReplace: component.replacements.length,
                serializedReplacements: newSerializedReplacements,
                replacementsToWithhold: 0,
            };

            replacementChanges.push(replacementInstruction);

            workspace.lastReplacementParameters = {
                sourcesChildIndices,
                sourcesOfReplacements: sourcesChildIndices.slice(
                    0,
                    numIterates,
                ),
                numIterates,
                replacementsToWithhold: 0,
                withheldSubstitutionChildNames: [],
            };

            return { replacementChanges, diagnostics, nComponents };
        }

        let currentNumIterates = await component.stateValues.numIterates;
        let prevNumIterates = lrp.numIterates;
        let newReplacementsToWithhold = 0;
        let currentReplacementsToWithhold = component.replacementsToWithhold;
        if (!currentReplacementsToWithhold) {
            currentReplacementsToWithhold = 0;
        }
        let withheldSubstitutionChildNames = lrp.withheldSubstitutionChildNames;
        let sourcesOfReplacements = [...lrp.sourcesOfReplacements];

        // Check if any previous substitution child names
        // or any previously withheld child names
        // correspond to components that are now deleted

        let foundDeletedSourcesChild = false;
        if (currentNumIterates < prevNumIterates) {
            for (let ind = currentNumIterates; ind < prevNumIterates; ind++) {
                if (
                    components[
                        sourceComponentIdx(lrp.sourcesChildIndices[ind])
                    ] === undefined
                ) {
                    foundDeletedSourcesChild = true;
                }
            }

            if (!foundDeletedSourcesChild) {
                // check if any of the previously withheld substitutionChildNames are deleted
                for (let name of lrp.withheldSubstitutionChildNames) {
                    if (components[sourceComponentIdx(name)] === undefined) {
                        foundDeletedSourcesChild = true;
                    }
                }
            }
        }

        if (foundDeletedSourcesChild) {
            // delete all the extra replacements
            let firstReplacementToDelete = Math.min(
                currentNumIterates,
                prevNumIterates,
            );
            let numberReplacementsToDelete =
                component.replacements.length - firstReplacementToDelete;
            let replacementInstruction = {
                changeType: "delete",
                changeTopLevelReplacements: true,
                firstReplacementInd: firstReplacementToDelete,
                numberReplacementsToDelete,
                replacementsToWithhold: 0,
            };
            replacementChanges.push(replacementInstruction);

            withheldSubstitutionChildNames = [];
            sourcesOfReplacements = sourcesOfReplacements.slice(
                0,
                firstReplacementToDelete,
            );
            currentReplacementsToWithhold = 0;
        }

        // if have fewer iterates than before
        // mark old replacements as hidden
        // unless one of the former sources child names does not exist
        if (currentNumIterates < prevNumIterates) {
            if (!foundDeletedSourcesChild) {
                newReplacementsToWithhold =
                    component.replacements.length - currentNumIterates;

                let replacementInstruction = {
                    changeType: "changeReplacementsToWithhold",
                    replacementsToWithhold: newReplacementsToWithhold,
                };
                replacementChanges.push(replacementInstruction);

                let withheldNames = lrp.withheldSubstitutionChildNames;
                if (withheldNames) {
                    withheldNames = [...withheldNames];
                } else {
                    withheldNames = [];
                }
                withheldNames = new Set([
                    ...lrp.sourcesChildIndices.slice(currentNumIterates),
                    ...withheldNames,
                ]);

                withheldSubstitutionChildNames = withheldNames;
            }
        } else if (currentNumIterates > prevNumIterates) {
            let numReplacementsToAdd = currentNumIterates - prevNumIterates;

            if (currentReplacementsToWithhold > 0) {
                if (currentReplacementsToWithhold >= numReplacementsToAdd) {
                    newReplacementsToWithhold =
                        currentReplacementsToWithhold - numReplacementsToAdd;
                    numReplacementsToAdd = 0;

                    let replacementInstruction = {
                        changeType: "changeReplacementsToWithhold",
                        replacementsToWithhold: newReplacementsToWithhold,
                    };
                    replacementChanges.push(replacementInstruction);
                } else {
                    numReplacementsToAdd -= currentReplacementsToWithhold;
                    prevNumIterates += currentReplacementsToWithhold;
                    newReplacementsToWithhold = 0;
                    // don't need to send changedReplacementsToWithhold instructions
                    // since will send add instructions,
                    // which will also recalculate replacements in parent
                }
            }

            if (numReplacementsToAdd > 0) {
                let replacements = [];

                for (
                    let iter = prevNumIterates;
                    iter < currentNumIterates;
                    iter++
                ) {
                    let res = await this.replacementForIter({
                        component,
                        iter,
                        componentInfoObjects,
                        components,
                        isUpdate: true,
                        nComponents,
                        workspace,
                    });
                    replacements.push(...res.replacements);
                    diagnostics.push(...res.diagnostics);
                    nComponents = res.nComponents;
                    sourcesOfReplacements[iter] = sourcesChildIndices[iter];
                }

                let replacementInstruction = {
                    changeType: "add",
                    changeTopLevelReplacements: true,
                    firstReplacementInd: prevNumIterates,
                    serializedReplacements: replacements,
                    replacementsToWithhold: 0,
                };
                replacementChanges.push(replacementInstruction);
            }
        }

        workspace.lastReplacementParameters = {
            sourcesChildIndices,
            sourcesOfReplacements,
            numIterates,
            replacementsToWithhold: newReplacementsToWithhold,
            withheldSubstitutionChildNames,
        };

        return { replacementChanges, diagnostics, nComponents };
    }

    static setUpVariant({ serializedComponent, sharedParameters }) {
        // The subvariants of a repeat's variant are those of its iteration
        // groups, which its template does not hold, so they are not handed
        // to the template's random components: its first one would be given
        // the variant of the first iteration's group, in every iteration.
        // The seed alone makes the iterations again, as it made them.
        setUpVariantSeedAndRng({
            serializedComponent,
            sharedParameters,
            useSubpartVariantRng: true,
        });
    }

    static determineNumberOfUniqueVariants({
        serializedComponent,
        componentInfoObjects,
        infoDiagnostics,
    }) {
        let numVariants = serializedComponent.variants?.numVariants;

        if (numVariants !== undefined) {
            return { success: true, numVariants };
        }

        let descendantVariantComponents = gatherVariantComponents({
            serializedComponents: serializedComponent.children,
            componentInfoObjects,
        });

        let numVariantsByDescendant = [];
        for (let descendant of descendantVariantComponents) {
            let descendantClass =
                componentInfoObjects.allComponentClasses[
                    descendant.componentType
                ];
            let result = descendantClass.determineNumberOfUniqueVariants({
                serializedComponent: descendant,
                componentInfoObjects,
                infoDiagnostics,
            });
            if (!result.success) {
                return { success: false };
            }
            numVariantsByDescendant.push(result.numVariants);
        }

        if (numVariantsByDescendant.every((x) => x === 1)) {
            // we have no extra variants created by our descendants,
            // so will have a single variant even if don't know how many times we are repeated
            serializedComponent.variants.numVariants = 1;

            return {
                success: true,
                numVariants: 1,
            };
        }

        return { success: false };
    }

    static getUniqueVariant({
        serializedComponent,
        variantIndex,
        componentInfoObjects,
    }) {
        let numVariants = serializedComponent.variants?.numVariants;
        if (numVariants === undefined) {
            return { success: false };
        }

        if (
            !Number.isInteger(variantIndex) ||
            variantIndex < 1 ||
            variantIndex > numVariants
        ) {
            return { success: false };
        }

        // so far, only have case where don't have any variants
        // so variantIndex will be one and we don't have subvariants

        let desiredVariant = { index: variantIndex };
        return { success: true, desiredVariant };
    }

    addOwnPotentialRendererTypes(rendererTypes, visited) {
        super.addOwnPotentialRendererTypes(rendererTypes, visited);

        this.addPotentialRendererTypesFromSerializedChildren(rendererTypes);
    }
}

// If a repeat is a `copyWithState` of another repeat (an unlinked copy that
// carries its source's state; a `copy` does not, COPIES-1.2),
// then when its replacements are created,
// they should be initialized with the current state
// of the original repeat's replacements.
// For example, if the original repeat has points that were
// moved before a snapshot was taken, the snapshot should
// be initialized with the the moved points.
export async function copyStateFromUnlinkedSource({
    components,
    component,
    iterateNumber,
    replacement,
    componentInfoObjects,
}) {
    // A safeguard: the source may not be made now, as a repeat in a case
    // not shown when a saved document is loaded again. A `copyWithState` of
    // a repeat reached through a case is an error when the document loads
    // (REFERENCES-2.2), so no document is known to reach this now.
    let sourceGroup =
        components[component.unlinkedCopySource]?.replacements?.[iterateNumber];

    if (sourceGroup) {
        let serializedSourceGroup = await sourceGroup.serialize({
            copyAll: true,
            copyVariants: true,
            copyPrimaryEssential: true,
            copyEssentialState: true,
        });

        await copyStateFromUnlinkedSourceSub({
            replacements: replacement.children,
            sources: serializedSourceGroup.children,
            components,
            componentInfoObjects,
        });

        // The iteration also takes the variant the source's iteration
        // generated, so that it hands its random descendants their
        // variants (as the random children added to a copy in the template)
        // rather than having them draw again from its seed, which gives the
        // same values only if they draw in the same order.
        let desiredVariant = serializedSourceGroup.variants?.desiredVariant;
        if (desiredVariant) {
            // A random child added to the copy in its template
            // (`<repeat copy="$r"><selectFromSequence/></repeat>`) follows
            // the copied children and gets none of the variant's subvariants,
            // so it would draw first from the source iteration's seed and get
            // the value a random component directly in the source's template
            // draws: the value copied into the iteration, unless the source's
            // random components are inside, say, a `<group>`, which draws
            // from that seed instead.
            // The iteration draws from a seed of its own instead, made from
            // the source's so that it is the same for a given variant, as an
            // unlinked `<group copy>` does (`addChildrenFromComposite`). The
            // copied children keep their values, as each was given its
            // source's variant, above.
            if (
                desiredVariant.seed !== undefined &&
                gatherVariantComponents({
                    // it marks what it gathers, which is left to the setup
                    serializedComponents: deepClone(
                        replacement.children.slice(
                            serializedSourceGroup.children.length,
                        ),
                    ),
                    componentInfoObjects,
                }).length > 0
            ) {
                desiredVariant = {
                    ...desiredVariant,
                    seed: `${desiredVariant.seed}c`,
                };
            }
            replacement.variants = { ...replacement.variants, desiredVariant };
        }
    }
}

// A copy can have more children than its source: children written inside
// `<repeat copy="$r">` follow the copied template and have no source.
// With `copyVariants` false, as for the components in an attribute and their
// descendants, no component takes its source's variant: see below.
async function copyStateFromUnlinkedSourceSub({
    replacements,
    sources,
    copyVariants = true,
    components,
    componentInfoObjects,
}) {
    for (let [i, repl] of replacements.entries()) {
        let src = sources[i];

        if (
            typeof repl === "object" &&
            typeof src === "object" &&
            repl.componentType === src.componentType
        ) {
            repl.state = src.state;
            // with what the source was made with, so that a `copy` of the
            // replacement starts as the source was written, not with the
            // state carried (`initialEssentialState`, COPIES-1.1)
            for (const field of [
                "initialEssentialState",
                "authoredPrimitiveChildren",
            ]) {
                if (src[field] !== undefined) {
                    repl[field] = src[field];
                } else {
                    delete repl[field];
                }
            }

            // A random component makes its choices from its variant, not its
            // state, so each takes the variant of its source. The copy's
            // seed alone does not always make the same choices: a
            // `<repeat for>` can draw from it differently than its copy.
            if (copyVariants && src.variants?.desiredVariant) {
                repl.variants = {
                    ...repl.variants,
                    desiredVariant: src.variants.desiredVariant,
                };
            }

            if (repl.children && src.children) {
                await copyStateFromUnlinkedSourceSub({
                    replacements: repl.children,
                    sources: src.children,
                    copyVariants,
                    components,
                    componentInfoObjects,
                });
            }

            for (let attrName in repl.attributes) {
                if (repl.attributes[attrName].keepSourceIterationValue) {
                    await holdAtSourceIterationValue({
                        repl,
                        src,
                        attrName,
                        components,
                        componentInfoObjects,
                    });
                    continue;
                }
                if (
                    repl.attributes[attrName].component &&
                    src.attributes[attrName]?.component
                ) {
                    // An attribute's component, such as the group a nested
                    // `<repeat for>` makes of its `for`, is set up before the
                    // component's children and draws the first seed from the
                    // component's seed, which the component took from its
                    // source. Given its source's seed, it would draw nothing,
                    // and each iteration of the nested repeat would draw the
                    // seed the one before it drew in the source. Left to
                    // draw, it draws its source's seed.
                    await copyStateFromUnlinkedSourceSub({
                        replacements: [repl.attributes[attrName].component],
                        sources: [src.attributes[attrName].component],
                        copyVariants: false,
                        components,
                        componentInfoObjects,
                    });
                } else if (
                    repl.attributes[attrName].type === "literal" &&
                    ("value" in repl.attributes[attrName] ||
                        repl.attributes[attrName].componentType === "point") &&
                    src.attributes[attrName]?.type === "literal" &&
                    "value" in src.attributes[attrName]
                ) {
                    // A literal held as its value (a boolean, or an attribute
                    // written with no value) takes the value the source's
                    // literal has now, with a reader's write over it, as the
                    // essential state of the attribute component it stands
                    // for was taken. So does a point written as numbers
                    // (`anchor="(1,2)"`): its point kept a write in the
                    // essential state of its coordinates. A literal written
                    // as text is not: the component kept a write in its text
                    // child, not its state.
                    // What the author wrote is kept (`authored`), for a
                    // `copy` of the replacement (COPIES-1.1).
                    repl.attributes[attrName] = {
                        ...literalWithValue(
                            repl.attributes[attrName],
                            src.attributes[attrName].value,
                        ),
                        authored:
                            src.attributes[attrName].authored ??
                            authoredOfLiteral(repl.attributes[attrName]),
                    };
                }
            }
        }
    }
}

/**
 * An attribute of a choosing tag in the template of a `copyWithState` of a
 * `<module>`, reached by a module attribute written on it
 * (`keepSourceIterationValue`, set by `keepChoicesReachedByModuleAttributes`
 * in `Copy.js`, `doenet-w0186`), is held at the value the source's
 * iteration (`src`, serialized from it) chose with, so the choices the
 * iteration (`repl`) carries from it still fit. A value that can't be
 * written back as text (`valueAsWritten`) is left to the module attribute,
 * as outside a template.
 */
async function holdAtSourceIterationValue({
    repl,
    src,
    attrName,
    components,
    componentInfoObjects,
}) {
    const attribute = repl.attributes[attrName];
    delete attribute.keepSourceIterationValue;
    let text;
    if (attribute.type === "unresolved") {
        // A choosing tag written with `copy` or `extend` (a `_copy`): the
        // value the source's wrapper gave what it made
        const madeBySource = components[src.originalIdx]?.replacements?.[0];
        const sourceAttribute = madeBySource?.attributes?.[attrName]?.component;
        text = await valueAsWritten(sourceAttribute);
        if (text !== undefined) {
            holdUnresolvedAttributeAt({ attribute, text });
        }
    } else if (attribute.type === "component") {
        const sourceAttribute = src.attributes?.[attrName]?.component;
        const source = components[sourceAttribute?.originalIdx];
        const held = await heldValueAsWritten(source);
        if (held !== undefined) {
            holdAttributeComponentAt({
                attribute,
                text: held.text,
                listSplitting: held.listSplitting,
                componentInfoObjects,
                listType: await listTypeAsWritten(source),
            });
        }
    }
}

async function addAndLinkAliasComponents(
    thisRepl,
    component,
    iter,
    nComponents,
    stateIdInfo,
    components,
) {
    let sourcesComponentIdx = await component.stateValues.sourcesComponentIdx;
    const sourcesChildIndices = await component.stateValues.sourcesChildIndices;
    // An item that is a wrapper of several components (REPEATS-2.1) is not
    // copied: the value's references name the wrapper itself, the
    // `<group>` (an iteration, a pick and a case are groups too) or the one
    // a reference to it stands for, so that a name after the value is
    // resolved in it (`$d.P`, REPEATS-2.1).
    const sourceIdx = sourcesChildIndices[iter];
    const wrapperIdx =
        typeof sourceIdx === "number"
            ? wrapperOfSeveralIdx(components[sourceIdx], components)
            : undefined;
    const itemIsWrapperOfSeveral = wrapperIdx !== undefined;

    const setupComponent = {
        type: "serialized",
        componentType: "setup",
        componentIdx: nComponents++,
        stateId: `${stateIdInfo.prefix}${stateIdInfo.num++}`,
        attributes: {},
        // Not written by the author (NAMES-1.4), so an index never reaches it:
        // the resolver is told so (`_iterationAliases`, `addNodesToFlatFragment`)
        doenetAttributes: { iterationAliases: true },
        state: {},
        children: [],
    };

    // a mapping from the dummy or value component indices to the new alias components we're creating
    const extendIdxMapping = {};

    // One component per name the iteration's value is read by: the
    // repeat's `valueName`, and that of each placeholder, of a copy's as of
    // its source's (`iterationAliasNames`, #2211).
    const values = iterationAliasNames({
        ownName: await component.stateValues.valueName,
        holdsList: hasIterationList(component, "_repeatValues"),
        dummies: await component.stateValues.valueDummies,
    });
    const valueComponentIdxByName = {};
    for (const name of values.names) {
        if (itemIsWrapperOfSeveral) {
            valueComponentIdxByName[name] = wrapperIdx;
            // For a reference from outside the iteration (`$r[2].v`), the
            // name is given to a group holding a copy of the item, which
            // makes its components.
            setupComponent.children.push({
                type: "serialized",
                componentType: "group",
                componentIdx: nComponents++,
                stateId: `${stateIdInfo.prefix}${stateIdInfo.num++}`,
                attributes: {
                    name: {
                        type: "primitive",
                        name: "name",
                        primitive: { type: "string", value: name },
                    },
                },
                doenetAttributes: {},
                state: {},
                children: [
                    {
                        type: "serialized",
                        componentType: "_copy",
                        componentIdx: nComponents++,
                        stateId: `${stateIdInfo.prefix}${stateIdInfo.num++}`,
                        attributes: {},
                        doenetAttributes: {},
                        children: [],
                        state: {},
                        extending: {
                            Ref: {
                                nodeIdx: wrapperIdx,
                                originalPath: [{ name: "", index: [] }],
                                unresolvedPath: null,
                                nodesInResolvedPath: [wrapperIdx],
                            },
                        },
                    },
                ],
            });
            continue;
        }
        const valueComponentIdx = nComponents++;
        valueComponentIdxByName[name] = valueComponentIdx;
        // `type`, when written, types every item (REPEATS-2.1): a
        // `<number>` item of `type="math"` is a math, as `<math
        // extend="$n"/>` is, and a math of `type="number"` a number.
        const madeAs = valueTypeWritten(component, components, sourceIdx);

        // Create reference with name `name` that will link to sources
        setupComponent.children.push({
            type: "serialized",
            componentType: "_copy",
            componentIdx: nComponents++,
            stateId: `${stateIdInfo.prefix}${stateIdInfo.num++}`,
            attributes: {
                _createComponentIdx: {
                    type: "primitive",
                    name: "_createComponentIdx",
                    primitive: { type: "number", value: valueComponentIdx },
                },
                _createComponentName: {
                    type: "primitive",
                    name: "_createComponentName",
                    primitive: { type: "string", value: name },
                },
                ...(madeAs !== undefined && {
                    _createComponentOfType: {
                        type: "primitive",
                        name: "_createComponentOfType",
                        primitive: { type: "string", value: madeAs },
                    },
                }),
            },
            doenetAttributes: {},
            children: [],
            state: {},
            extending: {
                Ref: sourceRefForIter({
                    sourcesChildIndices,
                    sourcesComponentIdx,
                    iter,
                }),
            },
        });
    }
    for (const [dummyIdx, name] of Object.entries(values.nameOfDummy)) {
        extendIdxMapping[dummyIdx] = valueComponentIdxByName[name];
    }
    // The references to the value name the wrapper itself, which does not
    // have the value's name: they are resolved from it with no name
    // (`remapRefResolutionForIteration`).
    const namelessTargets = itemIsWrapperOfSeveral
        ? new Set(Object.keys(values.nameOfDummy).map(Number))
        : undefined;

    const indices = iterationAliasNames({
        ownName: await component.stateValues.indexName,
        holdsList: hasIterationList(component, "_repeatIndices"),
        dummies: await component.stateValues.indexDummies,
    });
    const indexComponentIdxByName = {};
    for (const name of indices.names) {
        const indexComponentIdx = nComponents++;
        indexComponentIdxByName[name] = indexComponentIdx;

        setupComponent.children.push({
            type: "serialized",
            componentType: "integer",
            componentIdx: indexComponentIdx,
            stateId: `${stateIdInfo.prefix}${stateIdInfo.num++}`,
            attributes: {
                name: {
                    type: "primitive",
                    name: "name",
                    primitive: { type: "string", value: name },
                },
            },
            doenetAttributes: {},
            children: [],
            state: { value: iter + 1, fixed: true },
        });
    }
    for (const [dummyIdx, name] of Object.entries(indices.nameOfDummy)) {
        extendIdxMapping[dummyIdx] = indexComponentIdxByName[name];
    }

    const newRepl = { ...thisRepl };

    // The value and index that are lists of the repeat's own
    // (`_repeatValues`, `_repeatIndices`) are read at this iteration's entry.
    const entryIdxMapping = iterationEntryMapping(component, iter);

    if (
        Object.keys(extendIdxMapping).length > 0 ||
        Object.keys(entryIdxMapping).length > 0
    ) {
        newRepl.children = remapExtendIndices(
            thisRepl.children,
            extendIdxMapping,
            entryIdxMapping,
            namelessTargets,
        );
    }

    // A `<setup>` only for the components named after the value and index
    // that are not lists of the repeat's.
    if (setupComponent.children.length > 0) {
        newRepl.children.push(setupComponent);
    }

    return { replacement: newRepl, nComponents };
}

/**
 * The index of the wrapper of several components (`isWrapperOfSeveral`)
 * that `component` is, or that it stands for as a reference to a group with
 * nothing after the name; `undefined` if it is none. A wrapper made by
 * copying another (as `for="$r"` copies the iterations of `r`) is followed
 * to the one it copies: a reference to a copied wrapper would not follow a
 * change in what a composite inside it shows.
 */
function wrapperOfSeveralIdx(component, components) {
    if (!isWrapperOfSeveral(component)) {
        return undefined;
    }
    let wrapper =
        component.componentType === "_copy"
            ? components[component.state.extendedComponent.value.componentIdx]
            : component;
    while (
        wrapper?.shadows &&
        wrapper.shadows.propVariable === undefined &&
        // not one that adds children to what it copies
        // (`<group extend="$g">…</group>`), which holds more
        !(
            components[wrapper.shadows.compositeIdx]?.serializedChildren
                ?.length > 0
        ) &&
        components[wrapper.shadows.componentIdx]
    ) {
        wrapper = components[wrapper.shadows.componentIdx];
    }
    return (
        wrapper?.componentIdx ??
        component.state.extendedComponent.value.componentIdx
    );
}

const NUMERIC_TYPES = ["math", "number", "integer"];

/**
 * The tag the value of the item `sourceIdx` of the `<repeat>` `component`
 * is made as, when its `type` is written as `math` or `number` and the
 * item is a value of another of the types integer, number and math (one
 * type, LISTS-2.5): `type` types every item (REPEATS-2.1).
 * `undefined` otherwise, when the item is copied as it is.
 */
function valueTypeWritten(component, components, sourceIdx) {
    const written = component.attributes.type?.primitive?.value;
    if (written !== "math" && written !== "number") {
        return undefined;
    }
    let itemType;
    if (typeof sourceIdx === "string" && sourceIdx.includes("|")) {
        // an entry of a list component: of its class's entry type, which
        // for a `<sequence>`, `<collect>`, `<sort>` or `<shuffle>` is the
        // class made for what it holds (`classForEntryType`)
        itemType =
            components[sourceComponentIdx(sourceIdx)]?.constructor
                ?.listEntryComponentType;
    } else if (typeof sourceIdx === "number") {
        itemType = components[sourceIdx]?.componentType;
    }
    return NUMERIC_TYPES.includes(itemType) && itemType !== written
        ? written
        : undefined;
}

/**
 * The item of `sourcesChildIndices` for entry `entryInd` of the list
 * component `listIdx`, which has no component of its own.
 */
function listEntrySource(listIdx, entryInd) {
    return `${listIdx}|${entryInd}`;
}

/**
 * The component an item of `sourcesChildIndices` is or is in: itself, or the
 * list component of a list entry (`listEntrySource`).
 */
function sourceComponentIdx(source) {
    if (typeof source === "string" && source.includes("|")) {
        return Number(source.split("|")[0]);
    }
    return source;
}

/**
 * The reference that the `valueName` of iteration `iter` extends.
 *
 * It points straight at the item the iteration was counted from: entry `iter`
 * of `sourcesChildIndices`. Every composite among the sources has been replaced
 * by its items there, including one written inside a group, such as the
 * `<mathList>` in `<group><mathList>1 2 3</mathList></group>`, so iteration
 * `iter` gets the `iter`-th item that the group displays. An entry of a list
 * component is the list at the entry's index.
 *
 * A source that is text has no component to point at, so it is looked up at
 * position `iter + 1` in the `for` group's index.
 */
function sourceRefForIter({ sourcesChildIndices, sourcesComponentIdx, iter }) {
    const sourceIdx = sourcesChildIndices[iter];

    if (typeof sourceIdx === "string" && sourceIdx.includes("|")) {
        const [listIdx, entryInd] = sourceIdx.split("|").map(Number);
        const index = [{ value: [`${entryInd + 1}`] }];
        return {
            nodeIdx: listIdx,
            originalPath: [{ name: "", index }],
            unresolvedPath: [{ name: "", index }],
            nodesInResolvedPath: [listIdx],
        };
    }

    if (typeof sourceIdx === "number") {
        return {
            nodeIdx: sourceIdx,
            originalPath: [{ name: "", index: [] }],
            unresolvedPath: null,
            nodesInResolvedPath: [sourceIdx],
        };
    }

    return {
        nodeIdx: sourcesComponentIdx,
        originalPath: [{ name: "", index: [{ value: [`${iter + 1}`] }] }],
        unresolvedPath: [
            // get the item from the sources
            { name: "", index: [{ value: [`${iter + 1}`] }] },
        ],
        nodesInResolvedPath: [sourcesComponentIdx],
    };
}

/**
 * The children of a repeat that its template is made of, which it keeps
 * serialized and copies for each iteration: all but the lists of its values
 * and indices (`_repeatValues`, `_repeatIndices`), which it creates once.
 */
export function templateChildIndices(serializedComponent) {
    if (serializedComponent.children === undefined) {
        return [];
    }
    return Object.keys(serializedComponent.children).filter(
        (ind) =>
            !ITERATION_LIST_TYPES.includes(
                serializedComponent.children[ind].componentType,
            ),
    );
}

const ITERATION_LIST_TYPES = ["_repeatValues", "_repeatIndices"];

/**
 * Whether `component` holds its values (`_repeatValues`) or indices
 * (`_repeatIndices`) as a list, which its iterations read their entries of,
 * in place of a component of each iteration's own; or nothing reads them, so
 * that it holds them nowhere (`unreadIterationNames`, from
 * `utils/dast/valueReferences.ts`).
 */
export function hasIterationList(component, listType) {
    return (
        component.doenetAttributes.unreadIterationNames?.includes(listType) ||
        component.definingChildren.some(
            (child) => child.componentType === listType,
        )
    );
}

/**
 * For iteration `iter` of `component`, the entry of each list of its values
 * or indices that the iteration reads, by the list's index: what
 * `remapExtendIndices` points the iteration's references to the list at.
 */
export function iterationEntryMapping(component, iter) {
    const entryIdxMapping = {};
    for (const child of component.definingChildren) {
        if (ITERATION_LIST_TYPES.includes(child.componentType)) {
            entryIdxMapping[child.componentIdx] = iter + 1;
        }
    }
    return entryIdxMapping;
}

/**
 * Point the references in `components` at the components an iteration made
 * for the value and index: `extendIdxMapping` maps the component the
 * repeat's sugar named for each to the iteration's own. A reference to a
 * list of the repeat's values or indices instead reads the iteration's entry
 * of it, `entryIdxMapping[listIdx]`, as `$v[2]`.
 */
export function remapExtendIndices(
    components,
    extendIdxMapping,
    entryIdxMapping = {},
    namelessTargets = undefined,
) {
    const newComponents = [];
    for (const comp of components) {
        if (typeof comp === "string") {
            newComponents.push(comp);
            continue;
        }

        let newComponent = { ...comp };
        const extending = newComponent.extending;
        if (extending) {
            newComponent.extending = addSource(
                remapRefResolutionForIteration(
                    unwrapSource(extending),
                    extendIdxMapping,
                    entryIdxMapping,
                    namelessTargets,
                ),
                extending,
            );
        }

        newComponent.children = remapExtendIndices(
            newComponent.children,
            extendIdxMapping,
            entryIdxMapping,
            namelessTargets,
        );

        const attributes = { ...newComponent.attributes };
        for (const attrName in attributes) {
            const attr = attributes[attrName];
            if (attr.type === "component") {
                attr.component = remapExtendIndices(
                    [attr.component],
                    extendIdxMapping,
                    entryIdxMapping,
                    namelessTargets,
                )[0];
            } else if (attr.type === "references") {
                attr.references = remapExtendIndices(
                    attr.references,
                    extendIdxMapping,
                    entryIdxMapping,
                    namelessTargets,
                );
            } else if (attr.type === "unresolved") {
                attr.children = remapExtendIndices(
                    attr.children,
                    extendIdxMapping,
                    entryIdxMapping,
                    namelessTargets,
                );
            } else if (attr.type === "expression") {
                // the references the component resolves itself
                attributes[attrName] = {
                    ...attr,
                    slots: attr.slots.map((slot) => ({
                        ...slot,
                        refResolution: remapRefResolutionForIteration(
                            slot.refResolution,
                            extendIdxMapping,
                            entryIdxMapping,
                            namelessTargets,
                        ),
                    })),
                };
            }
        }

        newComponent.attributes = attributes;

        newComponents.push(newComponent);
    }

    return newComponents;
}
/**
 * `refResolution` pointed at what an iteration made for the value and index
 * (`remapExtendIndices`).
 */
function remapRefResolutionForIteration(
    refResolution,
    extendIdxMapping,
    entryIdxMapping,
    namelessTargets,
) {
    const newRefResolution = { ...refResolution };

    const remapIdx = extendIdxMapping[refResolution.nodeIdx];
    if (remapIdx != undefined) {
        newRefResolution.nodeIdx = remapIdx;
    }

    if (refResolution.unresolvedPath) {
        newRefResolution.unresolvedPath = remapExtendIndicesInPath(
            refResolution.unresolvedPath,
            extendIdxMapping,
            entryIdxMapping,
        );
    }

    newRefResolution.originalPath = remapExtendIndicesInPath(
        refResolution.originalPath,
        extendIdxMapping,
        entryIdxMapping,
    );

    if (refResolution.standIn) {
        const remapOrigin = extendIdxMapping[refResolution.standIn.origin];
        if (remapOrigin != undefined) {
            newRefResolution.standIn = {
                ...refResolution.standIn,
                origin: remapOrigin,
            };
        }
    }

    newRefResolution.nodesInResolvedPath =
        refResolution.nodesInResolvedPath.map((idx) => {
            const remapIdx = extendIdxMapping[idx];
            if (remapIdx != undefined) {
                return remapIdx;
            } else {
                return idx;
            }
        });

    if (namelessTargets?.has(refResolution.nodeIdx)) {
        // The value is the wrapper itself (an item of several components,
        // REPEATS-2.1), which is resolved from with no name, so that a name after
        // it is one it holds (`$d.P`).
        const [first, ...rest] = newRefResolution.originalPath;
        newRefResolution.originalPath = [{ ...first, name: "" }, ...rest];
        // resolved from the wrapper, as a reference to an iteration is
        // (`sourceRefForIter`)
        const at = newRefResolution.nodesInResolvedPath.indexOf(
            newRefResolution.nodeIdx,
        );
        if (at > 0) {
            newRefResolution.nodesInResolvedPath =
                newRefResolution.nodesInResolvedPath.slice(at);
        }
    }

    const entry = entryIdxMapping[refResolution.nodeIdx];
    if (entry !== undefined) {
        const entryIndex = { value: [`${entry}`] };
        newRefResolution.unresolvedPath = [
            { name: "", index: [entryIndex] },
            ...(newRefResolution.unresolvedPath ?? []),
        ];
        const [first, ...rest] = newRefResolution.originalPath;
        newRefResolution.originalPath = [
            { ...first, index: [entryIndex, ...first.index] },
            ...rest,
        ];
    }

    return newRefResolution;
}

function remapExtendIndicesInPath(path, extendIdxMapping, entryIdxMapping) {
    const unresolvedPath = [];
    for (const pathPath of path) {
        const newPathPart = { ...pathPath };
        const index = [];
        for (const indexPart of newPathPart.index) {
            const newIndexPart = { ...indexPart };

            newIndexPart.value = remapExtendIndices(
                newIndexPart.value,
                extendIdxMapping,
                entryIdxMapping,
            );
            index.push(newIndexPart);
        }
        newPathPart.index = index;
        unresolvedPath.push(newPathPart);
    }
    return unresolvedPath;
}
