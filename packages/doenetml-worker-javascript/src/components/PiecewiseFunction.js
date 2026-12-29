import Function from "./Function";
import {
    subsets,
    mathExpressionFromSubsetValue,
    returnPiecewiseNumericalFunctionFromChildren,
    find_effective_domains_piecewise_children,
} from "@doenet/utils";
import me from "math-expressions";
import {
    buildNumberDisplayParameters,
    returnNumberDisplayAttributeComponentShadowing,
} from "../utils/numberDisplay";
import {
    find_maxima_of_piecewise,
    find_minima_of_piecewise,
} from "../utils/extrema";
import {
    isNumericConstant,
    roundForDisplay,
    toNumberOrNaN,
} from "../utils/math";
import {
    contentTranslator,
    returnContentLocaleDependencies,
} from "../utils/contentLocale";

export default class PiecewiseFunction extends Function {
    // Each `<function>` child is a piece, so a copy's are added to its
    // source's (REFERENCES-1.6), not read once as a `<function>`'s are.
    static childGroupsReadOnce = [];

    static componentType = "piecewiseFunction";

    // Its children are its pieces, each with its own domain, so it is not
    // missing for a missing one (`BaseComponent.missingWhenContentMissing`).
    static missingWhenContentMissing = false;
    // It has no `through`.
    static missingWhenEntriesMissing = [];

    static componentDocs = {
        summary: "A function defined piecewise from sub-functions on intervals",
    };
    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        delete attributes.numInputs;
        delete attributes.numOutputs;
        delete attributes.minima;
        delete attributes.maxima;
        delete attributes.extrema;
        delete attributes.through;
        delete attributes.throughSlope;

