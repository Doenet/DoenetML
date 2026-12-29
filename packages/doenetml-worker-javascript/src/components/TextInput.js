import {
    moveGraphicalObjectWithAnchorAction,
    returnAnchorAttributes,
    returnAnchorStateVariableDefinition,
} from "../utils/graphical";
import { returnWrapNonLabelsDescriptionsSugarFunction } from "../utils/label";
import { returnTextPieceStateVariableDefinitions } from "../utils/text";
import Input from "./abstract/Input";
import {
    defineSubmitAnswerExternalAction,
    inputUpdateImmediateValue,
    inputUpdateValue,
    returnImmediateValueStateVariableDefinition,
    returnInputValueChangedStateVariableDefinitions,
} from "../utils/input";

export default class Textinput extends Input {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            updateImmediateValue: inputUpdateImmediateValue.bind(this),
            updateValue: inputUpdateValue.bind(this),
            moveInput: this.moveInput.bind(this),
        });

        defineSubmitAnswerExternalAction(this);
    }
    static componentType = "textInput";
    // An edit not yet entered (`immediateValue`) is committed when the input
    // is made, or shown again, unless it is the input the reader is editing
    // (`Core.commitUnenteredEdits`, SAVING-2.4).
    static holdsUnenteredEdit = true;

    static componentDocs = {
        summary: "An interactive text input",
    };
    static variableForImplicitProp = "value";

    // Width comes from the `width` attribute, not from what has been typed, so
    // the box an embedded field needs is known before the math is typeset.
    static canBeEmbeddedInMath = true;

    static processWhenJustUpdatedForNewComponent = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.prefill = {
            description:
                "Initial text shown in the input before the user types.",
            createComponentOfType: "text",
            createStateVariable: "prefill",
            defaultValue: "",
            public: true,
        };
        attributes.bindValueTo = {
            createComponentOfType: "text",
            description: "Two-way binding target for the input's value.",
        };
        attributes.expanded = {
            description: "Whether the input renders as a multi-line text area.",
            createComponentOfType: "boolean",
            createStateVariable: "expanded",
            defaultValue: false,
            forRenderer: true,
            public: true,
            fallBackToParentStateVariable: "expanded",
        };
        attributes.width = {
            createComponentOfType: "componentSize",
            // The default is conditional, so it cannot be declared here for
            // the schema to pick up; saying it in the description is what puts
            // it in front of an author, in the reference table and the
            // context-sensitive help alike.
            description:
                "Display width of the input. Defaults to 100% when expanded, and to 100px otherwise.",
            // a one-line input's line closes around it: a share of it is
            // nothing (`doenet-w0269`)
            percentageReadOnlyWhen: { attribute: "expanded", values: ["true"] },
        };
        attributes.height = {
            description:
                "Display height of the input. Applies only to an expanded input.",
            createComponentOfType: "componentSize",
            createStateVariable: "height",
            defaultValue: { size: 120, isAbsolute: true },
            // an expanded input grows to fit what it holds: a share of its
            // page is nothing (`doenet-w0269`); a one-line input ignores its
            // height anyway
            percentageReadOnlyWhen: {
                attribute: "expanded",
                values: ["false"],
            },
            forRenderer: true,
            public: true,
        };
        attributes.draggable = {
            description: "Whether the input can be dragged on a graph.",
            createComponentOfType: "boolean",
            createStateVariable: "draggable",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };

        Object.assign(attributes, returnAnchorAttributes());

        return attributes;
    }

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["string"];

    static returnSugarInstructions() {
        let sugarInstructions = super.returnSugarInstructions();

        sugarInstructions.push({
            replacementFunction: returnWrapNonLabelsDescriptionsSugarFunction({
                wrappingComponentType: "text",
                wrapSingleIfNotWrappingComponentType: true,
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
                group: "texts",
                componentTypes: ["text"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnInputValueChangedStateVariableDefinitions({
                valueChangedDescription:
                    "Whether the value has been changed from its initial state.",
                immediateValueChangedDescription:
                    "Whether the value, including in-progress edits, has been changed from its initial state.",
            }),
        );

        let anchorDefinition = returnAnchorStateVariableDefinition();
        Object.assign(stateVariableDefinitions, anchorDefinition);

        stateVariableDefinitions.width = {
            // Matches the `width` attribute's description: the attribute and
            // the property are listed side by side in the reference tables and
            // in the help panel, so they say the same thing about the default.
            description:
                "Display width of the input. Defaults to 100% when expanded, and to 100px otherwise.",
            forRenderer: true,
            hasEssential: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "componentSize",
            },
            returnDependencies: () => ({
                widthAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "width",
                    variableNames: ["componentSize"],
                },
                expanded: {
                    dependencyType: "stateVariable",
                    variableName: "expanded",
                },
            }),
            definition({ dependencyValues }) {
                // a size it can't read is `null`, and is read as if the
                // attribute weren't written (`ComponentSize.js`)
                if (
                    dependencyValues.widthAttr &&
                    dependencyValues.widthAttr.stateValues.componentSize !==
                        null
                ) {
                    return {
                        setValue: {
                            width: dependencyValues.widthAttr.stateValues
                                .componentSize,
                        },
                    };
                } else {
                    // An expanded input is a block of writing space, so it
                    // fills the column it sits in and stays in proportion when
                    // the reader's window is narrow. A word-sized input keeps
                    // an absolute width instead: it flows inline with the
                    // sentence around it, where a share of the column would
                    // mean nothing.
                    return {
                        useEssentialOrDefaultValue: {
                            width: {
                                defaultValue: dependencyValues.expanded
                                    ? { size: 100, isAbsolute: false }
                                    : { size: 100, isAbsolute: true },
                            },
                        },
                    };
                }
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                if (
                    dependencyValues.widthAttr &&
                    dependencyValues.widthAttr.stateValues.componentSize !==
                        null
                ) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "widthAttr",
                                desiredValue: desiredStateVariableValues.width,
                            },
                        ],
                    };
                } else {
                    return {
                        success: true,
                        instructions: [
                            {
                                setEssentialValue: "width",
                                value: desiredStateVariableValues.width,
                            },
                        ],
                    };
                }
            },
        };

        stateVariableDefinitions.value = {
            description: "The text value of the input.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            hasEssential: true,
            shadowVariable: true,
            returnDependencies: () => ({
                textChild: {
                    dependencyType: "child",
                    childGroups: ["texts"],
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
                immediateValueChanged: {
                    dependencyType: "stateVariable",
                    variableName: "immediateValueChanged",
                    onlyToSetInInverseDefinition: true,
                },
            }),
            definition: function ({ dependencyValues }) {
                if (dependencyValues.textChild.length > 0) {
                    return {
                        setValue: {
                            value: dependencyValues.textChild[0].stateValues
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
                // A text input holds text. A value of another type, such as
                // the math an `<updateValue>` without `type="text"` sends,
                // is refused rather than stored, where reading it as text
                // would throw (DIAGNOSTICS-2.5, #2607).
                if (typeof desiredStateVariableValues.value !== "string") {
                    return { success: false };
                }

                let instructions = [
                    {
                        setDependency: "valueChanged",
                        desiredValue: true,
                    },
                    {
                        setDependency: "immediateValueChanged",
                        desiredValue: true,
                    },
                ];

                if (dependencyValues.textChild.length > 0) {
                    instructions.push({
                        setDependency: "textChild",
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

        Object.assign(
            stateVariableDefinitions,
            returnImmediateValueStateVariableDefinition({
                description:
                    "The text value reflecting the user's in-progress edits.",
                createComponentOfType: "text",
            }),
        );

        stateVariableDefinitions.text = {
            description: "The current text as a plain text string.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
                },
            }),
            definition: function ({ dependencyValues }) {
                return { setValue: { text: dependencyValues.value } };
            },
        };

        stateVariableDefinitions.componentType = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { componentType: "text" } }),
        };

        let pieceDefs = returnTextPieceStateVariableDefinitions();
        Object.assign(stateVariableDefinitions, pieceDefs);

        return stateVariableDefinitions;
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
