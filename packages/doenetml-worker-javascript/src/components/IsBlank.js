import BooleanComponent from "./Boolean";
import { MISSING_TEXT, textIsBlank } from "../utils/missing";
import { valueHoldsBlank } from "../utils/booleanLogic";

/**
 * `<isBlank>`: whether its one child is wholly blank, `＿` (D88 items 5 and
 * 8). It is true for a math that is `＿` (an input left blank, a response
 * not yet given, a math that doesn't parse), a number with no value because
 * it is computed from a blank, a text that is `＿` or empty, and a reference
 * that names nothing. It is false otherwise, a math or text holding a blank
 * part (`x + ＿`, `x ＿ y`) and a boolean included, and it is never blank
 * itself. `isblank()` in a boolean's text is the same test
 * (`evaluateLogic`).
 */
export default class IsBlank extends BooleanComponent {
    static componentType = "isBlank";
    static rendererType = "boolean";

    static componentDocs = {
        summary:
            "True when its child is blank: an input left empty, a response not yet given, or a value with no usable value",
    };

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["string"];

    static returnSugarInstructions() {
        const sugarInstructions = [];

        // Text written, alone or with references (`<isBlank>＿</isBlank>`,
        // `<isBlank>$m + 1</isBlank>`), is one math, as in `<isNumber>`. A
        // single reference keeps its own type.
        function wrapStringsAndMacros({
            matchedChildren,
            nComponents,
            stateIdInfo,
        }) {
            if (
                !matchedChildren.every(
                    (child) =>
                        typeof child === "string" ||
                        (child.extending && "Ref" in child.extending),
                )
            ) {
                return { success: false };
            }
            if (
                matchedChildren.length === 1 &&
                typeof matchedChildren[0] !== "string"
            ) {
                return { success: false };
            }
            if (
                matchedChildren.every(
                    (child) => typeof child === "string" && child.trim() === "",
                )
            ) {
                return { success: false };
            }

            return {
                success: true,
                newChildren: [
                    {
                        type: "serialized",
                        componentType: "math",
                        componentIdx: nComponents++,
                        stateId: stateIdInfo
                            ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                            : undefined,
                        attributes: {},
                        doenetAttributes: {},
                        state: {},
                        children: matchedChildren,
                    },
                ],
                nComponents,
            };
        }

        sugarInstructions.push({
            replacementFunction: wrapStringsAndMacros,
        });

        return sugarInstructions;
    }

    static returnChildGroups() {
        return [
            {
                group: "values",
                // `_missing`: a bare reference to one thing that names
                // nothing (`$nothing`), which is blank
                componentTypes: [
                    "math",
                    "number",
                    "text",
                    "boolean",
                    "_missing",
                ],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        delete stateVariableDefinitions.parsedExpression;
        delete stateVariableDefinitions.mathChildrenByCode;

        stateVariableDefinitions.value = {
            description: "Whether the child is blank.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            forRenderer: true,
            returnDependencies: () => ({
                valueChildren: {
                    dependencyType: "child",
                    childGroups: ["values"],
                    variableNames: ["value", "valueMissing"],
                    variablesOptional: true,
                },
            }),
            definition({ dependencyValues, componentInfoObjects }) {
                const children = dependencyValues.valueChildren;
                if (children.length !== 1) {
                    return { setValue: { value: false } };
                }
                const child = children[0];
                const isType = (baseComponentType) =>
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: child.componentType,
                        baseComponentType,
                    });
                let value;
                if (isType("boolean")) {
                    // a boolean is never blank (D88)
                    value = false;
                } else if (child.stateValues.valueMissing) {
                    value = true;
                } else if (isType("math")) {
                    value = child.stateValues.value?.tree === MISSING_TEXT;
                } else if (isType("text")) {
                    value = textIsBlank(child.stateValues.value);
                } else {
                    // a number is blank only while it is missing, computed
                    // from a blank (`<number>$mi + 1</number>`)
                    value = false;
                }
                return { setValue: { value } };
            },
        };

        // Whether its child is, or holds, a blank, as for `isblank()` in a
        // `<when>`'s text: an award with credit doesn't credit
        // `<when><isBlank>$mi</isBlank></when>` for an empty `mi` (D88 item
        // 9). `matchBlanks` doesn't apply: `<isBlank>` compares nothing.
        stateVariableDefinitions.readsBlank = {
            returnDependencies: () => ({
                valueChildren: {
                    dependencyType: "child",
                    childGroups: ["values"],
                    variableNames: ["value", "valueMissing", "readsBlank"],
                    variablesOptional: true,
                },
            }),
            definition({ dependencyValues, componentInfoObjects }) {
                const readsBlank = dependencyValues.valueChildren.some(
                    (child) =>
                        componentInfoObjects.isInheritedComponentType({
                            inheritedComponentType: child.componentType,
                            baseComponentType: "boolean",
                        })
                            ? Boolean(child.stateValues.readsBlank)
                            : valueHoldsBlank(child),
                );
                return { setValue: { readsBlank } };
            },
        };

        return stateVariableDefinitions;
    }
}