        return attributes;
    }

    // Include children that can be added due to sugar, remove options from function
    static additionalSchemaChildren = [];

    static returnSugarInstructions() {
        return [];
    }

    static returnChildGroups() {
        return [
            {
                group: "functions",
                componentTypes: ["function"],
            },
            {
                group: "labels",
                componentTypes: ["label"],
            },
        ];
    }

    static returnStateVariableDefinitions(numerics) {
        let stateVariableDefinitions = super.returnStateVariableDefinitions(
            numerics,
        );

        delete stateVariableDefinitions.isInterpolatedFunction;

        stateVariableDefinitions.isPiecewiseFunction = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { isPiecewiseFunction: true } }),
        };

        stateVariableDefinitions.numInputs = {
            description: "Number of input variables.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({}),
            definition() {
                return { setValue: { numInputs: 1 } };
            },
        };

        stateVariableDefinitions.numOutputs = {
            description: "Number of output values.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({
                functionChildren: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: ["numOutputs"],
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.functionChildren.length > 0) {
                    return {
                        setValue: {
                            numOutputs:
                                dependencyValues.functionChildren[0].stateValues
                                    .numOutputs,
                        },
                    };
                } else {
                    return { setValue: { numOutputs: 1 } };
                }
            },
        };

        stateVariableDefinitions.numericalDomainsOfChildren = {
            additionalStateVariablesDefined: ["childrenWithNonNumericDomains"],
            returnDependencies: () => ({
                functionChildren: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: ["domain"],
                },
            }),
            definition({ dependencyValues }) {
                let numericalDomainsOfChildren = [];
                let childrenWithNonNumericDomains = [];

                // We can compute the domain of a function child only if it is real-valued.
                // Otherwise, we assume the domain is all real numbers
                for (let functionChild of dependencyValues.functionChildren) {
                    let fDomain = functionChild.stateValues.domain?.[0];
                    if (fDomain) {
                        // if fDomain exists, then it must be an interval, i.e., its tree must be of the form
                        // ["interval", ["tuple", 1,2], ["tuple", true, false]]
                        // where the above represents the interval [1,2)

                        let intervalMin = me
                            .fromAst(fDomain.tree[1][1])
                            .evaluate_to_constant();
                        let intervalMax = me
                            .fromAst(fDomain.tree[1][2])
                            .evaluate_to_constant();
                        let intervalMinIsClosed = fDomain.tree[2][1];
                        let intervalMaxIsClosed = fDomain.tree[2][2];

                        // `isNumericConstant` rather than `!Number.isNaN`,
                        // because an endpoint can also be complex and that is
                        // not a numeric domain either. It also used to be the
                        // only thing catching the `null` the engine answered
                        // for a free variable in `[a,a]` or `(s,t)`: testing
                        // NaN alone read those pieces as *numeric* with an
                        // unusable domain and dropped them from the rendered
                        // `\begin{cases}` entirely. ±Infinity is a legitimate
                        // numeric endpoint and passes.
                        childrenWithNonNumericDomains.push(
                            !isNumericConstant(intervalMin) ||
                                !isNumericConstant(intervalMax),
                        );

                        if (
                            !Number.isFinite(intervalMin) &&
                            intervalMin !== -Infinity
                        ) {
                            numericalDomainsOfChildren.push(null);
                        } else if (
                            !Number.isFinite(intervalMax) &&
                            intervalMax !== Infinity
                        ) {
                            numericalDomainsOfChildren.push(null);
                        } else if (intervalMax < intervalMin) {
                            numericalDomainsOfChildren.push(null);
                        } else if (
                            intervalMax === intervalMin &&
                            !(intervalMinIsClosed && intervalMaxIsClosed)
                        ) {
                            numericalDomainsOfChildren.push(null);
                        } else {
                            numericalDomainsOfChildren.push([
                                [intervalMin, intervalMax],
                                [intervalMinIsClosed, intervalMaxIsClosed],
                            ]);
                        }
                    } else {
                        numericalDomainsOfChildren.push([
                            [-Infinity, Infinity],
                            [false, false],
                        ]);
                    }
                }
                return {
                    setValue: {
                        numericalDomainsOfChildren,
                        childrenWithNonNumericDomains,
                    },
                };
            },
        };

        stateVariableDefinitions.domain = {
            returnDependencies: () => ({
                domainAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "domain",
                    variableNames: ["intervals"],
                },
                numericalDomainsOfChildren: {
                    dependencyType: "stateVariable",
                    variableName: "numericalDomainsOfChildren",
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.domainAttr !== null) {
                    let domain =
                        dependencyValues.domainAttr.stateValues.intervals[0];

                    if (
                        domain &&
                        Array.isArray(domain.tree) &&
                        domain.tree[0] === "interval"
                    ) {
                        return { setValue: { domain: [domain] } };
                    } else {
                        return { setValue: { domain: null } };
                    }
                }

                let foundChildDomain = false;
                let minD = Infinity;
                let maxD = -Infinity;
                let minDIsClosed = false;
                let maxDIsClosed = false;

                if (dependencyValues.numericalDomainsOfChildren.length > 0) {
                    // Since a domain currently has to be an interval, any missing intervals are filled in
                    for (let childDomain of dependencyValues.numericalDomainsOfChildren) {
                        if (childDomain) {
                            foundChildDomain = true;

                            let intervalMin = childDomain[0][0];
                            let intervalMax = childDomain[0][1];

                            let intervalMinIsClosed = childDomain[1][0];
                            let intervalMaxIsClosed = childDomain[1][1];

                            if (intervalMin < minD) {
                                minD = intervalMin;
                                minDIsClosed = intervalMinIsClosed;
                            } else if (
                                intervalMin === minD &&
                                intervalMinIsClosed
                            ) {
                                minDIsClosed = true;
                            }

                            if (intervalMax > maxD) {
                                maxD = intervalMax;
                                maxDIsClosed = intervalMaxIsClosed;
                            } else if (
                                intervalMax === maxD &&
                                intervalMaxIsClosed
                            ) {
                                maxDIsClosed = true;
                            }
                        }
                    }
                }

                if (foundChildDomain) {
                    let domain = [
                        me.fromAst([
                            "interval",
                            ["tuple", minD, maxD],
                            ["tuple", minDIsClosed, maxDIsClosed],
                        ]),
                    ];
                    return { setValue: { domain } };
                } else {
                    return { setValue: { domain: null } };
                }
            },
        };

        delete stateVariableDefinitions.unnormalizedFormula;

        // until we build in support for piecewise functions into math-expressions,
        // we cannot represent the formula in a math component
        stateVariableDefinitions.formula = {
            description: "The piecewise formula of the function.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { formula: me.fromAst("\uff3f") } }),
        };

        delete stateVariableDefinitions.numPrescribedPoints;
        delete stateVariableDefinitions.prescribedPoints;
        delete stateVariableDefinitions.prescribedMinima;
        delete stateVariableDefinitions.prescribedMaxima;
        delete stateVariableDefinitions.prescribedExtrema;
        delete stateVariableDefinitions.interpolationPoints;
        delete stateVariableDefinitions.xs;
        delete stateVariableDefinitions.mathChildName;
        delete stateVariableDefinitions.mathChildCreatedBySugar;
        delete stateVariableDefinitions.haveNaNChildToReevaluate;

        // until we build in support for piecewise functions into math-expressions,
        // we cannot represent the symbolicfs
        stateVariableDefinitions.symbolicfs = {
            isArray: true,
            entryPrefixes: ["symbolicf"],
            returnArraySizeDependencies: () => ({
                numOutputs: {
                    dependencyType: "stateVariable",
                    variableName: "numOutputs",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numOutputs];
            },
            returnArrayDependenciesByKey() {
                return {};
            },
            arrayDefinitionByKey: function ({ arrayKeys }) {
                let symbolicfs = {};
                for (let arrayKey of arrayKeys) {
                    symbolicfs[arrayKey] = (x) => me.fromAst("\uff3f");
                }
                return {
                    setValue: { symbolicfs },
                };
            },
        };

        // Since every entry of `symbolicfs` above returns a blank, a piecewise
        // function evaluates numerically unless the author sets `symbolic`.
        // Unlike `Function`, we do not inherit `symbolic` from the first
        // function child: a `<function>` piece is symbolic by default,
        // which would send evaluation back to the blank `symbolicfs`.
        stateVariableDefinitions.symbolic = {
            description: "Whether the function is treated symbolically.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            defaultValue: false,
            hasEssential: true,
            returnDependencies: () => ({
                symbolicAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "symbolic",
                    variableNames: ["value"],
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.symbolicAttr !== null) {
                    return {
                        setValue: {
                            symbolic:
                                dependencyValues.symbolicAttr.stateValues.value,
                        },
                    };
                } else {
                    return { useEssentialOrDefaultValue: { symbolic: true } };
                }
            },
        };

        stateVariableDefinitions.numericalfs = {
            isArray: true,
            entryPrefixes: ["numericalf"],
            returnArraySizeDependencies: () => ({
                numOutputs: {
                    dependencyType: "stateVariable",
                    variableName: "numOutputs",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numOutputs];
            },
            returnArrayDependenciesByKey() {
                return {
                    globalDependencies: {
                        functionChildren: {
                            dependencyType: "child",
                            childGroups: ["functions"],
                            variableNames: ["numericalfs"],
                        },
                        numericalDomainsOfChildren: {
                            dependencyType: "stateVariable",
                            variableName: "numericalDomainsOfChildren",
                        },
                        numericalfShadow: {
                            dependencyType: "stateVariable",
                            variableName: "numericalfShadow",
                        },
                        domain: {
                            dependencyType: "stateVariable",
                            variableName: "domain",
                        },
                    },
                };
            },
            arrayDefinitionByKey: function ({
                globalDependencyValues,
                arrayKeys,
            }) {
                if (globalDependencyValues.functionChildren.length > 0) {
                    let numericalfs = {};
                    for (let arrayKey of arrayKeys) {
                        let numericalFsOfChildren =
                            globalDependencyValues.functionChildren
                                .filter(
                                    (_, i) =>
                                        globalDependencyValues
                                            .numericalDomainsOfChildren[i],
                                )
                                .map(
                                    (functionChild) =>
                                        functionChild.stateValues.numericalfs[
                                            arrayKey
                                        ],
                                );

                        let numericalDomainsOfChildren =
                            globalDependencyValues.numericalDomainsOfChildren.filter(
                                (x) => x,
                            );
                        numericalfs[arrayKey] =
                            returnPiecewiseNumericalFunctionFromChildren({
                                numericalFsOfChildren,
                                numericalDomainsOfChildren,
                                domain: globalDependencyValues.domain,
                                component: arrayKey,
                            });
                    }
                    return {
                        setValue: { numericalfs },
                    };
                } else if (globalDependencyValues.numericalfShadow) {
                    let numericalfs = {};
                    for (let arrayKey of arrayKeys) {
                        if (arrayKey === "0") {
                            numericalfs[arrayKey] =
                                globalDependencyValues.numericalfShadow;
                        } else {
                            numericalfs[arrayKey] = () => NaN;
                        }
                    }
                    return {
                        setValue: { numericalfs },
                    };
                } else if (globalDependencyValues.symbolicfShadow) {
                    let numericalfs = {};
                    for (let arrayKey of arrayKeys) {
                        if (arrayKey === "0") {
                            numericalfs[arrayKey] = function (x) {
                                // The same contract as `Function.js`' twin of
                                // this branch: a `numericalf` must answer a
                                // number, every other branch here answers
                                // `NaN` when it has nothing, and the engine's
                                // old `null` for a shadowed symbolic function
                                // that did not reduce to a constant was `0` to
                                // whatever plots or integrates it.
                                let val = globalDependencyValues
                                    .symbolicfShadow(me.fromAst(x))
                                    .evaluate_to_constant();
                                return toNumberOrNaN(val);
                            };
                        } else {
                            numericalfs[arrayKey] = () => NaN;
                        }
                    }
                    return {
                        setValue: { numericalfs },
                    };
                } else {
                    let numericalfs = {};
                    for (let arrayKey of arrayKeys) {
                        numericalfs[arrayKey] = () => NaN;
                    }
                    return {
                        setValue: { numericalfs },
                    };
                }
            },
        };

        stateVariableDefinitions.fDefinitions = {
            isArray: true,
            entryPrefixes: ["fDefinition"],
            returnArraySizeDependencies: () => ({
                numOutputs: {
                    dependencyType: "stateVariable",
                    variableName: "numOutputs",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numOutputs];
            },
            returnArrayDependenciesByKey() {
                return {
                    globalDependencies: {
                        functionChildren: {
                            dependencyType: "child",
                            childGroups: ["functions"],
                            variableNames: ["fDefinitions"],
                        },
                        numericalDomainsOfChildren: {
                            dependencyType: "stateVariable",
                            variableName: "numericalDomainsOfChildren",
                        },
                        numericalfShadow: {
                            dependencyType: "stateVariable",
                            variableName: "numericalfShadow",
                        },
                        domain: {
                            dependencyType: "stateVariable",
                            variableName: "domain",
                        },
                    },
                };
            },
            arrayDefinitionByKey: function ({
                globalDependencyValues,
                arrayKeys,
            }) {
                if (globalDependencyValues.functionChildren.length > 0) {
                    let fDefinitions = {};
                    for (let arrayKey of arrayKeys) {
                        let fDefinitionsOfChildren =
                            globalDependencyValues.functionChildren
                                .filter(
                                    (_, i) =>
                                        globalDependencyValues
                                            .numericalDomainsOfChildren[i],
                                )
                                .map(
                                    (functionChild) =>
                                        functionChild.stateValues.fDefinitions[
                                            arrayKey
                                        ],
                                );

                        let numericalDomainsOfChildren =
                            globalDependencyValues.numericalDomainsOfChildren.filter(
                                (x) => x,
                            );

                        fDefinitions[arrayKey] = {
                            functionType: "piecewise",
                            fDefinitionsOfChildren,
                            numericalDomainsOfChildren,
                            domain: globalDependencyValues.domain,
                            component: arrayKey,
                        };
                    }
                    return {
                        setValue: { fDefinitions },
                    };
                } else if (globalDependencyValues.numericalfShadow) {
                    // TODO: ??
                    let fDefinitions = {};
                    for (let arrayKey of arrayKeys) {
                        fDefinitions[arrayKey] = {};
                    }
                    return {
                        setValue: { fDefinitions },
                    };
                } else {
                    let fDefinitions = {};
                    for (let arrayKey of arrayKeys) {
                        fDefinitions[arrayKey] = {};
                    }
                    return {
                        setValue: { fDefinitions },
                    };
                }
            },
        };

        stateVariableDefinitions.latex = {
            public: true,
            description: "The piecewise function rendered as a LaTeX string.",
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "latex",
            },
            returnDependencies: () => ({
                variable: {
                    dependencyType: "stateVariable",
                    variableName: "variable",
                },
                functionChildren: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: ["formula", "variable", "domain"],
                },
                numericalDomainsOfChildren: {
                    dependencyType: "stateVariable",
                    variableName: "numericalDomainsOfChildren",
                },
                childrenWithNonNumericDomains: {
                    dependencyType: "stateVariable",
                    variableName: "childrenWithNonNumericDomains",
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
                padZeros: {
                    dependencyType: "stateVariable",
                    variableName: "padZeros",
                },
                avoidScientificNotation: {
                    dependencyType: "stateVariable",
                    variableName: "avoidScientificNotation",
                },
                ...returnContentLocaleDependencies(),
            }),
            definition: function ({ dependencyValues }) {
                let functionVariable = dependencyValues.variable;

                let toLatexParams = buildNumberDisplayParameters({
                    padZeros: dependencyValues.padZeros,
                    displayDigits: dependencyValues.displayDigits,
                    displayDecimals: dependencyValues.displayDecimals,
                    avoidScientificNotation:
                        dependencyValues.avoidScientificNotation,
                });

                // Latex display ignores domain of the function itself
                // (to be consistent with other cases of displaying latex of a function)
                let effectiveDomainsOfChildrenIgnoringDomain =
                    find_effective_domains_piecewise_children({
                        numericalDomainsOfChildren:
                            dependencyValues.numericalDomainsOfChildren,
                    });

                let me_infinity = me.fromAst(Infinity);
                let me_minus_infinity = me.fromAst(-Infinity);

                let formulaLatexByLine = [];
                let subsetDomainsByLine = [];
                let nonNumericConditionsByLine = [];
                let lineContainsNonNumeric = [];
                let lastNonNumeric = -1;

                for (let [
                    ind,
                    functionChild,
                ] of dependencyValues.functionChildren.entries()) {
                    let formula =
                        functionChild.stateValues.formula.subscripts_to_strings();
                    let variable =
                        functionChild.stateValues.variable.subscripts_to_strings();

                    formula = formula
                        .substitute({ [variable]: functionVariable })
                        .strings_to_subscripts();

                    let formulaLatex = roundForDisplay({
                        value: formula,
                        dependencyValues,
                    }).toLatex(toLatexParams);

                    let conditionLatex;

                    let fDomain = functionChild.stateValues.domain?.[0];

                    let haveNonNumeric = false;

                    if (dependencyValues.childrenWithNonNumericDomains[ind]) {
                        haveNonNumeric = true;

                        // if fDomain exists, then it must be an interval, i.e., its tree must be of the form
                        // ["interval", ["tuple", 1,2], ["tuple", true, false]]
                        // where the above represents the interval [1,2)

                        let intervalMin = me
                            .fromAst(fDomain.tree[1][1])
                            .simplify();
                        let intervalMax = me
                            .fromAst(fDomain.tree[1][2])
                            .simplify();
                        let intervalMinIsClosed = fDomain.tree[2][1];
                        let intervalMaxIsClosed = fDomain.tree[2][2];

                        if (intervalMin.equals(me_minus_infinity)) {
                            // only maxx
                            let operator = intervalMaxIsClosed ? "\\le" : "<";
                            let maxxLatex = roundForDisplay({
                                value: intervalMax,
                                dependencyValues,
                            }).toLatex(toLatexParams);
                            conditionLatex = `${functionVariable} ${operator} ${maxxLatex}`;
                        } else if (intervalMax.equals(me_infinity)) {
                            // only minx
                            let operator = intervalMinIsClosed ? "\\ge" : ">";

                            let minxLatex = roundForDisplay({
                                value: intervalMin,
                                dependencyValues,
                            }).toLatex(toLatexParams);
                            conditionLatex = `${functionVariable} ${operator} ${minxLatex}`;
                        } else if (
                            intervalMax.equals(intervalMin) &&
                            intervalMinIsClosed &&
                            intervalMaxIsClosed
                        ) {
                            // single point
                            let maxxLatex = roundForDisplay({
                                value: intervalMax,
                                dependencyValues,
                            }).toLatex(toLatexParams);
                            conditionLatex = `${functionVariable} = ${maxxLatex}`;
                        } else {
                            // unequal minx and maxx
                            let domainString =
                                "{" +
                                roundForDisplay({
                                    value: intervalMin,
                                    dependencyValues,
                                }).toLatex(toLatexParams) +
                                "}";
                            if (intervalMinIsClosed) {
                                domainString += " \\le ";
                            } else {
                                domainString += " < ";
                            }
                            domainString += functionVariable;
                            if (intervalMaxIsClosed) {
                                domainString += " \\le ";
                            } else {
                                domainString += " < ";
                            }
                            domainString += roundForDisplay({
                                value: intervalMax,
                                dependencyValues,
                            }).toLatex(toLatexParams);

                            conditionLatex = domainString;
                        }
                    } else {
                        // child started with a numerical domain

                        if (
                            effectiveDomainsOfChildrenIgnoringDomain[
                                ind
                            ].isEmpty()
                        ) {
                            continue;
                        }

                        if (
                            !fDomain ||
                            (fDomain.tree[1][1] === -Infinity &&
                                fDomain.tree[1][2] === Infinity)
                        ) {
                            if (formulaLatexByLine.length === 0) {
                                // first line has no conditions, so just return latex for first line
                                return { setValue: { latex: formulaLatex } };
                            }

                            let indexOfFormula =
                                formulaLatexByLine.lastIndexOf(formulaLatex);

                            if (
                                indexOfFormula > lastNonNumeric ||
                                indexOfFormula === formulaLatexByLine.length - 1
                            ) {
                                formulaLatexByLine.splice(indexOfFormula, 1);
                                nonNumericConditionsByLine.splice(
                                    indexOfFormula,
                                    1,
                                );
                                subsetDomainsByLine.splice(indexOfFormula, 1);
                                lineContainsNonNumeric.splice(
                                    indexOfFormula,
                                    1,
                                );
                            }

                            formulaLatexByLine.push(formulaLatex);
                            subsetDomainsByLine.push([]);
                            nonNumericConditionsByLine.push([
                                conditionOtherwise(dependencyValues),
                            ]);

                            break;
                        }

                        conditionLatex = latexFromSubsetDomain({
                            subsetDomain:
                                effectiveDomainsOfChildrenIgnoringDomain[ind],
                            dependencyValues,
                            functionVariable,
                            toLatexParams,
                        });
                    }

                    let indexOfFormula =
                        formulaLatexByLine.lastIndexOf(formulaLatex);
                    let canCombine = false;

                    if (
                        indexOfFormula !== -1 &&
                        indexOfFormula >= lastNonNumeric
                    ) {
                        canCombine = true;
                        if (
                            haveNonNumeric &&
                            indexOfFormula !== formulaLatexByLine.length - 1
                        ) {
                            // non numeric can only combine with previous
                            canCombine = false;
                        }
                    }

                    let indexUsed;
                    if (canCombine) {
                        indexUsed = indexOfFormula;
                    } else {
                        formulaLatexByLine.push(formulaLatex);
                        subsetDomainsByLine.push([]);
                        nonNumericConditionsByLine.push([]);
                        indexUsed = formulaLatexByLine.length - 1;
                    }

                    if (haveNonNumeric) {
                        lastNonNumeric = formulaLatexByLine.length - 1;
                        lineContainsNonNumeric[indexUsed] = true;
                        nonNumericConditionsByLine[indexUsed].push(
                            conditionLatex,
                        );
                    } else {
                        subsetDomainsByLine[indexUsed].push(
                            effectiveDomainsOfChildrenIgnoringDomain[ind],
                        );
                    }
                }

                let conditionLatexByLine = subsetDomainsByLine.map(
                    (subsetDomains, i) => {
                        const otherwise = conditionOtherwise(dependencyValues);
                        if (
                            nonNumericConditionsByLine[i].length === 1 &&
                            nonNumericConditionsByLine[i][0] === otherwise
                        ) {
                            return otherwise;
                        } else {
                            let conditionLatex = conditionIf(dependencyValues);
                            if (nonNumericConditionsByLine[i].length > 0) {
                                conditionLatex +=
                                    " " +
                                    nonNumericConditionsByLine[i].join(
                                        ` ${conditionOr(dependencyValues)} `,
                                    );
                            }

                            if (subsetDomains.length > 0) {
                                if (nonNumericConditionsByLine[i].length > 0) {
                                    conditionLatex += ` ${conditionOr(dependencyValues)} `;
                                } else {
                                    conditionLatex += " ";
                                }
                                // Simplify the expression for the numerical domain by calculating the combined subset
                                // and reconverting to latex
                                let overallDomain =
                                    subsets.Union(subsetDomains);
                                conditionLatex += latexFromSubsetDomain({
                                    subsetDomain: overallDomain,
                                    dependencyValues,
                                    functionVariable,
                                    toLatexParams,
                                });
                            }

                            return conditionLatex;
                        }
                    },
                );

                let latex = formulaLatexByLine
                    .map((v, i) => `${v} & ${conditionLatexByLine[i]}`)
                    .join("\\\\\n    ");

                latex = `\\begin{cases}\n    ${latex}\n\\end{cases}`;

                return { setValue: { latex } };
            },
        };

        stateVariableDefinitions.functionChildrenInfoToCalculateExtrema = {
            returnDependencies: () => ({
                functionChildren: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: [
                        "domain",
                        "xScale",
                        "isInterpolatedFunction",
                        "xs",
                        "coeffs",
                        "numericalf",
                        "formula",
                        "variables",
                        "functionChildrenInfoToCalculateExtrema",
                        "numInputs",
                        "numOutputs",
                        "numericalDomainsOfChildren",
                    ],
                    variablesOptional: true,
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        functionChildrenInfoToCalculateExtrema:
                            dependencyValues.functionChildren,
                    },
                };
            },
        };

        stateVariableDefinitions.allMinima = {
            additionalStateVariablesDefined: [
                "globalMinimumOption",
                "globalInfimumOption",
            ],
            returnDependencies() {
                return {
                    functionChildrenInfoToCalculateExtrema: {
                        dependencyType: "stateVariable",
                        variableName: "functionChildrenInfoToCalculateExtrema",
                    },
                    domain: {
                        dependencyType: "stateVariable",
                        variableName: "domain",
                    },
                    numericalDomainsOfChildren: {
                        dependencyType: "stateVariable",
                        variableName: "numericalDomainsOfChildren",
                    },
                    numericalf: {
                        dependencyType: "stateVariable",
                        variableName: "numericalf",
                    },
                };
            },
            definition: function ({ dependencyValues }) {
                let { localMinima, globalMinimum, globalInfimum } =
                    find_minima_of_piecewise({
                        functionChildrenInfoToCalculateExtrema:
                            dependencyValues.functionChildrenInfoToCalculateExtrema,
                        domain: dependencyValues.domain,
                        numericalDomainsOfChildren:
                            dependencyValues.numericalDomainsOfChildren,
                        numericalf: dependencyValues.numericalf,
                        numerics,
                    });

                return {
                    setValue: {
                        allMinima: localMinima,
                        globalMinimumOption: globalMinimum,
                        globalInfimumOption: globalInfimum,
                    },
                };
            },
        };

        stateVariableDefinitions.allMaxima = {
            additionalStateVariablesDefined: [
                "globalMaximumOption",
                "globalSupremumOption",
            ],
            returnDependencies() {
                return {
                    functionChildrenInfoToCalculateExtrema: {
                        dependencyType: "stateVariable",
                        variableName: "functionChildrenInfoToCalculateExtrema",
                    },
                    domain: {
                        dependencyType: "stateVariable",
                        variableName: "domain",
                    },
                    numericalDomainsOfChildren: {
                        dependencyType: "stateVariable",
                        variableName: "numericalDomainsOfChildren",
                    },
                    numericalf: {
                        dependencyType: "stateVariable",
                        variableName: "numericalf",
                    },
                };
            },
            definition: function ({ dependencyValues }) {
                let { localMaxima, globalMaximum, globalSupremum } =
                    find_maxima_of_piecewise({
                        functionChildrenInfoToCalculateExtrema:
                            dependencyValues.functionChildrenInfoToCalculateExtrema,
                        domain: dependencyValues.domain,
                        numericalDomainsOfChildren:
                            dependencyValues.numericalDomainsOfChildren,
                        numericalf: dependencyValues.numericalf,
                        numerics,
                    });

                return {
                    setValue: {
                        allMaxima: localMaxima,
                        globalMaximumOption: globalMaximum,
                        globalSupremumOption: globalSupremum,
                    },
                };
            },
        };

        stateVariableDefinitions.returnNumericalDerivatives = {
            returnDependencies: () => ({}),
            definition: function () {
                return { setValue: { returnNumericalDerivatives: null } };
            },
        };

        stateVariableDefinitions.numericalDerivativesDefinition = {
            returnDependencies: () => ({}),
            definition: function () {
                return { setValue: { numericalDerivativesDefinition: {} } };
            },
        };

        return stateVariableDefinitions;
    }
}

