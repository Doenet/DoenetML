import FunctionBaseOperator from "./abstract/FunctionBaseOperator";
import me from "math-expressions";
import { vectorOperators, functionOperatorDefinitions } from "@doenet/utils";
import { isValidVariable, returnNVariables } from "../utils/math";
import { codedDiagnostic } from "../utils/diagnostics";
import { levelFromSource } from "../utils/decidedByDoenetML";

export class ClampFunction extends FunctionBaseOperator {
    static componentType = "clampFunction";

    static componentDocs = {
        summary: "A function clamped to a specified output range",
    };
    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.lowerValue = {
            description: "Lower bound for the operator's range.",
            createComponentOfType: "number",
            createStateVariable: "lowerValue",
            defaultValue: 0,
            public: true,
        };
        attributes.upperValue = {
            description: "Upper bound for the operator's range.",
            createComponentOfType: "number",
            createStateVariable: "upperValue",
            defaultValue: 1,
            public: true,
        };

        return attributes;
    }

    static returnStateVariableDefinitions(numerics) {
        let stateVariableDefinitions = super.returnStateVariableDefinitions(
            numerics,
        );

        stateVariableDefinitions.numericalFunctionOperator = {
            additionalStateVariablesDefined: [
                "numericalFunctionOperatorArguments",
            ],
            returnDependencies: () => ({
                lowerValue: {
                    dependencyType: "stateVariable",
                    variableName: "lowerValue",
                },
                upperValue: {
                    dependencyType: "stateVariable",
                    variableName: "upperValue",
                },
            }),
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        numericalFunctionOperator:
                            functionOperatorDefinitions.clampFunction(
                                dependencyValues.lowerValue,
                                dependencyValues.upperValue,
                            ),
                        numericalFunctionOperatorArguments: [
                            dependencyValues.lowerValue,
                            dependencyValues.upperValue,
                        ],
                    },
                };
            },
        };

        stateVariableDefinitions.symbolicFunctionOperator = {
            returnDependencies: () => ({
                numericalFunctionOperator: {
                    dependencyType: "stateVariable",
                    variableName: "numericalFunctionOperator",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        symbolicFunctionOperator: (x) =>
                            me.fromAst(
                                dependencyValues.numericalFunctionOperator(
                                    x.evaluate_to_constant(),
                                ),
                            ),
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }
}

export class WrapFunctionPeriodic extends FunctionBaseOperator {
    static componentType = "wrapFunctionPeriodic";

    static componentDocs = {
        summary: "A function wrapped into a periodic output range",
    };
    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.lowerValue = {
            createComponentOfType: "number",
            createStateVariable: "lowerValue",
            defaultValue: 0,
            public: true,
            description: "Lower bound for the operator's range.",
        };
        attributes.upperValue = {
            createComponentOfType: "number",
            createStateVariable: "upperValue",
            defaultValue: 1,
            public: true,
            description: "Upper bound for the operator's range.",
        };
        return attributes;
    }

    static returnStateVariableDefinitions(numerics) {
        let stateVariableDefinitions = super.returnStateVariableDefinitions(
            numerics,
        );

        stateVariableDefinitions.numericalFunctionOperator = {
            additionalStateVariablesDefined: [
                "numericalFunctionOperatorArguments",
            ],
            returnDependencies: () => ({
                lowerValue: {
                    dependencyType: "stateVariable",
                    variableName: "lowerValue",
                },
                upperValue: {
                    dependencyType: "stateVariable",
                    variableName: "upperValue",
                },
            }),
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        numericalFunctionOperator:
                            functionOperatorDefinitions.wrapFunctionPeriodic(
                                dependencyValues.lowerValue,
                                dependencyValues.upperValue,
                            ),
                        numericalFunctionOperatorArguments: [
                            dependencyValues.lowerValue,
                            dependencyValues.upperValue,
                        ],
                    },
                };
            },
        };

        stateVariableDefinitions.symbolicFunctionOperator = {
            returnDependencies: () => ({
                numericalFunctionOperator: {
                    dependencyType: "stateVariable",
                    variableName: "numericalFunctionOperator",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        symbolicFunctionOperator: (x) =>
                            me.fromAst(
                                dependencyValues.numericalFunctionOperator(
                                    x.evaluate_to_constant(),
                                ),
                            ),
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }
}

export class Derivative extends FunctionBaseOperator {
    static componentType = "derivative";

    static componentDocs = {
        summary: "The derivative of a function",
    };
    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.derivVariables = {
            createComponentOfType: "_variableNameList",
            description: "Names of variables to differentiate with respect to.",
            replacesOnReference: ["derivVariable"],
        };
        attributes.derivVariable = {
            createComponentOfType: "_variableName",
            description:
                "Name of the variable to differentiate with respect to.",
            replacesOnReference: ["derivVariables"],
        };

        return attributes;
    }

    static returnStateVariableDefinitions(numerics) {
        let stateVariableDefinitions = super.returnStateVariableDefinitions(
            numerics,
        );

        stateVariableDefinitions.operatorBasedOnFormulaIfAvailable = {
            returnDependencies: () => ({}),
            definition: () => ({
                setValue: { operatorBasedOnFormulaIfAvailable: true },
            }),
        };

        stateVariableDefinitions.operatorComposesWithOriginal = {
            returnDependencies: () => ({}),
            definition: () => ({
                setValue: { operatorComposesWithOriginal: false },
            }),
        };

        stateVariableDefinitions.haveFunctionChild = {
            returnDependencies: () => ({
                functionChild: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        haveFunctionChild:
                            dependencyValues.functionChild.length > 0,
                    },
                };
            },
        };

        stateVariableDefinitions.numInputs = {
            description: "Number of input variables.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            stateVariablesDeterminingDependencies: ["haveFunctionChild"],
            returnDependencies({ stateValues }) {
                let dependencies = {
                    numInputsAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "numInputs",
                        variableNames: ["value"],
                    },
                    functionChild: {
                        dependencyType: "child",
                        childGroups: ["functions"],
                        variableNames: ["numInputs"],
                    },
                    variablesAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "variables",
                        variableNames: ["numComponents"],
                        dontRecurseToShadowsIfHaveAttribute: "variable",
                    },
                    variableAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "variable",
                        dontRecurseToShadowsIfHaveAttribute: "variables",
                    },
                };

                if (stateValues.haveFunctionChild) {
                    // decided with the number of inputs, so reported when
                    // the derivative is made
                    dependencies.variablesDropInputs = {
                        dependencyType: "stateVariable",
                        variableName: "variablesDropInputs",
                    };
                } else {
                    dependencies.derivVariablesAttr = {
                        dependencyType: "attributeComponent",
                        attributeName: "derivVariables",
                        variableNames: ["variables"],
                        dontRecurseToShadowsIfHaveAttribute: "derivVariable",
                    };
                }

                return dependencies;
            },
            definition({ dependencyValues }) {
                if (dependencyValues.numInputsAttr !== null) {
                    let numInputs =
                        dependencyValues.numInputsAttr.stateValues.value;
                    if (!(numInputs >= 0)) {
                        numInputs = 1;
                    }
                    return { setValue: { numInputs } };
                } else if (
                    dependencyValues.variablesAttr !== null ||
                    dependencyValues.variableAttr !== null
                ) {
                    return {
                        setValue: {
                            numInputs: Math.max(
                                1,
                                dependencyValues.variablesAttr?.stateValues
                                    .numComponents || 0,
                            ),
                        },
                    };
                } else if (dependencyValues.functionChild.length > 0) {
                    return {
                        setValue: {
                            numInputs:
                                dependencyValues.functionChild[0].stateValues
                                    .numInputs,
                        },
                    };
                } else if (dependencyValues.derivVariablesAttr !== null) {
                    let nUniqueDerivVariables = [
                        ...new Set(
                            dependencyValues.derivVariablesAttr.stateValues.variables.map(
                                (x) => x.subscripts_to_strings().tree,
                            ),
                        ),
                    ].length;

                    return { setValue: { numInputs: nUniqueDerivVariables } };
                } else {
                    return { setValue: { numInputs: 1 } };
                }
            },
        };

        // The warning that `variables` drops some of the function's
        // variables (`droppedVariablesDiagnostic`), decided where they are
        // written: a copy (`$d`, `extend`, `copy`, `$$d(1, 2)`'s function)
        // reports nothing more unless its own tag writes them (DIAGNOSTICS-2.4).
        stateVariableDefinitions.variablesDropInputs = {
            returnDependencies: () => ({
                numInputsAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "numInputs",
                },
                variablesAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "variables",
                    variableNames: ["variables"],
                    dontRecurseToShadowsIfHaveAttribute: "variable",
                },
                variableAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "variable",
                    variableNames: ["value"],
                    dontRecurseToShadowsIfHaveAttribute: "variables",
                },
                functionChild: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: ["variables"],
                },
                derivVariablesAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "derivVariables",
                },
                derivVariableAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "derivVariable",
                },
                // a copy, linked or not (`$d`, `copy="$d"`), shows its
                // source's variables, which the source reports (DIAGNOSTICS-2.4),
                // unless its tag writes its own
                shadowSource: {
                    dependencyType: "shadowSource",
                },
                unlinkedCopySource: {
                    dependencyType: "unlinkedCopySource",
                },
                // the tag as written, to quote the attribute (DIAGNOSTICS-2.3)
                doenetML: {
                    dependencyType: "doenetML",
                },
                // whether the DoenetML decides both counts (DIAGNOSTICS-2.2), asked
                // of their dimension, as a drag changes a function's
                // values, not how many inputs it has
                countsDecidedByDoenetML: {
                    dependencyType: "decidedByDoenetML",
                    attributeNames: ["variables", "variable"],
                    childGroups: ["functions"],
                    dimension: true,
                },
            }),
            definition({ dependencyValues }) {
                const conditionDiagnostics =
                    droppedVariablesDiagnostic(dependencyValues);
                return {
                    setValue: {
                        variablesDropInputs: conditionDiagnostics.length > 0,
                    },
                    conditionDiagnostics,
                };
            },
        };

        stateVariableDefinitions.variables = {
            description: "Names of the input variables.",
            isArray: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "_variableName",
            },
            entryPrefixes: ["variable"],
            returnArraySizeDependencies: () => ({
                numInputs: {
                    dependencyType: "stateVariable",
                    variableName: "numInputs",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numInputs];
            },
            stateVariablesDeterminingDependencies: ["haveFunctionChild"],
            returnArrayDependenciesByKey({ stateValues }) {
                let globalDependencies = {
                    variablesAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "variables",
                        variableNames: ["variables"],
                        dontRecurseToShadowsIfHaveAttribute: "variable",
                    },
                    variableAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "variable",
                        variableNames: ["value"],
                        dontRecurseToShadowsIfHaveAttribute: "variables",
                    },
                    parentVariableForChild: {
                        dependencyType: "parentStateVariable",
                        variableName: "variableForChild",
                    },
                    isInterpolatedFunction: {
                        dependencyType: "stateVariable",
                        variableName: "isInterpolatedFunction",
                    },
                    haveFunctionChild: {
                        dependencyType: "stateVariable",
                        variableName: "haveFunctionChild",
                    },
                };

                if (stateValues.haveFunctionChild) {
                    globalDependencies.functionChild = {
                        dependencyType: "child",
                        childGroups: ["functions"],
                        variableNames: ["variables"],
                    };
                } else {
                    globalDependencies.derivVariablesAttr = {
                        dependencyType: "attributeComponent",
                        attributeName: "derivVariables",
                        variableNames: ["variables"],
                        dontRecurseToShadowsIfHaveAttribute: "derivVariable",
                    };
                    globalDependencies.derivVariableAttr = {
                        dependencyType: "attributeComponent",
                        attributeName: "derivVariable",
                        variableNames: ["value"],
                        dontRecurseToShadowsIfHaveAttribute: "derivVariables",
                    };
                }

                return { globalDependencies };
            },
            arrayDefinitionByKey({
                globalDependencyValues,
                arraySize,
                usedDefault,
            }) {
                if (
                    globalDependencyValues.variablesAttr !== null ||
                    globalDependencyValues.variableAttr !== null
                ) {
                    let variablesSpecified =
                        globalDependencyValues.variablesAttr?.stateValues
                            .variables;
                    if (!variablesSpecified) {
                        variablesSpecified = [
                            globalDependencyValues.variableAttr.stateValues
                                .value,
                        ];
                    }
                    return {
                        setValue: {
                            variables: returnNVariables(
                                arraySize[0],
                                variablesSpecified,
                            ),
                        },
                    };
                } else if (globalDependencyValues.haveFunctionChild) {
                    // This function's numInputs can be larger than the
                    // child's (e.g., when set by a numInputs attribute).
                    // Inputs the child doesn't have get default names that
                    // differ from the child's variables.
                    return {
                        setValue: {
                            variables: returnNVariables(
                                arraySize[0],
                                globalDependencyValues.functionChild[0]
                                    .stateValues.variables,
                            ),
                        },
                    };
                } else if (
                    globalDependencyValues.derivVariablesAttr !== null ||
                    globalDependencyValues.derivVariableAttr !== null
                ) {
                    let variablesSpecified = [];
                    let variablesSpecifiedTrans = [];

                    let variablesFromAttribute =
                        globalDependencyValues.derivVariablesAttr?.stateValues
                            .variables;
                    if (!variablesFromAttribute) {
                        variablesFromAttribute = [
                            globalDependencyValues.derivVariableAttr.stateValues
                                .value,
                        ];
                    }

                    for (let variable of variablesFromAttribute) {
                        let variableTrans =
                            variable.subscripts_to_strings().tree;

                        if (!variablesSpecifiedTrans.includes(variableTrans)) {
                            variablesSpecified.push(variable);
                            variablesSpecifiedTrans.push(variableTrans);
                        }
                    }

                    return {
                        setValue: {
                            variables: returnNVariables(
                                arraySize[0],
                                variablesSpecified,
                            ),
                        },
                    };
                } else if (
                    globalDependencyValues.parentVariableForChild &&
                    !usedDefault.parentVariableForChild
                ) {
                    return {
                        setValue: {
                            variables: Array(arraySize[0]).fill(
                                globalDependencyValues.parentVariableForChild,
                            ),
                        },
                    };
                } else {
                    return {
                        setValue: {
                            variables: returnNVariables(arraySize[0], []),
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.numDerivatives = {
            description: "Number of derivatives applied.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies() {
                let dependencies = {
                    derivVariablesAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "derivVariables",
                        variableNames: ["numComponents"],
                        dontRecurseToShadowsIfHaveAttribute: "derivVariable",
                    },
                };

                return dependencies;
            },
            definition({ dependencyValues }) {
                if (dependencyValues.derivVariablesAttr !== null) {
                    return {
                        setValue: {
                            numDerivatives:
                                dependencyValues.derivVariablesAttr.stateValues
                                    .numComponents,
                        },
                    };
                } else {
                    return { setValue: { numDerivatives: 1 } };
                }
            },
        };

        stateVariableDefinitions.derivVariables = {
            description:
                "Variables with respect to which derivatives are taken.",
            isArray: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "_variableName",
            },
            entryPrefixes: ["derivVariable"],
            returnArraySizeDependencies: () => ({
                numDerivatives: {
                    dependencyType: "stateVariable",
                    variableName: "numDerivatives",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numDerivatives];
            },
            returnArrayDependenciesByKey() {
                let globalDependencies = {
                    derivVariablesAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "derivVariables",
                        variableNames: ["variables"],
                        dontRecurseToShadowsIfHaveAttribute: "derivVariable",
                    },
                    derivVariableAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "derivVariable",
                        variableNames: ["value"],
                        dontRecurseToShadowsIfHaveAttribute: "derivVariables",
                    },
                    variable1: {
                        dependencyType: "stateVariable",
                        variableName: "variable1",
                    },
                };

                return { globalDependencies };
            },
            arrayDefinitionByKey({ globalDependencyValues }) {
                if (globalDependencyValues.derivVariablesAttr !== null) {
                    return {
                        setValue: {
                            derivVariables:
                                globalDependencyValues.derivVariablesAttr
                                    .stateValues.variables,
                        },
                    };
                } else if (globalDependencyValues.derivVariableAttr !== null) {
                    return {
                        setValue: {
                            derivVariables: [
                                globalDependencyValues.derivVariableAttr
                                    .stateValues.value,
                            ],
                        },
                    };
                } else {
                    return {
                        setValue: {
                            derivVariables: {
                                0: globalDependencyValues.variable1,
                            },
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.formulaOperator = {
            returnDependencies: () => ({
                derivVariables: {
                    dependencyType: "stateVariable",
                    variableName: "derivVariables",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        formulaOperator: function (formula) {
                            // `derivative` throws on a formula it cannot
                            // differentiate symbolically -- a tuple raises
                            // "Operator tuple not implemented for conversion to
                            // mathjs". Reachable from `<derivative>` of a
                            // `<function>` whose sugar folded a math child and
                            // a multi-valued child into one formula, so the
                            // derivative is nothing rather than the whole
                            // document being nothing (#1876).
                            try {
                                return derivativeOfFormula(
                                    formula,
                                    dependencyValues.derivVariables,
                                );
                            } catch (e) {
                                return me.fromAst("＿");
                            }
                        },
                    },
                };
            },
        };

        function derivativeOfFormula(formula, derivVariables) {
            let formulaIsVectorValued =
                Array.isArray(formula.tree) &&
                vectorOperators.includes(formula.tree[0]);

            let value = formula.subscripts_to_strings();

            if (formulaIsVectorValued) {
                let nComponents = formula.tree.length - 1;
                let derivComps = [];
                for (let comp = 0; comp < nComponents; comp++) {
                    let valComp = value.get_component(comp);
                    for (let variable of derivVariables) {
                        valComp = valComp
                            .normalize_applied_functions()
                            .derivative(variable.subscripts_to_strings().tree);
                    }
                    derivComps.push(valComp.tree);
                }

                value = me.fromAst([value.tree[0], ...derivComps]);
            } else {
                for (let variable of derivVariables) {
                    value = value
                        .normalize_applied_functions()
                        .derivative(variable.subscripts_to_strings().tree);
                }
            }
            return value.strings_to_subscripts();
        }

        stateVariableDefinitions.numericalFunctionOperator = {
            returnDependencies: () => ({
                functionChild: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: ["returnNumericalDerivatives"],
                    variablesOptional: true,
                },
                derivVariables: {
                    dependencyType: "stateVariable",
                    variableName: "derivVariables",
                },
            }),
            additionalStateVariablesDefined: ["returnNumericalDerivatives"],
            definition: function ({ dependencyValues }) {
                if (
                    dependencyValues.functionChild.length === 0 ||
                    !dependencyValues.functionChild[0].stateValues
                        .returnNumericalDerivatives
                ) {
                    return {
                        setValue: {
                            numericalFunctionOperator: (x) => NaN,
                            returnNumericalDerivatives: null,
                        },
                    };
                }

                let derivativeNumericalFunctionOperator =
                    dependencyValues.functionChild[0].stateValues.returnNumericalDerivatives(
                        dependencyValues.derivVariables,
                    );

                let augmentedReturnNumericalDerivatives = function (
                    derivVariables,
                ) {
                    let allDerivVariables = [
                        ...dependencyValues.derivVariables,
                        ...derivVariables,
                    ];
                    return dependencyValues.functionChild[0].stateValues.returnNumericalDerivatives(
                        allDerivVariables,
                    );
                };

                return {
                    setValue: {
                        numericalFunctionOperator:
                            derivativeNumericalFunctionOperator,
                        returnNumericalDerivatives:
                            augmentedReturnNumericalDerivatives,
                    },
                };
            },
        };

        stateVariableDefinitions.numericalFunctionOperatorArguments = {
            returnDependencies: () => ({
                functionChild: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: ["numericalDerivativesDefinition"],
                    variablesOptional: true,
                },
                derivVariables: {
                    dependencyType: "stateVariable",
                    variableName: "derivVariables",
                },
            }),
            additionalStateVariablesDefined: ["numericalDerivativesDefinition"],
            definition: function ({ dependencyValues }) {
                if (
                    dependencyValues.functionChild.length === 0 ||
                    !dependencyValues.functionChild[0].stateValues
                        .numericalDerivativesDefinition
                ) {
                    return {
                        setValue: {
                            numericalFunctionOperatorArguments: [],
                            numericalDerivativesDefinition: {},
                        },
                    };
                }

                let derivDefinition =
                    dependencyValues.functionChild[0].stateValues
                        .numericalDerivativesDefinition;
                let augmentedDerivDefinition = { ...derivDefinition };
                if (augmentedDerivDefinition.additionalDerivVariables) {
                    augmentedDerivDefinition.additionalDerivVariables = [
                        ...dependencyValues.derivVariables,
                        ...augmentedDerivDefinition.additionalDerivVariables,
                    ];
                } else {
                    augmentedDerivDefinition.additionalDerivVariables = [
                        ...dependencyValues.derivVariables,
                    ];
                }

                return {
                    setValue: {
                        numericalFunctionOperatorArguments: [
                            derivDefinition,
                            dependencyValues.derivVariables,
                        ],
                        numericalDerivativesDefinition:
                            augmentedDerivDefinition,
                    },
                };
            },
        };

        stateVariableDefinitions.symbolicFunctionOperator = {
            returnDependencies: () => ({
                numericalFunctionOperator: {
                    dependencyType: "stateVariable",
                    variableName: "numericalFunctionOperator",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        symbolicFunctionOperator: (x) =>
                            me.fromAst(
                                dependencyValues.numericalFunctionOperator(
                                    x.evaluate_to_constant(),
                                ),
                            ),
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }
}

/**
 * The warning that `variables` (or `variable`) on a `<derivative>` of a
 * function drops some of the function's variables (`doenet-w0251`, DIAGNOSTICS-2.1):
 * written there, it sets the derivative's variables, replacing the
 * function's, so `variable="a"` of `f(a, b)` makes a function of `a` alone,
 * and `$$d(1, 2)` a blank. It suggests `derivVariable`, which differentiates
 * with respect to a variable and keeps the function's, or, with
 * `derivVariables` written, leaving `variables` out. Not for a blank
 * variable, and not on a copy whose tag writes no variables of its own,
 * whose source reports them. Only for a function (a `<function>`, or a reference to
 * one), not a formula written in the derivative, and only when the
 * derivative has fewer variables than the function: renaming or reordering
 * them (`variables="q"` of `f(x)`) gives nothing. A warning when the DoenetML
 * decides both counts, an info when a value decides either (DIAGNOSTICS-2.2).
 */
function droppedVariablesDiagnostic(dependencyValues) {
    const functionChild = dependencyValues.functionChild?.[0];
    if (
        !functionChild ||
        ((dependencyValues.shadowSource != null ||
            dependencyValues.unlinkedCopySource != null) &&
            !writesVariables(dependencyValues.doenetML)) ||
        dependencyValues.numInputsAttr !== null ||
        (dependencyValues.variablesAttr === null &&
            dependencyValues.variableAttr === null)
    ) {
        return [];
    }
    const written =
        dependencyValues.variablesAttr?.stateValues.variables ??
        (dependencyValues.variableAttr
            ? [dependencyValues.variableAttr.stateValues.value]
            : []);
    const name = (variable) =>
        variable?.subscripts_to_strings
            ? variable.toString()
            : String(variable);
    const key = (variable) =>
        variable?.subscripts_to_strings
            ? JSON.stringify(variable.subscripts_to_strings().tree)
            : String(variable);
    const functionVariables = functionChild.stateValues.variables ?? [];
    // its number of inputs, as `numInputs` decides it
    if (!(Math.max(1, written.length) < functionVariables.length)) {
        return [];
    }
    const writtenKeys = new Set(written.map(key));
    const dropped = functionVariables.filter(
        (variable) => !writtenKeys.has(key(variable)),
    );
    // A variable that is a blank (`variables="$mi"` of an empty or
    // invalid entry) is not given yet, and is not named in a message
    // (DIAGNOSTICS-2.3, VALUES-1.2); the count is not the one meant, as `<evaluate>`
    // leaves its argument count then.
    if (
        written.length === 0 ||
        dropped.length === 0 ||
        !written.every((variable) => isValidVariable(variable))
    ) {
        return [];
    }
    const attribute =
        dependencyValues.variablesAttr !== null ? "variables" : "variable";
    const derivVariablesWritten =
        dependencyValues.derivVariablesAttr !== null ||
        dependencyValues.derivVariableAttr !== null;
    return [
        codedDiagnostic({
            type: levelFromSource(dependencyValues.countsDecidedByDoenetML),
            code: "doenet-w0251",
            args: {
                attribute: attributeAsWritten(
                    dependencyValues.doenetML,
                    attribute,
                    written.map(name).join(" "),
                ),
                kept: {
                    list: written.map((variable) => `\`${name(variable)}\``),
                    type: "conjunction",
                },
                dropped: {
                    list: dropped.map((variable) => `\`${name(variable)}\``),
                    type: "conjunction",
                },
                // with no `derivVariables` written, the derivative is with
                // respect to the first variable written, which
                // `derivVariable` keeps, also one the function doesn't
                // have (leaving out `variable` would differentiate with
                // respect to the function's first instead)
                suggest: derivVariablesWritten ? "leaveOut" : "derivVariable",
                first: name(written[0]),
                name: attribute,
            },
        }),
    ];
}

/** The opening tag `doenetML` is written with, if it is a tag. */
function openingTagOf(doenetML) {
    const text = typeof doenetML === "string" ? doenetML : "";
    return /^\s*<[^>]*>/.exec(text)?.[0] ?? "";
}

/**
 * Whether the tag `doenetML` writes `variables` or `variable` itself (a
 * copy, `<derivative copy="$d" variable="b"/>`, that sets its own).
 */
function writesVariables(doenetML) {
    // attribute names are case-insensitive, as `Variable="b"` is applied
    return /\svariables?\s*=/i.test(openingTagOf(doenetML));
}

/**
 * The attribute `name` as written in the opening tag of `doenetML`
 * (`variable="$v"`), so the message quotes what the author wrote (DIAGNOSTICS-2.3),
 * else `name="value"`.
 */
function attributeAsWritten(doenetML, name, value) {
    const openingTag = openingTagOf(doenetML);
    const found = new RegExp(
        `\\s(${name})\\s*=\\s*("[^"]*"|'[^']*')`,
        "i",
    ).exec(openingTag);
    return found ? `${found[1]}=${found[2]}` : `${name}="${value}"`;
}
