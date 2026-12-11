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
    returnSequenceValues,
    returnStandardSequenceAttributes,
    returnStandardSequenceStateVariableDefinitions,
} from "../utils/sequence";
import { convertUnresolvedAttributesForComponentType } from "../utils/dast/convertNormalizedDast";
import { createNewComponentIndices } from "../utils/componentIndices";
import {
    copyStateFromUnlinkedSource,
    hasIterationList,
    iterationEntryMapping,
    remapExtendIndices,
    templateChildIndices,
} from "./Repeat";
export default class RepeatForSequence extends CompositeComponent {
    static componentType = "repeatForSequence";

    // A collection: its attributes are not properties (D41 decision 2).
    static attributesAreProperties = false;

    // Its replacements are a list, whatever its `asList`, which says only
    // how they are shown: in a `<math>` its iterations are separate entries
    // (D82, LISTS-1.1).
    static replacementsAreAList = true;

    static componentDocs = {
        summary:
            "Repeats template content for each value in an arithmetic sequence",
    };
    static takesIndex = true;

    static allowInSchemaAnywhere = true;

    static createsVariants = true;

    static includeBlankStringChildren = true;

    static stateVariableToEvaluateAfterReplacements =
        "readyToExpandWhenResolved";

    static keepChildrenSerialized({ serializedComponent }) {
        return templateChildIndices(serializedComponent);
    }

    // since don't have child groups, tell schema about children here
    static additionalSchemaChildren = ["_base"];

