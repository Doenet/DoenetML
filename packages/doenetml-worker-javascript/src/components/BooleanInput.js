import {
    moveGraphicalObjectWithAnchorAction,
    returnAnchorAttributes,
    returnAnchorStateVariableDefinition,
} from "../utils/graphical";
import { returnWrapNonLabelsDescriptionsSugarFunction } from "../utils/label";
import Input from "./abstract/Input";
import {
    buildInputResponseEvent,
    defineSubmitAnswerExternalAction,
} from "../utils/input";
import { booleanWord } from "../utils/booleanWords";
import {
    contentTranslator,
    returnContentLocaleDependencies,
} from "../utils/contentLocale";

export default class BooleanInput extends Input {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            updateBoolean: this.updateBoolean.bind(this),
            moveInput: this.moveInput.bind(this),
        });

        defineSubmitAnswerExternalAction(this);
    }
    static componentType = "booleanInput";

    static componentDocs = {
        summary: "An interactive boolean (toggle/checkbox) input",
    };
    static variableForImplicitProp = "value";

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.prefill = {
            createComponentOfType: "boolean",
            createStateVariable: "prefill",
            defaultValue: false,
            public: true,
            description:
                "The initial value of the input before the student interacts.",
        };
        attributes.asToggleButton = {
            createComponentOfType: "boolean",
            createStateVariable: "asToggleButton",
            defaultValue: false,
            forRenderer: true,
            public: true,
            description:
                "Whether to render the input as a toggle button rather than a checkbox.",
        };
        attributes.bindValueTo = {
            createComponentOfType: "boolean",
            description: "Two-way binding target for the input's value.",
        };

        attributes.draggable = {
            createComponentOfType: "boolean",
            createStateVariable: "draggable",
            defaultValue: true,
            public: true,
            forRenderer: true,
            description:
                "Whether the input can be dragged on a graph by its anchor.",
        };

        Object.assign(attributes, returnAnchorAttributes());

        attributes.labelPosition.defaultValue = "end";
        // a toggle button's label is in it (#4212)
        attributes.labelPosition.appliesOnlyWhen = {
            attribute: "asToggleButton",
            values: ["false"],
        };

        return attributes;
    }

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["math", "number", "string"];

    static returnSugarInstructions() {
        let sugarInstructions = super.returnSugarInstructions();

        sugarInstructions.push({
            replacementFunction: returnWrapNonLabelsDescriptionsSugarFunction({
                wrappingComponentType: "boolean",
            }),
        });

        return sugarInstructions;
    }

    static returnChildGroups() {
        return [
            {
                group: "labels",
                componentTypes: ["label"],
            },
            {
                group: "descriptions",
                componentTypes: ["description"],
            },
            {
                group: "shortDescriptions",
                componentTypes: ["shortDescription"],
            },
            {
                group: "booleans",
                componentTypes: ["boolean"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        let anchorDefinition = returnAnchorStateVariableDefinition();
        Object.assign(stateVariableDefinitions, anchorDefinition);

        stateVariableDefinitions.valueChanged = {
            description:
                "Whether the input's value has been changed from its prefill value.",
            public: true,
            hasEssential: true,
            defaultValue: false,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({}),
            definition() {
                return { useEssentialOrDefaultValue: { valueChanged: true } };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "valueChanged",
                            value: Boolean(
                                desiredStateVariableValues.valueChanged,
                            ),
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.value = {
            description: "The current boolean value of the input.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            forRenderer: true,
            hasEssential: true,
            shadowVariable: true,
            returnDependencies: () => ({
                booleanChild: {
                    dependencyType: "child",
                    childGroups: ["booleans"],
                    variableNames: ["value"],
                },
                bindValueTo: {
                    dependencyType: "attributeComponent",
                    attributeName: "bindValueTo",
                    variableNames: ["value"],
                },
                prefill: {
                    dependencyType: "stateVariable",
                    variableName: "prefill",
                },
                valueChanged: {
                    dependencyType: "stateVariable",
                    variableName: "valueChanged",
                    onlyToSetInInverseDefinition: true,
                },
            }),
            definition: function ({ dependencyValues }) {
                if (dependencyValues.booleanChild.length > 0) {
                    return {
                        setValue: {
                            value: dependencyValues.booleanChild[0].stateValues
                                .value,
                        },
                    };
                } else if (dependencyValues.bindValueTo) {
                    return {
                        setValue: {
                            value: dependencyValues.bindValueTo.stateValues
                                .value,
                        },
                    };
                } else {
                    return {
                        useEssentialOrDefaultValue: {
                            value: {
                                defaultValue: dependencyValues.prefill,
                            },
                        },
                    };
                }
            },
            inverseDefinition: function ({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                let instructions = [
                    {
                        setDependency: "valueChanged",
                        desiredValue: true,
                    },
                ];

                if (dependencyValues.booleanChild.length > 0) {
                    instructions.push({
                        setDependency: "booleanChild",
                        desiredValue: desiredStateVariableValues.value,
                        variableIndex: 0,
                        childIndex: 0,
                    });
                } else if (dependencyValues.bindValueTo) {
                    instructions.push({
                        setDependency: "bindValueTo",
                        desiredValue: desiredStateVariableValues.value,
                        variableIndex: 0,
                    });
                } else {
                    // no child or bindValueTo, so value is essential and give it the desired value
                    instructions.push({
                        setEssentialValue: "value",
                        value: desiredStateVariableValues.value,
                    });
                }

                return { success: true, instructions };
            },
        };

        stateVariableDefinitions.text = {
            description:
                'The current value rendered as a text string ("true" or "false", in the document\'s language).',
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
                },
                ...returnContentLocaleDependencies(),
            }),
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        text: booleanWord(
                            dependencyValues.value,
                            contentTranslator(dependencyValues),
                        ),
                    },
                };
            },
        };

        stateVariableDefinitions.componentType = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { componentType: "boolean" } }),
        };

        return stateVariableDefinitions;
    }

    static adapters = ["value"];

    async updateBoolean({
        boolean,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (!(await this.stateValues.disabled)) {
            let updateInstructions = [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "value",
                    value: boolean,
                },
            ];

            let event = await buildInputResponseEvent({
                component: this,
                verb: "selected",
                response: boolean,
                responseText: boolean.toString(),
            });

            await this.coreFunctions.performUpdate({
                updateInstructions,
                event,
                actionId,
                sourceInformation,
                skipRendererUpdate: true,
            });

            return await this.coreFunctions.triggerChainedActions({
                componentIdx: this.componentIdx,
                actionId,
                sourceInformation,
                skipRendererUpdate,
            });
        }
    }

    async moveInput({
        x,
        y,
        z,
        transient,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        return await moveGraphicalObjectWithAnchorAction({
            x,
            y,
            z,
            transient,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            componentIdx: this.componentIdx,
            component: this,
            componentType: this.componentType,
            coreFunctions: this.coreFunctions,
        });
    }
}
