import { createNewComponentIndices } from "../utils/componentIndices";
import CompositeComponent from "./abstract/CompositeComponent";
import { deepClone, serializedComponentsReplacer } from "@doenet/utils";

/**
 * The `dynamicChildren` essential value records the groups of children added
 * by `addChildren`, and it is part of a reader's saved state. It is stored as
 *
 *     { sources: [serializedComponents, ...], groups: [sourceInd, ...] }
 *
 * `groups` has one entry per added group, the index into `sources` of the
 * serialized components that group was made from. Each distinct set of
 * serialized components is stored once, however many groups were made from
 * it, so a `<callAction>` clicked a thousand times adds a thousand small
 * integers to the saved state, not a thousand copies of its children
 * (Doenet/DoenetML#2760). What a group must keep from the time it was added —
 * the values a `copyWithState` carried, the draws of a random component — is
 * saved under the group's own state ids, not here, so groups made from one
 * source restore with their own values.
 *
 * A saved state written before this format stores an array with one
 * serialized `<group>` per added group; `normalizeDynamicChildren` reads that
 * too.
 */
export function normalizeDynamicChildren(value) {
    if (!Array.isArray(value)) {
        return {
            sources: value?.sources ?? [],
            groups: value?.groups ?? [],
        };
    }

    // The legacy format: one serialized `<group>` per added group.
    const sources = [];
    const sourceKeys = [];
    const groups = [];
    for (const group of value) {
        const children = group?.children ?? [];
        groups.push(sourceIndexFor({ children, sources, sourceKeys }));
    }
    return { sources, groups };
}

/**
 * The index of `children` in `sources`, appending it if no source with the
 * same content is there yet. `sourceKeys` holds the serialization of each
 * entry of `sources`, built as needed and extended in step with it.
 */
function sourceIndexFor({ children, sources, sourceKeys }) {
    const key = JSON.stringify(children, serializedComponentsReplacer);
    while (sourceKeys.length < sources.length) {
        sourceKeys.push(
            JSON.stringify(
                sources[sourceKeys.length],
                serializedComponentsReplacer,
            ),
        );
    }
    let ind = sourceKeys.indexOf(key);
    if (ind === -1) {
        ind = sources.length;
        sources.push(children);
        sourceKeys.push(key);
    }
    return ind;
}

