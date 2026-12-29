import Input from "./abstract/Input";
import me from "math-expressions";
import {
    buildEffectiveMathInputFunctionNames,
    deepCompare,
    convertValueToMathExpression,
} from "@doenet/utils";
import {
    buildNumberDisplayParameters,
    returnNumberDisplayAttributeComponentShadowing,
    returnNumberDisplayAttributes,
    returnNumberDisplayStateVariableDefinitions,
} from "../utils/numberDisplay";
import { returnWrapNonLabelsDescriptionsSugarFunction } from "../utils/label";
import {
    latexToMathFactory,
    normalizeLatexString,
    roundForDisplay,
    stripLatex,
} from "../utils/math";
import {
    returnMathVectorMatrixStateVariableDefinitions,
    returnValueEntriesStateVariableDefinitions,
    VALUE_ENTRIES,
} from "../utils/mathVectorMatrixStateVariables";
import {
    buildInputResponseEvent,
    ENTERED_BY_CORE,
    enteringUpdateOptions,
    defineSubmitAnswerExternalAction,
    immediateValueFollowsValue,
    valueUnderEditVariable,
    valueUnderEditRecord,
} from "../utils/input";
import {
    moveGraphicalObjectWithAnchorAction,
    returnAnchorAttributes,
    returnAnchorStateVariableDefinition,
} from "../utils/graphical";
import { codedDiagnostic } from "../utils/diagnostics";
import { levelFromSource } from "../utils/decidedByDoenetML";

