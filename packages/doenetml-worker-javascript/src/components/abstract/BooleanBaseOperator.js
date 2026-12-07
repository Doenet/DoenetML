import BooleanComponent from "../Boolean";
import { returnGroupIntoListEntriesOfComponentType } from "../commonsugar/lists";

export default class BooleanOperator extends BooleanComponent {
    static componentType = "_booleanOperator";

    static rendererType = "boolean";

    static descendantCompositesMustHaveAReplacement = false;

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["string"];

    static returnSugarInstructions() {
        let sugarInstructions = super.returnSugarInstructions();

        // Break the children into the entries of a list by the one rule for
        // lists (Doenet/DoenetML#2492) and wrap each in a boolean:
        // `<and>true false</and>`, or `<and>x > 1, y < 2</and>`. A reference
        // is an operand of its own, wherever it is written.
        const groupIntoListEntries = returnGroupIntoListEntriesOfComponentType({
            componentType: "boolean",
            componentsAreEntries: true,
            componentNameForDiagnostics: this.componentType,
        });

        let breakStringsIntoBooleansBySpaces = function ({
            matchedChildren,
            componentInfoObjects,
            nComponents,
            stateIdInfo,
            parentComponentType,
        }) {
            return groupIntoListEntries({
                matchedChildren,
                componentInfoObjects,
                nComponents,
                stateIdInfo,
                parentComponentType,
            });
        };

        sugarInstructions.push({
            replacementFunction: breakStringsIntoBooleansBySpaces,
        });

        return sugarInstructions;
    }

    static returnChildGroups() {
        return [
            {
                group: "booleans",
                // `_missing`: a bare reference to one thing that names
                // nothing (`$nothing`), a blank operand (D37), as
                // `<boolean extend="$nothing"/>` is
                componentTypes: ["boolean", "_missing"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        delete stateVariableDefinitions.parsedExpression;
        delete stateVariableDefinitions.mathChildrenByCode;

        // Whether a boolean it combines reads a blank, or is a reference
        // that names nothing, so that an award with credit doesn't credit
        // `<when><and>…</and></when>` for an empty input (D88 item 9).
        stateVariableDefinitions.readsBlank = {
            returnDependencies: () => ({
                matchBlanks: {
                    dependencyType: "stateVariable",
                    variableName: "matchBlanks",
                },
                booleanChildren: {
                    dependencyType: "child",
                    childGroups: ["booleans"],
                    variableNames: ["readsBlank"],
                    variablesOptional: true,
                },
            }),
            definition({ dependencyValues }) {
                const readsBlank =
                    !dependencyValues.matchBlanks &&
                    dependencyValues.booleanChildren.some(
                        (child) =>
                            child.componentType === "_missing" ||
                            Boolean(child.stateValues.readsBlank),
                    );
                return { setValue: { readsBlank } };
            },
        };

        let constructor = this;

        stateVariableDefinitions.value = {
            description:
                "The boolean result of applying this operator to its child boolean values.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            forRenderer: true,
            returnDependencies: () => ({
                matchBlanks: {
                    dependencyType: "stateVariable",
                    variableName: "matchBlanks",
                },
                booleanChildren: {
                    dependencyType: "child",
                    childGroups: ["booleans"],
                    variableNames: ["value", "valueMissing"],
                    variablesOptional: true,
                },
            }),
            definition: function ({ dependencyValues }) {
                // A missing operand (`valueMissing`: a value reference with
                // nothing to read, such as `$bl[$i]` with `$i` past the end
                // of the list) is not true (D88): `<and>$nothing
                // true</and>` is false, `<or>$nothing true</or>` true.
                return {
                    setValue: {
                        value: constructor.applyBooleanOperator(
                            dependencyValues.booleanChildren.map((x) =>
                                x.stateValues.valueMissing
                                    ? false
                                    : x.stateValues.value,
                            ),
                        ),
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }
}