/**
 * The three words this component writes into a branch's condition:
 * "if 1 < x < 2 or 4 < x < 5", and "otherwise" for the branch that catches
 * what the others leave.
 *
 * The inequalities around them are notation and stay as they are. The words
 * are prose — they are read aloud as prose, and `\\text{}` is literally the
 * escape out of math mode into text — so they follow the document's language.
 * `or` is the only conjunction the core composes into content; everything else
 * that reads as "a, b, and c" is a diagnostic, joined by `Intl.ListFormat`
 * once the reader's language is known.
 */
function conditionOr(dependencyValues) {
    const t = contentTranslator(dependencyValues);
    return `\\text{ ${t("piecewise-condition-or")} }`;
}

function conditionIf(dependencyValues) {
    const t = contentTranslator(dependencyValues);
    return `\\text{${t("piecewise-condition-if")} }`;
}

/**
 * Also the marker for a branch with no condition of its own: the string is
 * compared against itself a few lines later, which is safe because both sides
 * are built for the same document.
 */
function conditionOtherwise(dependencyValues) {
    const t = contentTranslator(dependencyValues);
    return `\\text{${t("piecewise-condition-otherwise")}}`;
}

function latexFromSubsetDomain({
    subsetDomain,
    dependencyValues,
    functionVariable,
    toLatexParams,
}) {
    let childDomainMath = mathExpressionFromSubsetValue({
        subsetValue: subsetDomain,
        variable: functionVariable,
        displayMode: "inequalities",
    });

    let childDomainLatex;

    if (childDomainMath.tree[0] === "or") {
        childDomainLatex = childDomainMath.tree
            .slice(1)
            .map((subint) =>
                roundForDisplay({
                    value: me.fromAst(subint),
                    dependencyValues,
                }).toLatex(toLatexParams),
            )
            .join(` ${conditionOr(dependencyValues)}`);
    } else {
        childDomainLatex = roundForDisplay({
            value: childDomainMath,
            dependencyValues,
        }).toLatex(toLatexParams);
    }
    return childDomainLatex;
}
