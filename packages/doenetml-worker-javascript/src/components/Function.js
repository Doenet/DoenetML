import InlineComponent from "./abstract/InlineComponent";
import GraphicalComponent, {
    labelTextStyleOnDemand,
} from "./abstract/GraphicalComponent";
import me from "math-expressions";
import {
    returnGraphicalStyleDescriptionDefinitions,
    returnInterpolatedFunction,
    returnNumericalFunctionFromFormula,
    returnNumericalFunctionFromReevaluatedFormula,
    returnReturnDerivativesOfInterpolatedFunction,
    returnSymbolicFunctionFromFormula,
    returnSymbolicFunctionFromReevaluatedFormula,
    returnTextStyleDescriptionDefinitions,
    toNumberOrNaN,
    vectorOperators,
    convertValueToMathExpression,
    numericInputFunction,
} from "@doenet/utils";
import {
    buildNumberDisplayParameters,
    returnNumberDisplayAttributeComponentShadowing,
    returnNumberDisplayAttributes,
    returnNumberDisplayStateVariableDefinitions,
} from "../utils/numberDisplay";
import {
    returnLabelAttributes,
    returnLabelWrittenAtStateVariableDefinition,
    returnWrapNonLabelsDescriptionsSugarFunction,
} from "../utils/label";
import {
    find_local_global_maxima,
    find_local_global_minima,
} from "../utils/extrema";
import {
    returnNVariables,
    roundForDisplay,
    mergeListsIfNeeded,
    superSubscriptsToUnicode,
} from "../utils/math";
import { codedDiagnostic } from "../utils/diagnostics";
import {
    levelFromSource,
    withLevelsFromSource,
} from "../utils/decidedByDoenetML";
import {
    rendererVariablesWithWhereDrawn,
    whereDrawnRendererVariablesOnDemand,
    whereDrawnStateVariablesOnDemand,
} from "../utils/defaultStyleNumber";

/**
 * The attributes that change what a function computes. A copy that sets any of
 * them computes its own formula and functions.
 */
const attributesDefiningFunction = [
    "simplify",
    "expand",
    "numInputs",
    "numOutputs",
    "domain",
    "minima",
    "maxima",
    "extrema",
    "through",
    "throughSlopes",
    "xScale",
    "yScale",
    "variables",
    "variable",
    "symbolic",
];

/**
 * The array keys of an entry of a global extremum array (`globalMinimum`,
 * `globalMaximum`, `globalInfimum` or `globalSupremum`), whose size is `[2]`
 * (location, value) when the extremum exists and `[0]` when it doesn't.
 * The location entry is key `"0"` and the value entry key `"1"`, but neither
 * has a key when the array has size `[0]`.
 *
 * Without `arraySize`, return the keys assuming the array is large enough,
 * as they are used to determine the potential array entries.
 */
function globalExtremumArrayKeys({
    arrayEntryPrefix,
    arraySize,
    locationPrefix,
    valuePrefix,
}) {
    let arrayKey;
    if (arrayEntryPrefix === locationPrefix) {
        arrayKey = 0;
    } else if (arrayEntryPrefix === valuePrefix) {
        arrayKey = 1;
    } else {
        return [];
    }
    if (arraySize && arrayKey >= arraySize[0]) {
        return [];
    }
    return [String(arrayKey)];
}

/**
 * Make the state variable `varName` take the value of the same variable of the
 * function this component copies whenever the boolean state variable
 * `conditionName` is true, and be computed by its own definition otherwise.
 */
function forwardFromShadowSourceIfUnmodified(stateDef, varName, conditionName) {
    stateDef.stateVariablesDeterminingDependencies = [
        ...(stateDef.stateVariablesDeterminingDependencies ?? []),
        conditionName,
    ];

    let forwardingDependencies = {
        forward: {
            dependencyType: "stateVariable",
            variableName: conditionName,
        },
        shadowSourceValue: {
            dependencyType: "shadowSourceStateVariable",
            variableName: varName,
        },
    };

    if (stateDef.isArray) {
        let returnArrayDependenciesByKey =
            stateDef.returnArrayDependenciesByKey;
        let arrayDefinitionByKey = stateDef.arrayDefinitionByKey;

        stateDef.returnArrayDependenciesByKey = function (args) {
            if (args.stateValues[conditionName]) {
                return { globalDependencies: forwardingDependencies };
            }
            return returnArrayDependenciesByKey.call(this, args);
        };
        stateDef.arrayDefinitionByKey = function (args) {
            let { globalDependencyValues, arrayKeys } = args;
            if (globalDependencyValues?.forward) {
                let values = {};
                for (let arrayKey of arrayKeys) {
                    values[arrayKey] =
                        globalDependencyValues.shadowSourceValue[arrayKey];
                }
                return { setValue: { [varName]: values } };
            }
            return arrayDefinitionByKey.call(this, args);
        };
    } else {
        let returnDependencies = stateDef.returnDependencies;
        let definition = stateDef.definition;

        stateDef.returnDependencies = function (args) {
            if (args.stateValues[conditionName]) {
                return forwardingDependencies;
            }
            return returnDependencies.call(this, args);
        };
        stateDef.definition = function (args) {
            if (args.dependencyValues.forward) {
                return {
                    setValue: {
                        [varName]: args.dependencyValues.shadowSourceValue,
                    },
                };
            }
            return definition.call(this, args);
        };
    }
}

export default class Function extends InlineComponent {
    static componentType = "function";
    // A function in a graph is drawn as a curve, a graphical object: with
    // no style it is style 1 (INHERITANCE-1.5).
    static drawsInStyleColors = true;
    // Outside a graph it is drawn as text, in its container's text color, as
    // a point there is (INHERITANCE-1.5): it makes `styleNumberWhereDrawn`
    // and `textStyleWhereDrawn` then, and only then
    // (`utils/defaultStyleNumber.ts`).
    static drawnAsTextOutsideGraph = true;

    // Its label is drawn by its curve in a graph, whose `labelTextStyle`
    // reads its own (`labelTextStyleOnDemand`).
    createOnDemandStateVariableDefinitions({ stateVariable }) {
        return [
            ...whereDrawnStateVariablesOnDemand(
                this.constructor,
                stateVariable,
            ),
            ...labelTextStyleOnDemand(this, stateVariable),
        ];
    }

    get rendererVariablesOnDemand() {
        return whereDrawnRendererVariablesOnDemand(this);
    }

    get rendererVariables() {
        return rendererVariablesWithWhereDrawn(this.constructor);
    }

    /**
     * A function is defined by its first `<math>` or `<function>` child, so
     * of one written on its copy and the source's, the last written wins
     * (REFERENCES-1.7, `addChildrenFromComposite`, #2486).
     */
    static childGroupsReadOnce = ["maths", "functions"];

    // missing while its content is only missing children (VALUES-2.3,
    // `BaseComponent.missingWhenContentMissing`)
    static missingWhenContentMissing = true;

    // and while a point it is made through is missing, as a shape is
    // (VALUES-2.3): `<function through="(1,2) $Q"/>` with no `Q` is missing,
    // rather than interpolating through the origin
    // (`BaseComponent.missingWhenEntriesMissing`)
    static missingWhenEntriesMissing = ["through"];

    static componentDocs = {
        summary: "A mathematical function, defined by formula or interpolation",
    };
    static rendererType = "math";

    // Opt into line style overrides (lineStyle, lineWidth) so that they are
    // forwarded to the curve when this function is adapted into one inside a
    // <graph>. Fill overrides are intentionally excluded: functions have no
    // enclosed interior.
    static styleOverrideCategories = ["line"];

    static primaryStateVariableForDefinition = "numericalfShadow";

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["string"];

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.simplify = {
            createComponentOfType: "text",
            createStateVariable: "simplifySpecified",
            defaultValue: "full",
            toLowerCase: true,
            valueForTrue: "full",
            valueForFalse: "none",
            validValues: [
                {
                    value: "none",
                    description: "No simplification is applied.",
                },
                {
                    value: "full",
                    description: "Fully simplify the function's formula.",
                },
                {
                    value: "numbers",
                    description:
                        "Simplify numeric subexpressions only, leaving symbolic structure intact.",
                },
                {
                    value: "numbersPreserveOrder",
                    description:
                        "Like `numbers`, but does not reorder commutative operands.",
                },
                {
                    value: "normalizeOrder",
                    description:
                        "Reorder commutative operands into a canonical form without simplifying values.",
                },
            ],
            description:
                "Level of simplification applied to the function's formula.",
        };
        attributes.expand = {
            description: "Whether to expand the function's formula.",
            createComponentOfType: "boolean",
            createStateVariable: "expandSpecified",
            defaultValue: false,
            public: true,
        };
        attributes.xScale = {
            description: "Scale factor used along the x-axis.",
            createComponentOfType: "number",
            createStateVariable: "xScale",
            defaultValue: 1,
            public: true,
        };
        attributes.yScale = {
            description: "Scale factor used along the y-axis.",
            createComponentOfType: "number",
            createStateVariable: "yScale",
            defaultValue: 1,
            public: true,
        };
        attributes.numInputs = {
            createComponentOfType: "integer",
            description: "Number of input arguments the function accepts.",
        };
        attributes.numOutputs = {
            createComponentOfType: "integer",
            description: "Number of output values the function produces.",
        };
        attributes.domain = {
            createComponentOfType: "intervalList",
            description:
                "Restriction of the function's domain to a list of intervals.",
        };

        // include attributes of graphical components
        // for case when function is adapted into a curve

        Object.assign(attributes, returnLabelAttributes());

        attributes.applyStyleToLabel = {
            description: "Whether to apply the function's style to its label.",
            createComponentOfType: "boolean",
            createStateVariable: "applyStyleToLabel",
            defaultValue: false,
            public: true,
            forRenderer: true,
        };

