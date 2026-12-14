import MathComponent from "./Math";
import { holdsBlank, holdsNaN } from "../utils/missing";
import { codedDiagnostic } from "../utils/diagnostics";
import { levelFromSource } from "../utils/decidedByDoenetML";
import { isValidVariable } from "../utils/math";
import me from "math-expressions";
import {
    returnNumericFunctionForEvaluate,
    returnSymbolicFunctionForEvaluate,
    vectorOperators,
    find_effective_domain,
} from "@doenet/utils";
import {
    returnNumberDisplayAttributeComponentShadowing,
    returnNumberDisplayStateVariableDefinitions,
} from "../utils/numberDisplay";

export default class Evaluate extends MathComponent {
    static componentType = "evaluate";

    static componentDocs = {
        summary: "Evaluates a function at a math value",
    };
    static rendererType = "math";

    // remove variableForImplicitProp so that an evaluate copied into a function
    // behaves like an evaluate (not just the value property) and can be reevaluated
    static variableForImplicitProp = undefined;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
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

        attributes.function = {
            createComponentOfType: "function",
            description: "The function to evaluate.",
        };

        attributes.input = {
            createComponentOfType: "mathList",
            description: "Input value(s) at which to evaluate the function.",
        };

        attributes.unordered = {
            description: "Whether to treat the inputs as unordered.",
            createComponentOfType: "boolean",
            createStateVariable: "unordered",
            defaultValue: false,
            public: true,
        };

