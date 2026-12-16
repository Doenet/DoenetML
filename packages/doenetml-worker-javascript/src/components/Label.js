import InlineComponent from "./abstract/InlineComponent";
import {
    returnSelectedStyleStateVariableDefinition,
    returnTextStyleDescriptionDefinitions,
} from "@doenet/utils";
import me from "math-expressions";
import {
    moveGraphicalObjectWithAnchorAction,
    returnAnchorAttributes,
    returnAnchorStateVariableDefinition,
} from "../utils/graphical";
import { textFromChildren } from "../utils/text";
import { MISSING_TEXT } from "../utils/missing";
import { latexToText, textToLatex } from "../utils/math";
import { codedDiagnostic } from "../utils/diagnostics";
import { addClickTargetStateVariableDefinition } from "../utils/triggering";
import { targetIdxOfRefResolution } from "../utils/refTargets";

export default class Label extends InlineComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            moveLabel: this.moveLabel.bind(this),
            labelClicked: this.labelClicked.bind(this),
            labelFocused: this.labelFocused.bind(this),
        });
    }
    static componentType = "label";
    // Content, one type with all content (LISTS-2.5; `utils/componentKinds.ts`).
    static isContent = true;

    static componentDocs = {
        summary: "A label for an input, answer, button, or graphical object",
    };
    static rendererType = "label";
    static renderChildren = true;

    static includeBlankStringChildren = true;

    // used when creating new component via adapter or copy prop
    static primaryStateVariableForDefinition = "valueShadow";

    static variableForImplicitProp = "value";
    static implicitPropReturnsSameType = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        // A label is its object's child, so it takes its object's style,
        // written or the object's default: a label on an unstyled point is
        // style 1, as the point is. Its own `styleNumber` wins
        // (INHERITANCE-1.5, #2695).
        attributes.styleNumber = {
            ...attributes.styleNumber,
            fallBackToParentDefault: true,
            description:
                "The style number used to select this component's visual styling from the available style definitions. Style 0 is the page's text. With none written on the label, it takes the style of the component it labels.",
        };

        attributes.for = {
            createReferences: true,
            description:
                "Reference to the component this label is for (e.g., an input).",
        };

        attributes.forObject = {
            createReferences: true,
            description:
                "Reference to the graphical object this label is attached to.",
        };

        attributes.draggable = {
            description: "Whether the label can be dragged on a graph.",
            createComponentOfType: "boolean",
            createStateVariable: "draggable",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };

        attributes.layer = {
            description: "Z-order layer index when shown on a graph.",
            createComponentOfType: "number",
            createStateVariable: "layer",
            defaultValue: 0,
            public: true,
            forRenderer: true,
        };

        attributes.maskLabel = {
            description:
                "Whether to give the label an opaque background so it stays legible when it overlaps an axis, grid line, or another object.",
            createComponentOfType: "boolean",
            createStateVariable: "maskLabel",
            defaultValue: false,
            public: true,
            forRenderer: true,
        };

        Object.assign(attributes, returnAnchorAttributes());

        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "inlines",
                componentTypes: ["_inline"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        let selectedStyleDefinition =
            returnSelectedStyleStateVariableDefinition();
        Object.assign(stateVariableDefinitions, selectedStyleDefinition);

        let styleDescriptionDefinitions =
            returnTextStyleDescriptionDefinitions();
        Object.assign(stateVariableDefinitions, styleDescriptionDefinitions);

        let anchorDefinition = returnAnchorStateVariableDefinition();
        Object.assign(stateVariableDefinitions, anchorDefinition);

        stateVariableDefinitions.valueShadow = {
            hasEssential: true,
            defaultValue: null,
            returnDependencies: () => ({}),
            definition() {
                return {
                    useEssentialOrDefaultValue: { valueShadow: true },
                };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "valueShadow",
                            value: desiredStateVariableValues.valueShadow,
                        },
                    ],
                };
            },
        };

        // The label itself, for a reference to the label (`$l`) to copy
        // (`componentToCopyVariable`), so the reference keeps the markup of
        // its children (`<em>`, `<delete>`, math), which the `value` string
        // drops. `null` when the label has no children and takes its value
        // from `valueShadow` (a label made from a string): a reference then
        // makes a label from the string.
        stateVariableDefinitions.valueComponentToCopy = {
            returnDependencies: () => ({
                inlineChildren: {
                    dependencyType: "child",
                    childGroups: ["inlines"],
                },
                valueShadow: {
                    dependencyType: "stateVariable",
                    variableName: "valueShadow",
                },
            }),
            definition({ dependencyValues, componentIdx }) {
                if (
                    dependencyValues.inlineChildren.length === 0 &&
                    dependencyValues.valueShadow !== null
                ) {
                    return { setValue: { valueComponentToCopy: null } };
                }
                return { setValue: { valueComponentToCopy: componentIdx } };
            },
        };

        stateVariableDefinitions.hasLatex = {
            description: "Whether the label contains LaTeX content.",
            public: true,
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({
                inlineChildren: {
                    dependencyType: "child",
                    childGroups: ["inlines"],
                    variableNames: [
                        "text",
                        "latex",
                        "value",
                        "hasLatex",
                        "renderAsMath",
                        "valueMissing",
                    ],
                    variablesOptional: true,
                },
                valueShadow: {
                    dependencyType: "stateVariable",
                    variableName: "valueShadow",
                },
            }),
            definition: function ({ dependencyValues }) {
                if (
                    dependencyValues.inlineChildren.length === 0 &&
                    dependencyValues.valueShadow !== null
                ) {
                    let value = dependencyValues.valueShadow;
                    let hasLatex = Boolean(/\\\(.*\\\)/.exec(value));
                    return { setValue: { hasLatex } };
                }

                let hasLatex = false;
                for (let comp of dependencyValues.inlineChildren) {
                    if (typeof comp !== "object") {
                    } else if (comp.stateValues.valueMissing) {
                        // a missing child is the plain blank `＿` (VALUES-1.2)
                    } else if (
                        typeof comp.stateValues.hasLatex === "boolean" &&
                        typeof comp.stateValues.value === "string" &&
                        typeof comp.stateValues.text === "string"
                    ) {
                        // if component has a boolean hasLatex state variable
                        // and value and text are strings
                        // then use  hasLatex directly
                        if (comp.stateValues.hasLatex) {
                            return { setValue: { hasLatex: true } };
                        }
                    } else if (
                        typeof comp.stateValues.renderAsMath === "boolean" &&
                        typeof comp.stateValues.latex === "string" &&
                        typeof comp.stateValues.text === "string"
                    ) {
                        // if have both latex and string,
                        // use render as math, if exists, to decide which to use
                        if (comp.stateValues.renderAsMath) {
                            return { setValue: { hasLatex: true } };
                        }
                    } else if (typeof comp.stateValues.latex === "string") {
                        return { setValue: { hasLatex: true } };
                    }
                }

                return { setValue: { hasLatex } };
            },
        };

        stateVariableDefinitions.text = {
            public: true,
            description: "The label's text content.",
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            additionalStateVariablesDefined: [
                {
                    variableName: "latex",
                    public: true,
                    shadowingInstructions: {
                        createComponentOfType: "latex",
                    },
                    description: "The label's content as a LaTeX string.",
                },
                {
                    variableName: "value",
                    public: true,
                    forRenderer: true,
                    shadowingInstructions: {
                        createComponentOfType: this.componentType,
                        // A reference to the label (`$l`, whose implicit
                        // prop is `value`) copies the label itself when its
                        // value comes from its children, keeping their
                        // markup (`valueComponentToCopy`). `$l.value` is
                        // still a new label made from the string, which
                        // takes none of the label's style or anchor.
                        componentToCopyVariable: "valueComponentToCopy",
                        copyComponentOnlyForImplicitProp: true,
                        addStateVariablesShadowingStateVariables: {
                            hasLatex: {
                                stateVariableToShadow: "hasLatex",
                            },
                        },
                    },
                    description: "The label's content as a label-typed value.",
                },
            ],
            returnDependencies: () => ({
                inlineChildren: {
                    dependencyType: "child",
                    childGroups: ["inlines"],
                    variableNames: [
                        "text",
                        "latex",
                        "value",
                        "hasLatex",
                        "renderAsMath",
                        // A child is left out when it has a `hide` of its
                        // own, not when it is hidden only with the label, or
                        // with what the label labels: a hidden point's
                        // `<label>` is still its label (INHERITANCE-1.9, #571), and
                        // `hidden` would ask where the label is drawn (#1463).
                        "hiddenIgnoreParent",
                        "valueMissing",
                    ],
                    variablesOptional: true,
                },
                valueShadow: {
                    dependencyType: "stateVariable",
                    variableName: "valueShadow",
                },
                hasLatex: {
                    dependencyType: "stateVariable",
                    variableName: "hasLatex",
                },
            }),
            definition: function ({ dependencyValues, componentIdx }) {
                if (
                    dependencyValues.inlineChildren.length === 0 &&
                    dependencyValues.valueShadow !== null
                ) {
                    let value = dependencyValues.valueShadow;
                    let text = value;
                    let latex = value;
                    if (dependencyValues.hasLatex) {
                        latex = latex.replace(/\\\(/g, "");
                        latex = latex.replace(/\\\)/g, "");

                        text = extractTextFromLabel(text);
                    }

                    return { setValue: { text, latex, value } };
                }

                let valueFromComponentConverter = function (comp) {
                    if (typeof comp !== "object") {
                        return comp.toString();
                    } else if (comp.stateValues.hiddenIgnoreParent) {
                        return "";
                    } else if (comp.stateValues.valueMissing) {
                        // A missing child reads as a blank (VALUES-1.2), as in a
                        // `<text>` (`textFromComponent`), not as the value of
                        // `<T/>` it holds.
                        return MISSING_TEXT;
                    } else if (
                        typeof comp.stateValues.hasLatex === "boolean" &&
                        typeof comp.stateValues.value === "string"
                    ) {
                        // if component has a boolean hasLatex state variable
                        // and value is string
                        // then use value directly
                        // (as it is a label or similar)
                        return comp.stateValues.value;
                    } else if (
                        typeof comp.stateValues.renderAsMath === "boolean" &&
                        typeof comp.stateValues.latex === "string" &&
                        typeof comp.stateValues.text === "string"
                    ) {
                        // if have both latex and string,
                        // and renderAsMath exists, then we'll use renderAsMath
                        // to decide which to use
                        if (comp.stateValues.renderAsMath) {
                            return "\\(" + comp.stateValues.latex + "\\)";
                        } else {
                            return comp.stateValues.text;
                        }
                    } else if (typeof comp.stateValues.latex === "string") {
                        // if no renderAsMath, then we'll use latex if it exists
                        return "\\(" + comp.stateValues.latex + "\\)";
                    } else if (typeof comp.stateValues.text === "string") {
                        return comp.stateValues.text;
                    }
                };

                let textFromComponentConverter = function (
                    comp,
                    preferLatex = false,
                ) {
                    if (typeof comp !== "object") {
                        return comp.toString();
                    } else if (comp.stateValues.hiddenIgnoreParent) {
                        return "";
                    } else if (comp.stateValues.valueMissing) {
                        return MISSING_TEXT;
                    } else if (
                        typeof comp.stateValues.text === "string" &&
                        !preferLatex
                    ) {
                        return comp.stateValues.text;
                    } else if (typeof comp.stateValues.latex === "string") {
                        return comp.stateValues.latex;
                    } else if (typeof comp.stateValues.text === "string") {
                        return comp.stateValues.text;
                    }
                };

                let value = textFromChildren(
                    dependencyValues.inlineChildren,
                    valueFromComponentConverter,
                );
                let text = textFromChildren(
                    dependencyValues.inlineChildren,
                    (x) => textFromComponentConverter(x, false),
                );
                let latex = textFromChildren(
                    dependencyValues.inlineChildren,
                    (x) => textFromComponentConverter(x, true),
                );

                return { setValue: { text, latex, value } };
            },
            inverseDefinition: function ({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                // if specify desired value, text, or latex, use that to set value
                let desiredValue;
                if (typeof desiredStateVariableValues.value === "string") {
                    desiredValue = desiredStateVariableValues.value;
                } else if (
                    typeof desiredStateVariableValues.text === "string"
                ) {
                    if (dependencyValues.hasLatex) {
                        // if hasLatex is set, then the only invertible form is where there is a single
                        // latex expression.
                        // Attempt to convert text into latex.
                        desiredValue = textToLatex(
                            desiredStateVariableValues.text,
                        );
                    } else {
                        desiredValue = desiredStateVariableValues.text;
                    }
                } else if (
                    typeof desiredStateVariableValues.latex === "string"
                ) {
                    desiredValue = desiredStateVariableValues.latex;
                } else {
                    return { success: false };
                }

                if (
                    dependencyValues.inlineChildren.length === 0 &&
                    dependencyValues.valueShadow !== null
                ) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "valueShadow",
                                desiredValue,
                            },
                        ],
                    };
                } else if (dependencyValues.inlineChildren.length === 1) {
                    let comp = dependencyValues.inlineChildren[0];

                    if (typeof comp !== "object") {
                        return {
                            success: true,
                            instructions: [
                                {
                                    setDependency: "inlineChildren",
                                    desiredValue,
                                    childIndex: 0,
                                },
                            ],
                        };
                    } else if (
                        typeof comp.stateValues.hasLatex === "boolean" &&
                        typeof comp.stateValues.value === "string" &&
                        typeof comp.stateValues.text === "string"
                    ) {
                        // if child has a boolean hasLatex state variable
                        // and value and text are strings
                        // then set value directly

                        return {
                            success: true,
                            instructions: [
                                {
                                    setDependency: "inlineChildren",
                                    desiredValue,
                                    childIndex: 0,
                                    variableIndex: 2, // the variable "value"
                                },
                            ],
                        };
                    } else if (
                        typeof comp.stateValues.renderAsMath === "boolean" &&
                        typeof comp.stateValues.latex === "string" &&
                        typeof comp.stateValues.text === "string"
                    ) {
                        // if have both latex and string,
                        // use render as math, if exists, to decide which to use
                        if (comp.stateValues.renderAsMath) {
                            // set the latex variable to the value, after remove the latex delimiters
                            let match = desiredValue.match(/^\\\((.*)\\\)/);
                            if (match) {
                                desiredValue = match[1];
                            }
                            return {
                                success: true,
                                instructions: [
                                    {
                                        setDependency: "inlineChildren",
                                        desiredValue,
                                        childIndex: 0,
                                        variableIndex: 1, // the "latex" variable
                                    },
                                ],
                            };
                        } else {
                            // set the text variable to the value
                            return {
                                success: true,
                                instructions: [
                                    {
                                        setDependency: "inlineChildren",
                                        desiredValue,
                                        childIndex: 0,
                                        variableIndex: 0, // the "text" variable
                                    },
                                ],
                            };
                        }
                    } else if (typeof comp.stateValues.latex === "string") {
                        // set the latex variable to the value, after remove the latex delimiters
                        let match = desiredValue.match(/^\\\((.*)\\\)/);
                        if (match) {
                            desiredValue = match[1];
                        }
                        return {
                            success: true,
                            instructions: [
                                {
                                    setDependency: "inlineChildren",
                                    desiredValue,
                                    childIndex: 0,
                                    variableIndex: 1, // the "latex" variable
                                },
                            ],
                        };
                    } else if (typeof comp.stateValues.text === "string") {
                        // set the text variable to the value
                        return {
                            success: true,
                            instructions: [
                                {
                                    setDependency: "inlineChildren",
                                    desiredValue,
                                    childIndex: 0,
                                    variableIndex: 0, // the "text" variable
                                },
                            ],
                        };
                    } else {
                        return { success: false };
                    }
                } else {
                    // more than 1 inline child
                    return { success: false };
                }
            },
        };

        // `forObjectListEntry`: for one entry of a list component, the list
        // and the entry's index (from 0), by which a legend finds the entry
        // among the list's.
        stateVariableDefinitions.forObjectComponentIdx = {
            additionalStateVariablesDefined: ["forObjectListEntry"],
            returnDependencies: () => ({
                forObject: {
                    dependencyType: "attributeRefResolutions",
                    attributeName: "forObject",
                },
            }),
            definition({ dependencyValues }) {
                let forObjectComponentIdx;
                let forObjectListEntry = null;

                if (dependencyValues.forObject?.length === 1) {
                    // One entry of a list component (`$pl[2]`) is named by
                    // the index reserved for it (`targetIdxOfRefResolution`).
                    const target = targetIdxOfRefResolution(
                        dependencyValues.forObject[0],
                    );
                    if (target !== null) {
                        forObjectComponentIdx = target;
                        const listEntry =
                            dependencyValues.forObject[0].listEntry;
                        if (
                            dependencyValues.forObject[0].unresolvedPath !==
                                null &&
                            listEntry
                        ) {
                            forObjectListEntry = {
                                listIdx: listEntry.listIdx,
                                entryIndex: listEntry.entryIndex,
                            };
                        }
                    } else {
                        // if there was a `forObject` attribute but it didn't match  an object,
                        // then set `forObjectComponentIdx` to `-1`
                        // so that this label will not be used in a legend
                        forObjectComponentIdx = -1;
                    }
                } else {
                    forObjectComponentIdx = null;
                }

                return {
                    setValue: { forObjectComponentIdx, forObjectListEntry },
                };
            },
        };

        stateVariableDefinitions.forAttributeData = {
            returnDependencies: () => ({
                forResolutions: {
                    dependencyType: "attributeRefResolutions",
                    attributeName: "for",
                },
                graphAncestor: {
                    dependencyType: "ancestor",
                    componentType: "graph",
                },
            }),
            definition({ dependencyValues }) {
                const diagnostics = [];
                const forResolutions = dependencyValues.forResolutions ?? [];
                const hasForAttribute = forResolutions.length > 0;
                const isGraphicalLabel = Boolean(
                    dependencyValues.graphAncestor,
                );

                let targetComponentIdx = null;

                if (hasForAttribute) {
                    if (isGraphicalLabel) {
                        diagnostics.push(
                            codedDiagnostic({
                                type: "warning",
                                code: "doenet-w0021",
                            }),
                        );
                    } else if (forResolutions.length !== 1) {
                        diagnostics.push(
                            codedDiagnostic({
                                type: "warning",
                                code: "doenet-w0022",
                            }),
                        );
                    } else if (forResolutions[0].unresolvedPath !== null) {
                        diagnostics.push(
                            codedDiagnostic({
                                type: "warning",
                                code: "doenet-w0023",
                            }),
                        );
                    } else {
                        targetComponentIdx = forResolutions[0].componentIdx;
                    }
                }

                return {
                    setValue: {
                        forAttributeData: {
                            hasForAttribute,
                            isGraphicalLabel,
                            targetComponentIdx,
                        },
                    },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.forTargetComponentIdentity = {
            stateVariablesDeterminingDependencies: ["forAttributeData"],
            returnDependencies({ stateValues }) {
                const targetComponentIdx =
                    stateValues.forAttributeData?.targetComponentIdx;

                if (
                    targetComponentIdx !== null &&
                    targetComponentIdx !== undefined
                ) {
                    return {
                        targetComponentIdentity: {
                            dependencyType: "componentIdentity",
                            componentIdx: targetComponentIdx,
                        },
                    };
                }

                return {};
            },
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        forTargetComponentIdentity:
                            dependencyValues.targetComponentIdentity ?? null,
                    },
                };
            },
        };

        // `forTargetComponentIdentity` is the component named by the author's
        // `for` reference exactly as written. That can be an input directly, or
        // it can be an `<answer>`. We keep this identity separate from the final
        // input target because answers are labeled through the input they create,
        // not through the answer container itself.
        stateVariableDefinitions.forTargetInputComponentIdx = {
            stateVariablesDeterminingDependencies: [
                "forAttributeData",
                "forTargetComponentIdentity",
            ],
            returnDependencies({ stateValues, componentInfoObjects }) {
                const dependencies = {
                    forAttributeData: {
                        dependencyType: "stateVariable",
                        variableName: "forAttributeData",
                    },
                    forTargetComponentIdentity: {
                        dependencyType: "stateVariable",
                        variableName: "forTargetComponentIdentity",
                    },
                };

                const targetIdentity = stateValues.forTargetComponentIdentity;
                if (
                    targetIdentity &&
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: targetIdentity.componentType,
                        baseComponentType: "answer",
                    })
                ) {
                    dependencies.answerInputComponentIdxForLabel = {
                        dependencyType: "stateVariable",
                        componentIdx: targetIdentity.componentIdx,
                        variableName: "inputComponentIdxForLabel",
                    };
                    dependencies.answerHasAuthoredInputChildrenForLabel = {
                        dependencyType: "stateVariable",
                        componentIdx: targetIdentity.componentIdx,
                        variableName: "hasAuthoredInputChildrenForLabel",
                    };
                }

                return dependencies;
            },
            definition({ dependencyValues, componentInfoObjects }) {
                const diagnostics = [];
                const forAttributeData = dependencyValues.forAttributeData;

                if (
                    !forAttributeData?.hasForAttribute ||
                    forAttributeData.isGraphicalLabel
                ) {
                    return { setValue: { forTargetInputComponentIdx: null } };
                }

                const targetIdentity =
                    dependencyValues.forTargetComponentIdentity;
                if (!targetIdentity) {
                    return { setValue: { forTargetInputComponentIdx: null } };
                }

                if (
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: targetIdentity.componentType,
                        baseComponentType: "_input",
                    })
                ) {
                    return {
                        setValue: {
                            forTargetInputComponentIdx:
                                targetIdentity.componentIdx,
                        },
                    };
                }

                if (
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: targetIdentity.componentType,
                        baseComponentType: "answer",
                    })
                ) {
                    const answerInputComponentIdxForLabel =
                        dependencyValues.answerInputComponentIdxForLabel;
                    const answerHasAuthoredInputChildrenForLabel =
                        dependencyValues.answerHasAuthoredInputChildrenForLabel;

                    if (
                        answerInputComponentIdxForLabel !== null &&
                        answerInputComponentIdxForLabel !== undefined
                    ) {
                        return {
                            setValue: {
                                forTargetInputComponentIdx:
                                    answerInputComponentIdxForLabel,
                            },
                            sendDiagnostics: diagnostics,
                        };
                    }

                    if (answerHasAuthoredInputChildrenForLabel) {
                        diagnostics.push(
                            codedDiagnostic({
                                type: "warning",
                                code: "doenet-w0024",
                            }),
                        );

                        return {
                            setValue: { forTargetInputComponentIdx: null },
                            sendDiagnostics: diagnostics,
                        };
                    }

                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0025",
                        }),
                    );

                    return {
                        setValue: { forTargetInputComponentIdx: null },
                        sendDiagnostics: diagnostics,
                    };
                }

                diagnostics.push(
                    codedDiagnostic({
                        type: "warning",
                        code: "doenet-w0026",
                    }),
                );

                return {
                    setValue: { forTargetInputComponentIdx: null },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        // This renderer id is only meaningful for single-control targets where
        // the renderer can expose a concrete DOM control id such as `${id}_input`.
        // Grouped widgets like non-inline choiceInput, matrixInput, and
        // fractionInput still need the input component identity above, but they
        // are labeled through `aria-labelledby` rather than `htmlFor`.
        stateVariableDefinitions.forTargetRendererId = {
            forRenderer: true,
            stateVariablesDeterminingDependencies: [
                "forTargetInputComponentIdx",
            ],
            returnDependencies({ stateValues }) {
                const dependencies = {
                    forTargetInputComponentIdx: {
                        dependencyType: "stateVariable",
                        variableName: "forTargetInputComponentIdx",
                    },
                };

                if (stateValues.forTargetInputComponentIdx !== null) {
                    dependencies.forTargetRendererId = {
                        dependencyType: "rendererId",
                        componentIdx: stateValues.forTargetInputComponentIdx,
                    };
                }

                return dependencies;
            },
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        forTargetRendererId:
                            dependencyValues.forTargetRendererId ?? null,
                    },
                };
            },
        };

        // Preserve the resolved input component identity so the renderer can
        // distinguish single DOM controls from grouped widgets that still extend
        // `_input` at the worker level.
        stateVariableDefinitions.forTargetInputComponentIdentity = {
            stateVariablesDeterminingDependencies: [
                "forTargetInputComponentIdx",
            ],
            returnDependencies({ stateValues }) {
                const forTargetInputComponentIdx =
                    stateValues.forTargetInputComponentIdx;

                if (
                    forTargetInputComponentIdx !== null &&
                    forTargetInputComponentIdx !== undefined
                ) {
                    return {
                        forTargetInputComponentIdentity: {
                            dependencyType: "componentIdentity",
                            componentIdx: forTargetInputComponentIdx,
                        },
                    };
                }

                return {};
            },
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        forTargetInputComponentIdentity:
                            dependencyValues.forTargetInputComponentIdentity ??
                            null,
                    },
                };
            },
        };

        stateVariableDefinitions.canBeAccessibilityLabel = {
            returnDependencies: () => ({
                forTargetInputComponentIdx: {
                    dependencyType: "stateVariable",
                    variableName: "forTargetInputComponentIdx",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        canBeAccessibilityLabel:
                            dependencyValues.forTargetInputComponentIdx !==
                            null,
                    },
                };
            },
        };

        // Group targets are widgets that should consume an external label via
        // `aria-labelledby` on the group container instead of `htmlFor` on a
        // single DOM control. Today that applies to matrixInput,
        // fractionInput, and non-inline choiceInput. Inline choiceInput remains
        // a single control because the react-select input exposes a concrete
        // input id.
        stateVariableDefinitions.forTargetIsGroup = {
            forRenderer: true,
            stateVariablesDeterminingDependencies: [
                "forTargetInputComponentIdentity",
            ],
            returnDependencies({ stateValues }) {
                const dependencies = {
                    forTargetInputComponentIdentity: {
                        dependencyType: "stateVariable",
                        variableName: "forTargetInputComponentIdentity",
                    },
                };

                const inputIdentity =
                    stateValues.forTargetInputComponentIdentity;

                if (inputIdentity?.componentType === "choiceInput") {
                    dependencies.choiceInputInline = {
                        dependencyType: "stateVariable",
                        componentIdx: inputIdentity.componentIdx,
                        variableName: "inline",
                    };
                }

                return dependencies;
            },
            definition({ dependencyValues, componentInfoObjects }) {
                const inputIdentity =
                    dependencyValues.forTargetInputComponentIdentity;

                if (!inputIdentity) {
                    return { setValue: { forTargetIsGroup: false } };
                }

                let forTargetIsGroup = false;

                if (
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: inputIdentity.componentType,
                        baseComponentType: "matrixInput",
                    }) ||
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: inputIdentity.componentType,
                        baseComponentType: "fractionInput",
                    })
                ) {
                    forTargetIsGroup = true;
                } else if (
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: inputIdentity.componentType,
                        baseComponentType: "choiceInput",
                    })
                ) {
                    forTargetIsGroup =
                        dependencyValues.choiceInputInline === false;
                }

                return { setValue: { forTargetIsGroup } };
            },
        };

        addClickTargetStateVariableDefinition(stateVariableDefinitions);

        return stateVariableDefinitions;
    }

    /**
     * The property a message suggests in place of a type change this label
     * doesn't stand in as (REFERENCES-2.2, `valuePropertyFor`): its text, which a
     * `<math>` or a `<number>` reads.
     */
    static valueProperties = { math: "text", number: "text" };

    static adapters = ["text"];

    async moveLabel({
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

    async labelClicked({
        actionId,
        gestureId,
        componentIdx,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (!(await this.stateValues.fixed)) {
            await this.coreFunctions.triggerChainedActions({
                triggeringAction: "click",
                componentIdx, // use componentIdx rather than this.componentIdx to get original componentIdx if adapted
                actionId,
                gestureId,
                sourceInformation,
                skipRendererUpdate,
            });
        }
    }

    async labelFocused({
        actionId,
        gestureId,
        componentIdx,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (!(await this.stateValues.fixed)) {
            await this.coreFunctions.triggerChainedActions({
                triggeringAction: "focus",
                componentIdx, // use componentIdx rather than this.componentIdx to get original componentIdx if adapted
                actionId,
                gestureId,
                sourceInformation,
                skipRendererUpdate,
            });
        }
    }
}

/**
 * Extract text from a label string consisting of regular text and latex snippets enclosed by `\(` and `\)`.
 *
 * For each latex string delimited by `\(` and `\)`, attempt to create a math expression from that latex.
 */
function extractTextFromLabel(labelValue) {
    let unprocessedText = labelValue;
    let text = "";
    let match = unprocessedText.match(/\\\((.*?)\\\)/);
    while (match) {
        let preChars = match.index;

        // add text before the latex piece found
        text += unprocessedText.slice(0, preChars);

        // attempt to convert the latex piece found
        text += latexToText(match[1]);

        // remove processed text and continue
        unprocessedText = unprocessedText.slice(preChars + match[0].length);
        match = unprocessedText.match(/\\\((.*?)\\\)/);
    }

    // add any leftover text after all latex pieces
    text += unprocessedText;

    return text;
}
