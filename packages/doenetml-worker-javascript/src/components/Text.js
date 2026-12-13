import {
    moveGraphicalObjectWithAnchorAction,
    returnAnchorAttributes,
    returnAnchorStateVariableDefinition,
} from "../utils/graphical";
import {
    returnSelectedStyleStateVariableDefinition,
    returnTextStyleDescriptionDefinitions,
} from "@doenet/utils";
import {
    returnTextPieceStateVariableDefinitions,
    textFromChildren,
} from "../utils/text";
import { plainComplex } from "../utils/math";
import InlineComponent from "./abstract/InlineComponent";
import me from "math-expressions";
import { addClickTargetStateVariableDefinition } from "../utils/triggering";
import {
    textChildValuesFromDesired,
    textFromMath,
    textToMath,
} from "../utils/valueFunctions/text";
import { valueOnBlankAttribute, withValueOnBlank } from "../utils/valueOnBlank";
import { textIsBlank } from "../utils/missing";
import { renameStateVariable } from "../utils/stateVariables";

export default class Text extends InlineComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            moveText: this.moveText.bind(this),
            textClicked: this.textClicked.bind(this),
            textFocused: this.textFocused.bind(this),
        });
    }
    static componentType = "text";
    // A value, of its value's type (LISTS-2.5, D46; `utils/componentKinds.ts`).
    static isValue = true;

    static componentDocs = {
        summary: "A text string",
    };
    static includeBlankStringChildren = true;

    static variableForImplicitProp = "value";
    static implicitPropReturnsSameType = true;

    static descendantCompositesMustHaveAReplacement = true;
    static descendantCompositesDefaultReplacementType = "text";

    // a value instead of a blank (VALUES-2.5, `BaseComponent.takesValueOnBlank`),
    // on `<text>`, not the tags built on it
    static get takesValueOnBlank() {
        return this.componentType === "text";
    }

    // A reference that redefines the text's value as a shadow (an `extend`
    // of an input or of a property, an adapter) redefines `valuePreBlank`,
    // so the text's `value` still takes `valueOnBlank` (as `<math>` names
    // `unnormalizedValue`)
    static get primaryStateVariableForDefinition() {
        return this.takesValueOnBlank ? "valuePreBlank" : undefined;
    }

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.draggable = {
            description: "Whether the text can be dragged on a graph.",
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

        attributes.isLatex = {
            description: "Whether the text content is treated as LaTeX.",
            createComponentOfType: "boolean",
            createStateVariable: "isLatex",
            defaultValue: false,
            public: true,
        };

        Object.assign(attributes, returnAnchorAttributes());

        if (this.takesValueOnBlank) {
            attributes.valueOnBlank = valueOnBlankAttribute(
                "text",
                "Text to use instead of a blank, when the text would be blank as a whole: an empty input, a response not yet given, or a reference that names nothing. A text that holds a blank among other words keeps it.",
            );
        }

        return attributes;
    }

    static returnChildGroups() {
        // Note: Latex class extends Text and depends on "textLike" being the first entry
        return [
            {
                group: "textLike",
                componentTypes: [
                    "string",
                    "text",
                    "_singleCharacterInline",
                    "_inlineRenderInlineChildren",
                    // a bare reference to one thing that names nothing
                    // (`$nothing`), which reads as a blank (VALUES-1.2)
                    "_missing",
                ],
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

        stateVariableDefinitions.inUnorderedList = {
            returnDependencies: () => ({
                sourceCompositeUnordered: {
                    dependencyType: "sourceCompositeStateVariable",
                    variableName: "unordered",
                    skipCopies: true,
                },
            }),
            definition({ dependencyValues, usedDefault }) {
                if (
                    dependencyValues.sourceCompositeUnordered !== null &&
                    !usedDefault.sourceCompositeUnordered
                ) {
                    return {
                        setValue: {
                            inUnorderedList: Boolean(
                                dependencyValues.sourceCompositeUnordered,
                            ),
                        },
                    };
                } else {
                    return {
                        setValue: {
                            inUnorderedList: false,
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.value = {
            description: "The text value.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: this.componentType,
            },
            hasEssential: true,
            returnDependencies: () => ({
                textLikeChildren: {
                    dependencyType: "child",
                    childGroups: ["textLike"],
                    // a missing child reads as a blank (`textFromComponent`,
                    // VALUES-1.2); like any child, whether or not it is hidden, as
                    // a `<text>` reads its children's values and ignores
                    // their `hide`
                    variableNames: ["text", "valueMissing"],
                    variablesOptional: true,
                },
            }),
            defaultValue: "",
            set: (x) => (x === null ? "" : String(x)),
            definition: function ({ dependencyValues }) {
                if (dependencyValues.textLikeChildren.length === 0) {
                    return {
                        useEssentialOrDefaultValue: {
                            value: true,
                        },
                    };
                }

                let value = textFromChildren(dependencyValues.textLikeChildren);

                return { setValue: { value } };
            },
            inverseDefinition: function ({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                let numChildren = dependencyValues.textLikeChildren.length;

                if (numChildren > 0) {
                    const childValues = textChildValuesFromDesired({
                        desiredValue: desiredStateVariableValues.value,
                        numChildren,
                        compositeReplacementRange:
                            dependencyValues.textLikeChildren
                                .compositeReplacementRange,
                    });
                    if (childValues === null) {
                        return { success: false };
                    }
                    return {
                        success: true,
                        instructions: childValues.map((v, i) => ({
                            setDependency: "textLikeChildren",
                            desiredValue: v,
                            childIndex: i,
                            variableIndex: 0,
                        })),
                    };
                }
                // no children, so set essential value to the desired value
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "value",
                            value:
                                desiredStateVariableValues.value === null
                                    ? ""
                                    : String(desiredStateVariableValues.value),
                        },
                    ],
                };
            },
        };

        if (this.takesValueOnBlank) {
            // a value instead of a blank, when `valueOnBlank` is given (VALUES-2.5).
            // The value the text holds, its essential one included
            // (`<text/>`, or one an input bound to it wrote), is
            // `valuePreBlank` (saved state holds a write under that name);
            // `value` is it, or `valueOnBlank` while it is blank, as for a
            // `<math>`.
            renameStateVariable({
                stateVariableDefinitions,
                oldName: "value",
                newName: "valuePreBlank",
            });
            const valuePreBlank = stateVariableDefinitions.valuePreBlank;
            valuePreBlank.essentialVarName = "value";
            delete valuePreBlank.public;
            delete valuePreBlank.shadowingInstructions;
            valuePreBlank.description =
                "The text value before `valueOnBlank` takes the place of a blank.";

            stateVariableDefinitions.value = withValueOnBlank(
                {
                    description: "The text value.",
                    public: true,
                    // what an empty one is, and how a value given to it is
                    // made a text, for a reference that redefines it as a
                    // shadow (an adapter, an entry that is not there)
                    defaultValue: "",
                    set: valuePreBlank.set,
                    shadowingInstructions: {
                        createComponentOfType: this.componentType,
                    },
                    returnDependencies: () => ({
                        valuePreBlank: {
                            dependencyType: "stateVariable",
                            variableName: "valuePreBlank",
                        },
                    }),
                    definition: ({ dependencyValues }) => ({
                        setValue: { value: dependencyValues.valuePreBlank },
                    }),
                    inverseDefinition: ({ desiredStateVariableValues }) => ({
                        success: true,
                        instructions: [
                            {
                                setDependency: "valuePreBlank",
                                desiredValue: desiredStateVariableValues.value,
                            },
                        ],
                    }),
                },
                textIsBlank,
            );
        }

        stateVariableDefinitions.text = {
            description: "The text rendered as a plain text string.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            forRenderer: true,
            returnDependencies: () => ({
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: { text: dependencyValues.value },
            }),
            inverseDefinition: ({ desiredStateVariableValues }) => ({
                success: true,
                instructions: [
                    {
                        setDependency: "value",
                        desiredValue: desiredStateVariableValues.text,
                    },
                ],
            }),
        };

        stateVariableDefinitions.math = {
            description: "The text parsed as a math expression.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "math",
            },
            forRenderer: true,
            returnDependencies: () => ({
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
                },
                isLatex: {
                    dependencyType: "stateVariable",
                    variableName: "isLatex",
                },
            }),
            definition({ dependencyValues }) {
                return { setValue: { math: textToMath(dependencyValues) } };
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                // Not a `NaN` (`x` typed into an input bound to an entry of
                // a `<numberList>` made from the text): a text that isn't a
                // number makes a missing number, not `NaN` (VALUES-1.2), so the
                // write is refused and the input snaps back (INTERACTION-1.1), as a
                // `<number>` made from a text refuses it (`Number.js`).
                const desiredTree = desiredStateVariableValues.math?.tree;
                if (
                    typeof desiredTree === "number" &&
                    Number.isNaN(desiredTree)
                ) {
                    return { success: false };
                }
                const text = textFromMath({
                    math: desiredStateVariableValues.math,
                    isLatex: dependencyValues.isLatex,
                });
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "value",
                            desiredValue: text,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.number = {
            description: "The text parsed as a number.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            forRenderer: true,
            returnDependencies: () => ({
                math: {
                    dependencyType: "stateVariable",
                    variableName: "math",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        // `?? NaN` rather than `evaluateToNumber`: a
                        // *complex* result has to survive here —
                        // `<number><text>3+4i</text></number>` reads this
                        // through `Number.js`, which keeps complex values —
                        // and `evaluateToNumber` would flatten it. "No value"
                        // is already `NaN`, so the `??` is now belt and braces
                        // against a `null` from somewhere else entirely.
                        //
                        // `plainComplex` because this is `public` and
                        // `forRenderer`: the math.js `Complex` it would
                        // otherwise hold is structured-cloned to the main
                        // thread, where its prototype does not survive.
                        number: plainComplex(
                            dependencyValues.math.evaluate_to_constant() ?? NaN,
                        ),
                    },
                };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "math",
                            desiredValue: me.fromAst(
                                Number(desiredStateVariableValues.number),
                            ),
                        },
                    ],
                };
            },
        };

        let pieceDefs = returnTextPieceStateVariableDefinitions();
        Object.assign(stateVariableDefinitions, pieceDefs);

        addClickTargetStateVariableDefinition(stateVariableDefinitions);

        return stateVariableDefinitions;
    }

    static adapters = ["math", "number"];

    async moveText({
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

    async textClicked({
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

    async textFocused({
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