        attributes.labelPosition = {
            description: "Position of the function's label.",
            createComponentOfType: "text",
            createStateVariable: "labelPosition",
            defaultValue: "upperRight",
            public: true,
            forRenderer: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "upperRight",
                    description:
                        "Place the label above and to the right of the function curve.",
                },
                {
                    value: "upperLeft",
                    description:
                        "Place the label above and to the left of the function curve.",
                },
                {
                    value: "lowerRight",
                    description:
                        "Place the label below and to the right of the function curve.",
                },
                {
                    value: "lowerLeft",
                    description:
                        "Place the label below and to the left of the function curve.",
                },
                {
                    value: "top",
                    description:
                        "Place the label directly above the function curve.",
                },
                {
                    value: "bottom",
                    description:
                        "Place the label directly below the function curve.",
                },
                {
                    value: "left",
                    description:
                        "Place the label directly to the left of the function curve.",
                },
                {
                    value: "right",
                    description:
                        "Place the label directly to the right of the function curve.",
                },
            ],
        };

        attributes.layer = {
            description:
                "Z-order layer index for stacking the function on a graph.",
            createComponentOfType: "number",
            createStateVariable: "layer",
            defaultValue: 0,
            public: true,
            forRenderer: true,
        };

        attributes.minima = {
            createComponentOfType: "extrema",
            description: "Local minima of an interpolated function.",
        };
        attributes.maxima = {
            createComponentOfType: "extrema",
            description: "Local maxima of an interpolated function.",
        };
        attributes.extrema = {
            createComponentOfType: "extrema",
            description:
                "Local extrema (combined minima and maxima) of an interpolated function.",
        };
        attributes.through = {
            createComponentOfType: "pointList",
            description:
                "Points the interpolated function should pass through.",
        };
        attributes.throughSlopes = {
            createComponentOfType: "mathList",
            description:
                "Slopes the interpolated function should have at each through-point.",
        };
        attributes.variables = {
            createComponentOfType: "_variableNameList",
            description: "Names of the function's input variables.",
            replacesOnReference: ["variable"],
        };
        attributes.variable = {
            createComponentOfType: "_variableName",
            description: "Name of the function's single input variable.",
            replacesOnReference: ["variables"],
        };
        attributes.symbolic = {
            createComponentOfType: "boolean",
            description:
                "Whether the function should be evaluated symbolically rather than numerically.",
        };

        Object.assign(attributes, returnNumberDisplayAttributes());

        attributes.nearestPointAsCurve = {
            createComponentOfType: "boolean",
            createStateVariable: "nearestPointAsCurve",
            defaultValue: false,
            description:
                "Whether nearest-point queries should treat the function as a curve in the plane rather than a graph y = f(x).",
        };

        // Per-component line style overrides (lineStyle, lineWidth). These
        // attributes mirror those on <curve> so that a bare <function> inside a
        // <graph> behaves identically to <curve lineStyle="..." lineWidth="...">
        // wrapping it.
        GraphicalComponent.addStyleOverrideAttributes.call(this, attributes);

        return attributes;
    }

    static returnSugarInstructions() {
        let sugarInstructions = super.returnSugarInstructions();

        sugarInstructions.push({
            replacementFunction: returnWrapNonLabelsDescriptionsSugarFunction({
                wrappingComponentType: "math",
            }),
        });

        return sugarInstructions;
    }

    static returnChildGroups() {
        return [
            {
                group: "maths",
                componentTypes: ["math"],
            },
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
        // Must use `.call(this)` so that `resolveOverrideGroups` inside
        // GraphicalComponent reads *this* class's `styleOverrideCategories`
        // (["line"]) rather than GraphicalComponent's empty default.
        let stateVariableDefinitions =
            GraphicalComponent.returnStateVariableDefinitions.call(this);

        let styleDescriptionDefinitions =
            returnTextStyleDescriptionDefinitions();
        Object.assign(
            stateVariableDefinitions,
            styleDescriptionDefinitions,
            returnLabelWrittenAtStateVariableDefinition(),
        );

        Object.assign(
            stateVariableDefinitions,
            returnGraphicalStyleDescriptionDefinitions({
                kind: "stroke",
                noun: "function",
            }),
        );

        let roundingDefinitions = returnNumberDisplayStateVariableDefinitions({
            childGroupsIfSingleMatch: ["functions"],
        });
        Object.assign(stateVariableDefinitions, roundingDefinitions);

        stateVariableDefinitions.isInterpolatedFunction = {
            returnDependencies: () => ({
                through: {
                    dependencyType: "attributeComponent",
                    attributeName: "through",
                },
                minima: {
                    dependencyType: "attributeComponent",
                    attributeName: "minima",
                },
                maxima: {
                    dependencyType: "attributeComponent",
                    attributeName: "maxima",
                },
                extrema: {
                    dependencyType: "attributeComponent",
                    attributeName: "extrema",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        isInterpolatedFunction: Boolean(
                            dependencyValues.through ||
                            dependencyValues.minima ||
                            dependencyValues.maxima ||
                            dependencyValues.extrema,
                        ),
                    },
                };
            },
        };

        stateVariableDefinitions.numInputs = {
            description: "Number of input variables of the function.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({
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
                isInterpolatedFunction: {
                    dependencyType: "stateVariable",
                    variableName: "isInterpolatedFunction",
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.isInterpolatedFunction) {
                    return { setValue: { numInputs: 1 } };
                } else if (dependencyValues.numInputsAttr !== null) {
                    let numInputs =
                        dependencyValues.numInputsAttr.stateValues.value;
                    if (!(numInputs >= 0)) {
                        numInputs = 1;
                    }
                    return { setValue: { numInputs } };
                } else if (dependencyValues.variablesAttr !== null) {
                    return {
                        setValue: {
                            numInputs: Math.max(
                                1,
                                dependencyValues.variablesAttr.stateValues
                                    .numComponents,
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
                } else {
                    return { setValue: { numInputs: 1 } };
                }
            },
        };

        stateVariableDefinitions.numOutputs = {
            description: "Number of output values of the function.",
            defaultValue: 1,
            hasEssential: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({
                numOutputsAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "numOutputs",
                    variableNames: ["value"],
                },
                functionChild: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: ["numOutputs"],
                },
                mathChild: {
                    dependencyType: "child",
                    childGroups: ["maths"],
                    variableNames: ["value"],
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.functionChild.length > 0) {
                    return {
                        setValue: {
                            numOutputs:
                                dependencyValues.functionChild[0].stateValues
                                    .numOutputs,
                        },
                    };
                } else if (dependencyValues.numOutputsAttr !== null) {
                    let numOutputs =
                        dependencyValues.numOutputsAttr.stateValues.value;
                    if (!(numOutputs >= 0)) {
                        numOutputs = 1;
                    }
                    return { setValue: { numOutputs } };
                } else if (dependencyValues.mathChild.length > 0) {
                    let formula =
                        dependencyValues.mathChild[0].stateValues.value;
                    let formulaIsVectorValued =
                        Array.isArray(formula.tree) &&
                        vectorOperators.includes(formula.tree[0]);

                    let numOutputs = 1;
                    if (formulaIsVectorValued) {
                        numOutputs = formula.tree.length - 1;
                    }
                    return { setValue: { numOutputs } };
                } else {
                    return { useEssentialOrDefaultValue: { numOutputs: true } };
                }
            },
        };

        stateVariableDefinitions.domain = {
            description: "Domain interval(s) of the function.",
            isArray: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "interval",
            },
            returnArraySizeDependencies: () => ({
                numInputs: {
                    dependencyType: "stateVariable",
                    variableName: "numInputs",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numInputs];
            },
            returnArrayDependenciesByKey: () => ({
                globalDependencies: {
                    domainAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "domain",
                        variableNames: ["intervals"],
                    },
                    functionChild: {
                        dependencyType: "child",
                        childGroups: ["functions"],
                        variableNames: ["domain"],
                    },
                    numInputs: {
                        dependencyType: "stateVariable",
                        variableName: "numInputs",
                    },
                    // whether the domain and what decides the number of
                    // inputs are written in the DoenetML, so a domain that
                    // doesn't fit is a warning, or come from values that can
                    // change, so it is an info (DIAGNOSTICS-2.2); a label decides
                    // neither
                    domainDecidedByDoenetML: {
                        dependencyType: "decidedByDoenetML",
                        attributeNames: ["domain", "numInputs", "variables"],
                        childGroups: ["maths", "functions"],
                    },
                },
            }),
            arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
                // what is reported while the domain doesn't fit, under each
                // key recalculated, as all are set
                const byKey = (diagnostics) =>
                    Object.fromEntries(
                        arrayKeys.map((arrayKey) => [arrayKey, diagnostics]),
                    );
                const levelDecided =
                    globalDependencyValues.domainDecidedByDoenetML;
                if (globalDependencyValues.domainAttr !== null) {
                    let numInputs = globalDependencyValues.numInputs;
                    // Function domains are stored as one interval per input
                    // variable. For example, f(x,y) with
                    // domain="(-1,2) (0,3)" becomes [(-1,2), (0,3)].
                    // Multiple entries here represent different input
                    // dimensions, not multiple pieces of a 1D domain.
                    let specifiedDomain =
                        globalDependencyValues.domainAttr.stateValues.intervals.slice(
                            0,
                            numInputs,
                        );
                    if (specifiedDomain.length !== numInputs) {
                        let warning = codedDiagnostic({
                            type: levelFromSource(levelDecided),
                            code: "doenet-w0038",
                            args: {
                                intervals: specifiedDomain.length,
                                inputs: numInputs,
                            },
                            position:
                                globalDependencyValues.domainAttr.position ||
                                undefined,
                        });
                        let infDomain = me.fromAst([
                            "interval",
                            ["tuple", -Infinity, Infinity],
                            ["tuple", false, false],
                        ]);
                        let domain = Array(numInputs).fill(infDomain);
                        return {
                            setValue: { domain },
                            conditionDiagnosticsByKey: byKey([warning]),
                        };
                    }

                    if (
                        !specifiedDomain.every(
                            (interval) =>
                                // At present, each input dimension must be a
                                // single interval tree. Compound 1D domains
                                // such as unions are not accepted here.
                                Array.isArray(interval.tree) &&
                                interval.tree[0] === "interval",
                        )
                    ) {
                        let warning = codedDiagnostic({
                            type: levelFromSource(levelDecided),
                            code: "doenet-w0039",
                            position:
                                globalDependencyValues.domainAttr.position ||
                                undefined,
                        });
                        let infDomain = me.fromAst([
                            "interval",
                            ["tuple", -Infinity, Infinity],
                            ["tuple", false, false],
                        ]);
                        let domain = Array(numInputs).fill(infDomain);
                        return {
                            setValue: { domain },
                            conditionDiagnosticsByKey: byKey([warning]),
                        };
                    }

                    return { setValue: { domain: specifiedDomain } };
                } else if (globalDependencyValues.functionChild.length > 0) {
                    // Take the child's domain only at the keys asked for.
                    // This function's numInputs can differ from the child's
                    // (e.g., when set by a numInputs or variables attribute),
                    // so the child's domain can have more entries than this
                    // array's size, or fewer. The child's domain is null
                    // when it isn't numeric (e.g., a piecewise function whose
                    // pieces have symbolic bounds). An input missing from the
                    // child's domain gets an unrestricted domain.
                    let childDomain =
                        globalDependencyValues.functionChild[0].stateValues
                            .domain;
                    let domain = {};
                    for (let arrayKey of arrayKeys) {
                        domain[arrayKey] =
                            childDomain?.[arrayKey] ??
                            me.fromAst([
                                "interval",
                                ["tuple", -Infinity, Infinity],
                                ["tuple", false, false],
                            ]);
                    }
                    return { setValue: { domain } };
                } else {
                    let infDomain = me.fromAst([
                        "interval",
                        ["tuple", -Infinity, Infinity],
                        ["tuple", false, false],
                    ]);
                    let domain = Array(globalDependencyValues.numInputs).fill(
                        infDomain,
                    );
                    return { setValue: { domain } };
                }
            },
        };

        stateVariableDefinitions.simplify = {
            description:
                "Level of simplification applied when displaying the formula.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                simplifySpecified: {
                    dependencyType: "stateVariable",
                    variableName: "simplifySpecified",
                },
                functionChild: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: ["simplify"],
                },
            }),
            definition({ dependencyValues, usedDefault }) {
                if (
                    usedDefault.simplifySpecified &&
                    dependencyValues.functionChild.length > 0
                ) {
                    return {
                        setValue: {
                            simplify:
                                dependencyValues.functionChild[0].stateValues
                                    .simplify,
                        },
                    };
                } else {
                    return {
                        setValue: {
                            simplify: dependencyValues.simplifySpecified,
                        },
                    };
                }
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
                usedDefault,
            }) {
                if (
                    usedDefault.simplifySpecified &&
                    dependencyValues.functionChild.length > 0
                ) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "functionChild",
                                desiredValue:
                                    desiredStateVariableValues.simplify,
                                childIndex: 0,
                                variableIndex: 0,
                            },
                        ],
                    };
                } else {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "simplifySpecified",
                                desiredValue:
                                    desiredStateVariableValues.simplify,
                            },
                        ],
                    };
                }
            },
        };

        stateVariableDefinitions.expand = {
            description: "Whether to expand the formula.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                expandSpecified: {
                    dependencyType: "stateVariable",
                    variableName: "expandSpecified",
                },
                functionChild: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: ["expand"],
                },
            }),
            definition({ dependencyValues, usedDefault }) {
                if (
                    usedDefault.expandSpecified &&
                    dependencyValues.functionChild.length > 0
                ) {
                    return {
                        setValue: {
                            expand: dependencyValues.functionChild[0]
                                .stateValues.expand,
                        },
                    };
                } else {
                    return {
                        setValue: { expand: dependencyValues.expandSpecified },
                    };
                }
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
                usedDefault,
            }) {
                if (
                    usedDefault.expandSpecified &&
                    dependencyValues.functionChild.length > 0
                ) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "functionChild",
                                desiredValue: desiredStateVariableValues.expand,
                                childIndex: 0,
                                variableIndex: 0,
                            },
                        ],
                    };
                } else {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "expandSpecified",
                                desiredValue: desiredStateVariableValues.expand,
                            },
                        ],
                    };
                }
            },
        };

        stateVariableDefinitions.numericalfShadow = {
            defaultValue: null,
            hasEssential: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    numericalfShadow: true,
                },
            }),
        };

        stateVariableDefinitions.symbolicfShadow = {
            defaultValue: null,
            hasEssential: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    symbolicfShadow: true,
                },
            }),
        };

        stateVariableDefinitions.symbolic = {
            description: "Whether the function is treated symbolically.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            defaultValue: true,
            hasEssential: true,
            returnDependencies: () => ({
                symbolicAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "symbolic",
                    variableNames: ["value"],
                },
                functionChild: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: ["symbolic"],
                },
                numericalfShadow: {
                    dependencyType: "stateVariable",
                    variableName: "numericalfShadow",
                },
                symbolicfShadow: {
                    dependencyType: "stateVariable",
                    variableName: "symbolicfShadow",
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
                } else if (dependencyValues.functionChild.length > 0) {
                    return {
                        setValue: {
                            symbolic:
                                dependencyValues.functionChild[0].stateValues
                                    .symbolic,
                        },
                    };
                } else if (dependencyValues.numericalfShadow) {
                    return { setValue: { symbolic: false } };
                } else if (dependencyValues.symbolicfShadow) {
                    return { setValue: { symbolic: true } };
                } else {
                    return { useEssentialOrDefaultValue: { symbolic: true } };
                }
            },
        };

        stateVariableDefinitions.variables = {
            description: "The names of the function's input variables.",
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
            returnArrayDependenciesByKey() {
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
                    functionChild: {
                        dependencyType: "child",
                        childGroups: ["functions"],
                        variableNames: ["variables"],
                    },
                };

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
                } else if (globalDependencyValues.functionChild.length > 0) {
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

        stateVariableDefinitions.variable = {
            isAlias: true,
            targetVariableName: "variable1",
            description: "The function's first input variable name.",
        };

        stateVariableDefinitions.mathChildName = {
            returnDependencies() {
                return {
                    mathChild: {
                        dependencyType: "child",
                        childGroups: ["maths"],
                    },
                };
            },
            definition({ dependencyValues }) {
                if (dependencyValues.mathChild.length > 0) {
                    return {
                        setValue: {
                            mathChildName:
                                dependencyValues.mathChild[0].componentIdx,
                        },
                    };
                } else {
                    return { setValue: { mathChildName: null } };
                }
            },
        };

        stateVariableDefinitions.mathChildCreatedBySugar = {
            stateVariablesDeterminingDependencies: ["mathChildName"],
            returnDependencies({ stateValues }) {
                if (stateValues.mathChildName) {
                    return {
                        mathChildCreatedBySugar: {
                            dependencyType: "doenetAttribute",
                            componentIdx: stateValues.mathChildName,
                            attributeName: "createdFromSugar",
                        },
                    };
                } else {
                    return {};
                }
            },
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        mathChildCreatedBySugar: Boolean(
                            dependencyValues.mathChildCreatedBySugar,
                        ),
                    },
                };
            },
        };

        stateVariableDefinitions.haveNaNChildToReevaluate = {
            stateVariablesDeterminingDependencies: [
                "mathChildName",
                "mathChildCreatedBySugar",
            ],
            returnDependencies({ stateValues }) {
                let dependencies = {};
                if (!stateValues.isInterpolatedFunction) {
                    dependencies.variables = {
                        dependencyType: "stateVariable",
                        variableName: "variables",
                    };
                    if (stateValues.mathChildName) {
                        if (stateValues.mathChildCreatedBySugar) {
                            dependencies.mathChildExpressionWithCodes = {
                                dependencyType: "stateVariable",
                                componentIdx: stateValues.mathChildName,
                                variableName: "expressionWithCodes",
                            };
                            dependencies.mathChildMathChildren = {
                                dependencyType: "child",
                                parentIdx: stateValues.mathChildName,
                                childGroups: ["maths"],
                                variableNames: [
                                    "value",
                                    "fReevaluate",
                                    "inputMaths",
                                ],
                                variablesOptional: true,
                            };
                            dependencies.mathChildCodePre = {
                                dependencyType: "stateVariable",
                                componentIdx: stateValues.mathChildName,
                                variableName: "codePre",
                            };
                        } else {
                            dependencies.mathChild = {
                                dependencyType: "child",
                                childGroups: ["maths"],
                                variableNames: [
                                    "value",
                                    "fReevaluate",
                                    "inputMaths",
                                ],
                                variablesOptional: true,
                            };
                        }
                    }
                }
                return dependencies;
            },
            definition({ dependencyValues }) {
                let containsNaN = (ast) => {
                    if (typeof ast === "number") {
                        return Number.isNaN(ast);
                    }
                    if (!Array.isArray(ast)) {
                        return false;
                    }
                    return ast.slice(1).some((v) => containsNaN(v));
                };

                // Have mathChildMathChildren only if the math child was created by sugar.
                // In this case, the children of the math child were specified as direct
                // children of the function.
                // If any of those children is an <evaluate> (i.e., have fReevaluate state variable)
                // and has a variable in its input that is a function variable,
                // then when evaluating the function, we would reevaluate the <evaluate>
                // using the values of the variables passed to the function
                // In this case, if the value is NaN, set haveNaNChildToReevaluate = true.
                if (dependencyValues.mathChildMathChildren?.length > 0) {
                    let variables = dependencyValues.variables.map(
                        (x) => x.subscripts_to_strings().tree,
                    );

                    // Formula is based on a math child that has math children.
                    // Check to see if any of those children are evaluates whose inputs contain a variable
                    for (let mathGrandChild of dependencyValues.mathChildMathChildren) {
                        if (mathGrandChild.stateValues.fReevaluate) {
                            let inputVariables =
                                mathGrandChild.stateValues.inputMaths.reduce(
                                    (a, c) => [
                                        ...a,
                                        ...c
                                            .subscripts_to_strings()
                                            .variables(),
                                    ],
                                    [],
                                );

                            if (
                                inputVariables.some((invar) =>
                                    variables.includes(invar),
                                )
                            ) {
                                // The inputMaths to the <evaluate> contain a function variable.
                                // In this case, we would need to reevaluate this math.
                                // Check to see if its value has a NaN.

                                if (
                                    containsNaN(
                                        mathGrandChild.stateValues.value.tree,
                                    )
                                ) {
                                    return {
                                        setValue: {
                                            haveNaNChildToReevaluate: true,
                                        },
                                    };
                                }
                            }
                        }
                    }
                } else if (
                    dependencyValues.mathChild?.[0].stateValues.fReevaluate
                ) {
                    // We have a single mathChild that is an <evaluate>
                    // that was not added via sugar,
                    // i.e., it was a direct child of the <function>.

                    let variables = dependencyValues.variables.map(
                        (x) => x.subscripts_to_strings().tree,
                    );

                    let mathChild = dependencyValues.mathChild[0];
                    let inputVariables =
                        mathChild.stateValues.inputMaths.reduce(
                            (a, c) => [
                                ...a,
                                ...c.subscripts_to_strings().variables(),
                            ],
                            [],
                        );

                    if (
                        inputVariables.some((invar) =>
                            variables.includes(invar),
                        )
                    ) {
                        // The inputMaths to the <evaluate> contain a function variable.
                        // This sole <evaluate> is the only component to the function's formula,
                        // so we need to reevaluate the <evaluate> based on the inputs of the function

                        if (containsNaN(mathChild.stateValues.value.tree)) {
                            return {
                                setValue: { haveNaNChildToReevaluate: true },
                            };
                        }
                    }
                }
                return { setValue: { haveNaNChildToReevaluate: false } };
            },
        };

        stateVariableDefinitions.formula = {
            description: "The symbolic formula of the function.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            defaultValue: me.fromAst(0),
            hasEssential: true,
            // a save holds a math-expression as its tree, so a restored value
            // must be made a math-expression again
            set: convertValueToMathExpression,
            returnDependencies: () => ({
                mathChild: {
                    dependencyType: "child",
                    childGroups: ["maths"],
                    variableNames: ["value", "formula"],
                    variablesOptional: true,
                },
                functionChild: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: ["formula"],
                },
                isInterpolatedFunction: {
                    dependencyType: "stateVariable",
                    variableName: "isInterpolatedFunction",
                },
                haveNaNChildToReevaluate: {
                    dependencyType: "stateVariable",
                    variableName: "haveNaNChildToReevaluate",
                },
            }),
            definition: function ({ dependencyValues, usedDefault }) {
                if (dependencyValues.isInterpolatedFunction) {
                    return { setValue: { formula: me.fromAst("\uff3f") } };
                } else if (dependencyValues.mathChild.length > 0) {
                    if (dependencyValues.haveNaNChildToReevaluate) {
                        return { setValue: { formula: me.fromAst("\uff3f") } };
                    } else {
                        return {
                            setValue: {
                                formula:
                                    dependencyValues.mathChild[0].stateValues
                                        .value,
                            },
                        };
                    }
                } else if (
                    dependencyValues.functionChild.length > 0 &&
                    !usedDefault.functionChild[0].formula
                ) {
                    return {
                        setValue: {
                            formula:
                                dependencyValues.functionChild[0].stateValues
                                    .formula,
                        },
                    };
                } else {
                    return {
                        useEssentialOrDefaultValue: { formula: true },
                    };
                }
            },
        };

        // variables for interpolated function

        stateVariableDefinitions.numPrescribedPoints = {
            returnDependencies: () => ({
                through: {
                    dependencyType: "attributeComponent",
                    attributeName: "through",
                    variableNames: ["numPoints"],
                },
            }),
            definition({ dependencyValues }) {
                let numPrescribedPoints = 0;
                if (dependencyValues.through !== null) {
                    numPrescribedPoints =
                        dependencyValues.through.stateValues.numPoints;
                }
                return {
                    setValue: { numPrescribedPoints },
                };
            },
        };

        stateVariableDefinitions.prescribedPoints = {
            isArray: true,
            entryPrefixes: ["prescribedPoint"],
            returnArraySizeDependencies: () => ({
                numPrescribedPoints: {
                    dependencyType: "stateVariable",
                    variableName: "numPrescribedPoints",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numPrescribedPoints];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    let pointNum = Number(arrayKey) + 1;
                    dependenciesByKey[arrayKey] = {
                        through: {
                            dependencyType: "attributeComponent",
                            attributeName: "through",
                            variableNames: ["point" + pointNum],
                        },
                        throughSlopes: {
                            dependencyType: "attributeComponent",
                            attributeName: "throughSlopes",
                            variableNames: ["math" + pointNum],
                        },
                    };
                }

                return { dependenciesByKey };
            },
            arrayDefinitionByKey({ dependencyValuesByKey, arrayKeys }) {
                // console.log("array definition of prescribed points");
                // console.log(dependencyValuesByKey);
                // console.log(arrayKeys);

                let prescribedPoints = {};

                for (let arrayKey of arrayKeys) {
                    let through = dependencyValuesByKey[arrayKey].through;
                    if (through !== null) {
                        let pointNum = Number(arrayKey) + 1;
                        let point = through.stateValues["point" + pointNum];
                        let slope = null;

                        let throughSlopes =
                            dependencyValuesByKey[arrayKey].throughSlopes;
                        if (throughSlopes !== null) {
                            slope =
                                throughSlopes.stateValues["math" + pointNum];
                            if (slope === undefined) {
                                slope = null;
                            }
                        }

                        prescribedPoints[arrayKey] = {
                            x: point[0] || me.fromAst("\uff3f"),
                            y: point[1] || me.fromAst("\uff3f"),
                            slope,
                        };
                    }
                }
                return { setValue: { prescribedPoints } };
            },
        };

        stateVariableDefinitions.prescribedMinima = {
            returnDependencies: () => ({
                minima: {
                    dependencyType: "attributeComponent",
                    attributeName: "minima",
                    variableNames: ["extrema"],
                },
            }),
            definition({ dependencyValues }) {
                let prescribedMinima = [];
                if (dependencyValues.minima !== null) {
                    prescribedMinima =
                        dependencyValues.minima.stateValues.extrema.map(
                            (v) => ({
                                x: v[0],
                                y: v[1],
                            }),
                        );
                }
                return {
                    setValue: { prescribedMinima },
                };
            },
        };

        stateVariableDefinitions.prescribedMaxima = {
            returnDependencies: () => ({
                maxima: {
                    dependencyType: "attributeComponent",
                    attributeName: "maxima",
                    variableNames: ["extrema"],
                },
            }),
            definition({ dependencyValues }) {
                let prescribedMaxima = [];
                if (dependencyValues.maxima !== null) {
                    prescribedMaxima =
                        dependencyValues.maxima.stateValues.extrema.map(
                            (v) => ({
                                x: v[0],
                                y: v[1],
                            }),
                        );
                }
                return {
                    setValue: { prescribedMaxima },
                };
            },
        };

        stateVariableDefinitions.prescribedExtrema = {
            returnDependencies: () => ({
                extrema: {
                    dependencyType: "attributeComponent",
                    attributeName: "extrema",
                    variableNames: ["extrema"],
                },
            }),
            definition({ dependencyValues }) {
                let prescribedExtrema = [];
                if (dependencyValues.extrema !== null) {
                    prescribedExtrema =
                        dependencyValues.extrema.stateValues.extrema.map(
                            (v) => ({
                                x: v[0],
                                y: v[1],
                            }),
                        );
                }
                return {
                    setValue: { prescribedExtrema },
                };
            },
        };

        stateVariableDefinitions.interpolationPoints = {
            returnDependencies: () => ({
                xScale: {
                    dependencyType: "stateVariable",
                    variableName: "xScale",
                },
                yScale: {
                    dependencyType: "stateVariable",
                    variableName: "yScale",
                },
                prescribedPoints: {
                    dependencyType: "stateVariable",
                    variableName: "prescribedPoints",
                },
                prescribedMinima: {
                    dependencyType: "stateVariable",
                    variableName: "prescribedMinima",
                },
                prescribedMaxima: {
                    dependencyType: "stateVariable",
                    variableName: "prescribedMaxima",
                },
                prescribedExtrema: {
                    dependencyType: "stateVariable",
                    variableName: "prescribedExtrema",
                },
                // whether the points are written in the DoenetML, so a point
                // that is not numerical, or two at the same x, is a warning,
                // or come from values that can change, so it is an info
                // (DIAGNOSTICS-2.2)
                pointsDecidedByDoenetML: {
                    dependencyType: "decidedByDoenetML",
                    attributeNames: [
                        "through",
                        "throughSlopes",
                        "minima",
                        "maxima",
                        "extrema",
                    ],
                },
            }),
            definition({ dependencyValues }) {
                const { setValue, diagnostics } = calculateInterpolationPoints({
                    dependencyValues,
                    numerics,
                });
                // a point missing both coordinates is as written (w0041);
                // the others are reported while their condition holds (B33)
                const conditionCodes = ["doenet-w0040", "doenet-w0042"];
                return {
                    setValue,
                    sendDiagnostics: diagnostics.filter(
                        (d) => !conditionCodes.includes(d.code),
                    ),
                    conditionDiagnostics: withLevelsFromSource(
                        diagnostics.filter((d) =>
                            conditionCodes.includes(d.code),
                        ),
                        {
                            "doenet-w0040":
                                dependencyValues.pointsDecidedByDoenetML,
                            "doenet-w0042":
                                dependencyValues.pointsDecidedByDoenetML,
                        },
                    ),
                };
            },
        };

        stateVariableDefinitions.xs = {
            additionalStateVariablesDefined: ["coeffs"],
            returnDependencies: () => ({
                interpolationPoints: {
                    dependencyType: "stateVariable",
                    variableName: "interpolationPoints",
                },
            }),
            definition: computeSplineParamCoeffs,
        };

        stateVariableDefinitions.symbolicfs = {
            isArray: true,
            entryPrefixes: ["symbolicf"],
            stateVariablesDeterminingDependencies: [
                "isInterpolatedFunction",
                "mathChildName",
                "mathChildCreatedBySugar",
            ],
            returnArraySizeDependencies: () => ({
                numOutputs: {
                    dependencyType: "stateVariable",
                    variableName: "numOutputs",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numOutputs];
            },
            returnArrayDependenciesByKey({ stateValues }) {
                if (stateValues.isInterpolatedFunction) {
                    return {
                        globalDependencies: {
                            xs: {
                                dependencyType: "stateVariable",
                                variableName: "xs",
                            },
                            coeffs: {
                                dependencyType: "stateVariable",
                                variableName: "coeffs",
                            },
                            interpolationPoints: {
                                dependencyType: "stateVariable",
                                variableName: "interpolationPoints",
                            },
                            isInterpolatedFunction: {
                                dependencyType: "stateVariable",
                                variableName: "isInterpolatedFunction",
                            },
                            domain: {
                                dependencyType: "stateVariable",
                                variableName: "domain",
                            },
                        },
                    };
                } else {
                    let globalDependencies = {
                        formula: {
                            dependencyType: "stateVariable",
                            variableName: "formula",
                        },
                        variables: {
                            dependencyType: "stateVariable",
                            variableName: "variables",
                        },
                        numInputs: {
                            dependencyType: "stateVariable",
                            variableName: "numInputs",
                        },
                        numOutputs: {
                            dependencyType: "stateVariable",
                            variableName: "numOutputs",
                        },
                        numOutputsAttr: {
                            dependencyType: "attributeComponent",
                            attributeName: "numOutputs",
                        },
                        functionChild: {
                            dependencyType: "child",
                            childGroups: ["functions"],
                            variableNames: ["symbolicfs"],
                        },
                        simplify: {
                            dependencyType: "stateVariable",
                            variableName: "simplify",
                        },
                        expand: {
                            dependencyType: "stateVariable",
                            variableName: "expand",
                        },
                        isInterpolatedFunction: {
                            dependencyType: "stateVariable",
                            variableName: "isInterpolatedFunction",
                        },
                        symbolicfShadow: {
                            dependencyType: "stateVariable",
                            variableName: "symbolicfShadow",
                        },
                        numericalfShadow: {
                            dependencyType: "stateVariable",
                            variableName: "numericalfShadow",
                        },
                        domain: {
                            dependencyType: "stateVariable",
                            variableName: "domain",
                        },
                    };

                    if (stateValues.mathChildName) {
                        if (stateValues.mathChildCreatedBySugar) {
                            globalDependencies.mathChildExpressionWithCodes = {
                                dependencyType: "stateVariable",
                                componentIdx: stateValues.mathChildName,
                                variableName: "expressionWithCodes",
                            };
                            globalDependencies.mathChildMathChildren = {
                                dependencyType: "child",
                                parentIdx: stateValues.mathChildName,
                                childGroups: ["maths"],
                                variableNames: [
                                    "value",
                                    "fReevaluate",
                                    "inputMaths",
                                ],
                                variablesOptional: true,
                            };
                            globalDependencies.mathChildCodePre = {
                                dependencyType: "stateVariable",
                                componentIdx: stateValues.mathChildName,
                                variableName: "codePre",
                            };
                        } else {
                            globalDependencies.mathChild = {
                                dependencyType: "child",
                                childGroups: ["maths"],
                                variableNames: [
                                    "value",
                                    "fReevaluate",
                                    "inputMaths",
                                ],
                                variablesOptional: true,
                            };
                        }
                    }

                    return { globalDependencies };
                }
            },
            arrayDefinitionByKey: function ({
                globalDependencyValues,
                usedDefault,
                arrayKeys,
            }) {
                if (globalDependencyValues.isInterpolatedFunction) {
                    let symbolicfs = {};
                    for (let arrayKey of arrayKeys) {
                        if (arrayKey === "0") {
                            let numericalf = returnInterpolatedFunction({
                                xs: globalDependencyValues.xs,
                                coeffs: globalDependencyValues.coeffs,
                                interpolationPoints:
                                    globalDependencyValues.interpolationPoints,
                                domain: globalDependencyValues.domain,
                            });
                            symbolicfs[arrayKey] = function (x) {
                                let val = x.evaluate_to_constant();
                                // An interpolated function has no symbolic
                                // form, so a symbolic input has no value here.
                                // While `evaluate_to_constant` reported that as
                                // `null`, and `null` is `0` to arithmetic,
                                // `$$f(x)` with `x` unbound came back as *f(0)*
                                // and became a constant in the caller's
                                // formula, taking its extrema with it. The
                                // engine answers `NaN` now; the `typeof` test
                                // still catches the `Complex` arm, which
                                // `numericalf` cannot take.
                                if (typeof val !== "number") {
                                    return me.fromAst(NaN);
                                }
                                return me.fromAst(numericalf(val));
                            };
                            // This "symbolic" function is the numeric one with
                            // an unwrap in front and a rewrap behind — an
                            // interpolated function has no symbolic form to
                            // preserve. Naming the function underneath lets a
                            // caller that only wants a number call it directly
                            // and skip both wrappings; the result is the same
                            // float, not merely an equal one.
                            symbolicfs[arrayKey].numericalCounterpart =
                                numericalf;
                        } else {
                            symbolicfs[arrayKey] = (x) => me.fromAst("\uff3f");
                        }
                    }
                    return {
                        setValue: { symbolicfs },
                    };
                } else if (globalDependencyValues.functionChild.length > 0) {
                    let symbolicfs = {};
                    for (let arrayKey of arrayKeys) {
                        symbolicfs[arrayKey] =
                            globalDependencyValues.functionChild[0].stateValues.symbolicfs[
                                arrayKey
                            ];
                    }
                    return {
                        setValue: { symbolicfs },
                    };
                } else if (!usedDefault.formula) {
                    // Have mathChildMathChildren only if the math child was created by sugar.
                    // In this case, the children of the math child were specified as direct
                    // children of the function.
                    // If any of those children is an <evaluate> (i.e., have fReevaluate state variable)
                    // and has a variable in its input that is a function variable,
                    // then when evaluating the function, we will reevaluate the <evaluate>
                    // using the values of the variables passed to the function
                    if (
                        globalDependencyValues.mathChildMathChildren?.length > 0
                    ) {
                        let variables = globalDependencyValues.variables.map(
                            (x) => x.subscripts_to_strings().tree,
                        );

                        let evaluateChildrenToReevaluate = {};
                        let needToReevaluate = false;

                        let codePre = globalDependencyValues.mathChildCodePre;
                        let subsMapping = {};

                        // Formula is based on a math child that has math children.
                        // Check to see if any of those children are evaluates whose inputs contain a variable
                        for (let [
                            ind,
                            mathGrandChild,
                        ] of globalDependencyValues.mathChildMathChildren.entries()) {
                            if (mathGrandChild.stateValues.fReevaluate) {
                                let inputVariables =
                                    mathGrandChild.stateValues.inputMaths.reduce(
                                        (a, c) => [
                                            ...a,
                                            ...c
                                                .subscripts_to_strings()
                                                .variables(),
                                        ],
                                        [],
                                    );

                                if (
                                    inputVariables.some((invar) =>
                                        variables.includes(invar),
                                    )
                                ) {
                                    // The inputMaths to the <evaluate> contain a function variable.
                                    // In this case, we won't use the value state variable
                                    // but instead will reevaluate.
                                    // Create a data structure with the info we'll need to reevaluate on function evaluation
                                    evaluateChildrenToReevaluate[
                                        codePre + ind
                                    ] = {
                                        fReevaluate:
                                            mathGrandChild.stateValues
                                                .fReevaluate,
                                        inputMathFs:
                                            mathGrandChild.stateValues.inputMaths.map(
                                                (x) => {
                                                    const x_transformed =
                                                        x.subscripts_to_strings();
                                                    return (args) =>
                                                        x_transformed
                                                            .substitute(args)
                                                            .strings_to_subscripts();
                                                },
                                            ),
                                    };
                                    needToReevaluate = true;
                                } else {
                                    // Just use the precomputed value of the <evaluate>
                                    // Add that value to the subsMapping in case we are recreating the formula
                                    // due to a reevaluation for another <evaluate>
                                    subsMapping[codePre + ind] =
                                        mathGrandChild.stateValues.value;
                                }
                            } else {
                                // We have a <math> that isn't an <evaluate>.
                                // Add its value to subsMapping in case we are recreating the fomrulat
                                // due to a reevaluation for an <evaluate>
                                subsMapping[codePre + ind] =
                                    mathGrandChild.stateValues.value;
                            }
                        }

                        if (needToReevaluate) {
                            // We found one <evaluate> that needs to be reevaluated

                            // For all values that don't need to be reevaluated,
                            // substitute them directly into the expressionWithCodes for the formula.

                            let formulaExpressionWithCodes =
                                globalDependencyValues.mathChildExpressionWithCodes;
                            if (Object.keys(subsMapping).length > 0) {
                                formulaExpressionWithCodes =
                                    formulaExpressionWithCodes.substitute(
                                        subsMapping,
                                    );
                            }

                            // Rebuild only if there was actually a nested list
                            // to flatten: `me.fromAst` goes through JSON, which
                            // would turn an exact user-typed decimal into the
                            // nearest f64.
                            formulaExpressionWithCodes = mergeListsIfNeeded(
                                formulaExpressionWithCodes,
                            );

                            // At this point, formulaExpressionWithCodes contains only those codes from
                            // <evaluate>s that need to be reevaluated.
                            // evaluateChildrenToReevaluate contains information for reevaluating those <evaluates>
                            // based on the inputs passed to the function
                            let symbolicfs = {};
                            for (let arrayKey of arrayKeys) {
                                symbolicfs[arrayKey] =
                                    returnSymbolicFunctionFromReevaluatedFormula(
                                        {
                                            formulaExpressionWithCodes,
                                            evaluateChildrenToReevaluate,
                                            simplify:
                                                globalDependencyValues.simplify,
                                            expand: globalDependencyValues.expand,
                                            numInputs:
                                                globalDependencyValues.numInputs,
                                            variables:
                                                globalDependencyValues.variables,
                                            domain: globalDependencyValues.domain,
                                            component: arrayKey,
                                            numOutputs:
                                                globalDependencyValues.numOutputs,
                                            numOutputsWritten:
                                                globalDependencyValues.numOutputsAttr !==
                                                null,
                                        },
                                    );
                            }
                            return {
                                setValue: { symbolicfs },
                            };
                        }
                    } else if (
                        globalDependencyValues.mathChild?.[0].stateValues
                            .fReevaluate
                    ) {
                        // We have a single mathChild that is an <evaluate>
                        // that was not added via sugar,
                        // i.e., it was a direct child of the <function>.

                        let variables = globalDependencyValues.variables.map(
                            (x) => x.subscripts_to_strings().tree,
                        );

                        let mathChild = globalDependencyValues.mathChild[0];
                        let inputVariables =
                            mathChild.stateValues.inputMaths.reduce(
                                (a, c) => [
                                    ...a,
                                    ...c.subscripts_to_strings().variables(),
                                ],
                                [],
                            );

                        if (
                            inputVariables.some((invar) =>
                                variables.includes(invar),
                            )
                        ) {
                            // The inputMaths to the <evaluate> contain a function variable.
                            // This sole <evaluate> is the only component to the function's formula,
                            // so we need to reevaluate the <evaluate> based on the inputs of the function

                            // So that we can reuse returnNumericalFunctionFromReevaluatedFormula,
                            // we create a fake formulaExpressionWithCodes just containing a code for the evaluate
                            let formulaExpressionWithCodes = me.fromAst("code");

                            // We create the same data structure for the reevaluation, as above

                            let evaluateChildrenToReevaluate = {
                                code: {
                                    fReevaluate:
                                        mathChild.stateValues.fReevaluate,
                                    inputMathFs:
                                        mathChild.stateValues.inputMaths.map(
                                            (x) => {
                                                const x_transformed =
                                                    x.subscripts_to_strings();
                                                return (args) =>
                                                    x_transformed
                                                        .substitute(args)
                                                        .strings_to_subscripts();
                                            },
                                        ),
                                },
                            };

                            let symbolicfs = {};
                            for (let arrayKey of arrayKeys) {
                                symbolicfs[arrayKey] =
                                    returnSymbolicFunctionFromReevaluatedFormula(
                                        {
                                            formulaExpressionWithCodes,
                                            evaluateChildrenToReevaluate,
                                            simplify:
                                                globalDependencyValues.simplify,
                                            expand: globalDependencyValues.expand,
                                            numInputs:
                                                globalDependencyValues.numInputs,
                                            variables:
                                                globalDependencyValues.variables,
                                            domain: globalDependencyValues.domain,
                                            component: arrayKey,
                                            numOutputs:
                                                globalDependencyValues.numOutputs,
                                            numOutputsWritten:
                                                globalDependencyValues.numOutputsAttr !==
                                                null,
                                        },
                                    );
                            }
                            return {
                                setValue: { symbolicfs },
                            };
                        }
                    }

                    let symbolicfs = {};
                    for (let arrayKey of arrayKeys) {
                        symbolicfs[arrayKey] =
                            returnSymbolicFunctionFromFormula({
                                formula: globalDependencyValues.formula,
                                simplify: globalDependencyValues.simplify,
                                expand: globalDependencyValues.expand,
                                numInputs: globalDependencyValues.numInputs,
                                variables: globalDependencyValues.variables,
                                domain: globalDependencyValues.domain,
                                component: arrayKey,
                            });
                    }
                    return {
                        setValue: { symbolicfs },
                    };
                } else if (globalDependencyValues.symbolicfShadow) {
                    let symbolicfs = {};
                    for (let arrayKey of arrayKeys) {
                        if (arrayKey === "0") {
                            symbolicfs[arrayKey] =
                                globalDependencyValues.symbolicfShadow;
                        } else {
                            symbolicfs[arrayKey] = (x) => me.fromAst("\uff3f");
                        }
                    }
                    return {
                        setValue: { symbolicfs },
                    };
                } else if (globalDependencyValues.numericalfShadow) {
                    let symbolicfs = {};
                    for (let arrayKey of arrayKeys) {
                        if (arrayKey === "0") {
                            symbolicfs[arrayKey] = function (x) {
                                // Same guard, and for the same reason, as the
                                // interpolated branch above: a shadowed
                                // *numerical* function has no symbolic form, so
                                // a symbolic input has no value here. While
                                // `evaluate_to_constant` reported that as
                                // `null`, which is `0` to arithmetic,
                                // `$$f(x)` with `x` unbound answered `f(0)` —
                                // a plausible constant rather than a blank.
                                let input = x.evaluate_to_constant();
                                if (typeof input !== "number") {
                                    return me.fromAst(NaN);
                                }
                                return me.fromAst(
                                    globalDependencyValues.numericalfShadow(
                                        input,
                                    ),
                                );
                            };
                        } else {
                            symbolicfs[arrayKey] = (x) => me.fromAst("\uff3f");
                        }
                    }
                    return {
                        setValue: { symbolicfs },
                    };
                } else {
                    let symbolicfs = {};
                    for (let arrayKey of arrayKeys) {
                        symbolicfs[arrayKey] =
                            returnSymbolicFunctionFromFormula({
                                formula: globalDependencyValues.formula,
                                simplify: globalDependencyValues.simplify,
                                expand: globalDependencyValues.expand,
                                numInputs: globalDependencyValues.numInputs,
                                variables: globalDependencyValues.variables,
                                domain: globalDependencyValues.domain,
                                component: arrayKey,
                            });
                    }
                    return {
                        setValue: { symbolicfs },
                    };
                }
            },
        };

        stateVariableDefinitions.symbolicf = {
            isAlias: true,
            targetVariableName: "symbolicf1",
            description: "The function's first symbolic output function.",
        };

        stateVariableDefinitions.numericalfs = {
            isArray: true,
            entryPrefixes: ["numericalf"],
            stateVariablesDeterminingDependencies: [
                "isInterpolatedFunction",
                "mathChildName",
                "mathChildCreatedBySugar",
            ],
            returnArraySizeDependencies: () => ({
                numOutputs: {
                    dependencyType: "stateVariable",
                    variableName: "numOutputs",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numOutputs];
            },
            returnArrayDependenciesByKey({ stateValues }) {
                if (stateValues.isInterpolatedFunction) {
                    return {
                        globalDependencies: {
                            xs: {
                                dependencyType: "stateVariable",
                                variableName: "xs",
                            },
                            coeffs: {
                                dependencyType: "stateVariable",
                                variableName: "coeffs",
                            },
                            interpolationPoints: {
                                dependencyType: "stateVariable",
                                variableName: "interpolationPoints",
                            },
                            isInterpolatedFunction: {
                                dependencyType: "stateVariable",
                                variableName: "isInterpolatedFunction",
                            },
                            domain: {
                                dependencyType: "stateVariable",
                                variableName: "domain",
                            },
                        },
                    };
                } else {
                    let globalDependencies = {
                        formula: {
                            dependencyType: "stateVariable",
                            variableName: "formula",
                        },
                        variables: {
                            dependencyType: "stateVariable",
                            variableName: "variables",
                        },
                        // the entries of a tuple an `<evaluate>` in the
                        // formula gives (`returnNumericalFunctionFromReevaluatedFormula`)
                        numOutputs: {
                            dependencyType: "stateVariable",
                            variableName: "numOutputs",
                        },
                        numInputs: {
                            dependencyType: "stateVariable",
                            variableName: "numInputs",
                        },
                        functionChild: {
                            dependencyType: "child",
                            childGroups: ["functions"],
                            variableNames: ["numericalfs"],
                        },
                        isInterpolatedFunction: {
                            dependencyType: "stateVariable",
                            variableName: "isInterpolatedFunction",
                        },
                        symbolicfShadow: {
                            dependencyType: "stateVariable",
                            variableName: "symbolicfShadow",
                        },
                        numericalfShadow: {
                            dependencyType: "stateVariable",
                            variableName: "numericalfShadow",
                        },
                        domain: {
                            dependencyType: "stateVariable",
                            variableName: "domain",
                        },
                    };

                    if (stateValues.mathChildName) {
                        if (stateValues.mathChildCreatedBySugar) {
                            globalDependencies.mathChildExpressionWithCodes = {
                                dependencyType: "stateVariable",
                                componentIdx: stateValues.mathChildName,
                                variableName: "expressionWithCodes",
                            };
                            globalDependencies.mathChildMathChildren = {
                                dependencyType: "child",
                                parentIdx: stateValues.mathChildName,
                                childGroups: ["maths"],
                                variableNames: [
                                    "value",
                                    "fReevaluate",
                                    "inputMaths",
                                    "substitutedFormula",
                                ],
                                variablesOptional: true,
                            };
                            globalDependencies.mathChildCodePre = {
                                dependencyType: "stateVariable",
                                componentIdx: stateValues.mathChildName,
                                variableName: "codePre",
                            };
                        } else {
                            globalDependencies.mathChild = {
                                dependencyType: "child",
                                childGroups: ["maths"],
                                variableNames: [
                                    "value",
                                    "fReevaluate",
                                    "inputMaths",
                                    "substitutedFormula",
                                ],
                                variablesOptional: true,
                            };
                        }
                    }

                    return { globalDependencies };
                }
            },
            arrayDefinitionByKey: function ({
                globalDependencyValues,
                usedDefault,
                arrayKeys,
            }) {
                if (globalDependencyValues.isInterpolatedFunction) {
                    let numericalfs = {};
                    for (let arrayKey of arrayKeys) {
                        if (arrayKey === "0") {
                            numericalfs[arrayKey] = returnInterpolatedFunction({
                                xs: globalDependencyValues.xs,
                                coeffs: globalDependencyValues.coeffs,
                                interpolationPoints:
                                    globalDependencyValues.interpolationPoints,
                                domain: globalDependencyValues.domain,
                            });
                        } else {
                            numericalfs[arrayKey] = (x) => me.fromAst("\uff3f");
                        }
                    }
                    return {
                        setValue: { numericalfs },
                    };
                } else if (globalDependencyValues.functionChild.length > 0) {
                    let numericalfs = {};
                    for (let arrayKey of arrayKeys) {
                        numericalfs[arrayKey] =
                            globalDependencyValues.functionChild[0].stateValues.numericalfs[
                                arrayKey
                            ];
                    }
                    return {
                        setValue: { numericalfs },
                    };
                } else if (!usedDefault.formula) {
                    // Have mathChildMathChildren only if the math child was created by sugar.
                    // In this case, the children of the math child were specified as direct
                    // children of the function.
                    // If any of those children is an <evaluate> (i.e., have fReevaluate state variable)
                    // and has a variable in its input that is a function variable,
                    // then when evaluating the function, we will reevaluate the <evaluate>
                    // using the values of the variables passed to the function
                    if (
                        globalDependencyValues.mathChildMathChildren?.length > 0
                    ) {
                        let variables = globalDependencyValues.variables.map(
                            (x) => x.subscripts_to_strings().tree,
                        );

                        let evaluateChildrenToReevaluate = {};
                        let needToReevaluate = false;
                        let substitutedAny = false;

                        let codePre = globalDependencyValues.mathChildCodePre;
                        let subsMapping = {};

                        // Formula is based on a math child that has math children.
                        // Check to see if any of those children are evaluates whose inputs contain a variable
                        for (let [
                            ind,
                            mathGrandChild,
                        ] of globalDependencyValues.mathChildMathChildren.entries()) {
                            if (mathGrandChild.stateValues.fReevaluate) {
                                let inputVariables =
                                    mathGrandChild.stateValues.inputMaths.reduce(
                                        (a, c) => [
                                            ...a,
                                            ...c
                                                .subscripts_to_strings()
                                                .variables(),
                                        ],
                                        [],
                                    );

                                if (
                                    inputVariables.some((invar) =>
                                        variables.includes(invar),
                                    ) &&
                                    mathGrandChild.stateValues
                                        .substitutedFormula
                                ) {
                                    // The inputMaths to the <evaluate> contain a function variable,
                                    // and evaluating its function is evaluating a formula.
                                    // Substitute that formula, with the inputs in place,
                                    // so the whole formula is compiled once.
                                    subsMapping[codePre + ind] =
                                        mathGrandChild.stateValues.substitutedFormula;
                                    substitutedAny = true;
                                } else if (
                                    inputVariables.some((invar) =>
                                        variables.includes(invar),
                                    )
                                ) {
                                    // The inputMaths to the <evaluate> contain a function variable.
                                    // In this case, we won't use the value state variable
                                    // but instead will reevaluate.
                                    // Create a data structure with the info we'll need to reevaluate on function evaluation
                                    // Compiled numeric evaluators: numbers in,
                                    // number out. They serve as both routes,
                                    // and taking the numeric one keeps the
                                    // whole sample out of the engine.
                                    const inputFs =
                                        mathGrandChild.stateValues.inputMaths.map(
                                            numericInputFunction,
                                        );
                                    evaluateChildrenToReevaluate[
                                        codePre + ind
                                    ] = {
                                        fReevaluate:
                                            mathGrandChild.stateValues
                                                .fReevaluate,
                                        inputMathFs: inputFs,
                                        inputNumericFs: inputFs,
                                    };
                                    needToReevaluate = true;
                                } else {
                                    // Just use the precomputed value of the <evaluate>
                                    // Add that value to the subsMapping in case we are recreating the formula
                                    // due to a reevaluation for another <evaluate>
                                    subsMapping[codePre + ind] =
                                        mathGrandChild.stateValues.value;
                                }
                            } else {
                                // We have a <math> that isn't an <evaluate>.
                                // Add its value to subsMapping in case we are recreating the fomrulat
                                // due to a reevaluation for an <evaluate>
                                subsMapping[codePre + ind] =
                                    mathGrandChild.stateValues.value;
                            }
                        }

                        if (needToReevaluate || substitutedAny) {
                            // We found one <evaluate> that needs to be reevaluated
                            // or whose formula has been substituted

                            // For all values that don't need to be reevaluated,
                            // substitute them directly into the expressionWithCodes for the formula.

                            let formulaExpressionWithCodes =
                                globalDependencyValues.mathChildExpressionWithCodes;
                            if (Object.keys(subsMapping).length > 0) {
                                formulaExpressionWithCodes =
                                    formulaExpressionWithCodes.substitute(
                                        subsMapping,
                                    );
                            }

                            // Rebuild only if there was actually a nested list
                            // to flatten: `me.fromAst` goes through JSON, which
                            // would turn an exact user-typed decimal into the
                            // nearest f64.
                            formulaExpressionWithCodes = mergeListsIfNeeded(
                                formulaExpressionWithCodes,
                            );

                            if (!needToReevaluate) {
                                // Every <evaluate> was substituted, so this is a formula
                                let numericalfs = {};
                                for (let arrayKey of arrayKeys) {
                                    numericalfs[arrayKey] =
                                        returnNumericalFunctionFromFormula({
                                            formula: formulaExpressionWithCodes,
                                            numInputs:
                                                globalDependencyValues.numInputs,
                                            variables:
                                                globalDependencyValues.variables,
                                            domain: globalDependencyValues.domain,
                                            component: arrayKey,
                                        });
                                }
                                return {
                                    setValue: { numericalfs },
                                };
                            }

                            // At this point, formulaExpressionWithCodes contains only those codes from
                            // <evaluate>s that need to be reevaluated.
                            // evaluateChildrenToReevaluate contains information for reevaluating those <evaluates>
                            // based on the inputs passed to the function
                            let numericalfs = {};
                            for (let arrayKey of arrayKeys) {
                                numericalfs[arrayKey] =
                                    returnNumericalFunctionFromReevaluatedFormula(
                                        {
                                            formulaExpressionWithCodes,
                                            evaluateChildrenToReevaluate,
                                            numInputs:
                                                globalDependencyValues.numInputs,
                                            variables:
                                                globalDependencyValues.variables,
                                            domain: globalDependencyValues.domain,
                                            component: arrayKey,
                                            numOutputs:
                                                globalDependencyValues.numOutputs,
                                        },
                                    );
                            }
                            return {
                                setValue: { numericalfs },
                            };
                        }
                    } else if (
                        globalDependencyValues.mathChild?.[0].stateValues
                            .fReevaluate
                    ) {
                        // We have a single mathChild that is an <evaluate>
                        // that was not added via sugar,
                        // i.e., it was a direct child of the <function>.

                        let variables = globalDependencyValues.variables.map(
                            (x) => x.subscripts_to_strings().tree,
                        );

                        let mathChild = globalDependencyValues.mathChild[0];
                        let inputVariables =
                            mathChild.stateValues.inputMaths.reduce(
                                (a, c) => [
                                    ...a,
                                    ...c.subscripts_to_strings().variables(),
                                ],
                                [],
                            );

                        if (
                            inputVariables.some((invar) =>
                                variables.includes(invar),
                            ) &&
                            mathChild.stateValues.substitutedFormula
                        ) {
                            // As above: evaluating the <evaluate>'s function is evaluating a formula,
                            // so compile that formula, with the inputs in place, once.
                            let numericalfs = {};
                            for (let arrayKey of arrayKeys) {
                                numericalfs[arrayKey] =
                                    returnNumericalFunctionFromFormula({
                                        formula:
                                            mathChild.stateValues
                                                .substitutedFormula,
                                        numInputs:
                                            globalDependencyValues.numInputs,
                                        variables:
                                            globalDependencyValues.variables,
                                        domain: globalDependencyValues.domain,
                                        component: arrayKey,
                                    });
                            }
                            return {
                                setValue: { numericalfs },
                            };
                        } else if (
                            inputVariables.some((invar) =>
                                variables.includes(invar),
                            )
                        ) {
                            // The inputMaths to the <evaluate> contain a function variable.
                            // This sole <evaluate> is the only component to the function's formula,
                            // so we need to reevaluate the <evaluate> based on the inputs of the function

                            // So that we can reuse returnNumericalFunctionFromReevaluatedFormula,
                            // we create a fake formulaExpressionWithCodes just containing a code for the evaluate
                            let formulaExpressionWithCodes = me.fromAst("code");

                            // We create the same data structure for the reevaluation, as above

                            // As above: these are numeric evaluators, so the
                            // numeric route applies.
                            const inputFs =
                                mathChild.stateValues.inputMaths.map(
                                    numericInputFunction,
                                );
                            let evaluateChildrenToReevaluate = {
                                code: {
                                    fReevaluate:
                                        mathChild.stateValues.fReevaluate,
                                    inputMathFs: inputFs,
                                    inputNumericFs: inputFs,
                                },
                            };

                            let numericalfs = {};
                            for (let arrayKey of arrayKeys) {
                                numericalfs[arrayKey] =
                                    returnNumericalFunctionFromReevaluatedFormula(
                                        {
                                            formulaExpressionWithCodes,
                                            evaluateChildrenToReevaluate,
                                            numInputs:
                                                globalDependencyValues.numInputs,
                                            variables:
                                                globalDependencyValues.variables,
                                            domain: globalDependencyValues.domain,
                                            component: arrayKey,
                                            numOutputs:
                                                globalDependencyValues.numOutputs,
                                        },
                                    );
                            }
                            return {
                                setValue: { numericalfs },
                            };
                        }
                    }

                    let numericalfs = {};
                    for (let arrayKey of arrayKeys) {
                        numericalfs[arrayKey] =
                            returnNumericalFunctionFromFormula({
                                formula: globalDependencyValues.formula,
                                numInputs: globalDependencyValues.numInputs,
                                variables: globalDependencyValues.variables,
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
                                // A `numericalf` must answer a number, and
                                // every other branch of this definition answers
                                // `NaN` when it has nothing. The engine used to
                                // report `null` for a shadowed symbolic
                                // function that did not reduce to a constant,
                                // and `null` is `0` to whatever plots or
                                // integrates it; it reports `NaN` now, and the
                                // `Complex` arm still needs folding.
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
                        numericalfs[arrayKey] =
                            returnNumericalFunctionFromFormula({
                                formula: globalDependencyValues.formula,
                                numInputs: globalDependencyValues.numInputs,
                                variables: globalDependencyValues.variables,
                                domain: globalDependencyValues.domain,
                                component: arrayKey,
                            });
                    }
                    return {
                        setValue: { numericalfs },
                    };
                }
            },
        };

        // rather than use alias, create actual numericalf
        // state variable as we use it for an adapter
        stateVariableDefinitions.numericalf = {
            returnDependencies: () => ({
                numericalf1: {
                    dependencyType: "stateVariable",
                    variableName: "numericalf1",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: { numericalf: dependencyValues.numericalf1 },
                };
            },
        };

        stateVariableDefinitions.fDefinitions = {
            isArray: true,
            entryPrefixes: ["fDefinition"],
            stateVariablesDeterminingDependencies: [
                "isInterpolatedFunction",
                "mathChildName",
                "mathChildCreatedBySugar",
            ],
            returnArraySizeDependencies: () => ({
                numOutputs: {
                    dependencyType: "stateVariable",
                    variableName: "numOutputs",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numOutputs];
            },
            returnArrayDependenciesByKey({ stateValues }) {
                if (stateValues.isInterpolatedFunction) {
                    return {
                        globalDependencies: {
                            xs: {
                                dependencyType: "stateVariable",
                                variableName: "xs",
                            },
                            coeffs: {
                                dependencyType: "stateVariable",
                                variableName: "coeffs",
                            },
                            interpolationPoints: {
                                dependencyType: "stateVariable",
                                variableName: "interpolationPoints",
                            },
                            isInterpolatedFunction: {
                                dependencyType: "stateVariable",
                                variableName: "isInterpolatedFunction",
                            },
                            domain: {
                                dependencyType: "stateVariable",
                                variableName: "domain",
                            },
                        },
                    };
                } else {
                    let globalDependencies = {
                        formula: {
                            dependencyType: "stateVariable",
                            variableName: "formula",
                        },
                        variables: {
                            dependencyType: "stateVariable",
                            variableName: "variables",
                        },
                        numInputs: {
                            dependencyType: "stateVariable",
                            variableName: "numInputs",
                        },
                        functionChild: {
                            dependencyType: "child",
                            childGroups: ["functions"],
                            variableNames: ["fDefinitions"],
                        },
                        isInterpolatedFunction: {
                            dependencyType: "stateVariable",
                            variableName: "isInterpolatedFunction",
                        },
                        symbolicfShadow: {
                            dependencyType: "stateVariable",
                            variableName: "symbolicfShadow",
                        },
                        numericalfShadow: {
                            dependencyType: "stateVariable",
                            variableName: "numericalfShadow",
                        },
                        domain: {
                            dependencyType: "stateVariable",
                            variableName: "domain",
                        },
                    };

                    if (stateValues.mathChildName) {
                        if (stateValues.mathChildCreatedBySugar) {
                            globalDependencies.mathChildExpressionWithCodes = {
                                dependencyType: "stateVariable",
                                componentIdx: stateValues.mathChildName,
                                variableName: "expressionWithCodes",
                            };
                            globalDependencies.mathChildMathChildren = {
                                dependencyType: "child",
                                parentIdx: stateValues.mathChildName,
                                childGroups: ["maths"],
                                variableNames: [
                                    "value",
                                    "fReevaluateDefinition",
                                    "inputMaths",
                                    "substitutedFormula",
                                ],
                                variablesOptional: true,
                            };
                            globalDependencies.mathChildCodePre = {
                                dependencyType: "stateVariable",
                                componentIdx: stateValues.mathChildName,
                                variableName: "codePre",
                            };
                        } else {
                            globalDependencies.mathChild = {
                                dependencyType: "child",
                                childGroups: ["maths"],
                                variableNames: [
                                    "value",
                                    "fReevaluateDefinition",
                                    "inputMaths",
                                    "substitutedFormula",
                                ],
                                variablesOptional: true,
                            };
                        }
                    }

                    return { globalDependencies };
                }
            },
            arrayDefinitionByKey: function ({
                globalDependencyValues,
                usedDefault,
                arrayKeys,
            }) {
                if (globalDependencyValues.isInterpolatedFunction) {
                    let fDefinitions = {};
                    for (let arrayKey of arrayKeys) {
                        if (arrayKey === "0") {
                            fDefinitions[arrayKey] = {
                                functionType: "interpolated",
                                xs: globalDependencyValues.xs,
                                coeffs: globalDependencyValues.coeffs,
                                interpolationPoints:
                                    globalDependencyValues.interpolationPoints,
                                domain: globalDependencyValues.domain
                                    ? globalDependencyValues.domain.map(
                                          (x) => x.tree,
                                      )
                                    : null,
                            };
                        } else {
                            fDefinitions[arrayKey] = {};
                        }
                    }
                    return {
                        setValue: { fDefinitions },
                    };
                } else if (globalDependencyValues.functionChild.length > 0) {
                    let fDefinitions = {};
                    for (let arrayKey of arrayKeys) {
                        fDefinitions[arrayKey] =
                            globalDependencyValues.functionChild[0].stateValues.fDefinitions[
                                arrayKey
                            ];
                    }
                    return {
                        setValue: { fDefinitions },
                    };
                } else if (!usedDefault.formula) {
                    // Have mathChildMathChildren only if the math child was created by sugar.
                    // In this case, the children of the math child were specified as direct
                    // children of the function.
                    // If any of those children is an <evaluate> (i.e., have fReevaluate state variable)
                    // and has a variable in its input that is a function variable,
                    // then when evaluating the function, we will reevaluate the <evaluate>
                    // using the values of the variables passed to the function
                    if (
                        globalDependencyValues.mathChildMathChildren?.length > 0
                    ) {
                        let variables = globalDependencyValues.variables.map(
                            (x) => x.subscripts_to_strings().tree,
                        );

                        let evaluateChildrenToReevaluate = {};
                        let needToReevaluate = false;
                        let substitutedAny = false;

                        let codePre = globalDependencyValues.mathChildCodePre;
                        let subsMapping = {};

                        // Formula is based on a math child that has math children.
                        // Check to see if any of those children are evaluates whose inputs are a variable
                        for (let [
                            ind,
                            mathGrandChild,
                        ] of globalDependencyValues.mathChildMathChildren.entries()) {
                            if (
                                mathGrandChild.stateValues.fReevaluateDefinition
                            ) {
                                let inputVariables =
                                    mathGrandChild.stateValues.inputMaths.reduce(
                                        (a, c) => [
                                            ...a,
                                            ...c
                                                .subscripts_to_strings()
                                                .variables(),
                                        ],
                                        [],
                                    );

                                if (
                                    inputVariables.some((invar) =>
                                        variables.includes(invar),
                                    ) &&
                                    mathGrandChild.stateValues
                                        .substitutedFormula
                                ) {
                                    // As in `numericalfs`: substitute the formula of the <evaluate>'s function
                                    subsMapping[codePre + ind] =
                                        mathGrandChild.stateValues.substitutedFormula;
                                    substitutedAny = true;
                                } else if (
                                    inputVariables.some((invar) =>
                                        variables.includes(invar),
                                    )
                                ) {
                                    // The inputMaths to the <evaluate> contain a function variable.
                                    // In this case, we won't use the value state variable
                                    // but instead will reevaluate.
                                    // Create a data structure with the info we'll need to reevaluate on function evaluation
                                    evaluateChildrenToReevaluate[
                                        codePre + ind
                                    ] = {
                                        fReevaluateDefinition:
                                            mathGrandChild.stateValues
                                                .fReevaluateDefinition,
                                        inputMaths:
                                            mathGrandChild.stateValues
                                                .inputMaths,
                                    };
                                    needToReevaluate = true;
                                } else {
                                    // Just use the precomputed value of the <evaluate>
                                    // Add that value to the subsMapping in case we are recreating the formula
                                    // due to a reevaluation for another <evaluate>
                                    subsMapping[codePre + ind] =
                                        mathGrandChild.stateValues.value;
                                }
                            } else {
                                // We have a <math> that isn't an <evaluate>.
                                // Add its value to subsMapping in case we are recreating the fomrulat
                                // due to a reevaluation for an <evaluate>
                                subsMapping[codePre + ind] =
                                    mathGrandChild.stateValues.value;
                            }
                        }

                        if (needToReevaluate || substitutedAny) {
                            // We found one <evaluate> that needs to be reevaluated
                            // or whose formula has been substituted

                            // For all values that don't need to be reevaluated,
                            // substitute them directly into the expressionWithCodes for the formula.

                            let formulaExpressionWithCodes =
                                globalDependencyValues.mathChildExpressionWithCodes;
                            if (Object.keys(subsMapping).length > 0) {
                                formulaExpressionWithCodes =
                                    formulaExpressionWithCodes.substitute(
                                        subsMapping,
                                    );
                            }

                            // Rebuild only if there was actually a nested list
                            // to flatten: `me.fromAst` goes through JSON, which
                            // would turn an exact user-typed decimal into the
                            // nearest f64.
                            formulaExpressionWithCodes = mergeListsIfNeeded(
                                formulaExpressionWithCodes,
                            );

                            if (!needToReevaluate) {
                                // Every <evaluate> was substituted, so this is a formula
                                let fDefinitions = {};
                                for (let arrayKey of arrayKeys) {
                                    fDefinitions[arrayKey] = {
                                        functionType: "formula",
                                        formula:
                                            formulaExpressionWithCodes.tree,
                                        variables:
                                            globalDependencyValues.variables.map(
                                                (x) => x.tree,
                                            ),
                                        numInputs:
                                            globalDependencyValues.numInputs,
                                        numOutputs:
                                            globalDependencyValues.numOutputs,
                                        domain: globalDependencyValues.domain
                                            ? globalDependencyValues.domain.map(
                                                  (x) => x.tree,
                                              )
                                            : null,
                                        component: arrayKey,
                                    };
                                }
                                return {
                                    setValue: { fDefinitions },
                                };
                            }

                            // At this point, formulaExpressionWithCodes contains only those codes from
                            // <evaluate>s that need to be reevaluated.
                            // evaluateChildrenToReevaluate contains information for reevaluating those <evaluates>
                            // based on the inputs passed to the function

                            let fDefinitions = {};

                            for (let arrayKey of arrayKeys) {
                                fDefinitions[arrayKey] = {
                                    functionType: "reevaluatedFormula",
                                    formulaExpressionWithCodes,
                                    evaluateChildrenToReevaluate,
                                    numInputs: globalDependencyValues.numInputs,
                                    variables:
                                        globalDependencyValues.variables.map(
                                            (x) => x.tree,
                                        ),
                                    domain: globalDependencyValues.domain
                                        ? globalDependencyValues.domain.map(
                                              (x) => x.tree,
                                          )
                                        : null,
                                    component: arrayKey,
                                };
                            }
                            return {
                                setValue: { fDefinitions },
                            };
                        }
                    } else if (
                        globalDependencyValues.mathChild?.[0].stateValues
                            .fReevaluateDefinition
                    ) {
                        // We have a single mathChild that is an <evaluate>
                        // that was not added via sugar,
                        // i.e., it was a direct child of the <function>.

                        let variables = globalDependencyValues.variables.map(
                            (x) => x.subscripts_to_strings().tree,
                        );

                        let mathChild = globalDependencyValues.mathChild[0];
                        let inputVariables =
                            mathChild.stateValues.inputMaths.reduce(
                                (a, c) => [
                                    ...a,
                                    ...c.subscripts_to_strings().variables(),
                                ],
                                [],
                            );

                        if (
                            inputVariables.some((invar) =>
                                variables.includes(invar),
                            ) &&
                            mathChild.stateValues.substitutedFormula
                        ) {
                            // As in `numericalfs`: the formula of the <evaluate>'s function, with the inputs in place
                            let fDefinitions = {};
                            for (let arrayKey of arrayKeys) {
                                fDefinitions[arrayKey] = {
                                    functionType: "formula",
                                    formula:
                                        mathChild.stateValues.substitutedFormula
                                            .tree,
                                    variables:
                                        globalDependencyValues.variables.map(
                                            (x) => x.tree,
                                        ),
                                    numInputs: globalDependencyValues.numInputs,
                                    numOutputs:
                                        globalDependencyValues.numOutputs,
                                    domain: globalDependencyValues.domain
                                        ? globalDependencyValues.domain.map(
                                              (x) => x.tree,
                                          )
                                        : null,
                                    component: arrayKey,
                                };
                            }
                            return {
                                setValue: { fDefinitions },
                            };
                        } else if (
                            inputVariables.some((invar) =>
                                variables.includes(invar),
                            )
                        ) {
                            // The inputMaths to the <evaluate> contain a function variable.
                            // This sole <evaluate> is the only component to the function's formula,
                            // so we need to reevaluate the <evaluate> based on the inputs of the function

                            // So that we can reuse returnNumericalFunctionFromReevaluatedFormula,
                            // we create a fake formulaExpressionWithCodes just containing a code for the evaluate
                            let formulaExpressionWithCodes = me.fromAst("code");

                            // We create the same data structure for the reevaluation, as above

                            let evaluateChildrenToReevaluate = {
                                code: {
                                    fReevaluateDefinition:
                                        mathChild.stateValues
                                            .fReevaluateDefinition,
                                    inputMaths:
                                        mathChild.stateValues.inputMaths,
                                },
                            };

                            let fDefinitions = {};

                            for (let arrayKey of arrayKeys) {
                                fDefinitions[arrayKey] = {
                                    functionType: "reevaluatedFormula",
                                    formulaExpressionWithCodes,
                                    evaluateChildrenToReevaluate,
                                    numInputs: globalDependencyValues.numInputs,
                                    variables:
                                        globalDependencyValues.variables.map(
                                            (x) => x.tree,
                                        ),
                                    domain: globalDependencyValues.domain
                                        ? globalDependencyValues.domain.map(
                                              (x) => x.tree,
                                          )
                                        : null,
                                    component: arrayKey,
                                };
                            }
                            return {
                                setValue: { fDefinitions },
                            };
                        }
                    }

                    let fDefinitions = {};
                    for (let arrayKey of arrayKeys) {
                        fDefinitions[arrayKey] = {
                            functionType: "formula",
                            formula: globalDependencyValues.formula.tree,
                            variables: globalDependencyValues.variables.map(
                                (x) => x.tree,
                            ),
                            numInputs: globalDependencyValues.numInputs,
                            numOutputs: globalDependencyValues.numOutputs,
                            domain: globalDependencyValues.domain
                                ? globalDependencyValues.domain.map(
                                      (x) => x.tree,
                                  )
                                : null,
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
                } else if (globalDependencyValues.symbolicfShadow) {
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
                        fDefinitions[arrayKey] = {
                            functionType: "formula",
                            formula: globalDependencyValues.formula.tree,
                            variables: globalDependencyValues.variables.map(
                                (x) => x.tree,
                            ),
                            numInputs: globalDependencyValues.numInputs,
                            numOutputs: globalDependencyValues.numOutputs,
                            domain: globalDependencyValues.domain
                                ? globalDependencyValues.domain.map(
                                      (x) => x.tree,
                                  )
                                : null,
                            component: arrayKey,
                        };
                    }
                    return {
                        setValue: { fDefinitions },
                    };
                }
            },
        };

        stateVariableDefinitions.fDefinition = {
            isAlias: true,
            targetVariableName: "fDefinition1",
            description:
                "Renderer-side definition of the function's first output function.",
        };

        stateVariableDefinitions.fs = {
            isArray: true,
            entryPrefixes: ["f"],
            returnArraySizeDependencies: () => ({
                numOutputs: {
                    dependencyType: "stateVariable",
                    variableName: "numOutputs",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numOutputs];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let globalDependencies = {
                    symbolic: {
                        dependencyType: "stateVariable",
                        variableName: "symbolic",
                    },
                };

                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;
                    dependenciesByKey[arrayKey] = {
                        symbolicf: {
                            dependencyType: "stateVariable",
                            variableName: "symbolicf" + varEnding,
                        },
                        numericalf: {
                            dependencyType: "stateVariable",
                            variableName: "numericalf" + varEnding,
                        },
                    };
                }

                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({
                globalDependencyValues,
                dependencyValuesByKey,
                arrayKeys,
            }) {
                let fs = {};
                if (globalDependencyValues.symbolic) {
                    for (let arrayKey of arrayKeys) {
                        fs[arrayKey] =
                            dependencyValuesByKey[arrayKey].symbolicf;
                    }
                } else {
                    for (let arrayKey of arrayKeys) {
                        fs[arrayKey] =
                            dependencyValuesByKey[arrayKey].numericalf;
                    }
                }
                return { setValue: { fs } };
            },
        };

        stateVariableDefinitions.f = {
            isAlias: true,
            targetVariableName: "f1",
            description: "The function's first output function.",
        };

        stateVariableDefinitions.latex = {
            description: "The function rendered as a LaTeX string.",
            public: true,
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "latex",
            },
            returnDependencies: () => ({
                functionChild: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: ["latex"],
                },
                formula: {
                    dependencyType: "stateVariable",
                    variableName: "formula",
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
            }),
            definition: function ({ dependencyValues }) {
                if (
                    dependencyValues.functionChild?.[0]?.componentType ===
                    "piecewiseFunction"
                ) {
                    // Note: A temporary solution until we can capture a piecewise function in formula (a math-expression).
                    // This solution is not perfect as it ignores any display attributes
                    // from the outer function.
                    return {
                        setValue: {
                            latex: dependencyValues.functionChild[0].stateValues
                                .latex,
                        },
                    };
                }
                let params = buildNumberDisplayParameters({
                    padZeros: dependencyValues.padZeros,
                    displayDigits: dependencyValues.displayDigits,
                    displayDecimals: dependencyValues.displayDecimals,
                    avoidScientificNotation:
                        dependencyValues.avoidScientificNotation,
                });
                let latex = roundForDisplay({
                    value: dependencyValues.formula,
                    dependencyValues,
                }).toLatex(params);
                return { setValue: { latex } };
            },
        };

        stateVariableDefinitions.text = {
            description: "The function rendered as a plain text string.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                functionChild: {
                    dependencyType: "child",
                    childGroups: ["functions"],
                    variableNames: ["text"],
                },
                formula: {
                    dependencyType: "stateVariable",
                    variableName: "formula",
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
            }),
            definition: function ({ dependencyValues }) {
                if (
                    dependencyValues.functionChild?.[0]?.componentType ===
                    "piecewiseFunction"
                ) {
                    // Note: A temporary solution until we can capture a piecewise function in formula (a math-expression).
                    // This solution is not perfect as it ignores any display attributes
                    // from the outer function.
                    return {
                        setValue: {
                            text: dependencyValues.functionChild[0].stateValues
                                .text,
                        },
                    };
                }
                let params = buildNumberDisplayParameters({
                    padZeros: dependencyValues.padZeros,
                    displayDigits: dependencyValues.displayDigits,
                    displayDecimals: dependencyValues.displayDecimals,
                    avoidScientificNotation:
                        dependencyValues.avoidScientificNotation,
                });
                let text = roundForDisplay({
                    value: dependencyValues.formula,
                    dependencyValues,
                }).toString(params);
                return { setValue: { text: superSubscriptsToUnicode(text) } };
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
                        "isPiecewiseFunction",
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
            stateVariablesDeterminingDependencies: ["isInterpolatedFunction"],
            additionalStateVariablesDefined: [
                "globalMinimumOption",
                "globalInfimumOption",
            ],
            returnDependencies({ stateValues }) {
                if (stateValues.isInterpolatedFunction) {
                    return {
                        xs: {
                            dependencyType: "stateVariable",
                            variableName: "xs",
                        },
                        coeffs: {
                            dependencyType: "stateVariable",
                            variableName: "coeffs",
                        },
                        isInterpolatedFunction: {
                            dependencyType: "stateVariable",
                            variableName: "isInterpolatedFunction",
                        },
                        domain: {
                            dependencyType: "stateVariable",
                            variableName: "domain",
                        },
                        numericalf: {
                            dependencyType: "stateVariable",
                            variableName: "numericalf",
                        },
                    };
                } else {
                    return {
                        numericalf: {
                            dependencyType: "stateVariable",
                            variableName: "numericalf",
                        },
                        formula: {
                            dependencyType: "stateVariable",
                            variableName: "formula",
                        },
                        variables: {
                            dependencyType: "stateVariable",
                            variableName: "variables",
                        },
                        xScale: {
                            dependencyType: "stateVariable",
                            variableName: "xScale",
                        },
                        functionChildrenInfoToCalculateExtrema: {
                            dependencyType: "stateVariable",
                            variableName:
                                "functionChildrenInfoToCalculateExtrema",
                        },
                        isInterpolatedFunction: {
                            dependencyType: "stateVariable",
                            variableName: "isInterpolatedFunction",
                        },
                        numInputs: {
                            dependencyType: "stateVariable",
                            variableName: "numInputs",
                        },
                        numOutputs: {
                            dependencyType: "stateVariable",
                            variableName: "numOutputs",
                        },
                        domain: {
                            dependencyType: "stateVariable",
                            variableName: "domain",
                        },
                    };
                }
            },
            definition: function ({ dependencyValues }) {
                let { localMinima, globalMinimum, globalInfimum } =
                    find_local_global_minima({
                        domain: dependencyValues.domain,
                        xScale: dependencyValues.xScale,
                        isInterpolatedFunction:
                            dependencyValues.isInterpolatedFunction,
                        xs: dependencyValues.xs,
                        coeffs: dependencyValues.coeffs,
                        numericalf: dependencyValues.numericalf,
                        formula: dependencyValues.formula,
                        variables: dependencyValues.variables,
                        functionChildrenInfoToCalculateExtrema:
                            dependencyValues.functionChildrenInfoToCalculateExtrema,
                        numInputs: dependencyValues.numInputs,
                        numOutputs: dependencyValues.numOutputs,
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

        stateVariableDefinitions.numMinima = {
            description: "Number of local minima of the function.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                allMinima: {
                    dependencyType: "stateVariable",
                    variableName: "allMinima",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: { numMinima: dependencyValues.allMinima.length },
                    checkForActualChange: { numMinima: true },
                };
            },
        };

        stateVariableDefinitions.minima = {
            description: "Local minima of the function.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                attributesToShadow: ["styleNumber"],
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
                returnWrappingComponents(prefix) {
                    if (prefix === "minimum" || prefix === undefined) {
                        // minimum or entire array
                        // These are points,
                        // wrap inner dimension by both <point> and <xs>
                        // don't wrap outer dimension (for entire array)
                        return [
                            [
                                "point",
                                {
                                    componentType: "mathList",
                                    isAttributeNamed: "xs",
                                },
                            ],
                        ];
                    } else {
                        // don't wrap minimumLocation(s) or minimumValues(s)
                        return [];
                    }
                },
            },
            isArray: true,
            numDimensions: 2,
            entryPrefixes: [
                "minimum",
                "minimumLocations",
                "minimumLocation",
                "minimumValues",
                "minimumValue",
            ],
            schemaSubarrays: {
                minimumLocations: {
                    numDimensions: 1,
                    description:
                        "The x-coordinates of the function's local minima.",
                },
                minimumValues: {
                    numDimensions: 1,
                    description: "The values of the function's local minima.",
                },
            },
            returnEntryDimensions: (prefix) => {
                if (["minimumLocation", "minimumValue"].includes(prefix)) {
                    return 0;
                } else {
                    return 1;
                }
            },
            getArrayKeysFromVarName({
                arrayEntryPrefix,
                varEnding,
                arraySize,
            }) {
                if (
                    ["minimum", "minimumLocation", "minimumValue"].includes(
                        arrayEntryPrefix,
                    )
                ) {
                    let pointInd = Number(varEnding) - 1;
                    if (Number.isInteger(pointInd) && pointInd >= 0) {
                        // If not given the array size,
                        // then return the array keys assuming the array is large enough.
                        // Must do this as it is used to determine potential array entries.
                        if (!arraySize || pointInd < arraySize[0]) {
                            if (arrayEntryPrefix === "minimum") {
                                return [pointInd + ",0", pointInd + ",1"];
                            } else if (arrayEntryPrefix === "minimumLocation") {
                                return [pointInd + ",0"];
                            } else {
                                return [pointInd + ",1"];
                            }
                        } else {
                            return [];
                        }
                    } else {
                        return [];
                    }
                } else if (arrayEntryPrefix === "minimumLocations") {
                    if (varEnding !== "") {
                        return [];
                    }

                    if (!arraySize) {
                        // if don't have arraySize, just use first point assuming array size is large enough
                        return ["0,0"];
                    }

                    // array of "i,0"", where i=0, ..., arraySize[0]-1
                    return Array.from(Array(arraySize[0]), (_, i) => i + ",0");
                } else if (arrayEntryPrefix === "minimumValues") {
                    if (varEnding !== "") {
                        return [];
                    }

                    if (!arraySize) {
                        // if don't have arraySize, just use first point assuming array size is large enough
                        return ["0,1"];
                    }

                    // array of "i,1"", where i=0, ..., arraySize[0]-1
                    return Array.from(Array(arraySize[0]), (_, i) => i + ",1");
                } else {
                    return [];
                }
            },
            arrayVarNameFromArrayKey(arrayKey) {
                let [ind1, ind2] = arrayKey.split(",");

                if (ind2 === "0") {
                    return "minimumLocation" + (Number(ind1) + 1);
                } else {
                    return "minimumValue" + (Number(ind1) + 1);
                }
            },
            arrayVarNameFromPropIndex(propIndex, varName) {
                if (varName === "minima") {
                    if (propIndex.length === 1) {
                        return "minimum" + propIndex[0];
                    } else {
                        // if propIndex has additional entries, ignore them
                        let componentNum = Number(propIndex[0]);
                        if (
                            Number.isInteger(componentNum) &&
                            componentNum > 0
                        ) {
                            if (propIndex[1] === 1) {
                                return "minimumLocation" + componentNum;
                            } else if (propIndex[1] === 2) {
                                return "minimumValue" + componentNum;
                            }
                        }
                        return null;
                    }
                }
                if (varName === "minimumLocations") {
                    // if propIndex has additional entries, ignore them
                    return "minimumLocation" + propIndex[0];
                }
                if (varName === "minimumValues") {
                    // if propIndex has additional entries, ignore them
                    return "minimumValue" + propIndex[0];
                }
                if (varName.slice(0, 7) === "minimum") {
                    // could be minimum, minimumLocation, or minimumValue
                    let componentNum = Number(varName.slice(7));
                    if (Number.isInteger(componentNum) && componentNum > 0) {
                        // if propIndex has additional entries, ignore them
                        if (propIndex[0] === 1) {
                            return "minimumLocation" + componentNum;
                        } else if (propIndex[0] === 2) {
                            return "minimumValue" + componentNum;
                        }
                    }
                }
                return null;
            },
            returnArraySizeDependencies: () => ({
                numMinima: {
                    dependencyType: "stateVariable",
                    variableName: "numMinima",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numMinima, 2];
            },
            returnArrayDependenciesByKey() {
                let globalDependencies = {
                    allMinima: {
                        dependencyType: "stateVariable",
                        variableName: "allMinima",
                    },
                };

                return { globalDependencies };
            },
            arrayDefinitionByKey({ globalDependencyValues }) {
                // console.log(`array definition by key of function minima`)
                // console.log(globalDependencyValues)

                let minima = {};

                for (
                    let ptInd = 0;
                    ptInd < globalDependencyValues.__array_size[0];
                    ptInd++
                ) {
                    for (let i = 0; i < 2; i++) {
                        let arrayKey = `${ptInd},${i}`;

                        minima[arrayKey] =
                            globalDependencyValues.allMinima[ptInd][i];
                    }
                }

                return { setValue: { minima } };
            },
        };

        stateVariableDefinitions.globalMinimum = {
            description: "The global minimum of the function (if attained).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                attributesToShadow: ["styleNumber"],
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
                returnWrappingComponents(prefix) {
                    if (prefix === undefined) {
                        // Whole array is point,
                        // wrap by both <point> and <xs>
                        return [
                            [
                                "point",
                                {
                                    componentType: "mathList",
                                    isAttributeNamed: "xs",
                                },
                            ],
                        ];
                    } else {
                        // don't wrap minimumLocation(s) or minimumValues(s)
                        return [];
                    }
                },
            },
            isArray: true,
            entryPrefixes: ["globalMinimumLocation", "globalMinimumValue"],
            getArrayKeysFromVarName({ arrayEntryPrefix, arraySize }) {
                return globalExtremumArrayKeys({
                    arrayEntryPrefix,
                    arraySize,
                    locationPrefix: "globalMinimumLocation",
                    valuePrefix: "globalMinimumValue",
                });
            },
            arrayVarNameFromArrayKey(arrayKey) {
                if (arrayKey === "0") {
                    return "globalMinimumLocation";
                } else if (arrayKey === "1") {
                    return "globalMinimumValue";
                } else {
                    return "invalid";
                }
            },
            arrayVarNameFromPropIndex(propIndex, varName) {
                if (varName === "globalMinimum") {
                    if (propIndex.length === 1) {
                        if (propIndex[0] === 1) {
                            return "globalMinimumLocation";
                        } else if (propIndex[0] === 2) {
                            return "globalMinimumValue";
                        }
                    }
                }
                return null;
            },
            returnArraySizeDependencies: () => ({
                globalMinimumOption: {
                    dependencyType: "stateVariable",
                    variableName: "globalMinimumOption",
                },
            }),
            returnArraySize({ dependencyValues }) {
                if (dependencyValues.globalMinimumOption) {
                    return [2];
                } else {
                    return [0];
                }
            },
            returnArrayDependenciesByKey() {
                return {
                    globalDependencies: {
                        globalMinimumOption: {
                            dependencyType: "stateVariable",
                            variableName: "globalMinimumOption",
                        },
                    },
                };
            },
            arrayDefinitionByKey({ globalDependencyValues }) {
                return {
                    setValue: {
                        globalMinimum:
                            globalDependencyValues.globalMinimumOption,
                    },
                };
            },
        };

        stateVariableDefinitions.globalInfimum = {
            description: "The global infimum of the function.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                attributesToShadow: ["styleNumber"],
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
                returnWrappingComponents(prefix) {
                    if (prefix === undefined) {
                        // Whole array is point,
                        // wrap by both <point> and <xs>
                        return [
                            [
                                "point",
                                {
                                    componentType: "mathList",
                                    isAttributeNamed: "xs",
                                },
                            ],
                        ];
                    } else {
                        // don't wrap minimumLocation(s) or minimumValues(s)
                        return [];
                    }
                },
            },
            isArray: true,
            entryPrefixes: ["globalInfimumLocation", "globalInfimumValue"],
            getArrayKeysFromVarName({ arrayEntryPrefix, arraySize }) {
                return globalExtremumArrayKeys({
                    arrayEntryPrefix,
                    arraySize,
                    locationPrefix: "globalInfimumLocation",
                    valuePrefix: "globalInfimumValue",
                });
            },
            arrayVarNameFromArrayKey(arrayKey) {
                if (arrayKey === "0") {
                    return "globalInfimumLocation";
                } else if (arrayKey === "1") {
                    return "globalInfimumValue";
                } else {
                    return "invalid";
                }
            },
            arrayVarNameFromPropIndex(propIndex, varName) {
                if (varName === "globalInfimum") {
                    if (propIndex.length === 1) {
                        if (propIndex[0] === 1) {
                            return "globalInfimumLocation";
                        } else if (propIndex[0] === 2) {
                            return "globalInfimumValue";
                        }
                    }
                }
                return null;
            },
            returnArraySizeDependencies: () => ({
                globalInfimumOption: {
                    dependencyType: "stateVariable",
                    variableName: "globalInfimumOption",
                },
            }),
            returnArraySize({ dependencyValues }) {
                if (dependencyValues.globalInfimumOption) {
                    return [2];
                } else {
                    return [0];
                }
            },
            returnArrayDependenciesByKey() {
                return {
                    globalDependencies: {
                        globalInfimumOption: {
                            dependencyType: "stateVariable",
                            variableName: "globalInfimumOption",
                        },
                    },
                };
            },
            arrayDefinitionByKey({ globalDependencyValues }) {
                return {
                    setValue: {
                        globalInfimum:
                            globalDependencyValues.globalInfimumOption,
                    },
                };
            },
        };

        stateVariableDefinitions.allMaxima = {
            stateVariablesDeterminingDependencies: ["isInterpolatedFunction"],
            additionalStateVariablesDefined: [
                "globalMaximumOption",
                "globalSupremumOption",
            ],
            returnDependencies({ stateValues }) {
                if (stateValues.isInterpolatedFunction) {
                    return {
                        xs: {
                            dependencyType: "stateVariable",
                            variableName: "xs",
                        },
                        coeffs: {
                            dependencyType: "stateVariable",
                            variableName: "coeffs",
                        },
                        isInterpolatedFunction: {
                            dependencyType: "stateVariable",
                            variableName: "isInterpolatedFunction",
                        },
                        domain: {
                            dependencyType: "stateVariable",
                            variableName: "domain",
                        },
                        numericalf: {
                            dependencyType: "stateVariable",
                            variableName: "numericalf",
                        },
                    };
                } else {
                    return {
                        numericalf: {
                            dependencyType: "stateVariable",
                            variableName: "numericalf",
                        },
                        formula: {
                            dependencyType: "stateVariable",
                            variableName: "formula",
                        },
                        variables: {
                            dependencyType: "stateVariable",
                            variableName: "variables",
                        },
                        xScale: {
                            dependencyType: "stateVariable",
                            variableName: "xScale",
                        },
                        functionChildrenInfoToCalculateExtrema: {
                            dependencyType: "stateVariable",
                            variableName:
                                "functionChildrenInfoToCalculateExtrema",
                        },
                        isInterpolatedFunction: {
                            dependencyType: "stateVariable",
                            variableName: "isInterpolatedFunction",
                        },
                        numInputs: {
                            dependencyType: "stateVariable",
                            variableName: "numInputs",
                        },
                        numOutputs: {
                            dependencyType: "stateVariable",
                            variableName: "numOutputs",
                        },
                        domain: {
                            dependencyType: "stateVariable",
                            variableName: "domain",
                        },
                    };
                }
            },
            definition: function ({ dependencyValues }) {
                let { localMaxima, globalMaximum, globalSupremum } =
                    find_local_global_maxima({
                        domain: dependencyValues.domain,
                        xScale: dependencyValues.xScale,
                        isInterpolatedFunction:
                            dependencyValues.isInterpolatedFunction,
                        xs: dependencyValues.xs,
                        coeffs: dependencyValues.coeffs,
                        numericalf: dependencyValues.numericalf,
                        formula: dependencyValues.formula,
                        variables: dependencyValues.variables,
                        functionChildrenInfoToCalculateExtrema:
                            dependencyValues.functionChildrenInfoToCalculateExtrema,
                        numInputs: dependencyValues.numInputs,
                        numOutputs: dependencyValues.numOutputs,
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

        stateVariableDefinitions.numMaxima = {
            description: "Number of local maxima of the function.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                allMaxima: {
                    dependencyType: "stateVariable",
                    variableName: "allMaxima",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: { numMaxima: dependencyValues.allMaxima.length },
                    checkForActualChange: { numMaxima: true },
                };
            },
        };

        stateVariableDefinitions.maxima = {
            description: "Local maxima of the function.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                attributesToShadow: ["styleNumber"],
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
                returnWrappingComponents(prefix) {
                    if (prefix === "maximum" || prefix === undefined) {
                        // maximum or entire array
                        // These are points,
                        // wrap inner dimension by both <point> and <xs>
                        // don't wrap outer dimension (for entire array)
                        return [
                            [
                                "point",
                                {
                                    componentType: "mathList",
                                    isAttributeNamed: "xs",
                                },
                            ],
                        ];
                    } else {
                        // don't wrap maximumLocation(s) or maximumValues(s)
                        return [];
                    }
                },
            },
            isArray: true,
            numDimensions: 2,
            entryPrefixes: [
                "maximum",
                "maximumLocations",
                "maximumLocation",
                "maximumValues",
                "maximumValue",
            ],
            schemaSubarrays: {
                maximumLocations: {
                    numDimensions: 1,
                    description:
                        "The x-coordinates of the function's local maxima.",
                },
                maximumValues: {
                    numDimensions: 1,
                    description: "The values of the function's local maxima.",
                },
            },
            returnEntryDimensions: (prefix) => {
                if (["maximumLocation", "maximumValue"].includes(prefix)) {
                    return 0;
                } else {
                    return 1;
                }
            },
            getArrayKeysFromVarName({
                arrayEntryPrefix,
                varEnding,
                arraySize,
            }) {
                if (
                    ["maximum", "maximumLocation", "maximumValue"].includes(
                        arrayEntryPrefix,
                    )
                ) {
                    let pointInd = Number(varEnding) - 1;
                    if (Number.isInteger(pointInd) && pointInd >= 0) {
                        // If not given the array size,
                        // then return the array keys assuming the array is large enough.
                        // Must do this as it is used to determine potential array entries.
                        if (!arraySize || pointInd < arraySize[0]) {
                            if (arrayEntryPrefix === "maximum") {
                                return [pointInd + ",0", pointInd + ",1"];
                            } else if (arrayEntryPrefix === "maximumLocation") {
                                return [pointInd + ",0"];
                            } else {
                                return [pointInd + ",1"];
                            }
                        } else {
                            return [];
                        }
                    } else {
                        return [];
                    }
                } else if (arrayEntryPrefix === "maximumLocations") {
                    if (varEnding !== "") {
                        return [];
                    }

                    if (!arraySize) {
                        // if don't have arraySize, just use first point assuming array size is large enough
                        return ["0,0"];
                    }

                    // array of "i,0"", where i=0, ..., arraySize[0]-1
                    return Array.from(Array(arraySize[0]), (_, i) => i + ",0");
                } else if (arrayEntryPrefix === "maximumValues") {
                    if (varEnding !== "") {
                        return [];
                    }

                    if (!arraySize) {
                        // if don't have arraySize, just use first point assuming array size is large enough
                        return ["0,1"];
                    }

                    // array of "i,1"", where i=0, ..., arraySize[0]-1
                    return Array.from(Array(arraySize[0]), (_, i) => i + ",1");
                } else {
                    return [];
                }
            },
            arrayVarNameFromArrayKey(arrayKey) {
                let [ind1, ind2] = arrayKey.split(",");

                if (ind2 === "0") {
                    return "maximumLocation" + (Number(ind1) + 1);
                } else {
                    return "maximumValue" + (Number(ind1) + 1);
                }
            },
            arrayVarNameFromPropIndex(propIndex, varName) {
                if (varName === "maxima") {
                    if (propIndex.length === 1) {
                        return "maximum" + propIndex[0];
                    } else {
                        // if propIndex has additional entries, ignore them
                        let componentNum = Number(propIndex[0]);
                        if (
                            Number.isInteger(componentNum) &&
                            componentNum > 0
                        ) {
                            if (propIndex[1] === 1) {
                                return "maximumLocation" + componentNum;
                            } else if (propIndex[1] === 2) {
                                return "maximumValue" + componentNum;
                            }
                        }
                        return null;
                    }
                }
                if (varName === "maximumLocations") {
                    // if propIndex has additional entries, ignore them
                    return "maximumLocation" + propIndex[0];
                }
                if (varName === "maximumValues") {
                    // if propIndex has additional entries, ignore them
                    return "maximumValue" + propIndex[0];
                }
                if (varName.slice(0, 7) === "maximum") {
                    // could be maximum, maximumLocation, or maximumValue
                    let componentNum = Number(varName.slice(7));
                    if (Number.isInteger(componentNum) && componentNum > 0) {
                        // if propIndex has additional entries, ignore them
                        if (propIndex[0] === 1) {
                            return "maximumLocation" + componentNum;
                        } else if (propIndex[0] === 2) {
                            return "maximumValue" + componentNum;
                        }
                    }
                }
                return null;
            },
            returnArraySizeDependencies: () => ({
                numMaxima: {
                    dependencyType: "stateVariable",
                    variableName: "numMaxima",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numMaxima, 2];
            },
            returnArrayDependenciesByKey() {
                let globalDependencies = {
                    allMaxima: {
                        dependencyType: "stateVariable",
                        variableName: "allMaxima",
                    },
                };

                return { globalDependencies };
            },
            arrayDefinitionByKey({ globalDependencyValues }) {
                // console.log(`array definition by key of function maxima`)
                // console.log(globalDependencyValues)

                let maxima = {};

                for (
                    let ptInd = 0;
                    ptInd < globalDependencyValues.__array_size[0];
                    ptInd++
                ) {
                    for (let i = 0; i < 2; i++) {
                        let arrayKey = `${ptInd},${i}`;

                        maxima[arrayKey] =
                            globalDependencyValues.allMaxima[ptInd][i];
                    }
                }

                return { setValue: { maxima } };
            },
        };

        stateVariableDefinitions.globalMaximum = {
            description: "The global maximum of the function (if attained).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                attributesToShadow: ["styleNumber"],
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
                returnWrappingComponents(prefix) {
                    if (prefix === undefined) {
                        // Whole array is point,
                        // wrap by both <point> and <xs>
                        return [
                            [
                                "point",
                                {
                                    componentType: "mathList",
                                    isAttributeNamed: "xs",
                                },
                            ],
                        ];
                    } else {
                        // don't wrap maximumLocation(s) or maximumValues(s)
                        return [];
                    }
                },
            },
            isArray: true,
            entryPrefixes: ["globalMaximumLocation", "globalMaximumValue"],
            getArrayKeysFromVarName({ arrayEntryPrefix, arraySize }) {
                return globalExtremumArrayKeys({
                    arrayEntryPrefix,
                    arraySize,
                    locationPrefix: "globalMaximumLocation",
                    valuePrefix: "globalMaximumValue",
                });
            },
            arrayVarNameFromArrayKey(arrayKey) {
                if (arrayKey === "0") {
                    return "globalMaximumLocation";
                } else if (arrayKey === "1") {
                    return "globalMaximumValue";
                } else {
                    return "invalid";
                }
            },
            arrayVarNameFromPropIndex(propIndex, varName) {
                if (varName === "globalMaximum") {
                    if (propIndex.length === 1) {
                        if (propIndex[0] === 1) {
                            return "globalMaximumLocation";
                        } else if (propIndex[0] === 2) {
                            return "globalMaximumValue";
                        }
                    }
                }
                return null;
            },
            returnArraySizeDependencies: () => ({
                globalMaximumOption: {
                    dependencyType: "stateVariable",
                    variableName: "globalMaximumOption",
                },
            }),
            returnArraySize({ dependencyValues }) {
                if (dependencyValues.globalMaximumOption) {
                    return [2];
                } else {
                    return [0];
                }
            },
            returnArrayDependenciesByKey() {
                return {
                    globalDependencies: {
                        globalMaximumOption: {
                            dependencyType: "stateVariable",
                            variableName: "globalMaximumOption",
                        },
                    },
                };
            },
            arrayDefinitionByKey({ globalDependencyValues }) {
                return {
                    setValue: {
                        globalMaximum:
                            globalDependencyValues.globalMaximumOption,
                    },
                };
            },
        };

        stateVariableDefinitions.globalSupremum = {
            description: "The global supremum of the function.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                attributesToShadow: ["styleNumber"],
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
                returnWrappingComponents(prefix) {
                    if (prefix === undefined) {
                        // Whole array is point,
                        // wrap by both <point> and <xs>
                        return [
                            [
                                "point",
                                {
                                    componentType: "mathList",
                                    isAttributeNamed: "xs",
                                },
                            ],
                        ];
                    } else {
                        // don't wrap maximumLocation(s) or maximumValues(s)
                        return [];
                    }
                },
            },
            isArray: true,
            entryPrefixes: ["globalSupremumLocation", "globalSupremumValue"],
            getArrayKeysFromVarName({ arrayEntryPrefix, arraySize }) {
                return globalExtremumArrayKeys({
                    arrayEntryPrefix,
                    arraySize,
                    locationPrefix: "globalSupremumLocation",
                    valuePrefix: "globalSupremumValue",
                });
            },
            arrayVarNameFromArrayKey(arrayKey) {
                if (arrayKey === "0") {
                    return "globalSupremumLocation";
                } else if (arrayKey === "1") {
                    return "globalSupremumValue";
                } else {
                    return "invalid";
                }
            },
            arrayVarNameFromPropIndex(propIndex, varName) {
                if (varName === "globalSupremum") {
                    if (propIndex.length === 1) {
                        if (propIndex[0] === 1) {
                            return "globalSupremumLocation";
                        } else if (propIndex[0] === 2) {
                            return "globalSupremumValue";
                        }
                    }
                }
                return null;
            },
            returnArraySizeDependencies: () => ({
                globalSupremumOption: {
                    dependencyType: "stateVariable",
                    variableName: "globalSupremumOption",
                },
            }),
            returnArraySize({ dependencyValues }) {
                if (dependencyValues.globalSupremumOption) {
                    return [2];
                } else {
                    return [0];
                }
            },
            returnArrayDependenciesByKey() {
                return {
                    globalDependencies: {
                        globalSupremumOption: {
                            dependencyType: "stateVariable",
                            variableName: "globalSupremumOption",
                        },
                    },
                };
            },
            arrayDefinitionByKey({ globalDependencyValues }) {
                return {
                    setValue: {
                        globalSupremum:
                            globalDependencyValues.globalSupremumOption,
                    },
                };
            },
        };

        stateVariableDefinitions.numExtrema = {
            description:
                "Number of local extrema (minima + maxima) of the function.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                numMinima: {
                    dependencyType: "stateVariable",
                    variableName: "numMinima",
                },
                numMaxima: {
                    dependencyType: "stateVariable",
                    variableName: "numMaxima",
                },
            }),
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        numExtrema:
                            dependencyValues.numMinima +
                            dependencyValues.numMaxima,
                    },
                    checkForActualChange: { numExtrema: true },
                };
            },
        };

        stateVariableDefinitions.allExtrema = {
            returnDependencies: () => ({
                allMinima: {
                    dependencyType: "stateVariable",
                    variableName: "allMinima",
                },
                allMaxima: {
                    dependencyType: "stateVariable",
                    variableName: "allMaxima",
                },
            }),
            definition({ dependencyValues }) {
                // console.log(`definition of allExtrema of function`)
                // console.log(dependencyValues)
                let allExtrema = [
                    ...dependencyValues.allMinima,
                    ...dependencyValues.allMaxima,
                ].sort((a, b) => a[0] - b[0]);

                return { setValue: { allExtrema } };
            },
        };

        stateVariableDefinitions.extrema = {
            description: "Local extrema (minima + maxima) of the function.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                attributesToShadow: ["styleNumber"],
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
                returnWrappingComponents(prefix) {
                    if (prefix === "extremum" || prefix === undefined) {
                        // extremum or entire array
                        // These are points,
                        // wrap inner dimension by both <point> and <xs>
                        // don't wrap outer dimension (for entire array)
                        return [
                            [
                                "point",
                                {
                                    componentType: "mathList",
                                    isAttributeNamed: "xs",
                                },
                            ],
                        ];
                    } else {
                        // don't wrap extremumLocation(s) or extremumValues(s)
                        return [];
                    }
                },
            },
            isArray: true,
            numDimensions: 2,
            entryPrefixes: [
                "extremum",
                "extremumLocations",
                "extremumLocation",
                "extremumValues",
                "extremumValue",
            ],
            schemaSubarrays: {
                extremumLocations: {
                    numDimensions: 1,
                    description:
                        "The x-coordinates of the function's local extrema.",
                },
                extremumValues: {
                    numDimensions: 1,
                    description: "The values of the function's local extrema.",
                },
            },
            returnEntryDimensions: (prefix) => {
                if (["extremumLocation", "extremumValue"].includes(prefix)) {
                    return 0;
                } else {
                    return 1;
                }
            },
            getArrayKeysFromVarName({
                arrayEntryPrefix,
                varEnding,
                arraySize,
            }) {
                if (
                    ["extremum", "extremumLocation", "extremumValue"].includes(
                        arrayEntryPrefix,
                    )
                ) {
                    let pointInd = Number(varEnding) - 1;
                    if (Number.isInteger(pointInd) && pointInd >= 0) {
                        // If not given the array size,
                        // then return the array keys assuming the array is large enough.
                        // Must do this as it is used to determine potential array entries.
                        if (!arraySize || pointInd < arraySize[0]) {
                            if (arrayEntryPrefix === "extremum") {
                                return [pointInd + ",0", pointInd + ",1"];
                            } else if (
                                arrayEntryPrefix === "extremumLocation"
                            ) {
                                return [pointInd + ",0"];
                            } else {
                                return [pointInd + ",1"];
                            }
                        } else {
                            return [];
                        }
                    } else {
                        return [];
                    }
                } else if (arrayEntryPrefix === "extremumLocations") {
                    if (varEnding !== "") {
                        return [];
                    }

                    if (!arraySize) {
                        // if don't have arraySize, just use first point assuming array size is large enough
                        return ["0,0"];
                    }

                    // array of "i,0"", where i=0, ..., arraySize[0]-1
                    return Array.from(Array(arraySize[0]), (_, i) => i + ",0");
                } else if (arrayEntryPrefix === "extremumValues") {
                    if (varEnding !== "") {
                        return [];
                    }

                    if (!arraySize) {
                        // if don't have arraySize, just use first point assuming array size is large enough
                        return ["0,1"];
                    }

                    // array of "i,1"", where i=0, ..., arraySize[0]-1
                    return Array.from(Array(arraySize[0]), (_, i) => i + ",1");
                } else {
                    return [];
                }
            },
            arrayVarNameFromArrayKey(arrayKey) {
                let [ind1, ind2] = arrayKey.split(",");

                if (ind2 === "0") {
                    return "extremumLocation" + (Number(ind1) + 1);
                } else {
                    return "extremumValue" + (Number(ind1) + 1);
                }
            },
            arrayVarNameFromPropIndex(propIndex, varName) {
                if (varName === "extrema") {
                    if (propIndex.length === 1) {
                        return "extremum" + propIndex[0];
                    } else {
                        // if propIndex has additional entries, ignore them
                        let componentNum = Number(propIndex[0]);
                        if (
                            Number.isInteger(componentNum) &&
                            componentNum > 0
                        ) {
                            if (propIndex[1] === 1) {
                                return "extremumLocation" + componentNum;
                            } else if (propIndex[1] === 2) {
                                return "extremumValue" + componentNum;
                            }
                        }
                        return null;
                    }
                }
                if (varName === "extremumLocations") {
                    // if propIndex has additional entries, ignore them
                    return "extremumLocation" + propIndex[0];
                }
                if (varName === "extremumValues") {
                    // if propIndex has additional entries, ignore them
                    return "extremumValue" + propIndex[0];
                }
                if (varName.slice(0, 8) === "extremum") {
                    // could be extremum, extremumLocation, or extremumValue
                    let componentNum = Number(varName.slice(8));
                    if (Number.isInteger(componentNum) && componentNum > 0) {
                        // if propIndex has additional entries, ignore them
                        if (propIndex[0] === 1) {
                            return "extremumLocation" + componentNum;
                        } else if (propIndex[0] === 2) {
                            return "extremumValue" + componentNum;
                        }
                    }
                }
                return null;
            },
            returnArraySizeDependencies: () => ({
                numExtrema: {
                    dependencyType: "stateVariable",
                    variableName: "numExtrema",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numExtrema, 2];
            },
            returnArrayDependenciesByKey() {
                let globalDependencies = {
                    allExtrema: {
                        dependencyType: "stateVariable",
                        variableName: "allExtrema",
                    },
                };

                return { globalDependencies };
            },
            arrayDefinitionByKey({ globalDependencyValues }) {
                // console.log(`array definition by key of function extrema`)
                // console.log(globalDependencyValues)

                let extrema = {};

                for (
                    let ptInd = 0;
                    ptInd < globalDependencyValues.__array_size[0];
                    ptInd++
                ) {
                    for (let i = 0; i < 2; i++) {
                        let arrayKey = `${ptInd},${i}`;

                        extrema[arrayKey] =
                            globalDependencyValues.allExtrema[ptInd][i];
                    }
                }

                return { setValue: { extrema } };
            },
        };

        stateVariableDefinitions.returnNumericalDerivatives = {
            stateVariablesDeterminingDependencies: ["isInterpolatedFunction"],
            returnDependencies({ stateValues }) {
                if (stateValues.isInterpolatedFunction) {
                    return {
                        xs: {
                            dependencyType: "stateVariable",
                            variableName: "xs",
                        },
                        coeffs: {
                            dependencyType: "stateVariable",
                            variableName: "coeffs",
                        },
                        // interpolationPoints: {
                        //   dependencyType: "stateVariable",
                        //   variableName: "interpolationPoints"
                        // },
                        isInterpolatedFunction: {
                            dependencyType: "stateVariable",
                            variableName: "isInterpolatedFunction",
                        },
                        variables: {
                            dependencyType: "stateVariable",
                            variableName: "variables",
                        },
                    };
                } else {
                    return {
                        functionChild: {
                            dependencyType: "child",
                            childGroups: ["functions"],
                            variableNames: [
                                "returnNumericalDerivatives",
                                "variables",
                            ],
                        },
                        isInterpolatedFunction: {
                            dependencyType: "stateVariable",
                            variableName: "isInterpolatedFunction",
                        },
                        variables: {
                            dependencyType: "stateVariable",
                            variableName: "variables",
                        },
                    };
                }
            },
            definition: function ({ dependencyValues }) {
                if (dependencyValues.isInterpolatedFunction) {
                    return {
                        setValue: {
                            returnNumericalDerivatives:
                                returnReturnDerivativesOfInterpolatedFunction(
                                    dependencyValues,
                                ),
                        },
                    };
                } else {
                    if (
                        dependencyValues.functionChild.length > 0 &&
                        dependencyValues.functionChild[0].stateValues
                            .returnNumericalDerivatives
                    ) {
                        // check if variables are the same
                        let functionVariables = dependencyValues.variables.map(
                            (x) => x.subscripts_to_strings().tree,
                        );
                        let childVariables =
                            dependencyValues.functionChild[0].stateValues
                                .variables;
                        let childVariablesTrans = childVariables.map(
                            (x) => x.subscripts_to_strings().tree,
                        );

                        let variableMapping = {};

                        for (let [
                            ind,
                            variable,
                        ] of functionVariables.entries()) {
                            if (
                                childVariablesTrans[ind] &&
                                childVariablesTrans[ind] !== variable
                            ) {
                                variableMapping[variable] = childVariables[ind];
                            }
                        }

                        if (Object.keys(variableMapping).length === 0) {
                            return {
                                setValue: {
                                    returnNumericalDerivatives:
                                        dependencyValues.functionChild[0]
                                            .stateValues
                                            .returnNumericalDerivatives,
                                },
                            };
                        } else {
                            let returnNumericalDerivatives = function (
                                derivVariables,
                            ) {
                                let mappedDerivVariables = [];

                                for (let dVar of derivVariables) {
                                    let mapped =
                                        variableMapping[
                                            dVar.subscripts_to_strings().tree
                                        ];
                                    if (mapped) {
                                        mappedDerivVariables.push(mapped);
                                    } else {
                                        // have a mapping, but
                                        mappedDerivVariables.push(
                                            me.fromAst("\uff3f"),
                                        );
                                    }
                                }

                                return dependencyValues.functionChild[0].stateValues.returnNumericalDerivatives(
                                    mappedDerivVariables,
                                );
                            };

                            return {
                                setValue: { returnNumericalDerivatives },
                            };
                        }
                    } else {
                        return {
                            setValue: { returnNumericalDerivatives: null },
                        };
                    }
                }
            },
        };

        stateVariableDefinitions.numericalDerivativesDefinition = {
            stateVariablesDeterminingDependencies: ["isInterpolatedFunction"],
            returnDependencies({ stateValues }) {
                if (stateValues.isInterpolatedFunction) {
                    return {
                        xs: {
                            dependencyType: "stateVariable",
                            variableName: "xs",
                        },
                        coeffs: {
                            dependencyType: "stateVariable",
                            variableName: "coeffs",
                        },
                        // interpolationPoints: {
                        //   dependencyType: "stateVariable",
                        //   variableName: "interpolationPoints"
                        // },
                        isInterpolatedFunction: {
                            dependencyType: "stateVariable",
                            variableName: "isInterpolatedFunction",
                        },
                        variables: {
                            dependencyType: "stateVariable",
                            variableName: "variables",
                        },
                    };
                } else {
                    return {
                        functionChild: {
                            dependencyType: "child",
                            childGroups: ["functions"],
                            variableNames: [
                                "numericalDerivativesDefinition",
                                "variables",
                            ],
                        },
                        isInterpolatedFunction: {
                            dependencyType: "stateVariable",
                            variableName: "isInterpolatedFunction",
                        },
                        variables: {
                            dependencyType: "stateVariable",
                            variableName: "variables",
                        },
                    };
                }
            },
            definition: function ({ dependencyValues }) {
                if (dependencyValues.isInterpolatedFunction) {
                    return {
                        setValue: {
                            numericalDerivativesDefinition: {
                                derivativeType: "interpolatedFunction",
                                xs: dependencyValues.xs,
                                coeffs: dependencyValues.coeffs,
                                variables: dependencyValues.variables,
                            },
                        },
                    };
                } else {
                    if (
                        dependencyValues.functionChild.length > 0 &&
                        dependencyValues.functionChild[0].stateValues
                            .numericalDerivativesDefinition
                    ) {
                        // check if variables are the same
                        let functionVariables = dependencyValues.variables.map(
                            (x) => x.subscripts_to_strings().tree,
                        );
                        let childVariables =
                            dependencyValues.functionChild[0].stateValues
                                .variables;
                        let childVariablesTrans = childVariables.map(
                            (x) => x.subscripts_to_strings().tree,
                        );

                        let variableMapping = {};

                        for (let [
                            ind,
                            variable,
                        ] of functionVariables.entries()) {
                            if (
                                childVariablesTrans[ind] &&
                                childVariablesTrans[ind] !== variable
                            ) {
                                variableMapping[variable] = childVariables[ind];
                            }
                        }

                        if (Object.keys(variableMapping).length === 0) {
                            return {
                                setValue: {
                                    numericalDerivativesDefinition:
                                        dependencyValues.functionChild[0]
                                            .stateValues
                                            .numericalDerivativesDefinition,
                                },
                            };
                        } else {
                            let derivDef = {
                                ...dependencyValues.functionChild[0].stateValues
                                    .numericalDerivativesDefinition,
                            };
                            if (derivDef.variableMappings) {
                                derivDef.variableMappings = [
                                    variableMapping,
                                    ...derivDef.variableMappings,
                                ];
                            } else {
                                derivDef.variableMappings = [variableMapping];
                            }

                            return {
                                setValue: {
                                    numericalDerivativesDefinition: derivDef,
                                },
                            };
                        }
                    } else {
                        return {
                            setValue: { numericalDerivativesDefinition: {} },
                        };
                    }
                }
            },
        };

        // A copy of a function that changes nothing, such as the function in
        // each `$$f(a)`, takes its formula and compiled functions from the
        // function it copies, so that function is compiled once per change,
        // not once per copy. Components built on <function>, such as
        // <piecewiseFunction> and the function operators, have children and
        // attributes of their own, so they compute theirs.
        if (this.componentType === "function") {
            stateVariableDefinitions.copiesWithoutChanges = {
                returnDependencies() {
                    let dependencies = {
                        shadowInfo: {
                            dependencyType: "shadowInfo",
                        },
                        childrenAdded: {
                            dependencyType: "child",
                            childGroups: ["maths", "functions"],
                            dontRecurseToShadows: true,
                        },
                    };
                    for (let attributeName of attributesDefiningFunction) {
                        dependencies[`${attributeName}AttrAdded`] = {
                            dependencyType: "attributeComponent",
                            attributeName,
                            dontRecurseToShadows: true,
                        };
                    }
                    return dependencies;
                },
                definition({ dependencyValues }) {
                    let shadowInfo = dependencyValues.shadowInfo;
                    let copiesWithoutChanges =
                        shadowInfo !== null &&
                        shadowInfo.propVariable === null &&
                        dependencyValues.childrenAdded.length === 0 &&
                        attributesDefiningFunction.every(
                            (attributeName) =>
                                dependencyValues[
                                    `${attributeName}AttrAdded`
                                ] === null,
                        );
                    return { setValue: { copiesWithoutChanges } };
                },
            };

            // Only a copy depends on its variables here, so a function that
            // is not a copy can take its variables from its own properties.
            stateVariableDefinitions.forwardToShadowSource = {
                stateVariablesDeterminingDependencies: ["copiesWithoutChanges"],
                returnDependencies({ stateValues }) {
                    if (!stateValues.copiesWithoutChanges) {
                        return {};
                    }
                    return {
                        variables: {
                            dependencyType: "stateVariable",
                            variableName: "variables",
                        },
                        shadowSourceVariables: {
                            dependencyType: "shadowSourceStateVariable",
                            variableName: "variables",
                        },
                    };
                },
                definition({ dependencyValues }) {
                    let sourceVariables =
                        dependencyValues.shadowSourceVariables;

                    // The variables can come from the parent (e.g., a `<curve>`),
                    // so a copy placed elsewhere may not share its source's.
                    let forwardToShadowSource =
                        Array.isArray(sourceVariables) &&
                        sourceVariables.length ===
                            dependencyValues.variables.length &&
                        sourceVariables.every((v, i) =>
                            v.equalsViaSyntax(dependencyValues.variables[i]),
                        );

                    return { setValue: { forwardToShadowSource } };
                },
            };

            // The number of outputs doesn't depend on the variables, so a copy
            // takes it from its source without depending on its variables,
            // which can themselves depend on the copy's number of outputs.
            forwardFromShadowSourceIfUnmodified(
                stateVariableDefinitions.numOutputs,
                "numOutputs",
                "copiesWithoutChanges",
            );
            for (let varName of [
                "formula",
                "symbolicfs",
                "numericalfs",
                "fDefinitions",
            ]) {
                forwardFromShadowSourceIfUnmodified(
                    stateVariableDefinitions[varName],
                    varName,
                    "forwardToShadowSource",
                );
            }
        }

        return stateVariableDefinitions;
    }

    /**
     * The property a message suggests in place of a type change this
     * function doesn't stand in as (REFERENCES-2.2, `valuePropertyFor`).
     */
    static valueProperties = { text: "formula" };

    static adapters = [
        {
            stateVariable: "numericalfs",
            componentType: "curve",
            // Shadow selectedStyle so the adapted curve inherits the
            // function's per-component lineStyle/lineWidth overrides.
            stateVariablesToShadow: [
                "label",
                "labelHasLatex",
                "labelWrittenAt",
                "selectedStyle",
            ],
        },
        {
            stateVariable: "formula",
            componentType: "math",
            stateVariablesToShadow: Object.keys(
                returnNumberDisplayStateVariableDefinitions(),
            ),
        },
    ];
}