        return attributes;
    }

    static returnChildGroups() {
        return [];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        delete stateVariableDefinitions.codePre;
        delete stateVariableDefinitions.expressionWithCodes;
        delete stateVariableDefinitions.mathChildrenFunctionSymbols;
        delete stateVariableDefinitions.codesAdjacentToStrings;
        delete stateVariableDefinitions.mathChildrenByVectorComponent;
        delete stateVariableDefinitions.mathChildrenWithCanBeModified;
        delete stateVariableDefinitions.unordered;

        stateVariableDefinitions.canBeModified = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { canBeModified: false } }),
        };

        let roundingDefinitions = returnNumberDisplayStateVariableDefinitions({
            additionalAttributeComponent: "function",
        });
        Object.assign(stateVariableDefinitions, roundingDefinitions);

        stateVariableDefinitions.inputMaths = {
            returnDependencies: () => ({
                inputAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "input",
                    variableNames: ["maths"],
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.inputAttr) {
                    return {
                        setValue: {
                            inputMaths:
                                dependencyValues.inputAttr.stateValues.maths,
                        },
                    };
                } else {
                    return { setValue: { inputMaths: [] } };
                }
            },
        };

        stateVariableDefinitions.evaluateSymbolically = {
            returnDependencies() {
                return {
                    functionAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "function",
                        variableNames: ["symbolic"],
                    },
                    forceSymbolic: {
                        dependencyType: "stateVariable",
                        variableName: "forceSymbolic",
                    },
                    forceNumeric: {
                        dependencyType: "stateVariable",
                        variableName: "forceNumeric",
                    },
                };
            },
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        evaluateSymbolically: Boolean(
                            dependencyValues.functionAttr &&
                            !dependencyValues.forceNumeric &&
                            (dependencyValues.functionAttr.stateValues
                                .symbolic ||
                                dependencyValues.forceSymbolic),
                        ),
                    },
                };
            },
        };

        stateVariableDefinitions.unnormalizedValue = {
            // Depend on only the function's symbolic or numerical form,
            // whichever evaluates it, so the function computes just that one.
            stateVariablesDeterminingDependencies: ["evaluateSymbolically"],
            returnDependencies({ stateValues }) {
                return {
                    inputMaths: {
                        dependencyType: "stateVariable",
                        variableName: "inputMaths",
                    },
                    functionAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "function",
                        variableNames: [
                            stateValues.evaluateSymbolically
                                ? "symbolicfs"
                                : "numericalfs",
                            "numInputs",
                            "variables",
                            "valueMissing",
                        ],
                        variablesOptional: true,
                    },
                    evaluateSymbolically: {
                        dependencyType: "stateVariable",
                        variableName: "evaluateSymbolically",
                    },
                    // for the diagnostic of an argument count the function
                    // doesn't take: the call as written, whether the entries
                    // of its one argument can be named and the property that
                    // gives them as a list (set at load,
                    // `listArgumentsAtLoad.ts`), and whether the
                    // count the function takes and the count it is given are
                    // decided by the DoenetML (DIAGNOSTICS-2.2): asked of their
                    // dimension, as a drag of a function or a point changes
                    // its values, not how many there are
                    doenetML: {
                        dependencyType: "doenetML",
                    },
                    argumentNamesEntries: {
                        dependencyType: "doenetAttribute",
                        attributeName: "argumentNamesEntries",
                    },
                    argumentListProperty: {
                        dependencyType: "doenetAttribute",
                        attributeName: "argumentListProperty",
                    },
                    countsDecidedByDoenetML: {
                        dependencyType: "decidedByDoenetML",
                        attributeNames: ["function", "input"],
                        dimension: true,
                    },
                };
            },
            definition({ dependencyValues }) {
                let functionComp = dependencyValues.functionAttr;

                if (!functionComp) {
                    return {
                        setValue: {
                            unnormalizedValue: me.fromAst("\uFF3F"),
                        },
                        conditionDiagnostics: [],
                    };
                }

                // A function given another number of arguments than it takes
                // is a blank (LISTS-1.7), with a warning, or an info when
                // what decides a count can change (DIAGNOSTICS-2.2, #2794 item 1).
                const conditionDiagnostics = [];
                const numInputs = functionComp.stateValues.numInputs;
                // `$$f()` gives no arguments, though its `input` holds one
                // blank. (To a function of one input that blank is its
                // argument, `$$g()` is `g(＿)`, as `$$g(＿)` is, so the count
                // is reported only where it makes the value a blank.)
                const givenMaths =
                    functionCallAsWritten(dependencyValues.doenetML)?.arguments
                        .length === 0
                        ? []
                        : dependencyValues.inputMaths;
                // An argument that is a blank was reported where it is (a
                // reference naming nothing, a container, `doenet-w0203`), or
                // is not given yet (an empty `<math>` or `<mathInput>`), and
                // may stand for the arguments meant, so the count is not
                // reported beside it (DIAGNOSTICS-2.4): `$$f($m, 1, 2)` of an empty
                // `m` has no message.
                // A function whose variables are not all variables
                // (`variables="x y"` from a text, `doenet-w0017`) has a
                // count that is not the one meant, so it is not reported
                // beside that (DIAGNOSTICS-2.4).
                const variablesValid = (
                    functionComp.stateValues.variables ?? []
                ).every((variable) => isValidVariable(variable));
                if (
                    !functionComp.stateValues.valueMissing &&
                    variablesValid &&
                    Number.isInteger(numInputs) &&
                    dependencyValues.inputMaths.length !== numInputs &&
                    givenMaths.length !== numInputs &&
                    !givenMaths.some((input) => input.tree === "\uff3f")
                ) {
                    conditionDiagnostics.push(
                        argumentCountDiagnostic({
                            doenetML: dependencyValues.doenetML,
                            inputMaths: givenMaths,
                            numInputs,
                            namesEntries:
                                dependencyValues.argumentNamesEntries === true,
                            listProperty: dependencyValues.argumentListProperty,
                            decidedByDoenetML:
                                dependencyValues.countsDecidedByDoenetML,
                        }),
                    );
                }

                // `$$h()` of a function of no inputs gives it none (its
                // `input` holds one blank, which a function of one input
                // takes as its argument, `$$g()` being `g(＿)`)
                const args =
                    givenMaths.length === 0 && numInputs === 0
                        ? givenMaths
                        : dependencyValues.inputMaths;

                let f;
                if (dependencyValues.evaluateSymbolically) {
                    f = returnSymbolicFunctionForEvaluate({
                        numInputs: functionComp.stateValues.numInputs,
                        symbolicfs: functionComp.stateValues.symbolicfs,
                    });
                } else {
                    f = returnNumericFunctionForEvaluate({
                        numInputs: functionComp.stateValues.numInputs,
                        numericalfs: functionComp.stateValues.numericalfs,
                    });
                }

                // A missing function has no value anywhere, and a numeric
                // function evaluated at a missing input computes a number,
                // which can't hold a blank, so both are missing (VALUES-2.3, VALUES-1.2,
                // #2460): `$$f($nothing)` of `f` with `symbolic="false"`, or
                // `$$g(2)` of `g` `through` a missing point. A
                // symbolic function holds the blank (`f(＿)`, `1 + ＿`), as a
                // `<math>` does.
                if (
                    functionComp.stateValues.valueMissing ||
                    (!dependencyValues.evaluateSymbolically &&
                        args.some(holdsBlank))
                ) {
                    return {
                        setValue: { unnormalizedValue: me.fromAst("\uFF3F") },
                        conditionDiagnostics,
                    };
                }

                let unnormalizedValue = f(args);

                // a `NaN` caused by a blank input is missing too
                if (holdsNaN(unnormalizedValue) && args.some(holdsBlank)) {
                    unnormalizedValue = me.fromAst("\uFF3F");
                }

                return {
                    setValue: { unnormalizedValue },
                    conditionDiagnostics,
                };
            },
        };

        stateVariableDefinitions.formula = {
            description:
                "The function evaluated at the inputs as a math expression.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies() {
                return {
                    inputMaths: {
                        dependencyType: "stateVariable",
                        variableName: "inputMaths",
                    },
                    functionAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "function",
                        variableNames: ["symbolicfs", "numInputs"],
                    },
                };
            },
            definition({ dependencyValues }) {
                let functionComp = dependencyValues.functionAttr;

                if (!functionComp) {
                    return {
                        setValue: {
                            formula: me.fromAst("\uFF3F"),
                        },
                    };
                }

                let f = returnSymbolicFunctionForEvaluate({
                    numInputs: functionComp.stateValues.numInputs,
                    symbolicfs: functionComp.stateValues.symbolicfs,
                });

                let formula = f(dependencyValues.inputMaths);

                return {
                    setValue: { formula },
                };
            },
        };

        stateVariableDefinitions.fReevaluate = {
            returnDependencies() {
                return {
                    functionAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "function",
                        variableNames: [
                            "symbolicfs",
                            "numericalfs",
                            "symbolic",
                            "numInputs",
                        ],
                    },
                    forceSymbolic: {
                        dependencyType: "stateVariable",
                        variableName: "forceSymbolic",
                    },
                    forceNumeric: {
                        dependencyType: "stateVariable",
                        variableName: "forceNumeric",
                    },
                };
            },
            definition({ dependencyValues }) {
                let functionComp = dependencyValues.functionAttr;

                if (!functionComp) {
                    return {
                        setValue: {
                            fReevaluate: (_) => me.fromAst("\uFF3F"),
                        },
                    };
                }

                let fReevaluate;

                if (
                    !dependencyValues.forceNumeric &&
                    (functionComp.stateValues.symbolic ||
                        dependencyValues.forceSymbolic)
                ) {
                    fReevaluate = returnSymbolicFunctionForEvaluate({
                        numInputs: functionComp.stateValues.numInputs,
                        symbolicfs: functionComp.stateValues.symbolicfs,
                    });
                    // A caller that wants a number, such as a `<function>`
                    // reevaluating this `<evaluate>` at each sample, gets the
                    // function's own numerical function: the value the function
                    // gives numerically and a graph of it draws, computed
                    // without building an expression per sample, and without
                    // the precision the symbolic route loses where the value is
                    // tiny.
                    fReevaluate.numeric ??= returnNumericFunctionForEvaluate({
                        numInputs: functionComp.stateValues.numInputs,
                        numericalfs: functionComp.stateValues.numericalfs,
                    }).numeric;
                } else {
                    fReevaluate = returnNumericFunctionForEvaluate({
                        numInputs: functionComp.stateValues.numInputs,
                        numericalfs: functionComp.stateValues.numericalfs,
                    });
                }

                return { setValue: { fReevaluate } };
            },
        };

        stateVariableDefinitions.substitutedFormula = {
            returnDependencies() {
                return {
                    inputMaths: {
                        dependencyType: "stateVariable",
                        variableName: "inputMaths",
                    },
                    functionAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "function",
                        variableNames: [
                            "fDefinitions",
                            "numInputs",
                            "numOutputs",
                        ],
                    },
                };
            },
            definition({ dependencyValues }) {
                let functionComp = dependencyValues.functionAttr;

                return {
                    setValue: {
                        substitutedFormula: functionComp
                            ? substituteInputsIntoFormula({
                                  fDefinition:
                                      functionComp.stateValues.fDefinitions[0],
                                  numInputs: functionComp.stateValues.numInputs,
                                  numOutputs:
                                      functionComp.stateValues.numOutputs,
                                  inputMaths: dependencyValues.inputMaths,
                              })
                            : null,
                    },
                };
            },
        };

        stateVariableDefinitions.fReevaluateDefinition = {
            returnDependencies() {
                return {
                    functionAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "function",
                        variableNames: [
                            "fDefinitions",
                            "symbolic",
                            "numInputs",
                        ],
                    },
                    forceSymbolic: {
                        dependencyType: "stateVariable",
                        variableName: "forceSymbolic",
                    },
                    forceNumeric: {
                        dependencyType: "stateVariable",
                        variableName: "forceNumeric",
                    },
                };
            },
            definition({ dependencyValues }) {
                let functionComp = dependencyValues.functionAttr;

                if (!functionComp) {
                    return {
                        setValue: {
                            fReevaluateDefinition: {},
                        },
                    };
                }

                let fReevaluateDefinition;

                if (
                    !dependencyValues.forceNumeric &&
                    (functionComp.stateValues.symbolic ||
                        dependencyValues.forceSymbolic)
                ) {
                    // TODO: fDefinitions only used for moving a function across the webworker barrier,
                    // i.e., to move it to a renderer.
                    // Currently, the only renderer using functions is graph, which just does numerical functions.
                    // Is there a reason to implement a "symbolicForEvaluate" functionType definition?
                    fReevaluateDefinition = {
                        functionType: "numericForEvaluate",
                        numInputs: functionComp.stateValues.numInputs,
                        fDefinitions: functionComp.stateValues.fDefinitions,
                    };
                } else {
                    fReevaluateDefinition = {
                        functionType: "numericForEvaluate",
                        numInputs: functionComp.stateValues.numInputs,
                        fDefinitions: functionComp.stateValues.fDefinitions,
                    };
                }

                return { setValue: { fReevaluateDefinition } };
            },
        };

        return stateVariableDefinitions;
    }
}