export default class MathInput extends Input {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            updateRawValue: this.updateRawValue.bind(this),
            updateValue: this.updateValue.bind(this),
            moveInput: this.moveInput.bind(this),
        });

        defineSubmitAnswerExternalAction(this);
    }
    static componentType = "mathInput";
    // An edit not yet entered (`immediateValue`) is committed when the input
    // is made, or shown again, unless it is the input the reader is editing
    // (`Core.commitUnenteredEdits`, SAVING-2.4).
    static holdsUnenteredEdit = true;

    static componentDocs = {
        summary: "An interactive math input",
    };
    static variableForImplicitProp = "value";
    // An index selects the entries of the value, as for a `<math>` (NAMES-1.3).
    static variableForIndexAsProp = VALUE_ENTRIES;

    // A math is one value (LISTS-1.7), so a comma outside brackets is invalid
    // input: what is entered is refused, with an info. A `<mathInput list>`
    // (`MathListInput`) takes a list.
    static acceptsList = false;

    // A math input changes width *and* height on nearly every keystroke, while
    // the caret is inside it, so unlike the other inputs its box cannot simply
    // be measured once. The renderer re-typesets around it as it grows, keeping
    // the field itself in place, which is what makes it drawable inside an
    // expression.
    static canBeEmbeddedInMath = true;

    static processWhenJustUpdatedForNewComponent = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.prefill = {
            description: "Initial value displayed in the input.",
            createComponentOfType: "math",
            createStateVariable: "prefill",
            defaultValue: me.fromAst("\uff3f"),
            public: true,
            copyComponentAttributesForCreatedComponent: [
                "format",
                "functionSymbols",
                "splitSymbols",
                "parseScientificNotation",
            ],
        };
        attributes.prefillLatex = {
            description: "Initial value as a LaTeX string.",
            createComponentOfType: "latex",
            createStateVariable: "prefillLatex",
            defaultValue: "",
            public: true,
        };
        attributes.format = {
            description: "Input format.",
            createComponentOfType: "text",
            createStateVariable: "format",
            defaultValue: "text",
            public: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "text",
                    description: "Plain-text math notation (e.g., `x^2 + 1`).",
                },
                {
                    value: "latex",
                    description: "LaTeX-formatted math (e.g., `x^{2} + 1`).",
                },
            ],
        };
        attributes.functionSymbols = {
            description: "Symbols treated as function names when parsing.",
            createComponentOfType: "textList",
            createStateVariable: "functionSymbols",
            defaultValue: ["f", "g"],
            public: true,
        };
        attributes.additionalFunctionNames = {
            description:
                "Extra identifiers to auto-format as function names in " +
                "the editor (e.g., 'erf'). Entries that also appear in " +
                "`removedFunctionNames` are dropped.",
            createComponentOfType: "textList",
            createStateVariable: "additionalFunctionNames",
            defaultValue: [],
            public: true,
        };
        attributes.removedFunctionNames = {
            description:
                "Built-in function names to stop auto-formatting in the " +
                "editor (e.g., 'min' so 'kg/min' can be typed as a unit).",
            createComponentOfType: "textList",
            createStateVariable: "removedFunctionNames",
            defaultValue: [],
            public: true,
        };
        attributes.resetFunctionNames = {
            description:
                "When set, replaces the entire auto-formatted function " +
                "name list (defaults, `additionalFunctionNames`, and " +
                "`removedFunctionNames` are all ignored). Set to an empty " +
                "value to disable auto-formatting entirely.",
            createComponentOfType: "textList",
            createStateVariable: "resetFunctionNames",
            defaultValue: null,
            public: true,
        };
        attributes.splitSymbols = {
            description:
                "Whether multi-character symbols are split into a product of single-character variables.",
            createComponentOfType: "boolean",
            createStateVariable: "splitSymbols",
            defaultValue: true,
            public: true,
            fallBackToParentStateVariable: "splitSymbols",
        };
        attributes.parseScientificNotation = {
            description:
                "Whether to parse expressions like 1e3 as scientific notation.",
            createComponentOfType: "boolean",
            createStateVariable: "parseScientificNotation",
            defaultValue: false,
            public: true,
            fallBackToParentStateVariable: "parseScientificNotation",
        };

        Object.assign(attributes, returnNumberDisplayAttributes());

        attributes.bindValueTo = {
            createComponentOfType: "math",
            description: "Two-way binding target for the input's value.",
        };
        // Literal, decided when the document loads (TYPES-2.1): a
        // `<mathInput list>` is made a `MathListInput`
        // (`utils/dast/listInputsAtLoad.ts`). A reference there is
        // `doenet-e0090`.
        attributes.list = {
            createPrimitiveOfType: "boolean",
            description:
                "Whether the input takes a list: items separated by commas. Its value is then a list of maths, so `$mi[2]` is an item and `$mi.numItems` counts them.",
        };
        attributes.unionFromU = {
            description: 'Whether "U" between sets is parsed as union.',
            createComponentOfType: "boolean",
            createStateVariable: "unionFromU",
            defaultValue: false,
            public: true,
        };
        attributes.hideNaN = {
            description:
                "Whether to hide NaN values when displaying the input.",
            createComponentOfType: "boolean",
            createStateVariable: "hideNaN",
            defaultValue: true,
            public: true,
        };
        attributes.removeStrings = {
            createComponentOfType: "textList",
            // Separated by spaces alone, with brackets not grouping: a comma
            // or a bracket is often one of the strings to remove
            // (`removeStrings=", $"`), so the rule for lists
            // (Doenet/DoenetML#2492), under which a comma separates
            // entries, does not apply.
            attributesForCreatedComponent: {
                _listSplitting: "space ignoreBrackets",
            },
            createStateVariable: "removeStrings",
            defaultValue: null,
            description: "Substrings to strip from the input before parsing.",
        };
        attributes.minWidth = {
            description: "Minimum rendered width of the input.",
            createComponentOfType: "integer",
            createStateVariable: "minWidth",
            defaultValue: 50,
            clamp: [0, Infinity],
            public: true,
            forRenderer: true,
        };

        attributes.showPreview = {
            createComponentOfType: "boolean",
            createStateVariable: "showPreviewPreliminary",
            defaultValue: false,
            description: "Whether to display a preview of the parsed math.",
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
                wrappingComponentType: "math",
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
                group: "maths",
                componentTypes: ["math"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        // what the reader enters is refused if it is a list and this input
        // takes one value
        const rejectList = !this.acceptsList;

        Object.assign(
            stateVariableDefinitions,
            returnNumberDisplayStateVariableDefinitions({
                displayDigitsDefault: 10,
                displaySmallAsZeroDefault: 0,
            }),
        );

        Object.assign(
            stateVariableDefinitions,
            returnAnchorStateVariableDefinition(),
        );

        stateVariableDefinitions.effectiveFunctionNames = {
            // Resolved MathQuill `autoOperatorNames` list — defaults
            // merged with `additionalFunctionNames` / `removedFunctionNames`
            // (or replaced wholesale when `resetFunctionNames` is set).
            // Computed here in the worker (rather than the renderer) so
            // we can emit a `warning` diagnostic when authored tokens
            // are dropped for failing MathQuill's validator — letting
            // those reach MathQuill would crash the `EditableMathField`
            // mount instead.
            forRenderer: true,
            returnDependencies: () => ({
                additionalFunctionNames: {
                    dependencyType: "stateVariable",
                    variableName: "additionalFunctionNames",
                },
                removedFunctionNames: {
                    dependencyType: "stateVariable",
                    variableName: "removedFunctionNames",
                },
                resetFunctionNames: {
                    dependencyType: "stateVariable",
                    variableName: "resetFunctionNames",
                },
                // The attribute components carry their own source
                // positions; we read them so each emitted diagnostic
                // points at the attribute whose contents actually
                // contributed an invalid token, rather than the whole
                // `<mathInput>` element. The `attributeComponent`
                // dependency returns `null` when the attribute is
                // absent, so the `?.position` guards below are real.
                additionalFunctionNamesAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "additionalFunctionNames",
                },
                resetFunctionNamesAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "resetFunctionNames",
                },
                // whether the names are written in the DoenetML, so an
                // invalid one is a warning, or come from values that can
                // change, so it is an info (DIAGNOSTICS-2.2)
                functionNamesDecidedByDoenetML: {
                    dependencyType: "decidedByDoenetML",
                    attributeNames: [
                        "additionalFunctionNames",
                        "removedFunctionNames",
                        "resetFunctionNames",
                    ],
                },
            }),
            definition({ dependencyValues }) {
                const { names, droppedFromAdditional, droppedFromReset } =
                    buildEffectiveMathInputFunctionNames({
                        additional: dependencyValues.additionalFunctionNames,
                        removed: dependencyValues.removedFunctionNames,
                        reset: dependencyValues.resetFunctionNames,
                    });
                const result = { setValue: { effectiveFunctionNames: names } };
                const diagnostics = [];
                const invalidNames = (attr, list, position) =>
                    codedDiagnostic({
                        type: levelFromSource(
                            dependencyValues.functionNamesDecidedByDoenetML,
                        ),
                        code: "doenet-w0082",
                        args: {
                            attribute: attr,
                            // Quoted here and joined at format time, so the
                            // separator follows the reader's language.
                            names: {
                                list: list.map((n) => `'${n}'`),
                                type: "unit",
                            },
                        },
                        position,
                    });
                // One diagnostic per *contributing* attribute. The
                // helper already enforces precedence (`reset` wins
                // over `additional`), so when both are authored only
                // `reset`'s invalid tokens surface — `additional` is
                // inactive in that case, and warning about its
                // contents would be misleading.
                if (droppedFromAdditional.length > 0) {
                    diagnostics.push(
                        invalidNames(
                            "additionalFunctionNames",
                            droppedFromAdditional,
                            dependencyValues.additionalFunctionNamesAttr
                                ?.position,
                        ),
                    );
                }
                if (droppedFromReset.length > 0) {
                    diagnostics.push(
                        invalidNames(
                            "resetFunctionNames",
                            droppedFromReset,
                            dependencyValues.resetFunctionNamesAttr?.position,
                        ),
                    );
                }
                // reported while the names are invalid (B33)
                result.conditionDiagnostics = diagnostics;
                return result;
            },
        };

        stateVariableDefinitions.showPreview = {
            description: "Whether to display a preview of the parsed math.",
            forRenderer: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({
                showPreviewPreliminary: {
                    dependencyType: "stateVariable",
                    variableName: "showPreviewPreliminary",
                },
                parentShowPreview: {
                    dependencyType: "parentStateVariable",
                    variableName: "showPreview",
                },
            }),
            definition({ dependencyValues, usedDefault }) {
                let showPreview = dependencyValues.showPreviewPreliminary;
                if (
                    usedDefault.showPreviewPreliminary &&
                    typeof dependencyValues.parentShowPreview === "boolean" &&
                    !usedDefault.parentShowPreview
                ) {
                    showPreview = dependencyValues.parentShowPreview;
                }

                return { setValue: { showPreview } };
            },
        };

        stateVariableDefinitions.valueChanged = {
            description:
                "Whether the value has been changed from its initial state.",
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
            description: "The math value of the input.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            hasEssential: true,
            shadowVariable: true,
            returnDependencies: () => ({
                mathChild: {
                    dependencyType: "child",
                    childGroups: ["maths"],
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
                prefillLatex: {
                    dependencyType: "stateVariable",
                    variableName: "prefillLatex",
                },
                unionFromU: {
                    dependencyType: "stateVariable",
                    variableName: "unionFromU",
                },
                functionSymbols: {
                    dependencyType: "stateVariable",
                    variableName: "functionSymbols",
                },
                splitSymbols: {
                    dependencyType: "stateVariable",
                    variableName: "splitSymbols",
                },
                parseScientificNotation: {
                    dependencyType: "stateVariable",
                    variableName: "parseScientificNotation",
                },
                removeStrings: {
                    dependencyType: "stateVariable",
                    variableName: "removeStrings",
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
            set: convertValueToMathExpression,
            definition: function ({ dependencyValues, usedDefault }) {
                if (dependencyValues.mathChild.length > 0) {
                    return {
                        setValue: {
                            value: dependencyValues.mathChild[0].stateValues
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
                                get defaultValue() {
                                    if (
                                        !usedDefault.prefill ||
                                        usedDefault.prefillLatex
                                    ) {
                                        return dependencyValues.prefill;
                                    } else {
                                        return calculateMathExpressionFromLatex(
                                            {
                                                rejectList,
                                                latex: dependencyValues.prefillLatex,
                                                unionFromU:
                                                    dependencyValues.unionFromU,
                                                functionSymbols:
                                                    dependencyValues.functionSymbols,
                                                splitSymbols:
                                                    dependencyValues.splitSymbols,
                                                parseScientificNotation:
                                                    dependencyValues.parseScientificNotation,
                                                removeStrings:
                                                    dependencyValues.removeStrings,
                                            },
                                        ).expression;
                                    }
                                },
                            },
                        },
                    };
                }
            },
            inverseDefinition: function ({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                // console.log(`inverse definition of value for mathInput`)
                // console.log(desiredStateVariableValues)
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

                if (dependencyValues.mathChild.length > 0) {
                    instructions.push({
                        setDependency: "mathChild",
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

        stateVariableDefinitions.immediateValueChanged = {
            description:
                "Whether the value, including in-progress edits, has been changed from its initial state.",
            public: true,
            hasEssential: true,
            defaultValue: false,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({}),
            definition() {
                return {
                    useEssentialOrDefaultValue: { immediateValueChanged: true },
                };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "immediateValueChanged",
                            value: Boolean(
                                desiredStateVariableValues.immediateValueChanged,
                            ),
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.immediateValue = {
            // the saved edit, kept only if still the last (`valueUnderEdit`),
            // which it defines, so that it can clear it when it follows its
            // value (#2554 item 1)
            provideEssentialValuesInDefinition: true,
            additionalStateVariablesDefined: [valueUnderEditVariable()],
            description:
                "The math value reflecting the user's in-progress edits.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            hasEssential: true,
            shadowVariable: true,
            returnDependencies: () => ({
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
                },
                immediateValueChanged: {
                    dependencyType: "stateVariable",
                    variableName: "immediateValueChanged",
                    onlyToSetInInverseDefinition: true,
                },
            }),
            set: convertValueToMathExpression,
            definition: function ({
                dependencyValues,
                changes,
                justUpdatedForNewComponent,
                justRestoredAtLoad,
                essentialValues,
                usedDefault,
            }) {
                // console.log(`definition of immediateValue`)
                // console.log(dependencyValues)
                // console.log(changes, usedDefault);
                // console.log(`justUpdatedForNewComponent: ${justUpdatedForNewComponent}`)

                if (
                    immediateValueFollowsValue({
                        valueChanged: changes.value,
                        valueUsedDefault: usedDefault.value,
                        justUpdatedForNewComponent,
                        justRestoredAtLoad,
                        value: dependencyValues.value,
                        valueUnderEdit: essentialValues.valueUnderEdit,
                        savedImmediateValue: essentialValues.immediateValue,
                    })
                ) {
                    // only update to value when it changes
                    // (otherwise, let its essential value change)
                    return {
                        setValue: {
                            immediateValue: dependencyValues.value,
                            valueUnderEdit: null,
                        },
                        setEssentialValue: {
                            immediateValue: dependencyValues.value,
                            // the value, not the reader's edit
                            valueUnderEdit: null,
                        },
                    };
                } else {
                    return {
                        useEssentialOrDefaultValue: {
                            valueUnderEdit: true,
                            immediateValue: {
                                defaultValue: dependencyValues.value,
                            },
                        },
                    };
                }
            },
            inverseDefinition: function ({
                desiredStateVariableValues,
                dependencyValues,
                initialChange,
                shadowedVariable,
            }) {
                // value is essential; give it the desired value
                let instructions = [
                    {
                        setEssentialValue: "immediateValue",
                        value: desiredStateVariableValues.immediateValue,
                    },
                    {
                        setDependency: "immediateValueChanged",
                        desiredValue: true,
                    },
                    {
                        setEssentialValue: "valueUnderEdit",
                        value: valueUnderEditRecord({
                            value: dependencyValues.value,
                            edit: desiredStateVariableValues.immediateValue,
                        }),
                    },
                ];

                // if from outside sources, also set value
                if (!(initialChange || shadowedVariable)) {
                    instructions.push({
                        setDependency: "value",
                        desiredValue: desiredStateVariableValues.immediateValue,
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.immediateValueLatex = {
            forRenderer: true,
            returnDependencies: () => ({
                immediateValue: {
                    dependencyType: "stateVariable",
                    variableName: "immediateValue",
                },
                showPreview: {
                    dependencyType: "stateVariable",
                    variableName: "showPreview",
                },
            }),
            definition({ dependencyValues }) {
                // If showPreview is false, then immediateValueLatex is not used.
                // In that case, return blank string to avoid latex computation.
                return {
                    setValue: {
                        immediateValueLatex: dependencyValues.showPreview
                            ? dependencyValues.immediateValue.toLatex({
                                  showBlanks: true,
                              })
                            : "",
                    },
                };
            },
        };

        stateVariableDefinitions.valueForDisplay = {
            returnDependencies: () => ({
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
                },
                displayDigits: {
                    dependencyType: "stateVariable",
                    variableName: "displayDigits",
                },
                displayDecimals: {
                    dependencyType: "stateVariable",
                    variableName: "displayDecimals",
                },
                displaySmallAsZero: {
                    dependencyType: "stateVariable",
                    variableName: "displaySmallAsZero",
                },
            }),
            set: convertValueToMathExpression,
            definition: function ({ dependencyValues }) {
                // round any decimal numbers to the significant digits
                // determined by displaydigits or displaydecimals
                // NOTE: this rounded value is used for semantic references
                // (e.g. $mi.value and $mi.immediateValue). The live input
                // display continues to come from rawRendererValue so we preserve
                // what the user typed while editing.
                let rounded = roundForDisplay({
                    value: dependencyValues.value,
                    dependencyValues,
                });

                return {
                    setValue: { valueForDisplay: rounded },
                };
            },
        };

        stateVariableDefinitions.text = {
            description: "The current input as a text string.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                valueForDisplay: {
                    dependencyType: "stateVariable",
                    variableName: "valueForDisplay",
                },
                padZeros: {
                    dependencyType: "stateVariable",
                    variableName: "padZeros",
                },
                displayDigits: {
                    dependencyType: "stateVariable",
                    variableName: "displayDigits",
                },
                displayDecimals: {
                    dependencyType: "stateVariable",
                    variableName: "displayDecimals",
                },
                avoidScientificNotation: {
                    dependencyType: "stateVariable",
                    variableName: "avoidScientificNotation",
                },
            }),
            definition: function ({ dependencyValues }) {
                // `.text` reflects number-display formatting, while the live
                // editor content is still preserved in rawRendererValue.
                let params = buildNumberDisplayParameters({
                    padZeros: dependencyValues.padZeros,
                    displayDigits: dependencyValues.displayDigits,
                    displayDecimals: dependencyValues.displayDecimals,
                    avoidScientificNotation:
                        dependencyValues.avoidScientificNotation,
                });
                return {
                    setValue: {
                        text: dependencyValues.valueForDisplay.toString(params),
                    },
                };
            },
        };

        stateVariableDefinitions.latex = {
            description: "The current input rendered as a LaTeX string.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "latex",
            },
            returnDependencies: () => ({
                valueForDisplay: {
                    dependencyType: "stateVariable",
                    variableName: "valueForDisplay",
                },
                padZeros: {
                    dependencyType: "stateVariable",
                    variableName: "padZeros",
                },
                displayDigits: {
                    dependencyType: "stateVariable",
                    variableName: "displayDigits",
                },
                displayDecimals: {
                    dependencyType: "stateVariable",
                    variableName: "displayDecimals",
                },
                avoidScientificNotation: {
                    dependencyType: "stateVariable",
                    variableName: "avoidScientificNotation",
                },
                hideNaN: {
                    dependencyType: "stateVariable",
                    variableName: "hideNaN",
                },
            }),
            definition: function ({ dependencyValues }) {
                // The committed value, formatted as `.text` is, so this is
                // stable while the reader types; `rawRendererValue` is the
                // editing buffer and changes with every keystroke.
                //
                // An input written inside an `<m>` contributes this to the
                // expression's `latex`, which is why an empty one has to come
                // back empty rather than as a placeholder: `<m>` puts its own
                // blank there, the one a PreTeXt export turns into a `<fillin>`.
                let params = buildNumberDisplayParameters({
                    padZeros: dependencyValues.padZeros,
                    displayDigits: dependencyValues.displayDigits,
                    displayDecimals: dependencyValues.displayDecimals,
                    avoidScientificNotation:
                        dependencyValues.avoidScientificNotation,
                });
                params.showBlanks = false;

                let latex;
                try {
                    latex = dependencyValues.valueForDisplay.toLatex(params);
                } catch (e) {
                    latex = "";
                }

                if (dependencyValues.hideNaN && latex === "NaN") {
                    latex = "";
                }

                return { setValue: { latex } };
            },
        };

        stateVariableDefinitions.dontUpdateRawValueInDefinition = {
            defaultValue: false,
            hasEssential: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    dontUpdateRawValueInDefinition: true,
                },
            }),
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "dontUpdateRawValueInDefinition",
                            value: desiredStateVariableValues.dontUpdateRawValueInDefinition,
                        },
                    ],
                };
            },
        };

        // raw value from renderer
        stateVariableDefinitions.rawRendererValue = {
            forRenderer: true,
            hasEssential: true,
            shadowVariable: true,
            defaultValue: "",
            provideEssentialValuesInDefinition: true,
            public: true,
            description:
                "The raw value used by the renderer (e.g. LaTeX string).",
            shadowingInstructions: {
                createComponentOfType: "latex",
            },
            additionalStateVariablesDefined: [
                {
                    variableName: "lastValueForDisplay",
                    hasEssential: true,
                    shadowVariable: true,
                    defaultValue: null,
                    set: convertValueToMathExpression,
                },
            ],
            returnDependencies: () => ({
                // include immediateValue for inverse definition
                // and to determine if used default value
                immediateValue: {
                    dependencyType: "stateVariable",
                    variableName: "immediateValue",
                },
                valueForDisplay: {
                    dependencyType: "stateVariable",
                    variableName: "valueForDisplay",
                },
                hideNaN: {
                    dependencyType: "stateVariable",
                    variableName: "hideNaN",
                },
                dontUpdateRawValueInDefinition: {
                    dependencyType: "stateVariable",
                    variableName: "dontUpdateRawValueInDefinition",
                },
                prefill: {
                    dependencyType: "stateVariable",
                    variableName: "prefill",
                },
                prefillLatex: {
                    dependencyType: "stateVariable",
                    variableName: "prefillLatex",
                },
            }),
            definition({
                dependencyValues,
                essentialValues,
                justRestoredAtLoad,
                usedDefault,
            }) {
                // console.log(`definition of raw value for ${componentIdx}`)
                // console.log(JSON.parse(JSON.stringify(dependencyValues)), JSON.parse(JSON.stringify(essentialValues)), JSON.parse(JSON.stringify(usedDefault)))

                // use deepCompare of trees rather than equalsViaSyntax
                // so even tiny numerical differences that are within double precision are detected
                if (
                    essentialValues.rawRendererValue === undefined ||
                    !(
                        // A restored value is kept as the document loads. In
                        // an input made from saved state later (a case shown
                        // again), it is kept only if the value it showed is
                        // still the value, as for `immediateValue` (#2325).
                        justRestoredAtLoad ||
                        deepCompare(
                            essentialValues.lastValueForDisplay.tree,
                            dependencyValues.valueForDisplay.tree,
                        ) ||
                        dependencyValues.dontUpdateRawValueInDefinition
                    )
                ) {
                    let rawRendererValue;
                    if (
                        usedDefault.immediateValue &&
                        usedDefault.prefill &&
                        !usedDefault.prefillLatex
                    ) {
                        rawRendererValue = stripLatex(
                            dependencyValues.prefillLatex,
                        );
                    } else {
                        rawRendererValue = stripLatex(
                            dependencyValues.valueForDisplay.toLatex({
                                showBlanks: false,
                            }),
                        );
                    }

                    if (
                        dependencyValues.hideNaN &&
                        rawRendererValue === "NaN"
                    ) {
                        rawRendererValue = "";
                    }
                    return {
                        setValue: {
                            rawRendererValue,
                            lastValueForDisplay:
                                dependencyValues.valueForDisplay,
                        },
                        setEssentialValue: {
                            rawRendererValue,
                            lastValueForDisplay:
                                dependencyValues.valueForDisplay,
                        },
                    };
                } else {
                    return {
                        useEssentialOrDefaultValue: {
                            rawRendererValue: true,
                            lastValueForDisplay: true,
                        },
                    };
                }
            },
            async inverseDefinition({
                desiredStateVariableValues,
                stateValues,
                essentialValues,
                dependencyValues,
                componentIdx,
            }) {
                // console.log(`inverse definition of rawRenderer value for ${componentIdx}`, desiredStateVariableValues, JSON.parse(JSON.stringify(essentialValues)))

                let instructions = [];

                if (
                    typeof desiredStateVariableValues.rawRendererValue ===
                    "string"
                ) {
                    let currentValue = essentialValues.rawRendererValue;
                    let desiredValue =
                        desiredStateVariableValues.rawRendererValue;

                    if (currentValue !== desiredValue) {
                        instructions.push({
                            setEssentialValue: "rawRendererValue",
                            value: desiredValue,
                        });
                    }

                    let unionFromU = await stateValues.unionFromU;
                    let functionSymbols = await stateValues.functionSymbols;
                    let splitSymbols = await stateValues.splitSymbols;
                    let parseScientificNotation =
                        await stateValues.parseScientificNotation;
                    let removeStrings = await stateValues.removeStrings;

                    // Compared as entered, before a list is refused: two
                    // different lists are both a blank once refused, and the
                    // value of a plain input can be a list (`prefill="1, 2"`,
                    // bound to `<math>1, 2</math>`), so entering another
                    // list must still refuse it.
                    const parseEntered = (latex, refuseList) =>
                        calculateMathExpressionFromLatex({
                            rejectList: refuseList,
                            latex,
                            unionFromU,
                            functionSymbols,
                            splitSymbols,
                            parseScientificNotation,
                            removeStrings,
                        }).expression;
                    let currentMath = parseEntered(currentValue, false);
                    let desiredEntered = parseEntered(desiredValue, false);

                    // use deepCompare of trees rather than equalsViaSyntax
                    // so even tiny numerical differences that within double precision are detected
                    if (!deepCompare(desiredEntered.tree, currentMath.tree)) {
                        instructions.push({
                            setDependency: "immediateValue",
                            desiredValue: rejectList
                                ? parseEntered(desiredValue, true)
                                : desiredEntered,
                            treatAsInitialChange: true, // so does not change value
                        });
                    }
                } else if (
                    desiredStateVariableValues.rawRendererValue instanceof
                    me.class
                ) {
                    // When desired rawRendererValue is a math-expression
                    // always update lastValueForDisplay
                    // Update rawRendererValue if desired expression is different
                    // from math-expression obtained from current raw value
                    // Do not update immediate value

                    instructions.push({
                        setEssentialValue: "lastValueForDisplay",
                        value: desiredStateVariableValues.rawRendererValue,
                    });

                    let unionFromU = await stateValues.unionFromU;
                    let functionSymbols = await stateValues.functionSymbols;
                    let splitSymbols = await stateValues.splitSymbols;
                    let parseScientificNotation =
                        await stateValues.parseScientificNotation;
                    let removeStrings = await stateValues.removeStrings;

                    let currentMath = calculateMathExpressionFromLatex({
                        rejectList,
                        latex: essentialValues.rawRendererValue,
                        unionFromU,
                        functionSymbols,
                        splitSymbols,
                        parseScientificNotation,
                        removeStrings,
                    }).expression;

                    // use deepCompare of trees rather than equalsViaSyntax
                    // so even tiny numerical differences that are within double precision are detected
                    if (
                        !deepCompare(
                            desiredStateVariableValues.rawRendererValue.tree,
                            currentMath.tree,
                        )
                    ) {
                        let desiredValue = stripLatex(
                            desiredStateVariableValues.rawRendererValue.toLatex(
                                {
                                    showBlanks: false,
                                },
                            ),
                        );
                        if (
                            dependencyValues.hideNaN &&
                            desiredValue === "NaN"
                        ) {
                            desiredValue = "";
                        }
                        instructions.push({
                            setEssentialValue: "rawRendererValue",
                            value: desiredValue,
                        });
                    }
                } else if (
                    desiredStateVariableValues.lastValueForDisplay instanceof
                    me.class
                ) {
                    // if desired value for lastValueForDisplay is a math,
                    // then only update lastValueForDisplay and not rawRendererValue

                    instructions.push({
                        setEssentialValue: "lastValueForDisplay",
                        value: desiredStateVariableValues.lastValueForDisplay,
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.errorMessageRawRenderer = {
            forRenderer: true,
            returnDependencies: () => ({
                rawRendererValue: {
                    dependencyType: "stateVariable",
                    variableName: "rawRendererValue",
                },
                unionFromU: {
                    dependencyType: "stateVariable",
                    variableName: "unionFromU",
                },
                functionSymbols: {
                    dependencyType: "stateVariable",
                    variableName: "functionSymbols",
                },
                splitSymbols: {
                    dependencyType: "stateVariable",
                    variableName: "splitSymbols",
                },
                parseScientificNotation: {
                    dependencyType: "stateVariable",
                    variableName: "parseScientificNotation",
                },
                removeStrings: {
                    dependencyType: "stateVariable",
                    variableName: "removeStrings",
                },
                showPreview: {
                    dependencyType: "stateVariable",
                    variableName: "showPreview",
                },
                immediateValue: {
                    dependencyType: "stateVariable",
                    variableName: "immediateValue",
                },
            }),
            definition: function ({ dependencyValues }) {
                let errorMessage = null;
                const raw = dependencyValues.rawRendererValue;
                const placeholder = "\uFF3F";
                // what the reader entered could not be made a math
                const refused =
                    raw !== null &&
                    raw !== "" &&
                    dependencyValues.immediateValue?.tree === placeholder;
                let parsed;
                const parse = () =>
                    (parsed ??= calculateMathExpressionFromLatex({
                        rejectList,
                        latex: raw,
                        unionFromU: dependencyValues.unionFromU,
                        functionSymbols: dependencyValues.functionSymbols,
                        splitSymbols: dependencyValues.splitSymbols,
                        parseScientificNotation:
                            dependencyValues.parseScientificNotation,
                        removeStrings: dependencyValues.removeStrings,
                    }));

                if (dependencyValues.showPreview && refused) {
                    // if we have a raw renderer value and immediate value is the placeholder,
                    // then we have latex that we could not parse.
                    // Show the error message from parsing in the preview instead of the placeholder.
                    errorMessage = parse().errorMessage;
                }

                // A list entered where one value is taken is refused, with
                // an info while it is what is entered (LISTS-1.7): a math
                // is one value, and `<mathInput list>` takes a list.
                const conditionDiagnostics =
                    rejectList &&
                    refused &&
                    raw.includes(",") &&
                    parse().enteredList
                        ? [
                              codedDiagnostic({
                                  type: "info",
                                  code: "doenet-i0066",
                              }),
                          ]
                        : [];

                return {
                    setValue: {
                        errorMessageRawRenderer: errorMessage,
                    },
                    conditionDiagnostics,
                };
            },
        };

        stateVariableDefinitions.componentType = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { componentType: "math" } }),
        };

        Object.assign(
            stateVariableDefinitions,
            returnMathVectorMatrixStateVariableDefinitions(),
            returnValueEntriesStateVariableDefinitions(),
        );

        return stateVariableDefinitions;
    }

    async updateRawValue({
        rawRendererValue,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (!(await this.stateValues.disabled)) {
            return await this.coreFunctions.performUpdate({
                updateInstructions: [
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "rawRendererValue",
                        value: rawRendererValue,
                    },
                    {
                        updateType: "setComponentNeedingUpdateValue",
                        componentIdx: this.componentIdx,
                    },
                ],
                // Deliberately NOT `transient`. That flag means "a step of a
                // continuous interaction, whose downstream may settle after the
                // interaction rather than during it", and a keystroke's downstream has
                // to keep up: an `<answer>`'s check-work button must drop "Incorrect"
                // on the first character of a correction, and a `$input.immediateValue`
                // echo would otherwise freeze for the length of a typing burst.
                // A keystroke was marked transient until Doenet/DoenetML#1990, to keep
                // it out of the saved state -- but that guard (`if (!transient)` around
                // saving) went away in Doenet/DoenetML#1035 and saving is debounced
                // instead, so the flag had no reader left here.
                actionId,
                sourceInformation,
                skipRendererUpdate,
            });
        }
    }

    async updateValue({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
        [ENTERED_BY_CORE]: enteredByCore,
    }) {
        // the core enters a disabled input's edit (`ENTERED_BY_CORE`)
        if (enteredByCore || !(await this.stateValues.disabled)) {
            let immediateValue = await this.stateValues.immediateValue;

            if (
                !deepCompare(
                    (await this.stateValues.value).tree,
                    immediateValue.tree,
                )
            ) {
                let updateInstructions = [
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "dontUpdateRawValueInDefinition",
                        value: true,
                    },
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "value",
                        value: immediateValue,
                    },
                    // in case value ended up being a different value than requested
                    // we set immediate value to whatever was the result
                    // (hence the need to execute update first)
                    {
                        updateType: "executeUpdate",
                    },
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "dontUpdateRawValueInDefinition",
                        value: false,
                    },
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "immediateValue",
                        valueOfStateVariable: "value",
                    },
                    {
                        updateType: "unsetComponentNeedingUpdateValue",
                        componentIdx: this.componentIdx,
                    },
                ];

                updateInstructions.push({
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "rawRendererValue",
                    valueOfStateVariable: "valueForDisplay",
                });

                let event = await buildInputResponseEvent({
                    component: this,
                    verb: "answered",
                    response: immediateValue,
                    responseText: immediateValue.toString(),
                });

                // TODO: we should should skip renderer updates here,
                // but doing so triggers a bug in the resolveItem logic
                // in an esoteric complicated case (factoringOldAlgorithm.cy.js, factor x^2-1).
                // We could chase down this bug, but a better long term
                // solution is to completely remove resolve blockers.
                await this.coreFunctions.performUpdate({
                    updateInstructions,
                    actionId,
                    sourceInformation,
                    skipRendererUpdate: false,
                    ...enteringUpdateOptions(enteredByCore, event),
                });

                if (enteredByCore?.readOnly) {
                    // no chained action is run under `readOnly`; the renderers
                    // show the value
                    return await this.coreFunctions.updateRenderers({
                        actionId,
                        sourceInformation,
                        skipRendererUpdate,
                    });
                }
                return await this.coreFunctions.triggerChainedActions({
                    componentIdx: this.componentIdx,
                    actionId,
                    sourceInformation,
                    skipRendererUpdate,
                });
            }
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

    static adapters = [
        {
            stateVariable: "value",
            stateVariablesToShadow: Object.keys(
                returnNumberDisplayStateVariableDefinitions(),
            ),
        },
    ];
}

/**
 * The math `latex` is, as a math input reads it, and the error that made it
 * a blank, if any. With `rejectList`, a list (a comma outside brackets) is
 * refused, a blank, as a math is one value (LISTS-1.7): `enteredList` says
 * so.
 */
function calculateMathExpressionFromLatex({
    latex,
    unionFromU,
    functionSymbols,
    splitSymbols,
    parseScientificNotation,
    removeStrings,
    rejectList = false,
}) {
    let expression;

    if (removeStrings) {
        for (let s of removeStrings) {
            if (["$", "%"].includes(s)) {
                // remove the escaped form (e.g., `\$`), which is what the
                // renderer produces, as well as any unescaped form,
                // which can come from a `prefillLatex`
                latex = latex.replaceAll("\\" + s, "");
            }
            latex = latex.replaceAll(s, "");
        }
    }

    latex = normalizeLatexString(latex, {
        unionFromU,
    });

    let fromLatex = latexToMathFactory({
        functionSymbols,
        splitSymbols,
        parseScientificNotation,
    });

    let errorMessage = null;
    try {
        expression = fromLatex(latex);
    } catch (e) {
        // TODO: error on bad latex
        expression = me.fromAst("\uFF3F");

        if (e.name === "ParseError") {
            errorMessage = e.message;
        }
    }
    let enteredList = false;
    if (
        rejectList &&
        Array.isArray(expression.tree) &&
        expression.tree[0] === "list"
    ) {
        enteredList = true;
        expression = me.fromAst("\uFF3F");
        errorMessage =
            "A comma outside brackets separates the items of a list, and this input takes one value.";
    }
    return { expression, errorMessage, enteredList };
}