function calculateInterpolationPoints({ dependencyValues, numerics }) {
    let pointsWithX = [];
    let pointsWithoutX = [];
    let diagnostics = [];

    let allPoints = {
        maximum: dependencyValues.prescribedMaxima,
        minimum: dependencyValues.prescribedMinima,
        extremum: dependencyValues.prescribedExtrema,
        point: dependencyValues.prescribedPoints,
    };

    for (let type in allPoints) {
        for (let point of allPoints[type]) {
            let x = null,
                y = null,
                slope = null;
            if (point.x !== null) {
                x = point.x.evaluate_to_constant();
                if (!Number.isFinite(x)) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0040",
                            args: { type },
                        }),
                    );
                    continue;
                }
            }
            if (point.y !== null) {
                y = point.y.evaluate_to_constant();
                if (!Number.isFinite(y)) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0040",
                            args: { type },
                        }),
                    );
                    continue;
                }
            }
            if (point.slope !== null && point.slope !== undefined) {
                slope = point.slope.evaluate_to_constant();
                if (!Number.isFinite(slope)) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0040",
                            args: { type: "slope" },
                        }),
                    );
                    slope = null;
                }
            }
            if (x === null) {
                if (y === null) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0041",
                            args: { type },
                        }),
                    );
                    continue;
                }
                pointsWithoutX.push({
                    type: type,
                    y: y,
                    slope: slope,
                });
            } else {
                pointsWithX.push({
                    type: type,
                    x: x,
                    y: y,
                    slope: slope,
                });
            }
        }
    }

    pointsWithX.sort((a, b) => a.x - b.x);
    pointsWithoutX.sort((a, b) => a.y - b.y);

    // don't allow multiple points with same x or very close x
    let xPrev = -Infinity;
    let eps = numerics.eps;
    for (let ind = 0; ind < pointsWithX.length; ind++) {
        let p = pointsWithX[ind];
        if (p.x <= xPrev + eps) {
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0042",
                }),
            );
            return {
                setValue: { interpolationPoints: null },
                diagnostics,
            };
        }
        xPrev = p.x;
    }

    let xscale = dependencyValues.xScale;
    let yscale = dependencyValues.yScale;

    xPrev = undefined;
    let yPrev, typePrev;
    let interpolationPoints = [];

    let pNext = pointsWithX[0];
    for (let ind = 0; ind < pointsWithX.length; ind++) {
        let p = pNext;
        pNext = pointsWithX[ind + 1];
        let newPoint = addPointWithX({
            p,
            pNext,
            typePrev,
            xPrev,
            yPrev,
        });

        typePrev = newPoint.type;
        xPrev = newPoint.x;
        yPrev = newPoint.y;
    }

    // flag if next point will be first point added
    let firstPoint = false;
    if (pointsWithX.length === 0) {
        firstPoint = true;
    }

    // if points without X remain, keep adding with spacing of 2*xscale
    while (pointsWithoutX.length > 0) {
        // see if can find a point that can be added without any intermediates
        let findMatch;
        if (typePrev === undefined) {
            findMatch = getPointWithoutX({
                allowedTypes: ["maximum", "minimum", "extremum"],
                comparison: "atLeast",
                value: -Infinity,
            });
        } else if (typePrev === "maximum") {
            findMatch = getPointWithoutX({
                allowedTypes: ["minimum", "extremum"],
                comparison: "atMost",
                value: yPrev - yscale,
            });
        } else if (typePrev === "minimum") {
            findMatch = getPointWithoutX({
                allowedTypes: ["maximum", "extremum"],
                comparison: "atLeast",
                value: yPrev + yscale,
            });
        } else if (typePrev === "point") {
            findMatch = getPointWithoutX({
                allowedTypes: ["maximum", "extremum"],
                comparison: "atLeast",
                value: yPrev + yscale,
            });
            if (findMatch.success !== true) {
                findMatch = getPointWithoutX({
                    allowedTypes: ["minimum", "extremum"],
                    comparison: "atMost",
                    value: yPrev - yscale,
                });
            }
        }

        let p;
        if (findMatch.success === true) {
            p = findMatch.point;
            pointsWithoutX.splice(findMatch.ind, 1);
            if (firstPoint) {
                p.x = 0;
                firstPoint = false;
            } else {
                p.x = xPrev + xscale;
            }
        } else {
            p = pointsWithoutX.pop();
            if (firstPoint) {
                p.x = 0;
                firstPoint = false;
            } else {
                // make scale larger, as know will need to add extra point
                p.x = xPrev + 2 * xscale;
            }
        }

        let newPoint = addPointWithX({
            p,
            typePrev,
            xPrev,
            yPrev,
        });

        typePrev = newPoint.type;
        xPrev = newPoint.x;
        yPrev = newPoint.y;
    }

    // used all prescribed point
    // now, add points at beginning and end to extrapolate

    // if not points prescribed, create a point through origin
    // which will make f be the constant function 0
    if (interpolationPoints.length === 0) {
        interpolationPoints.push({
            type: "point",
            x: 0,
            y: 0,
            slope: 0,
        });
    }

    firstPoint = interpolationPoints[0];
    if (firstPoint.type === "maximum") {
        // add point before maximum, xscale to left and yscale below
        // and set slope so ends with parabola
        let newPoint = {
            type: "point",
            x: firstPoint.x - xscale,
            y: firstPoint.y - yscale,
            slope: (2 * yscale) / xscale,
        };
        interpolationPoints.splice(0, 0, newPoint);
    } else if (firstPoint.type === "minimum") {
        // add point before minimum, xscale to left and yscale above
        // and set slope so ends with parabola
        let newPoint = {
            type: "point",
            x: firstPoint.x - xscale,
            y: firstPoint.y + yscale,
            slope: (-2 * yscale) / xscale,
        };
        interpolationPoints.splice(0, 0, newPoint);
    } else if (firstPoint.type === "point") {
        if (interpolationPoints.length === 1) {
            // if point is only point and slope isn't defined, set slope to zero
            if (firstPoint.slope === null) {
                firstPoint.slope = 0;
            }
        } else {
            let nextPoint = interpolationPoints[1];
            let secantslope =
                (nextPoint.y - firstPoint.y) / (nextPoint.x - firstPoint.x);
            if (nextPoint.type === "maximum" || nextPoint.type === "minimum") {
                if (firstPoint.slope === null) {
                    // set slope so ends with parabola
                    firstPoint.slope = 2 * secantslope;
                }
            } else {
                // two points in a row
                if (interpolationPoints.length === 2) {
                    // only two points, make slope for a line if slope isn't determined
                    if (firstPoint.slope === null) {
                        firstPoint.slope = secantslope;
                    }
                } else {
                    // if slope of next point isn't defined
                    // set next point slope according to monotonic formula
                    if (nextPoint.slope === null) {
                        nextPoint.slope = monotonicSlope({
                            point: nextPoint,
                            prevPoint: firstPoint,
                            nextPoint: interpolationPoints[2],
                        });
                    }

                    // if firstPoint slope is null
                    // fit a quadratic from firstPoint to nextPoint
                    // with slope matching that of nextPoint
                    // Calculate resulting slope at firstPoint
                    if (firstPoint.slope === null) {
                        firstPoint.slope =
                            (2 * (firstPoint.y - nextPoint.y)) /
                                (firstPoint.x - nextPoint.x) -
                            nextPoint.slope;
                    }
                }

                // add another point in line with slope that extrapolates as a line
                let newPoint = {
                    x: firstPoint.x - xscale,
                    y: firstPoint.y - xscale * firstPoint.slope,
                    slope: firstPoint.slope,
                };
                interpolationPoints.splice(0, 0, newPoint);
                // extapolateLinearBeginning = true;
            }
        }
    }

    let lastPoint = interpolationPoints[interpolationPoints.length - 1];
    if (lastPoint.type === "maximum") {
        // add point after maximum, xscale to right and yscale below
        // and set slope so ends with parabola
        let newPoint = {
            type: "point",
            x: lastPoint.x + xscale,
            y: lastPoint.y - yscale,
            slope: (-2 * yscale) / xscale,
        };
        interpolationPoints.push(newPoint);
    } else if (lastPoint.type === "minimum") {
        // add point after minimum, xscale to right and yscale above
        // and set slope so ends with parabola
        let newPoint = {
            type: "point",
            x: lastPoint.x + xscale,
            y: lastPoint.y + yscale,
            slope: (2 * yscale) / xscale,
        };
        interpolationPoints.push(newPoint);
    } else if (lastPoint.type === "point") {
        if (interpolationPoints.length === 1) {
            // if point is only point
            // add a second point so that get a line
            let newPoint = {
                type: "point",
                x: lastPoint.x + xscale,
                y: lastPoint.y + firstPoint.slope * xscale,
                slope: firstPoint.slope,
            };
            interpolationPoints.push(newPoint);
        } else {
            let prevPoint = interpolationPoints[interpolationPoints.length - 2];
            let secantslope =
                (prevPoint.y - lastPoint.y) / (prevPoint.x - lastPoint.x);
            if (prevPoint.type === "maximum" || prevPoint.type === "minimum") {
                // if slope not defined
                // set slope so ends with parabola
                if (lastPoint.slope === null) {
                    lastPoint.slope = 2 * secantslope;
                }
            } else {
                // two points in a row
                if (interpolationPoints.length === 2) {
                    // only two points, make a line if slope not defined
                    if (lastPoint.slope === null) {
                        lastPoint.slope = secantslope;
                    }
                } else {
                    // if previous point slope is null
                    // set previous point slope according to monotonic formula
                    if (prevPoint.slope === null) {
                        prevPoint.slope = monotonicSlope({
                            point: prevPoint,
                            prevPoint:
                                interpolationPoints[
                                    interpolationPoints.length - 3
                                ],
                            nextPoint: lastPoint,
                        });
                    }
                    // if lastPoint slope is null
                    // fit a quadratic from prevPoint to lastPoint
                    // with slope matching that of prevPoint
                    // Calculate resulting slope at lastPoint
                    if (lastPoint.slope === null) {
                        lastPoint.slope =
                            (2 * (prevPoint.y - lastPoint.y)) /
                                (prevPoint.x - lastPoint.x) -
                            prevPoint.slope;
                    }
                }

                // add another point in line with slope that extrapolates as a line
                let newPoint = {
                    x: lastPoint.x + xscale,
                    y: lastPoint.y + xscale * lastPoint.slope,
                    slope: lastPoint.slope,
                };
                interpolationPoints.push(newPoint);
            }
        }
    }

    // for any interpolation points whose slope are not given
    // use slope from monotonic cubic interpolation
    for (let ind = 1; ind < interpolationPoints.length - 1; ind++) {
        let point = interpolationPoints[ind];
        if (point.slope === null) {
            point.slope = monotonicSlope({
                point: point,
                prevPoint: interpolationPoints[ind - 1],
                nextPoint: interpolationPoints[ind + 1],
            });
        }
    }

    return { setValue: { interpolationPoints }, diagnostics };

    function monotonicSlope({ point, prevPoint, nextPoint }) {
        // monotonic cubic interpolation formula from
        // Steffens, Astron. Astrophys. 239:443 (1990)

        let dx1 = point.x - prevPoint.x;
        let dx2 = nextPoint.x - point.x;
        let dy1 = point.y - prevPoint.y;
        let dy2 = nextPoint.y - point.y;
        let s1 = dy1 / dx1;
        let s2 = dy2 / dx2;
        let p1 = (s1 * dx2 + s2 * dx1) / (dx1 + dx2);

        let slope =
            (Math.sign(s1) + Math.sign(s2)) *
            Math.min(Math.abs(s1), Math.abs(s2), 0.5 * Math.abs(p1));

        return slope;
    }

    function addPointWithX({ p, pNext, typePrev, xPrev, yPrev }) {
        let yNext;
        if (pNext !== undefined) {
            yNext = pNext.y;
        }
        if (p.type === "maximum") {
            return addMaximum({
                x: p.x,
                y: p.y,
                typePrev,
                xPrev,
                yPrev,
                yNext,
                pNext,
            });
        } else if (p.type === "minimum") {
            return addMinimum({
                x: p.x,
                y: p.y,
                typePrev,
                xPrev,
                yPrev,
                yNext,
                pNext,
            });
        } else if (p.type === "extremum") {
            let typeNext; // used only if there isn't a point before

            if (typePrev === undefined) {
                // nothing followed by extremum
                if (pNext === undefined) {
                    // if nothing on either side, treat as a maximum
                    return addMaximum({
                        x: p.x,
                        y: p.y,
                        typePrev,
                        xPrev,
                        yPrev,
                        yNext,
                        pNext,
                    });
                }
                // set typeNext so following logic can test if this is the first point
                typeNext = pNext.type;
            }

            if (typePrev === "maximum" || typeNext === "maximum") {
                // maximum followed by extremum (or preceeded by in case this is first point)
                if (p.y !== null && p.y > yPrev - yscale) {
                    // treat extremum as maximum,
                    // as would need two extra points if it were a minimum
                    return addMaximum({
                        x: p.x,
                        y: p.y,
                        typePrev,
                        xPrev,
                        yPrev,
                        yNext,
                        pNext,
                    });
                } else if (
                    typeNext !== undefined &&
                    p.y !== null &&
                    p.y > pNext.y - yscale
                ) {
                    // case where this is first point
                    // treat extremum as maximum,
                    // as would need two extra points if it were a minimum
                    return addMaximum({
                        x: p.x,
                        y: p.y,
                        typePrev,
                        xPrev,
                        yPrev,
                        yNext,
                        pNext,
                    });
                } else {
                    // treat extremum as a minimum
                    return addMinimum({
                        x: p.x,
                        y: p.y,
                        typePrev,
                        xPrev,
                        yPrev,
                        yNext,
                        pNext,
                    });
                }
            } else if (typePrev === "minimum" || typeNext === "minimum") {
                // minimum followed by extremum (or preceeded by in case this is first point)
                if (p.y !== null && p.y < yPrev + yscale) {
                    // treat extremum as minimum,
                    // as would need two extra points if it were a maximum
                    return addMinimum({
                        x: p.x,
                        y: p.y,
                        typePrev,
                        xPrev,
                        yPrev,
                        yNext,
                        pNext,
                    });
                } else if (
                    typeNext !== undefined &&
                    p.y !== null &&
                    p.y > pNext.y + yscale
                ) {
                    // case where this is first point
                    // treat extremum as minimum,
                    // as would need two extra points if it were a maximum
                    return addMinimum({
                        x: p.x,
                        y: p.y,
                        typePrev,
                        xPrev,
                        yPrev,
                        yNext,
                        pNext,
                    });
                } else {
                    return addMaximum({
                        x: p.x,
                        y: p.y,
                        typePrev,
                        xPrev,
                        yPrev,
                        yNext,
                        pNext,
                    });
                }
            } else if (typePrev === "point" || typeNext === "point") {
                // point followed by extremum (or preceeded by in case this is first point)
                let treatAs = "maximum";
                if (
                    p.y === null &&
                    pNext !== undefined &&
                    pNext.type === maximum
                ) {
                    treatAs = "minimum";
                } else if (p.y !== null && p.y <= yPrev - yscale) {
                    treatAs = "minimum";
                } else if (
                    typeNext !== undefined &&
                    p.y !== null &&
                    p.y >= pNext.y - yscale
                ) {
                    treatAs = "minimum";
                }
                if (treatAs === "minimum") {
                    return addMinimum({
                        x: p.x,
                        y: p.y,
                        typePrev,
                        xPrev,
                        yPrev,
                        yNext,
                        pNext,
                    });
                } else {
                    return addMaximum({
                        x: p.x,
                        y: p.y,
                        typePrev,
                        xPrev,
                        yPrev,
                        yNext,
                        pNext,
                    });
                }
            } else {
                // must be first point that is followed by an extremum
                if (p.y !== null && p.y < pNext.y - yscale) {
                    return addMinimum({
                        x: p.x,
                        y: p.y,
                        typePrev,
                        xPrev,
                        yPrev,
                        yNext,
                        pNext,
                    });
                } else {
                    return addMaximum({
                        x: p.x,
                        y: p.y,
                        typePrev,
                        xPrev,
                        yPrev,
                        yNext,
                        pNext,
                    });
                }
            }
        } else if (p.type === "point") {
            return addPoint({
                x: p.x,
                y: p.y,
                slope: p.slope,
                typePrev,
                xPrev,
                yPrev,
                yNext,
                pNext,
            });
        }
    }

    function addMaximum({ x, y, typePrev, xPrev, yPrev, yNext, pNext }) {
        if (typePrev === undefined) {
            // nothing followed by maximum
            if (y === null) {
                // check if there is a point to the right
                if (yNext === undefined) {
                    y = 0;
                } else if (pNext.type === "maximum") {
                    y = yNext;
                } else {
                    y = yNext + yscale;
                }
            }
        } else if (typePrev === "maximum") {
            // maximum followed by maximum
            if (y === null) {
                // check if there is a point to the right
                if (yNext === undefined) {
                    y = yPrev;
                } else if (pNext.type === "maximum") {
                    y = Math.max(yPrev, yNext);
                } else {
                    y = Math.max(yPrev, yNext + yscale);
                }
            }
            // need to put a minimum betwee'n the two max's
            // with y at least yscale below both
            let yMin = Math.min(yPrev, y) - yscale;
            let xNew = (x + xPrev) / 2;
            let yNew,
                typeNew,
                slopeNew = null;
            // see if can find a min or extremum that didn't have x specified
            let results = getPointWithoutX({
                allowedTypes: ["minimum", "extremum"],
                comparison: "atMost",
                value: yMin,
            });
            if (results.success === true) {
                typeNew = "minimum"; // treat as minimum even if was extremum
                yNew = results.point.y;
                pointsWithoutX.splice(results.ind, 1);
                slopeNew = 0;
            } else {
                typeNew = "point";
                yNew = yMin;
            }
            interpolationPoints.push({
                type: typeNew,
                x: xNew,
                y: yNew,
                slope: slopeNew,
            });
        } else if (typePrev === "minimum") {
            // minimum followed by maximum
            if (y === null) {
                // check if there is a point to the right
                if (yNext === undefined) {
                    y = yPrev + yscale;
                } else if (pNext.type === "maximum") {
                    y = Math.max(yPrev + yscale, yNext);
                } else {
                    y = Math.max(yPrev, yNext) + yscale;
                }
            } else {
                // have maximum with y defined
                if (y < yPrev + yscale) {
                    // minimum followed by a maximum that is lower
                    // (or at least not much higher) than the minimum
                    // to make both points have neighbors that are sufficiently different
                    // add two points between them
                    // - the first with height >= yPrev + yscale (to make the minimum obvious)
                    // - the second with height <= y - yscale (to make the maximum obvious)
                    let xs = [(2 * xPrev + x) / 3, (xPrev + 2 * x) / 3];
                    let findValues = [yPrev + yscale, y - yscale];
                    let findComparisons = ["atLeast", "atMost"];
                    let findTypes = [
                        ["maximum", "extremum"],
                        ["minimum", "extremum"],
                    ];
                    for (let newPointNum = 0; newPointNum < 2; newPointNum++) {
                        let xNew = xs[newPointNum];
                        let yNew,
                            typeNew,
                            slopeNew = null;
                        // attempt to find an unused point that meets criteria
                        let results = getPointWithoutX({
                            allowedTypes: findTypes[newPointNum],
                            comparison: findComparisons[newPointNum],
                            value: findValues[newPointNum],
                        });
                        if (results.success === true) {
                            typeNew = findTypes[newPointNum][0]; // treat as min/max even if was extremum
                            yNew = results.point.y;
                            pointsWithoutX.splice(results.ind, 1);
                            slopeNew = 0;
                        } else {
                            typeNew = "point";
                            yNew = findValues[newPointNum];
                            slopeNew = null;
                        }
                        interpolationPoints.push({
                            type: typeNew,
                            x: xNew,
                            y: yNew,
                            slope: slopeNew,
                        });
                    }
                }
            }
        } else if (typePrev === "point") {
            // point followed by maximum
            if (y === null) {
                // check if there is a point to the right
                if (yNext === undefined) {
                    y = yPrev + yscale;
                } else if (pNext.type === "maximum") {
                    y = Math.max(yPrev + yscale, yNext);
                } else {
                    y = Math.max(yPrev, yNext) + yscale;
                }
            } else {
                // have maximum with y defined
                if (y < yPrev + yscale) {
                    // need to add a point to the left at least as low as y-yscale
                    let xNew = (x + xPrev) / 2;
                    let yNew,
                        typeNew,
                        slopeNew = null;
                    // see if can find a min or extremum that didn't have x specified
                    let results = getPointWithoutX({
                        allowedTypes: ["minimum", "extremum"],
                        comparison: "atMost",
                        value: y - yscale,
                    });
                    if (results.success === true) {
                        typeNew = "minimum"; // treat as minimum even if was extremum
                        yNew = results.point.y;
                        pointsWithoutX.splice(results.ind, 1);
                        slopeNew = 0;
                    } else {
                        typeNew = "point";
                        yNew = y - yscale;
                    }
                    interpolationPoints.push({
                        type: typeNew,
                        x: xNew,
                        y: yNew,
                        slope: slopeNew,
                    });
                }
            }
        }

        let newMaximum = {
            type: "maximum",
            x: x,
            y: y,
            slope: 0,
        };
        interpolationPoints.push(newMaximum);
        return newMaximum;
    }

    function addMinimum({ x, y, typePrev, xPrev, yPrev, yNext, pNext }) {
        if (typePrev === undefined) {
            // nothing followed by minimum
            if (y === null) {
                // check if there is a point to the right
                if (yNext === undefined) {
                    y = 0;
                } else if (pNext.type === "minimum") {
                    y = yNext;
                } else {
                    y = yNext - yscale;
                }
            }
        } else if (typePrev === "maximum") {
            // maximum followed by minimum
            if (y === null) {
                // check if there is a point to the right
                if (yNext === undefined) {
                    y = yPrev - yscale;
                } else if (pNext.type === "minimum") {
                    y = Math.min(yPrev - yscale, yNext);
                } else {
                    y = Math.min(yPrev, yNext) - yscale;
                }
            } else {
                // have minimum with y defined
                if (y > yPrev - yscale) {
                    // maximum followed by a minimum that is higher
                    // (or at least not much lower) than the maximum
                    // to make both points have neighbors that are sufficiently different
                    // add two points between them
                    // - the first with height <= yPrev - yscale (to make the maximum obvious)
                    // - the second with height >= y + yscale (to make the minimum obvious)
                    let xs = [(2 * xPrev + x) / 3, (xPrev + 2 * x) / 3];
                    let findValues = [yPrev - yscale, y + yscale];
                    let findComparisons = ["atMost", "atLeast"];
                    let findTypes = [
                        ["minimum", "extremum"],
                        ["maximum", "extremum"],
                    ];
                    for (let newPointNum = 0; newPointNum < 2; newPointNum++) {
                        let xNew = xs[newPointNum];
                        let yNew,
                            typeNew,
                            slopeNew = null;
                        // attempt to find an unused point that meets criteria
                        let results = getPointWithoutX({
                            allowedTypes: findTypes[newPointNum],
                            comparison: findComparisons[newPointNum],
                            value: findValues[newPointNum],
                        });
                        if (results.success === true) {
                            typeNew = findTypes[newPointNum][0]; // treat as min/max even if was extremum
                            yNew = results.point.y;
                            pointsWithoutX.splice(results.ind, 1);
                            slopeNew = 0;
                        } else {
                            typeNew = "point";
                            yNew = findValues[newPointNum];
                            slopeNew = null;
                        }
                        interpolationPoints.push({
                            type: typeNew,
                            x: xNew,
                            y: yNew,
                            slope: slopeNew,
                        });
                    }
                }
            }
        } else if (typePrev === "minimum") {
            // minimum followed by minimum
            if (y === null) {
                // check if there is a point to the right
                if (yNext === undefined) {
                    y = yPrev;
                } else if (pNext.type === "minimum") {
                    y = Math.min(yPrev, yNext);
                } else {
                    y = Math.min(yPrev, yNext - yscale);
                }
            }
            // need to put a maximum between the two min's
            // with y at least yscale above both
            let yMax = Math.max(yPrev, y) + yscale;
            let xNew = (x + xPrev) / 2;
            let yNew,
                typeNew,
                slopeNew = null;
            // see if can find a min or extremum that didn't have x specified
            let results = getPointWithoutX({
                allowedTypes: ["maximum", "extremum"],
                comparison: "atLeast",
                value: yMax,
            });
            if (results.success === true) {
                typeNew = "maximum"; // treat as maximum even if was extremum
                yNew = results.point.y;
                pointsWithoutX.splice(results.ind, 1);
                slopeNew = 0;
            } else {
                typeNew = "point";
                yNew = yMax;
            }
            interpolationPoints.push({
                type: typeNew,
                x: xNew,
                y: yNew,
                slope: slopeNew,
            });
        } else if (typePrev === "point") {
            // point followed by minimum
            if (y === null) {
                // check if there is a point to the right
                if (yNext === undefined) {
                    y = yPrev - yscale;
                } else if (pNext.type === "minimum") {
                    y = Math.min(yPrev - yscale, yNext);
                } else {
                    y = Math.min(yPrev, yNext) - yscale;
                }
            } else {
                // have minimum with y defined
                if (y > yPrev - yscale) {
                    // need to add a point to the left at least as high as y+yscale
                    let xNew = (x + xPrev) / 2;
                    let yNew,
                        typeNew,
                        slopeNew = null;
                    // see if can find a max or extremum that didn't have x specified
                    let results = getPointWithoutX({
                        allowedTypes: ["maximum", "extremum"],
                        comparison: "atLeast",
                        value: y + yscale,
                    });
                    if (results.success === true) {
                        typeNew = "maximum"; // treat as maximum even if was extremum
                        yNew = results.point.y;
                        pointsWithoutX.splice(results.ind, 1);
                        slopeNew = 0;
                    } else {
                        typeNew = "point";
                        yNew = y + yscale;
                    }
                    interpolationPoints.push({
                        type: typeNew,
                        x: xNew,
                        y: yNew,
                        slope: slopeNew,
                    });
                }
            }
        }

        let newMinimum = {
            type: "minimum",
            x: x,
            y: y,
            slope: 0,
        };
        interpolationPoints.push(newMinimum);
        return newMinimum;
    }

    function addPoint({ x, y, slope, typePrev, xPrev, yPrev, yNext, pNext }) {
        if (typePrev === "maximum") {
            // maximum followed by point

            if (y > yPrev - yscale) {
                // point is too high to make previous maximum sufficiently different
                // Either
                // - find a minimum or extremum with height below min(y,yPrev)-yscale, or
                // - add a point with height yPrev-yscale

                let yMin = Math.min(yPrev, y) - yscale;
                let xNew = (x + xPrev) / 2;
                let yNew,
                    typeNew,
                    slopeNew = null;
                // see if can find a min or extremum that didn't have x specified
                let results = getPointWithoutX({
                    allowedTypes: ["minimum", "extremum"],
                    comparison: "atMost",
                    value: yMin,
                });
                if (results.success === true) {
                    typeNew = "minimum"; // treat as minimum even if was extremum
                    yNew = results.point.y;
                    pointsWithoutX.splice(results.ind, 1);
                    slopeNew = 0;
                } else {
                    typeNew = "point";
                    yNew = yPrev - yscale;
                }
                interpolationPoints.push({
                    type: typeNew,
                    x: xNew,
                    y: yNew,
                    slope: slopeNew,
                });
            }
        } else if (typePrev === "minimum") {
            // minimum followed by point
            if (y < yPrev + yscale) {
                // point is too low to make previous minimum sufficiently different
                // Either
                // - find a maximum or extremum with height above min(y,yPrev)+yscale, or
                // - add a point with height yPrev+yscale

                let yMax = Math.max(yPrev, y) + yscale;
                let xNew = (x + xPrev) / 2;
                let yNew,
                    typeNew,
                    slopeNew = null;
                // see if can find a max or extremum that didn't have x specified
                let results = getPointWithoutX({
                    allowedTypes: ["maximum", "extremum"],
                    comparison: "atLeast",
                    value: yMax,
                });
                if (results.success === true) {
                    typeNew = "maximum"; // treat as maximum even if was extremum
                    yNew = results.point.y;
                    pointsWithoutX.splice(results.ind, 1);
                    slopeNew = 0;
                } else {
                    typeNew = "point";
                    yNew = yPrev + yscale;
                }
                interpolationPoints.push({
                    type: typeNew,
                    x: xNew,
                    y: yNew,
                    slope: slopeNew,
                });
            }
        }

        let newPoint = {
            type: "point",
            x: x,
            y: y,
            slope: slope,
        };
        interpolationPoints.push(newPoint);
        return newPoint;
    }

    function getPointWithoutX({ allowedTypes, comparison, value }) {
        // try to find a function in pointsWithoutX of allowed type
        // whose y value fits the criterion specified by comparison and value
        // comparison must be either "atMost" or "atLeast"

        // since pointsWithoutMax are sort in increasing y value
        // search in reverse order if comparison is atMost
        // that way, find the point that is closest to the criterion
        let inds = [];
        if (comparison === "atMost") {
            inds = Object.keys(pointsWithoutX).reverse();
        } else if (comparison === "atLeast") {
            inds = Object.keys(pointsWithoutX);
        } else {
            return { success: false };
        }

        // prefer first allowed types, so search them in order
        for (let type of allowedTypes) {
            for (let ind of inds) {
                let p = pointsWithoutX[ind];

                if (p.type !== type) {
                    continue;
                }

                if (comparison === "atMost") {
                    if (p.y <= value) {
                        return {
                            success: true,
                            ind: ind,
                            point: p,
                        };
                    }
                } else {
                    if (p.y >= value) {
                        return {
                            success: true,
                            ind: ind,
                            point: p,
                        };
                    }
                }
            }
        }
        return { success: false };
    }
}