/**
 * The function's formula with `inputMaths` substituted for its variables, as a
 * single expression to be compiled once, or `null` when evaluating the function
 * numerically is not the same as evaluating that expression.
 *
 * A `<function>` whose formula evaluates another function at its own variable,
 * such as `$$g(x, 0, 1)`, uses this in place of calling `g` at every sample.
 *
 * It applies only when `g`'s numerical function is its compiled formula and
 * nothing more, which is what a `"formula"` definition records:
 * - a single output, and as many inputs as `g` has variables;
 * - no domain other than the whole real line for each input, since `g` would
 *   give no value outside it, and a substituted formula has no record of it;
 * - no symbol in the formula other than `g`'s variables, `e` and `pi`, since a
 *   free symbol that shares a name with the outer function's variable would be
 *   captured by it once substituted.
 *
 * When one of those inputs is a vector, the result holds a vector, which has
 * no number, so the formula returned is blank.
 */
function substituteInputsIntoFormula({
    fDefinition,
    numInputs,
    numOutputs,
    inputMaths,
}) {
    if (
        fDefinition?.functionType !== "formula" ||
        numOutputs !== 1 ||
        inputMaths.length !== numInputs ||
        !domainIsUnbounded(fDefinition.domain)
    ) {
        return null;
    }

    let formula = me.fromAst(fDefinition.formula).subscripts_to_strings();
    if (isVectorValued(formula)) {
        return null;
    }
    if (inputMaths.some(isVectorValued)) {
        return me.fromAst("\uff3f");
    }

    let variableNames = fDefinition.variables.map(
        (v) => me.fromAst(v).subscripts_to_strings().tree,
    );
    if (variableNames.some((name) => typeof name !== "string")) {
        return null;
    }

    let hasFreeSymbol = formula
        .variables()
        .some(
            (name) =>
                !variableNames.includes(name) && !["e", "pi"].includes(name),
        );
    if (hasFreeSymbol) {
        return null;
    }

    let substitutions = {};
    for (let [ind, name] of variableNames.entries()) {
        substitutions[name] = inputMaths[ind].subscripts_to_strings();
    }

    return formula.substitute(substitutions);
}

