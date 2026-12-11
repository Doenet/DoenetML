import ValueListComponent from "./abstract/ValueListComponent";
import me from "math-expressions";
import { vectorOperators } from "@doenet/utils";
import { returnNumberDisplayAttributeComponentShadowing } from "../utils/numberDisplay";
import { codedDiagnostic } from "../utils/diagnostics";
import { levelFromSource } from "../utils/decidedByDoenetML";
import { evaluateToNumber, isNumericConstant } from "../utils/math";

/**
 * The iterates of a function: a collection (LISTS-1.3, D41 decision 5), so a
 * list component (`ValueListComponent`) of maths, shown as its iterates
 * separated by commas. `$fi[2]` is the second iterate, a property after it
 * applies to each iterate, and `numItems` is the number of iterates.
 */
export default class FunctionIterates extends ValueListComponent {
    static componentType = "functionIterates";

    static componentDocs = {
        summary: "List of values produced by iterating a function",
    };

    static listEntryComponentType = "math";

    static listEntryValuesVariable = "allIterates";

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.numIterates = {
            description: "Number of iterations to compute.",
            createComponentOfType: "integer",
            createStateVariable: "numIterates",
            defaultValue: 0,
            public: true,
        };
        attributes.forceSymbolic = {
            description: "Whether to force symbolic evaluation.",
            createComponentOfType: "boolean",
            createStateVariable: "forceSymbolic",
            defaultValue: false,
            public: true,
        };
        attributes.forceNumeric = {
            description: "Whether to force numeric evaluation.",
            createComponentOfType: "boolean",
            createStateVariable: "forceNumeric",
            defaultValue: false,
            public: true,
        };
        attributes.initialValue = {
            createComponentOfType: "math",
            createStateVariable: "initialValue",
            defaultValue: me.fromAst("\uff3f"),
            description:
                "Starting value passed to the function on the first iteration.",
        };
        attributes.function = {
            createComponentOfType: "function",
            description: "The function to iterate.",
        };