function computeSplineParamCoeffs({ dependencyValues }) {
    // Compute coefficients for a cubic polynomial
    //   p(s) = c0 + c1*s + c2*s^2 + c3*s^3
    // such that
    //   p(0) = x1, p(s2) = x2
    // and
    //   p'(0) = t1, p'(s2) = t2
    let initCubicPoly = function (x1, x2, t1, t2, s2) {
        return [
            x1,
            t1,
            ((-3 * x1) / s2 + (3 * x2) / s2 - 2 * t1 - t2) / s2,
            ((2 * x1) / s2 - (2 * x2) / s2 + t1 + t2) / (s2 * s2),
        ];
    };

    let interpolationPoints = dependencyValues.interpolationPoints;

    if (interpolationPoints === null) {
        return {
            setValue: {
                xs: null,
                coeffs: null,
            },
        };
    }

    let coeffs = [];
    let xs = [];

    let p0;
    let p1 = interpolationPoints[0];
    xs.push(p1.x);
    for (let ind = 1; ind < interpolationPoints.length; ind++) {
        p0 = p1;
        p1 = interpolationPoints[ind];
        let c = initCubicPoly(p0.y, p1.y, p0.slope, p1.slope, p1.x - p0.x);

        // if nearly have quadratic or linear, except for roundoff error,
        // make exactly quadratic or linear
        if (
            Math.abs(c[3]) <
            1e-14 * Math.max(Math.abs(c[0]), Math.abs(c[1]), Math.abs(c[2]))
        ) {
            c[3] = 0;
            if (
                Math.abs(c[2]) <
                1e-14 * Math.max(Math.abs(c[0]), Math.abs(c[1]))
            ) {
                c[2] = 0;
            }
        }
        coeffs.push(c);

        xs.push(p1.x);
    }

    return {
        setValue: {
            xs,
            coeffs,
        },
    };
}