    static createAttributesObject() {
        const attributes = super.createAttributesObject();

        const sequenceAttributes = returnStandardSequenceAttributes();
        Object.assign(attributes, sequenceAttributes);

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
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        // A collection's settings are its own (LISTS-2.3).
        makeCollectionSettingsOwn(stateVariableDefinitions);

        const sequenceDefs = returnStandardSequenceStateVariableDefinitions();
        Object.assign(stateVariableDefinitions, sequenceDefs);

        stateVariableDefinitions.forValues = {
            additionalStateVariablesDefined: ["numIterates"],
            returnDependencies: () => ({
                type: {
                    dependencyType: "stateVariable",
                    variableName: "type",
                },
                length: {
                    dependencyType: "stateVariable",
                    variableName: "length",
                },
                from: {
                    dependencyType: "stateVariable",
                    variableName: "from",
                },
                step: {
                    dependencyType: "stateVariable",
                    variableName: "step",
                },
                last: {
                    dependencyType: "stateVariable",
                    variableName: "last",
                },
                exclude: {
                    dependencyType: "stateVariable",
                    variableName: "exclude",
                },
                lowercase: {
                    dependencyType: "stateVariable",
                    variableName: "lowercase",
                },
            }),
            definition({ dependencyValues }) {
                let forValues = returnSequenceValues(dependencyValues);

                return {
                    setValue: {
                        forValues,
                        numIterates: forValues.length,
                    },
                };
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

        // The number of items, its iterations (LISTS-2.3, D41 decision 2).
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
    }) {
        // console.log(`create serialized replacements for ${component.componentIdx}`);

        let diagnostics = [];

        if (workspace.replacementsCreated === undefined) {
            workspace.replacementsCreated = 0;
        }

        if (!(await component.stateValues.validSequence)) {
            workspace.lastReplacementParameters = {
                from: null,
                length: null,
                step: null,
                last: null,
                type: null,
                exclude: null,
                lowercase: null,
            };
            return { replacements: [], diagnostics, nComponents };
        }

        let from = await component.stateValues.from;
        let length = await component.stateValues.length;
        let step = await component.stateValues.step;
        let last = await component.stateValues.last;
        let type = await component.stateValues.type;
        let exclude = await component.stateValues.exclude;
        let lowercase = await component.stateValues.lowercase;

        workspace.lastReplacementParameters = {
            from,
            length,
            step,
            last,
            type,
            exclude,
            lowercase,
        };

        const numIterates = await component.stateValues.numIterates;

        let replacements = [];

        workspace.valueComponentIndices = [];

        for (let iter = 0; iter < numIterates; iter++) {
            const res = await this.replacementForIter({
                component,
                iter,
                componentInfoObjects,
                components,
                nComponents,
                workspace,
            });
            replacements.push(...res.replacements);
            diagnostics.push(...res.diagnostics);
            nComponents = res.nComponents;
            workspace.valueComponentIndices.push(res.valueComponentIndices);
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
        );

        replacements[0] = aliasResult.replacement;

        // What made the iteration, for the warning of an index after it. An
        // index after the iteration passes to its content when that is one
        // component, and otherwise names nothing, as the resolver decides
        // from its children (D27, NAMES-1.3, `IndexKind::of_content`).
        replacements[0].attributes._instanceOf = instanceOfAttribute(
            component.componentType,
        );
        nComponents = aliasResult.nComponents;
        const valueComponentIndices = aliasResult.valueComponentIndices;

        // only for a `copyWithState`: a `copy` makes its iterations as
        // written, with its own random choices (D33)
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

        return {
            replacements,
            diagnostics,
            nComponents,
            valueComponentIndices,
        };
    }

    static async calculateReplacementChanges({
        component,
        components,
        workspace,
        componentInfoObjects,
        nComponents,
    }) {
        let diagnostics = [];

        let replacementChanges = [];

        let lrp = { ...workspace.lastReplacementParameters };

        // if invalid, withhold any previous replacements
        if (!(await component.stateValues.validSequence)) {
            let currentReplacementsWithheld = component.replacementsToWithhold;
            if (!currentReplacementsWithheld) {
                currentReplacementsWithheld = 0;
            }

            if (
                component.replacements.length - currentReplacementsWithheld >
                0
            ) {
                let replacementsToWithhold = component.replacements.length;
                let replacementInstruction = {
                    changeType: "changeReplacementsToWithhold",
                    replacementsToWithhold,
                };
                replacementChanges.push(replacementInstruction);
            }

            // leave all previous replacement parameters as they were before
            // except make length zero.
            // That way, if later restore to previous parameter set,
            // we can restore the old replacements
            lrp.length = 0;

            workspace.lastReplacementParameters = lrp;

            return { replacementChanges, diagnostics, nComponents };
        }

        let from = await component.stateValues.from;
        let length = await component.stateValues.length;
        let step = await component.stateValues.step;
        // the last value, when it isn't computed from `from` and `step`
        let last = await component.stateValues.last;
        let type = await component.stateValues.type;
        let exclude = await component.stateValues.exclude;
        // letters are numbered from 1 whatever their case, so `from` alone
        // does not show that `a` became `A`
        let lowercase = await component.stateValues.lowercase;

        // Nothing to change. Without this check, a sequence with excluded
        // elements would be made again on every call. Making it again changes
        // its parent's children, which can mark the excluded values, and so
        // this sequence, for another update, without end.
        // (An exclude value that is not a number, such as a blank input,
        // is NaN for a number sequence, so NaN must match NaN.)
        const sameValue = (a, b) =>
            a === b ||
            (Number.isNaN(a) && Number.isNaN(b)) ||
            (typeof a?.equals === "function" && b != null && a.equals(b));
        if (
            lrp.type === type &&
            sameValue(lrp.from, from) &&
            lrp.length === length &&
            sameValue(lrp.step, step) &&
            sameValue(lrp.last ?? null, last) &&
            lrp.exclude?.length === exclude.length &&
            exclude.every((x, i) => sameValue(lrp.exclude[i], x)) &&
            lrp.lowercase === lowercase
        ) {
            return { replacementChanges, diagnostics, nComponents };
        }

        // check if changed type
        // or have excluded elements
        // TODO: don't completely recreate if have excluded elements
        if (lrp.type !== type || lrp.exclude.length > 0 || exclude.length > 0) {
            // calculate new serialized replacements
            let replacementResults = await this.createSerializedReplacements({
                component,
                workspace,
                componentInfoObjects,
                nComponents,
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
        } else {
            let modifyExistingValues = false;
            if (type === "math") {
                if (!(from.equals(lrp.from) && step.equals(lrp.step))) {
                    modifyExistingValues = true;
                }
            } else {
                if (
                    from !== lrp.from ||
                    step !== lrp.step ||
                    lowercase !== lrp.lowercase
                ) {
                    modifyExistingValues = true;
                }
            }
            // a last value that isn't computed from `from` and `step`, now
            // or before, is another value, or is one no longer
            if ((last ?? null) !== null || (lrp.last ?? null) !== null) {
                modifyExistingValues = true;
            }

            let prevLength = lrp.length;
            let numReplacementsToAdd = 0;
            let numToModify = 0;
            let firstToModify = prevLength;
            let newReplacementsToWithhold;

            // if have fewer replacements than before
            // mark old replacements as hidden
            if (length < prevLength) {
                newReplacementsToWithhold =
                    component.replacements.length - length;

                let replacementInstruction = {
                    changeType: "changeReplacementsToWithhold",
                    replacementsToWithhold: newReplacementsToWithhold,
                };

                replacementChanges.push(replacementInstruction);
            } else if (length > prevLength) {
                numReplacementsToAdd = length - prevLength;

                if (component.replacementsToWithhold > 0) {
                    if (
                        component.replacementsToWithhold >= numReplacementsToAdd
                    ) {
                        newReplacementsToWithhold =
                            component.replacementsToWithhold -
                            numReplacementsToAdd;
                        numToModify += numReplacementsToAdd;
                        prevLength += numReplacementsToAdd;
                        numReplacementsToAdd = 0;

                        let replacementInstruction = {
                            changeType: "changeReplacementsToWithhold",
                            replacementsToWithhold: newReplacementsToWithhold,
                        };
                        replacementChanges.push(replacementInstruction);
                    } else {
                        numReplacementsToAdd -=
                            component.replacementsToWithhold;
                        numToModify += component.replacementsToWithhold;
                        prevLength += component.replacementsToWithhold;
                        newReplacementsToWithhold = 0;
                        // don't need to send changedReplacementsToWithhold instructions
                        // since will send add instructions,
                        // which will also recalculate replacements in parent
                    }
                }
            }

            if (modifyExistingValues === true) {
                numToModify = prevLength;
                firstToModify = 0;
            }

            if (numToModify > 0) {
                // need to modify values of the first prevLength components

                for (
                    let ind = firstToModify;
                    ind < firstToModify + numToModify;
                    ind++
                ) {
                    const componentValue = (
                        await component.stateValues.forValues
                    )[ind];
                    for (const componentIdx of workspace.valueComponentIndices[
                        ind
                    ] ?? []) {
                        replacementChanges.push({
                            changeType: "updateStateVariables",
                            component: { componentIdx },
                            stateChanges: { value: componentValue },
                        });
                    }
                }
            }

            if (numReplacementsToAdd > 0) {
                // Need to add more replacement components

                let newSerializedReplacements = [];

                for (
                    let ind = prevLength;
                    ind < (await component.stateValues.length);
                    ind++
                ) {
                    const res = await this.replacementForIter({
                        component,
                        iter: ind,
                        componentInfoObjects,
                        components,
                        nComponents,
                        workspace,
                    });
                    newSerializedReplacements.push(...res.replacements);
                    diagnostics.push(...res.diagnostics);
                    nComponents = res.nComponents;
                    workspace.valueComponentIndices[ind] =
                        res.valueComponentIndices;
                }

                let replacementInstruction = {
                    changeType: "add",
                    changeTopLevelReplacements: true,
                    firstReplacementInd: prevLength,
                    serializedReplacements: newSerializedReplacements,
                    replacementsToWithhold: 0,
                };

                replacementChanges.push(replacementInstruction);
            }
        }
        lrp.type = type;
        lrp.from = from;
        lrp.length = length;
        lrp.step = step;
        lrp.last = last;
        lrp.exclude = exclude;
        lrp.lowercase = lowercase;

        workspace.lastReplacementParameters = lrp;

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

async function addAndLinkAliasComponents(
    thisRepl,
    component,
    iter,
    nComponents,
    stateIdInfo,
) {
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
    // its source's (`iterationAliasNames`, #2211). Each is given the value
    // again when it changes (`valueComponentIndices`).
    const values = iterationAliasNames({
        ownName: await component.stateValues.valueName,
        holdsList: hasIterationList(component, "_repeatValues"),
        dummies: await component.stateValues.valueDummies,
    });
    let type = await component.stateValues.type;
    if (type === "letters") {
        type = "text";
    }
    const valueComponentIdxByName = {};
    for (const name of values.names) {
        const valueComponentIdx = nComponents++;
        valueComponentIdxByName[name] = valueComponentIdx;

        // Create reference with name `name` that will link to sources
        setupComponent.children.push({
            type: "serialized",
            componentType: type,
            componentIdx: valueComponentIdx,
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
            state: {
                fixed: true,
                value: (await component.stateValues.forValues)[iter],
            },
        });
    }
    for (const [dummyIdx, name] of Object.entries(values.nameOfDummy)) {
        extendIdxMapping[dummyIdx] = valueComponentIdxByName[name];
    }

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
        );
    }

    // A `<setup>` only for the components named after the value and index
    // that are not lists of the repeat's.
    if (setupComponent.children.length > 0) {
        newRepl.children.push(setupComponent);
    }

    return {
        replacement: newRepl,
        nComponents,
        valueComponentIndices: Object.values(valueComponentIdxByName),
    };
}