        return attributes;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        stateVariableDefinitions.numDimensions = {
            description: "Number of dimensions of each iterate.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({
                functionAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "function",
                    variableNames: ["numInputs", "numOutputs"],
                },
                // whether the function is written in the DoenetML, so one
                // whose inputs and outputs don't match is a warning, or comes
                // from values that can change, so it is an info (DIAGNOSTICS-2.2)
                functionDecidedByDoenetML: {
                    dependencyType: "decidedByDoenetML",
                    attributeNames: ["function"],
                },
            }),
            definition({ dependencyValues }) {
                if (!dependencyValues.functionAttr) {
                    return { setValue: { numDimensions: 0 } };
                } else if (
                    dependencyValues.functionAttr.stateValues.numInputs !==
                    dependencyValues.functionAttr.stateValues.numOutputs
                ) {
                    let numInputs =
                        dependencyValues.functionAttr.stateValues.numInputs;
                    let numOutputs =
                        dependencyValues.functionAttr.stateValues.numOutputs;
                    let warning = codedDiagnostic({
                        type: levelFromSource(
                            dependencyValues.functionDecidedByDoenetML,
                        ),
                        code: "doenet-w0056",
                        args: { inputs: numInputs, outputs: numOutputs },
                        position:
                            dependencyValues.functionAttr.position || undefined,
                    });
                    return {
                        setValue: { numDimensions: 0 },
                        conditionDiagnostics: [warning],
                    };
                } else {
                    return {
                        setValue: {
                            numDimensions:
                                dependencyValues.functionAttr.stateValues
                                    .numInputs,
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.allIterates = {
            description: "All computed iterates of the function.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "mathList",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                functionAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "function",
                    variableNames: ["symbolicfs", "numericalfs", "symbolic"],
                },
                forceSymbolic: {
                    dependencyType: "stateVariable",
                    variableName: "forceSymbolic",
                },
                forceNumeric: {
                    dependencyType: "stateVariable",
                    variableName: "forceNumeric",
                },
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
                initialValue: {
                    dependencyType: "stateVariable",
                    variableName: "initialValue",
                },
                numIterates: {
                    dependencyType: "stateVariable",
                    variableName: "numIterates",
                },
            }),
            definition({ dependencyValues }) {
                let allIterates = [];
                let functionComp = dependencyValues.functionAttr;
                let initialValue = dependencyValues.initialValue;
                let symbolic =
                    !dependencyValues.forceNumeric &&
                    (functionComp.stateValues.symbolic ||
                        dependencyValues.forceSymbolic);
                let numIterates = dependencyValues.numIterates;

                if (
                    !functionComp ||
                    dependencyValues.numDimensions === 0 ||
                    !(
                        dependencyValues.numDimensions === 1 ||
                        (Array.isArray(initialValue.tree) &&
                            vectorOperators.includes(initialValue.tree[0]) &&
                            initialValue.tree.length ===
                                dependencyValues.numDimensions + 1)
                    )
                ) {
                    allIterates = Array(numIterates).fill(me.fromAst("\uff3f"));
                    return { setValue: { allIterates } };
                }

                if (symbolic) {
                    if (dependencyValues.numDimensions === 1) {
                        let symbolicf = functionComp.stateValues.symbolicfs[0];
                        let value = initialValue;
                        for (let ind = 0; ind < numIterates; ind++) {
                            value = symbolicf(value);
                            allIterates.push(value);
                        }
                    } else {
                        let symbolicfs = functionComp.stateValues.symbolicfs;
                        let value = initialValue.tree
                            .slice(1)
                            .map((v) => me.fromAst(v));
                        for (let ind = 0; ind < numIterates; ind++) {
                            let iterComps = [];
                            for (
                                let i = 0;
                                i < dependencyValues.numDimensions;
                                i++
                            ) {
                                iterComps.push(symbolicfs[i](...value).tree);
                            }
                            allIterates.push(
                                me.fromAst(["vector", ...iterComps]),
                            );
                            value = iterComps.map((v) => me.fromAst(v));
                        }
                    }
                } else {
                    if (dependencyValues.numDimensions === 1) {
                        let numericalf =
                            functionComp.stateValues.numericalfs[0];
                        let value = initialValue.evaluate_to_constant();
                        if (!isNumericConstant(value)) {
                            allIterates = Array(numIterates).fill(
                                me.fromAst("\uff3f"),
                            );
                        } else {
                            for (let ind = 0; ind < numIterates; ind++) {
                                value = numericalf(value);
                                allIterates.push(me.fromAst(value));
                            }
                        }
                    } else {
                        let numericalfs = functionComp.stateValues.numericalfs;
                        let value = initialValue.tree
                            .slice(1)
                            // `evaluateToNumber`, not the bare call: a
                            // component with no numeric value has to reach the
                            // numerical function as `NaN` and come back out as
                            // `NaN`, rather than as the orbit of some other
                            // point. The iterates then read `(NaN,NaN)`, which
                            // is this branch's spelling of "no value" — the
                            // one-dimensional branch above spells it `＿`
                            // instead, and the suite pins both.
                            .map((x) => evaluateToNumber(me.fromAst(x)));
                        for (let ind = 0; ind < numIterates; ind++) {
                            let iterComps = [];
                            for (
                                let i = 0;
                                i < dependencyValues.numDimensions;
                                i++
                            ) {
                                iterComps.push(numericalfs[i](...value));
                            }
                            allIterates.push(
                                me.fromAst(["vector", ...iterComps]),
                            );
                            value = iterComps;
                        }
                    }
                }

                return { setValue: { allIterates } };
            },
        };

        stateVariableDefinitions.allIteratesWithInitial = {
            description: "All iterates including the initial value.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "mathList",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                initialValue: {
                    dependencyType: "stateVariable",
                    variableName: "initialValue",
                },
                allIterates: {
                    dependencyType: "stateVariable",
                    variableName: "allIterates",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        allIteratesWithInitial: [
                            dependencyValues.initialValue,
                            ...dependencyValues.allIterates,
                        ],
                    },
                };
            },
        };

        stateVariableDefinitions.iterates = {
            description: "The list of iterate values.",
            isArray: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            entryPrefixes: ["iterate"],
            returnArraySizeDependencies: () => ({
                numIterates: {
                    dependencyType: "stateVariable",
                    variableName: "numIterates",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numIterates];
            },
            returnArrayDependenciesByKey() {
                let globalDependencies = {
                    allIterates: {
                        dependencyType: "stateVariable",
                        variableName: "allIterates",
                    },
                };

                return { globalDependencies };
            },
            arrayDefinitionByKey({ globalDependencyValues, arraySize }) {
                let iterates = {};

                for (let ind = 0; ind < arraySize[0]; ind++) {
                    iterates[ind] = globalDependencyValues.allIterates[ind];
                }

                return { setValue: { iterates } };
            },
        };

        stateVariableDefinitions.finalIterate = {
            description: "The last iterate value.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            stateVariablesDeterminingDependencies: ["numIterates"],
            returnDependencies({ stateValues }) {
                if (
                    !Number.isFinite(stateValues.numIterates) ||
                    stateValues.numIterates < 0
                ) {
                    return {};
                }

                if (stateValues.numIterates > 0) {
                    return {
                        finalIterate: {
                            dependencyType: "stateVariable",
                            variableName: `iterate${stateValues.numIterates}`,
                        },
                    };
                } else {
                    return {
                        finalIterate: {
                            dependencyType: "stateVariable",
                            variableName: "initialValue",
                        },
                    };
                }
            },
            definition({ dependencyValues }) {
                return {
                    setValue: { finalIterate: dependencyValues.finalIterate },
                };
            },
        };

        return stateVariableDefinitions;
    }
}