export default class DynamicChildren extends CompositeComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            addChildren: this.addChildren.bind(this),
            deleteChildren: this.deleteChildren.bind(this),
        });
    }

    static componentType = "_dynamicChildren";

    static componentDocs = {
        summary: "Internal container for dynamically-generated children.",
    };
    static treatAsComponentForRecursiveReplacements = true;

    static stateVariableToEvaluateAfterReplacements =
        "readyToExpandWhenResolved";

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.deferUntilParentRendered = {
            createComponentOfType: "boolean",
            createStateVariable: "deferUntilParentRendered",
            defaultValue: false,
            description:
                "Whether to wait until the parent is rendered before creating dynamic children.",
        };

        return attributes;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        stateVariableDefinitions.dynamicChildren = {
            hasEssential: true,
            defaultValue: { sources: [], groups: [] },
            returnDependencies: () => ({}),
            definition: function () {
                return {
                    useEssentialOrDefaultValue: { dynamicChildren: true },
                };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "dynamicChildren",
                            value: desiredStateVariableValues.dynamicChildren,
                        },
                    ],
                };
            },
        };

        // When dynamic children were added to postponed content, keep them
        // serialized until the parent reveals its content. Only sectioning
        // components that postpone rendering set `deferUntilParentRendered`, and
        // only those have a `rendered` state variable, so we request the parent
        // dependency only in that case (other parents like `<graph>` lack it).
        stateVariableDefinitions.createReplacements = {
            stateVariablesDeterminingDependencies: ["deferUntilParentRendered"],
            returnDependencies: ({ stateValues }) => {
                const dependencies = {
                    deferUntilParentRendered: {
                        dependencyType: "stateVariable",
                        variableName: "deferUntilParentRendered",
                    },
                };
                if (stateValues.deferUntilParentRendered) {
                    dependencies.parentRendered = {
                        dependencyType: "parentStateVariable",
                        variableName: "rendered",
                    };
                }
                return dependencies;
            },
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        createReplacements:
                            !dependencyValues.deferUntilParentRendered ||
                            dependencyValues.parentRendered !== false,
                    },
                };
            },
            markStale() {
                return { updateReplacements: true };
            },
        };

        stateVariableDefinitions.nGroups = {
            returnDependencies: () => ({
                dynamicChildren: {
                    dependencyType: "stateVariable",
                    variableName: "dynamicChildren",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        nGroups: normalizeDynamicChildren(
                            dependencyValues.dynamicChildren,
                        ).groups.length,
                    },
                };
            },
        };

        stateVariableDefinitions.readyToExpandWhenResolved = {
            returnDependencies: () => ({
                dynamicChildren: {
                    dependencyType: "stateVariable",
                    variableName: "dynamicChildren",
                },
                createReplacements: {
                    dependencyType: "stateVariable",
                    variableName: "createReplacements",
                },
            }),
            definition: function () {
                return { setValue: { readyToExpandWhenResolved: true } };
            },
            markStale() {
                return { updateReplacements: true };
            },
        };

        return stateVariableDefinitions;
    }

    async addChildren({
        serializedComponents,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (serializedComponents && serializedComponents.length > 0) {
            const { sources, groups } = normalizeDynamicChildren(
                await this.stateValues.dynamicChildren,
            );
            const newSources = [...sources];
            const sourceInd = sourceIndexFor({
                children: deepClone(serializedComponents),
                sources: newSources,
                sourceKeys: [],
            });
            const dynamicChildren = {
                sources: newSources,
                groups: [...groups, sourceInd],
            };

            return await this.coreFunctions.performUpdate({
                updateInstructions: [
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "dynamicChildren",
                        value: dynamicChildren,
                    },
                ],
                actionId,
                sourceInformation,
                skipRendererUpdate,
            });
        } else {
            return undefined;
        }
    }

    async deleteChildren({
        number,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        const nGroups = await this.stateValues.nGroups;
        let numberToDelete = Math.min(number, nGroups);

        if (numberToDelete > 0) {
            const { sources, groups } = normalizeDynamicChildren(
                await this.stateValues.dynamicChildren,
            );
            const dynamicChildren = dropUnusedSources({
                sources,
                groups: groups.slice(0, nGroups - numberToDelete),
            });

            return await this.coreFunctions.performUpdate({
                updateInstructions: [
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "dynamicChildren",
                        value: dynamicChildren,
                    },
                ],
                actionId,
                sourceInformation,
                skipRendererUpdate,
            });
        } else {
            return undefined;
        }
    }

    static async createSerializedReplacements({
        component,
        nComponents,
        workspace,
    }) {
        let diagnostics = [];

        if (workspace.replacementsCreated === undefined) {
            workspace.replacementsCreated = 0;
        }

        workspace.replacementsCreatedThroughGroup = [];

        let replacements = [];

        if (!(await component.stateValues.createReplacements)) {
            workspace.nGroups = 0;
            return {
                replacements,
                diagnostics,
                nComponents,
            };
        }

        const nGroups = await component.stateValues.nGroups;
        for (let groupNum = 0; groupNum < nGroups; groupNum++) {
            let groupReplacementResult = await this.replacementForGroup({
                component,
                groupNum,
                nComponents,
                workspace,
            });
            let groupReplacements = groupReplacementResult.replacements;
            nComponents = groupReplacementResult.nComponents;

            replacements.push(...groupReplacements);
        }

        workspace.nGroups = nGroups;

        // console.log(`serialized replacements for ${component.componentIdx}`)
        // console.log(JSON.parse(JSON.stringify(replacements)))

        return {
            replacements,
            diagnostics,
            nComponents,
        };
    }

    static async replacementForGroup({
        component,
        groupNum,
        nComponents,
        workspace,
    }) {
        const { sources, groups } = normalizeDynamicChildren(
            await component.stateValues.dynamicChildren,
        );
        let replacements = [
            {
                type: "serialized",
                componentType: "group",
                componentIdx: 0, // replaced by createNewComponentIndices
                attributes: {},
                doenetAttributes: {},
                state: {},
                children: deepClone(sources[groups[groupNum]]),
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

        workspace.replacementsCreated = stateIdInfo.num;

        workspace.replacementsCreatedThroughGroup = [
            ...workspace.replacementsCreatedThroughGroup,
            workspace.replacementsCreated,
        ];

        return {
            replacements,
            nComponents,
        };
    }

    static async calculateReplacementChanges({
        component,
        nComponents,
        workspace,
    }) {
        const createReplacements =
            await component.stateValues.createReplacements;
        const nGroups = createReplacements
            ? await component.stateValues.nGroups
            : 0;

        if (nGroups === workspace.nGroups) {
            return {
                replacementChanges: [],
                nComponents,
            };
        } else if (nGroups < workspace.nGroups) {
            const replacementChanges = [
                {
                    changeType: "delete",
                    changeTopLevelReplacements: true,
                    firstReplacementInd: nGroups,
                    numberReplacementsToDelete: workspace.nGroups - nGroups,
                },
            ];

            workspace.nGroups = nGroups;

            workspace.replacementsCreated =
                workspace.replacementsCreatedThroughGroup[nGroups - 1] || 0;

            workspace.replacementsCreatedThroughGroup =
                workspace.replacementsCreatedThroughGroup.slice(0, nGroups);

            return {
                replacementChanges,
                nComponents,
            };
        }

        let newSerializedReplacements = [];

        for (let groupNum = workspace.nGroups; groupNum < nGroups; groupNum++) {
            let groupReplacementResult = await this.replacementForGroup({
                component,
                groupNum,
                nComponents,
                workspace,
            });
            let groupReplacements = groupReplacementResult.replacements;
            nComponents = groupReplacementResult.nComponents;

            newSerializedReplacements.push(...groupReplacements);
        }

        let replacementInstruction = {
            changeType: "add",
            changeTopLevelReplacements: true,
            firstReplacementInd: workspace.nGroups,
            numberReplacementsToReplace: 0,
            serializedReplacements: newSerializedReplacements,
            replacementsToWithhold: 0,
        };

        workspace.nGroups = nGroups;

        return {
            replacementChanges: [replacementInstruction],
            nComponents,
        };
    }
}

/**
 * `dynamicChildren` with the sources no remaining group was made from
 * removed and the groups' indices renumbered to match, so deleting groups
 * also shrinks the saved state.
 */
function dropUnusedSources({ sources, groups }) {
    const newIndex = new Map();
    const newSources = [];
    const newGroups = groups.map((ind) => {
        if (!newIndex.has(ind)) {
            newIndex.set(ind, newSources.length);
            newSources.push(sources[ind]);
        }
        return newIndex.get(ind);
    });
    return { sources: newSources, groups: newGroups };
}
