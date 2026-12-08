import BlockComponent from "./abstract/BlockComponent";
import { textFromChildren } from "../utils/text";
import { codedDiagnostic } from "../utils/diagnostics";
import { returnShortDescriptionStateVariableDefinition } from "../utils/shortDescription";
import {
    height,
    inorder,
    isBST,
    isConnected,
    isHeap,
    parseLevelOrder,
    trimEmpty,
} from "../utils/binaryTree";

// Seven levels is 127 slots; deeper trees are too wide to draw or edit.
const MAX_DEPTH = 7;
// Longest value a student may type into a node.
const MAX_VALUE_LENGTH = 20;

/**
 * <binaryTree> — a binary tree written in level order, e.g.
 * `<binaryTree>20 10 28 5 14 _ 30</binaryTree>`, where `_` marks an empty slot.
 * With `editable`, students type into the nodes and fill empty slots.
 *
 * Grade with `$t.items`, or with properties such as `$t.isBST`.
 */
export default class BinaryTree extends BlockComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            updateNode: this.updateNode.bind(this),
            reset: this.reset.bind(this),
        });
    }

    static componentType = "binaryTree";

    static componentDocs = {
        summary:
            "A binary tree, written in level order, that students can read or edit.",
    };

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.editable = {
            highlighted: true,
            createComponentOfType: "boolean",
            createStateVariable: "editable",
            defaultValue: false,
            forRenderer: true,
            public: true,
            description:
                "Whether students can change the values in the tree and fill empty slots.",
        };
        attributes.maxDepth = {
            highlighted: true,
            createComponentOfType: "integer",
            description: `How many levels deep students can add nodes, up to ${MAX_DEPTH}. Defaults to one level below the authored tree. It is never less than the authored tree's height.`,
        };

        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "shortDescriptions",
                componentTypes: ["shortDescription"],
            },
            {
                group: "texts",
                componentTypes: ["string", "text"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        stateVariableDefinitions.decorative = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { decorative: false } }),
        };
        Object.assign(
            stateVariableDefinitions,
            returnShortDescriptionStateVariableDefinition({
                componentType: "binaryTree",
                componentName: "binary tree",
            }),
        );

        stateVariableDefinitions.initialValues = {
            returnDependencies: () => ({
                textChildren: {
                    dependencyType: "child",
                    childGroups: ["texts"],
                    variableNames: ["text"],
                    variablesOptional: true,
                },
            }),
            definition({ dependencyValues }) {
                const initialValues = parseLevelOrder(
                    textFromChildren(dependencyValues.textChildren),
                );
                return {
                    setValue: { initialValues },
                    sendDiagnostics: isConnected(initialValues)
                        ? []
                        : [
                              codedDiagnostic({
                                  type: "warning",
                                  code: "doenet-w0266",
                              }),
                          ],
                };
            },
        };

        stateVariableDefinitions.maxDepth = {
            forRenderer: true,
            public: true,
            shadowingInstructions: { createComponentOfType: "integer" },
            description:
                "How many levels deep the tree can grow when students edit it.",
            returnDependencies: () => ({
                maxDepthAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "maxDepth",
                    variableNames: ["value"],
                },
                initialValues: {
                    dependencyType: "stateVariable",
                    variableName: "initialValues",
                },
                editable: {
                    dependencyType: "stateVariable",
                    variableName: "editable",
                },
            }),
            definition({ dependencyValues }) {
                const authoredHeight = height(dependencyValues.initialValues);
                let maxDepth = dependencyValues.maxDepthAttr?.stateValues.value;
                if (!Number.isInteger(maxDepth)) {
                    maxDepth =
                        authoredHeight + (dependencyValues.editable ? 1 : 0);
                }
                return {
                    setValue: {
                        maxDepth: Math.min(
                            Math.max(maxDepth, authoredHeight, 1),
                            MAX_DEPTH,
                        ),
                    },
                };
            },
        };

        // Every slot down to `maxDepth`, in level order.
        stateVariableDefinitions.startingValues = {
            returnDependencies: () => ({
                initialValues: {
                    dependencyType: "stateVariable",
                    variableName: "initialValues",
                },
                maxDepth: {
                    dependencyType: "stateVariable",
                    variableName: "maxDepth",
                },
            }),
            definition({ dependencyValues }) {
                const numSlots = 2 ** dependencyValues.maxDepth - 1;
                const startingValues = Array.from(
                    { length: numSlots },
                    (_, i) => dependencyValues.initialValues[i] ?? "",
                );
                return { setValue: { startingValues } };
            },
        };

        // The tree as the student has left it (saved with their work).
        stateVariableDefinitions.values = {
            forRenderer: true,
            hasEssential: true,
            returnDependencies: () => ({
                startingValues: {
                    dependencyType: "stateVariable",
                    variableName: "startingValues",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    useEssentialOrDefaultValue: {
                        values: {
                            defaultValue: dependencyValues.startingValues,
                        },
                    },
                };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "values",
                            value: desiredStateVariableValues.values,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.trimmedValues = {
            returnDependencies: () => ({
                values: {
                    dependencyType: "stateVariable",
                    variableName: "values",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        trimmedValues: trimEmpty(dependencyValues.values),
                    },
                };
            },
        };

        for (const [varName, prefix, description, compute] of [
            [
                "items",
                "item",
                "The values level by level, left to right, with `_` for each empty slot (trailing empty slots left off).",
                (values) => values.map((value) => value || "_"),
            ],
            [
                "inOrder",
                "inOrderValue",
                "The values in inorder (left subtree, node, right subtree). For a binary search tree, this is sorted.",
                inorder,
            ],
        ]) {
            stateVariableDefinitions[varName] = {
                description,
                public: true,
                highlighted: true,
                shadowingInstructions: {
                    createComponentOfType: "text",
                },
                isArray: true,
                entryPrefixes: [prefix],
                returnArraySizeDependencies: () => ({
                    trimmedValues: {
                        dependencyType: "stateVariable",
                        variableName: "trimmedValues",
                    },
                }),
                returnArraySize({ dependencyValues }) {
                    return [compute(dependencyValues.trimmedValues).length];
                },
                returnArrayDependenciesByKey() {
                    return {
                        globalDependencies: {
                            trimmedValues: {
                                dependencyType: "stateVariable",
                                variableName: "trimmedValues",
                            },
                        },
                    };
                },
                arrayDefinitionByKey({ globalDependencyValues }) {
                    return {
                        setValue: {
                            [varName]: {
                                ...compute(
                                    globalDependencyValues.trimmedValues,
                                ),
                            },
                        },
                    };
                },
            };
        }

        for (const [varName, type, description, compute] of [
            [
                "numNodes",
                "integer",
                "The number of nodes (non-empty slots).",
                (values) => values.filter((value) => value !== "").length,
            ],
            [
                "height",
                "integer",
                "The number of levels holding a node.",
                height,
            ],
            [
                "isConnected",
                "boolean",
                "Whether every node hangs from another node, so no value sits below an empty slot.",
                isConnected,
            ],
            [
                "isBST",
                "boolean",
                "Whether the tree is a binary search tree of numbers: connected, and each node greater than everything in its left subtree and less than everything in its right subtree.",
                isBST,
            ],
            [
                "isMaxHeap",
                "boolean",
                "Whether the tree is a max heap of numbers: complete, and each node at least as large as its children.",
                (values) => isHeap(values, "max"),
            ],
            [
                "isMinHeap",
                "boolean",
                "Whether the tree is a min heap of numbers: complete, and each node no larger than its children.",
                (values) => isHeap(values, "min"),
            ],
        ]) {
            stateVariableDefinitions[varName] = {
                description,
                public: true,
                highlighted: varName.startsWith("is"),
                shadowingInstructions: { createComponentOfType: type },
                returnDependencies: () => ({
                    trimmedValues: {
                        dependencyType: "stateVariable",
                        variableName: "trimmedValues",
                    },
                }),
                definition({ dependencyValues }) {
                    return {
                        setValue: {
                            [varName]: compute(dependencyValues.trimmedValues),
                        },
                    };
                },
            };
        }

        return stateVariableDefinitions;
    }

    async setValues(
        values,
        { actionId, sourceInformation, skipRendererUpdate },
    ) {
        await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "values",
                    value: values,
                },
            ],
            actionId,
            sourceInformation,
            skipRendererUpdate: true,
            event: {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: { values },
            },
        });
        return await this.coreFunctions.triggerChainedActions({
            componentIdx: this.componentIdx,
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    async updateNode({
        index,
        value,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        const values = await this.stateValues.values;
        if (
            !(await this.stateValues.editable) ||
            !Number.isInteger(index) ||
            index < 0 ||
            index >= values.length ||
            typeof value !== "string"
        ) {
            return;
        }
        const trimmed = value.trim().slice(0, MAX_VALUE_LENGTH);
        if (/\s/.test(trimmed)) {
            return; // a value with a space would split in items
        }
        const newValue = parseLevelOrder(trimmed)[0] ?? "";
        const hasChild = [2 * index + 1, 2 * index + 2].some(
            (child) => (values[child] ?? "") !== "",
        );
        const parentEmpty = index > 0 && values[(index - 1) >> 1] === "";
        // Only a leaf can be deleted, and a node must hang from another
        // node, so the tree stays in one piece.
        if ((newValue === "" && hasChild) || (newValue !== "" && parentEmpty)) {
            return;
        }
        const newValues = [...values];
        newValues[index] = newValue;
        await this.setValues(newValues, {
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    async reset({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    } = {}) {
        if (!(await this.stateValues.editable)) {
            return;
        }
        await this.setValues([...(await this.stateValues.startingValues)], {
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }
}