function isVectorValued(expression) {
    return (
        Array.isArray(expression.tree) &&
        vectorOperators.includes(expression.tree[0])
    );
}

/**
 * Whether a function's domain, as a definition records it (one interval tree
 * per input, or `null`), is the whole real line in every input.
 */
function domainIsUnbounded(domain) {
    return (domain ?? []).every((interval) => {
        if (!interval) {
            return true;
        }
        let { minx, maxx } = find_effective_domain({
            domain: [me.fromAst(interval)],
        });
        return minx === -Infinity && maxx === Infinity;
    });
}

/**
 * The diagnostic for a function given `inputMaths.length` arguments where it
 * takes `numInputs` (`doenet-w0249`; LISTS-1.7, #2794 item 1): a warning when
 * the DoenetML decides both counts, an info when a value decides either
 * (DIAGNOSTICS-2.2).
 *
 * A function call (`$$f((2, 3))`, the `<evaluate>`'s `doenetML`) is quoted
 * whole (DIAGNOSTICS-2.3). When its one argument is a tuple of as many entries as the
 * function takes, the message suggests writing them as separate arguments:
 * the tuple's entries as written (`$$f(2, 3)`), or, for a reference the
 * load found to name a point, a vector or a math (`namesEntries`), its
 * entries by name (`$$f($P.x, $P.y)`, or `$$f($P[1], …)` past three), and,
 * when the load found the property listing them (`listProperty`: `xs` of a
 * point or a vector, `list` of a math), a list (`$$f($P.xs)`, `$$f($v.xs)`). Otherwise (`$$f($P.coords)`,
 * whose `$P.coords.x` names nothing) it says how many arguments to give.
 */
function argumentCountDiagnostic({
    doenetML,
    inputMaths,
    numInputs,
    namesEntries,
    listProperty,
    decidedByDoenetML,
}) {
    const given = inputMaths.length;
    const call = functionCallAsWritten(doenetML);
    const args = {
        form: call ? "call" : "tag",
        reference: call ? call.text : "",
        given,
        count: numInputs,
        kind: "other",
        separate: "",
        list: "none",
    };
    const tree = inputMaths[0]?.tree;
    if (
        given === 1 &&
        Array.isArray(tree) &&
        vectorOperators.includes(tree[0]) &&
        tree.length - 1 === numInputs
    ) {
        args.kind = "tuple";
        const written = call?.arguments.length === 1 ? call.arguments[0] : "";
        const inner = /^\((.*)\)$/s.exec(written)?.[1];
        if (inner !== undefined && splitTopLevel(inner).length === numInputs) {
            args.separate = `${call.callee}(${inner})`;
        } else if (namesEntries && /^\$[A-Za-z_][\w\-.]*$/.test(written)) {
            const entries = [];
            for (let i = 0; i < numInputs; i++) {
                entries.push(
                    numInputs <= 3
                        ? `${written}.${"xyz"[i]}`
                        : `${written}[${i + 1}]`,
                );
            }
            args.separate = `${call.callee}(${entries.join(", ")})`;
            if (typeof listProperty === "string") {
                args.list = `${call.callee}(${written}.${listProperty})`;
            }
        } else if (call) {
            args.kind = "other";
        }
    }
    return codedDiagnostic({
        type: levelFromSource(decidedByDoenetML),
        code: "doenet-w0249",
        args,
    });
}

/**
 * The function call `doenetML` is, if it is one (`$$f(2, 3)`, `$$f[2](x)`,
 * `$$(f)(x)`): its text, what is called (`$$f`), and its arguments as
 * written, split at the commas outside brackets. `undefined` for anything
 * else, such as an `<evaluate>` tag.
 */
function functionCallAsWritten(doenetML) {
    const text = typeof doenetML === "string" ? doenetML.trim() : "";
    if (!text.startsWith("$$") || !text.endsWith(")")) {
        return undefined;
    }
    // the parenthesis that opens the arguments balances the last
    let depth = 0;
    for (let i = text.length - 1; i > 1; i--) {
        if (text[i] === ")") {
            depth++;
        } else if (text[i] === "(" && --depth === 0) {
            const callee = text.slice(0, i);
            if (callee === "$$" || callee.endsWith("$$")) {
                return undefined;
            }
            const inside = text.slice(i + 1, -1);
            return {
                text,
                callee,
                arguments:
                    inside.trim() === ""
                        ? []
                        : splitTopLevel(inside).map((arg) => arg.trim()),
            };
        }
    }
    return undefined;
}

/** `text` split at the commas outside brackets. */
function splitTopLevel(text) {
    const parts = [];
    let depth = 0;
    let start = 0;
    for (let i = 0; i < text.length; i++) {
        const c = text[i];
        if ("([{".includes(c)) {
            depth++;
        } else if (")]}".includes(c)) {
            depth--;
        } else if (c === "," && depth === 0) {
            parts.push(text.slice(start, i));
            start = i + 1;
        }
    }
    parts.push(text.slice(start));
    return parts;
}
