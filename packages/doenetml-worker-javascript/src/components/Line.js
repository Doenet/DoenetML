import GraphicalComponent from "./abstract/GraphicalComponent";
import me from "math-expressions";
import {
    convertValueToMathExpression,
    returnGraphicalStyleDescriptionDefinitions,
    returnTextStyleDescriptionDefinitions,
} from "@doenet/utils";
import {
    buildNumberDisplayParameters,
    returnNumberDisplayAttributeComponentShadowing,
    returnNumberDisplayAttributes,
    returnNumberDisplayStateVariableDefinitions,
} from "../utils/numberDisplay";
import { returnLineFamilyLabelPositionAttribute } from "../utils/graphicalLabels";
import { allFinite } from "../utils/graphical";
import { returnWrapNonLabelsDescriptionsSugarFunction } from "../utils/label";
import {
    evaluateToNumber,
    returnNVariables,
    roundForDisplay,
} from "../utils/math";
import { codedDiagnostic } from "../utils/diagnostics";
import { levelFromSource } from "../utils/decidedByDoenetML";

export default class Line extends GraphicalComponent {
    static missingWhenEntriesMissing = ["through"];
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            moveLine: this.moveLine.bind(this),
            switchLine: this.switchLine.bind(this),
            lineClicked: this.lineClicked.bind(this),
            lineFocused: this.lineFocused.bind(this),
        });
    }
    static componentType = "line";
    // Drawn as text outside a graph, in its container's text color
    // (INHERITANCE-1.5).
    static drawnAsTextOutsideGraph = true;
    static styleOverrideCategories = ["line"];

    static componentDocs = {
        summary: "A line through two points or defined by an equation",
    };
    static canBeInList = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.draggable = {
            description: "Whether the line can be dragged on a graph.",
            createComponentOfType: "boolean",
            createStateVariable: "draggable",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };

        attributes.equation = {
            createComponentOfType: "math",
            description: "Implicit equation defining the line.",
        };
        attributes.through = {
            createComponentOfType: "pointList",
            description: "Points the line passes through.",
        };
        attributes.slope = {
            createComponentOfType: "number",
            description: "Slope of the line.",
        };
        attributes.perpendicularTo = {
            createComponentOfType: "_directionComponent",
            description:
                "Direction the line should be perpendicular to (e.g. another line or vector).",
        };
        attributes.parallelTo = {
            createComponentOfType: "_directionComponent",
            description:
                "Direction the line should be parallel to (e.g. another line or vector).",
        };

        attributes.variables = {
            createComponentOfType: "_variableNameList",
            description: "Names of the variables used in the line equation.",
        };

        Object.assign(attributes, returnNumberDisplayAttributes());

        attributes.labelPosition = returnLineFamilyLabelPositionAttribute();

        return attributes;
    }

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["math", "number", "string"];

    static returnSugarInstructions() {
        let sugarInstructions = super.returnSugarInstructions();

        sugarInstructions.push({
            replacementFunction: returnWrapNonLabelsDescriptionsSugarFunction({
                wrappingComponentType: "math",
                createAttributeOfType: "equation",
            }),
        });
        return sugarInstructions;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnNumberDisplayStateVariableDefinitions(),
        );

        let styleDescriptionDefinitions =
            returnTextStyleDescriptionDefinitions();
        Object.assign(stateVariableDefinitions, styleDescriptionDefinitions);

        Object.assign(
            stateVariableDefinitions,
            returnGraphicalStyleDescriptionDefinitions({
                kind: "stroke",
                noun: "line",
            }),
        );

        stateVariableDefinitions.numDimensions = {
            description: "Number of dimensions the line lives in.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            stateVariablesDeterminingDependencies: ["equationIdentity"],
            returnDependencies: function ({ stateValues }) {
                if (stateValues.equationIdentity === null) {
                    return {
                        throughAttr: {
                            dependencyType: "attributeComponent",
                            attributeName: "through",
                            variableNames: ["numDimensions"],
                        },
                        parallelToAttr: {
                            dependencyType: "attributeComponent",
                            attributeName: "parallelTo",
                            variableNames: ["numDimensions"],
                        },
                        perpendicularToAttr: {
                            dependencyType: "attributeComponent",
                            attributeName: "perpendicularTo",
                            variableNames: ["numDimensions"],
                        },
                    };
                } else {
                    return {
                        equation: {
                            dependencyType: "attributeComponent",
                            attributeName: "equation",
                        },
                    };
                }
            },
            definition: function ({ dependencyValues, changes }) {
                // console.log(`definition of numDimensions of ${componentIdx}`)
                // console.log(dependencyValues)
                // console.log(changes)

                // if have an equation, we must be 2D
                // (Haven't implemented a line in 3D determined by 2 equations)
                if (dependencyValues.equation) {
                    if (
                        changes.equation &&
                        changes.equation.componentIdentitiesChanged
                    ) {
                        return {
                            setValue: { numDimensions: 2 },
                            checkForActualChange: { numDimensions: true },
                        };
                    } else {
                        return { noChanges: ["numDimensions"] };
                    }
                } else {
                    if (dependencyValues.throughAttr) {
                        let numDimensions =
                            dependencyValues.throughAttr.stateValues
                                .numDimensions;
                        return {
                            setValue: { numDimensions },
                            checkForActualChange: { numDimensions: true },
                        };
                    } else if (dependencyValues.parallelToAttr) {
                        let numDimensions =
                            dependencyValues.parallelToAttr.stateValues
                                .numDimensions;
                        return {
                            setValue: { numDimensions },
                            checkForActualChange: { numDimensions: true },
                        };
                    } else if (dependencyValues.perpendicularToAttr) {
                        let numDimensions =
                            dependencyValues.perpendicularToAttr.stateValues
                                .numDimensions;
                        return {
                            setValue: { numDimensions },
                            checkForActualChange: { numDimensions: true },
                        };
                    } else {
                        // line through zero points
                        return { setValue: { numDimensions: 2 } };
                    }
                }
            },
        };

        stateVariableDefinitions.numPointsPrescribed = {
            returnDependencies: () => ({
                throughAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "through",
                    variableNames: ["numPoints"],
                },
            }),
            definition: function ({ dependencyValues }) {
                if (dependencyValues.throughAttr === null) {
                    return { setValue: { numPointsPrescribed: 0 } };
                } else {
                    return {
                        setValue: {
                            numPointsPrescribed:
                                dependencyValues.throughAttr.stateValues
                                    .numPoints,
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.basedOnSlope = {
            returnDependencies: () => ({
                slopeAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "slope",
                },
                numPointsPrescribed: {
                    dependencyType: "stateVariable",
                    variableName: "numPointsPrescribed",
                },
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        basedOnSlope:
                            dependencyValues.numPointsPrescribed < 2 &&
                            dependencyValues.slopeAttr !== null &&
                            dependencyValues.numDimensions === 2,
                    },
                };
            },
        };

        // when the second point is determined by slope, parallelTo, or perpendicularTo
        // distForSecondPt is the (signed) distance from first point to second point
        stateVariableDefinitions.distForSecondPt = {
            defaultValue: 1,
            hasEssential: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    distForSecondPt: true,
                },
            }),
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "distForSecondPt",
                            value: desiredStateVariableValues.distForSecondPt,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.basedOnParallel = {
            returnDependencies: () => ({
                parallelToAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "parallelTo",
                    variableNames: ["numDimensions"],
                },
                numPointsPrescribed: {
                    dependencyType: "stateVariable",
                    variableName: "numPointsPrescribed",
                },
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
                basedOnSlope: {
                    dependencyType: "stateVariable",
                    variableName: "basedOnSlope",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        basedOnParallel:
                            !dependencyValues.basedOnSlope &&
                            dependencyValues.numPointsPrescribed < 2 &&
                            dependencyValues.parallelToAttr?.stateValues
                                .numDimensions ===
                                dependencyValues.numDimensions,
                    },
                };
            },
        };

        stateVariableDefinitions.basedOnPerpendicular = {
            returnDependencies: () => ({
                perpendicularToAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "perpendicularTo",
                    variableNames: ["numDimensions"],
                },
                numPointsPrescribed: {
                    dependencyType: "stateVariable",
                    variableName: "numPointsPrescribed",
                },
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
                basedOnSlope: {
                    dependencyType: "stateVariable",
                    variableName: "basedOnSlope",
                },
                basedOnParallel: {
                    dependencyType: "stateVariable",
                    variableName: "basedOnParallel",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        basedOnPerpendicular:
                            !dependencyValues.basedOnSlope &&
                            !dependencyValues.basedOnParallel &&
                            dependencyValues.numPointsPrescribed < 2 &&
                            dependencyValues.perpendicularToAttr?.stateValues
                                .numDimensions === 2 &&
                            dependencyValues.numDimensions === 2,
                    },
                };
            },
        };

        stateVariableDefinitions.variables = {
            description: "Variable names used in the line's equation.",
            isArray: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "_variableName",
            },
            entryPrefixes: ["var"],
            returnArraySizeDependencies: () => ({
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numDimensions];
            },
            returnArrayDependenciesByKey() {
                let globalDependencies = {
                    variables: {
                        dependencyType: "attributeComponent",
                        attributeName: "variables",
                        variableNames: ["variables"],
                    },
                };

                return { globalDependencies };
            },
            arrayDefinitionByKey({ globalDependencyValues, arraySize }) {
                let variablesSpecified = [];
                if (globalDependencyValues.variables !== null) {
                    variablesSpecified =
                        globalDependencyValues.variables.stateValues.variables;
                }

                return {
                    setValue: {
                        variables: returnNVariables(
                            arraySize[0],
                            variablesSpecified,
                        ),
                    },
                };
            },
        };

        // we make equation identity be a state variable
        // as we need a state variable to determine other dependencies
        // using stateVariablesDeterminingDependencies
        stateVariableDefinitions.equationIdentity = {
            returnDependencies: () => ({
                equation: {
                    dependencyType: "attributeComponent",
                    attributeName: "equation",
                },
            }),
            definition: function ({ dependencyValues }) {
                // console.log(`definition of equation child for ${componentIdx}`)
                // console.log(dependencyValues);

                if (dependencyValues.equation !== null) {
                    return {
                        setValue: {
                            equationIdentity: dependencyValues.equation,
                        },
                    };
                } else {
                    return { setValue: { equationIdentity: null } };
                }
            },
        };

        stateVariableDefinitions.essentialPoints = {
            isArray: true,
            numDimensions: 2,
            isLocation: true,
            hasEssential: true,
            entryPrefixes: ["essentialPointX", "essentialPoint"],
            set: convertValueToMathExpression,
            defaultValueByArrayKey: (arrayKey) =>
                me.fromAst(arrayKey === "0,0" ? 1 : 0),
            getArrayKeysFromVarName({
                arrayEntryPrefix,
                varEnding,
                arraySize,
            }) {
                if (arrayEntryPrefix === "essentialPointX") {
                    // essentialPointX1_2 is the 2nd component of the first point
                    let indices = varEnding
                        .split("_")
                        .map((x) => Number(x) - 1);
                    if (
                        indices.length === 2 &&
                        indices.every((x, i) => Number.isInteger(x) && x >= 0)
                    ) {
                        if (arraySize) {
                            if (indices.every((x, i) => x < arraySize[i])) {
                                return [String(indices)];
                            } else {
                                return [];
                            }
                        } else {
                            // If not given the array size,
                            // then return the array keys assuming the array is large enough.
                            // Must do this as it is used to determine potential array entries.
                            return [String(indices)];
                        }
                    } else {
                        return [];
                    }
                } else {
                    // essentialPoint3 is all components of the third point

                    let pointInd = Number(varEnding) - 1;
                    if (!(Number.isInteger(pointInd) && pointInd >= 0)) {
                        return [];
                    }

                    if (!arraySize) {
                        // If don't have array size, we just need to determine if it is a potential entry.
                        // Return the first entry assuming array is large enough
                        return [pointInd + ",0"];
                    }
                    if (pointInd < arraySize[0]) {
                        // array of "pointInd,i", where i=0, ..., arraySize[1]-1
                        return Array.from(
                            Array(arraySize[1]),
                            (_, i) => pointInd + "," + i,
                        );
                    } else {
                        return [];
                    }
                }
            },
            returnArraySizeDependencies: () => ({
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [2, dependencyValues.numDimensions];
            },
            returnArrayDependenciesByKey: () => ({}),
            arrayDefinitionByKey({ arrayKeys }) {
                let essentialPoints = {};
                for (let arrayKey of arrayKeys) {
                    essentialPoints[arrayKey] = true;
                }

                return { useEssentialOrDefaultValue: { essentialPoints } };
            },
            inverseArrayDefinitionByKey({ desiredStateVariableValues }) {
                let instructions = [];

                for (let arrayKey in desiredStateVariableValues.essentialPoints) {
                    instructions.push({
                        setEssentialValue: "essentialPoints",
                        value: {
                            [arrayKey]: convertValueToMathExpression(
                                desiredStateVariableValues.essentialPoints[
                                    arrayKey
                                ],
                            ),
                        },
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.points = {
            public: true,
            description: "Two points the line passes through.",
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
                returnWrappingComponents(prefix) {
                    if (prefix === "pointX") {
                        return [];
                    } else {
                        // point or entire array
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
                    }
                },
            },
            isArray: true,
            numDimensions: 2,
            indexAliases: [[], ["x", "y", "z"]],
            entryPrefixes: ["pointX", "point"],
            returnEntryDimensions: (prefix) => (prefix === "point" ? 1 : 0),
            getArrayKeysFromVarName({
                arrayEntryPrefix,
                varEnding,
                arraySize,
            }) {
                if (arrayEntryPrefix === "pointX") {
                    // pointX1_2 is the 2nd component of the first point
                    let indices = varEnding
                        .split("_")
                        .map((x) => Number(x) - 1);
                    if (
                        indices.length === 2 &&
                        indices.every((x, i) => Number.isInteger(x) && x >= 0)
                    ) {
                        if (arraySize) {
                            if (indices.every((x, i) => x < arraySize[i])) {
                                return [String(indices)];
                            } else {
                                return [];
                            }
                        } else {
                            // If not given the array size,
                            // then return the array keys assuming the array is large enough.
                            // Must do this as it is used to determine potential array entries.
                            return [String(indices)];
                        }
                    } else {
                        return [];
                    }
                } else {
                    // point3 is all components of the third point

                    let pointInd = Number(varEnding) - 1;
                    if (!(Number.isInteger(pointInd) && pointInd >= 0)) {
                        return [];
                    }

                    if (!arraySize) {
                        // If don't have array size, we just need to determine if it is a potential entry.
                        // Return the first entry assuming array is large enough
                        return [pointInd + ",0"];
                    }
                    if (pointInd < arraySize[0]) {
                        // array of "pointInd,i", where i=0, ..., arraySize[1]-1
                        return Array.from(
                            Array(arraySize[1]),
                            (_, i) => pointInd + "," + i,
                        );
                    } else {
                        return [];
                    }
                }
            },
            arrayVarNameFromPropIndex(propIndex, varName) {
                if (varName === "points") {
                    if (propIndex.length === 1) {
                        return "point" + propIndex[0];
                    } else {
                        // if propIndex has additional entries, ignore them
                        return `pointX${propIndex[0]}_${propIndex[1]}`;
                    }
                }
                if (varName.slice(0, 5) === "point") {
                    // could be point or pointX
                    let pointNum = Number(varName.slice(5));
                    if (Number.isInteger(pointNum) && pointNum > 0) {
                        // if propIndex has additional entries, ignore them
                        return `pointX${pointNum}_${propIndex[0]}`;
                    }
                }
                return null;
            },
            stateVariablesDeterminingDependencies: [
                "equationIdentity",
                "numPointsPrescribed",
                "basedOnSlope",
                "basedOnParallel",
                "basedOnPerpendicular",
            ],
            returnArraySizeDependencies: () => ({
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [2, dependencyValues.numDimensions];
            },
            returnArrayDependenciesByKey({ stateValues, arrayKeys }) {
                if (stateValues.equationIdentity === null) {
                    let dependenciesByKey = {};
                    for (let arrayKey of arrayKeys) {
                        let [pointInd, dim] = arrayKey.split(",");
                        let varEnding =
                            Number(pointInd) + 1 + "_" + (Number(dim) + 1);

                        dependenciesByKey[arrayKey] = {
                            through: {
                                dependencyType: "attributeComponent",
                                attributeName: "through",
                                variableNames: ["pointX" + varEnding],
                            },
                        };
                        if (
                            stateValues.basedOnSlope ||
                            stateValues.basedOnParallel ||
                            stateValues.basedOnPerpendicular
                        ) {
                            if (pointInd === "1") {
                                if (stateValues.numPointsPrescribed === 1) {
                                    // need that first prescribed point to calculate second point
                                    dependenciesByKey[
                                        arrayKey
                                    ].through.variableNames.push(
                                        "pointX1_" + (Number(dim) + 1),
                                    );
                                }
                                dependenciesByKey[arrayKey].distForSecondPt = {
                                    dependencyType: "stateVariable",
                                    variableName: "distForSecondPt",
                                };
                                dependenciesByKey[arrayKey].slopeAttr = {
                                    dependencyType: "attributeComponent",
                                    attributeName: "slope",
                                    variableNames: ["value"],
                                };
                                dependenciesByKey[arrayKey].parallelToAttr = {
                                    dependencyType: "attributeComponent",
                                    attributeName: "parallelTo",
                                    variableNames: ["direction"],
                                };
                                dependenciesByKey[
                                    arrayKey
                                ].perpendicularToAttr = {
                                    dependencyType: "attributeComponent",
                                    attributeName: "perpendicularTo",
                                    variableNames: ["direction"],
                                };
                            }
                            if (stateValues.numPointsPrescribed === 0) {
                                // use second essential point so defaults to (0,0)
                                dependenciesByKey[arrayKey].essentialPoint = {
                                    dependencyType: "stateVariable",
                                    variableName:
                                        "essentialPointX2_" + (Number(dim) + 1),
                                };
                            }
                        } else {
                            // not based on slope, parallelTo, or perpendicularTo
                            dependenciesByKey[arrayKey].essentialPoint = {
                                dependencyType: "stateVariable",
                                variableName: "essentialPointX" + varEnding,
                            };
                        }
                    }
                    let globalDependencies = {
                        numPointsPrescribed: {
                            dependencyType: "stateVariable",
                            variableName: "numPointsPrescribed",
                        },
                        numDimensions: {
                            dependencyType: "stateVariable",
                            variableName: "numDimensions",
                        },
                        basedOnSlope: {
                            dependencyType: "stateVariable",
                            variableName: "basedOnSlope",
                        },
                        basedOnParallel: {
                            dependencyType: "stateVariable",
                            variableName: "basedOnParallel",
                        },
                        basedOnPerpendicular: {
                            dependencyType: "stateVariable",
                            variableName: "basedOnPerpendicular",
                        },
                    };
                    return { dependenciesByKey, globalDependencies };
                } else {
                    let globalDependencies = {
                        coeff0: {
                            dependencyType: "stateVariable",
                            variableName: "coeff0",
                        },
                        coeffVar1: {
                            dependencyType: "stateVariable",
                            variableName: "coeffVar1",
                        },
                        coeffVar2: {
                            dependencyType: "stateVariable",
                            variableName: "coeffVar2",
                        },
                        variables: {
                            dependencyType: "stateVariable",
                            variableName: "variables",
                        },
                        lastPointsFromInverting: {
                            dependencyType: "stateVariable",
                            variableName: "lastPointsFromInverting",
                        },
                        // whether the equation is written in the DoenetML,
                        // so one that is not linear is a warning, or comes
                        // from values that can change, so it is an info
                        // (DIAGNOSTICS-2.2)
                        equationDecidedByDoenetML: {
                            dependencyType: "decidedByDoenetML",
                            attributeNames: ["equation", "variables"],
                        },
                    };
                    return { globalDependencies };
                }
            },

            arrayDefinitionByKey({
                globalDependencyValues,
                dependencyValuesByKey,
                arrayKeys,
                arraySize,
            }) {
                // console.log(`array definition of points for ${componentIdx}`)
                // console.log(globalDependencyValues)
                // console.log(dependencyValuesByKey)
                // console.log(arrayKeys)

                if ("coeff0" in globalDependencyValues) {
                    let result = calculatePointsFromCoeffs(
                        globalDependencyValues,
                    );

                    if (!result.success) {
                        let points = {};
                        for (let ind1 = 0; ind1 < arraySize[0]; ind1++) {
                            for (let ind2 = 0; ind2 < arraySize[1]; ind2++) {
                                points[ind1 + "," + ind2] =
                                    me.fromAst("\uff3f");
                            }
                        }
                        // reported while the equation is not linear, under
                        // each key recalculated, as all are set
                        const conditionDiagnosticsByKey = {};
                        for (const arrayKey of arrayKeys) {
                            conditionDiagnosticsByKey[arrayKey] =
                                result.diagnostics ?? [];
                        }
                        return {
                            setValue: { points },
                            conditionDiagnosticsByKey,
                        };
                    } else {
                        return { setValue: { points: result.points } };
                    }
                } else {
                    let points = {};

                    for (let arrayKey of arrayKeys) {
                        let [pointInd, dim] = arrayKey.split(",");
                        let varEnding =
                            Number(pointInd) + 1 + "_" + (Number(dim) + 1);

                        if (
                            dependencyValuesByKey[arrayKey].through !== null &&
                            dependencyValuesByKey[arrayKey].through.stateValues[
                                "pointX" + varEnding
                            ]
                        ) {
                            points[arrayKey] =
                                dependencyValuesByKey[
                                    arrayKey
                                ].through.stateValues["pointX" + varEnding];
                        } else {
                            if (
                                globalDependencyValues.basedOnSlope ||
                                globalDependencyValues.basedOnParallel ||
                                globalDependencyValues.basedOnPerpendicular
                            ) {
                                let point1;
                                if (
                                    globalDependencyValues.numPointsPrescribed ===
                                    1
                                ) {
                                    point1 =
                                        dependencyValuesByKey[arrayKey].through
                                            .stateValues[
                                            "pointX1_" + (Number(dim) + 1)
                                        ];
                                } else {
                                    point1 =
                                        dependencyValuesByKey[arrayKey]
                                            .essentialPoint;
                                }

                                if (pointInd === "0") {
                                    // will get here only if numPointsPrescribed === 0
                                    points[arrayKey] = point1;
                                } else {
                                    if (globalDependencyValues.basedOnSlope) {
                                        // 0 or 1 points prescribed, slope prescribed, and on second point, in 2D
                                        let slope =
                                            dependencyValuesByKey[arrayKey]
                                                .slopeAttr.stateValues.value;

                                        if (
                                            dependencyValuesByKey[arrayKey]
                                                .distForSecondPt === 0
                                        ) {
                                            points[arrayKey] = point1;
                                        } else if (
                                            slope === Infinity ||
                                            slope === -Infinity
                                        ) {
                                            if (dim === "0") {
                                                points[arrayKey] = point1;
                                            } else {
                                                points[arrayKey] = me
                                                    .fromAst([
                                                        "+",
                                                        point1.tree,
                                                        dependencyValuesByKey[
                                                            arrayKey
                                                        ].distForSecondPt *
                                                            Math.sign(slope),
                                                    ])
                                                    .simplify();
                                            }
                                        } else if (Number.isFinite(slope)) {
                                            let theta = Math.atan(slope);
                                            if (dim === "0") {
                                                points[arrayKey] = me
                                                    .fromAst([
                                                        "+",
                                                        point1.tree,
                                                        dependencyValuesByKey[
                                                            arrayKey
                                                        ].distForSecondPt *
                                                            Math.cos(theta),
                                                    ])
                                                    .simplify();
                                            } else {
                                                points[arrayKey] = me
                                                    .fromAst([
                                                        "+",
                                                        point1.tree,
                                                        dependencyValuesByKey[
                                                            arrayKey
                                                        ].distForSecondPt *
                                                            Math.sin(theta),
                                                    ])
                                                    .simplify();
                                            }
                                        } else {
                                            points[arrayKey] =
                                                me.fromAst("\uff3f");
                                        }
                                    } else if (
                                        globalDependencyValues.basedOnParallel
                                    ) {
                                        // 0 or 1 points prescribed, parallelto prescribed, and on second point

                                        // this is a unit vector
                                        let parallelTo = dependencyValuesByKey[
                                            arrayKey
                                        ].parallelToAttr.stateValues.direction.map(
                                            (v) => v.evaluate_to_constant(),
                                        );

                                        if (
                                            dependencyValuesByKey[arrayKey]
                                                .distForSecondPt === 0
                                        ) {
                                            points[arrayKey] = point1;
                                        } else if (
                                            !parallelTo.every(Number.isFinite)
                                        ) {
                                            points[arrayKey] =
                                                me.fromAst("\uff3f");
                                        } else {
                                            points[arrayKey] = me
                                                .fromAst([
                                                    "+",
                                                    point1.tree,
                                                    dependencyValuesByKey[
                                                        arrayKey
                                                    ].distForSecondPt *
                                                        parallelTo[dim],
                                                ])
                                                .simplify();
                                        }
                                    } else {
                                        // 0 or 1 points prescribed, perpendicularto prescribed, and on second point, in 2D
                                        let perpendicularTo =
                                            dependencyValuesByKey[
                                                arrayKey
                                            ].perpendicularToAttr.stateValues.direction.map(
                                                (v) => v.evaluate_to_constant(),
                                            );

                                        if (
                                            dependencyValuesByKey[arrayKey]
                                                .distForSecondPt === 0
                                        ) {
                                            points[arrayKey] = point1;
                                        } else if (
                                            !perpendicularTo.every(
                                                Number.isFinite,
                                            )
                                        ) {
                                            points[arrayKey] =
                                                me.fromAst("\uff3f");
                                        } else {
                                            // this is a unit vector
                                            let parallelTo = [
                                                perpendicularTo[1],
                                                -perpendicularTo[0],
                                            ];

                                            points[arrayKey] = me
                                                .fromAst([
                                                    "+",
                                                    point1.tree,
                                                    dependencyValuesByKey[
                                                        arrayKey
                                                    ].distForSecondPt *
                                                        parallelTo[dim],
                                                ])
                                                .simplify();
                                        }
                                    }
                                }
                            } else {
                                points[arrayKey] =
                                    dependencyValuesByKey[
                                        arrayKey
                                    ].essentialPoint;
                            }
                        }
                    }

                    // console.log(`result of array definition of points of line`)
                    // console.log({points});
                    return { setValue: { points } };
                }
            },
            async inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                globalDependencyValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
                initialChange,
                stateValues,
                workspace,
                arraySize,
            }) {
                // console.log(`inverse array definition of points of line`);
                // console.log(desiredStateVariableValues);
                // console.log(JSON.parse(JSON.stringify(stateValues)))
                // console.log(dependencyValuesByKey);
                // console.log(globalDependencyValues);

                // if not draggable, then disallow initial change
                if (initialChange && !(await stateValues.draggable)) {
                    return { success: false };
                }

                if ("coeff0" in globalDependencyValues) {
                    // dependencies are coeffs

                    if (!workspace.desiredPoints) {
                        workspace.desiredPoints = {};
                    }

                    Object.assign(
                        workspace.desiredPoints,
                        desiredStateVariableValues.points,
                    );

                    let points = await stateValues.points;

                    let point1x, point1y, point2x, point2y;
                    if (workspace.desiredPoints["0,0"]) {
                        point1x = workspace.desiredPoints["0,0"];
                    } else {
                        point1x = points[0][0];
                    }
                    if (workspace.desiredPoints["0,1"]) {
                        point1y = workspace.desiredPoints["0,1"];
                    } else {
                        point1y = points[0][1];
                    }
                    if (workspace.desiredPoints["1,0"]) {
                        point2x = workspace.desiredPoints["1,0"];
                    } else {
                        point2x = points[1][0];
                    }
                    if (workspace.desiredPoints["1,1"]) {
                        point2y = workspace.desiredPoints["1,1"];
                    } else {
                        point2y = points[1][1];
                    }

                    if (
                        typeof point1x.tree === "number" &&
                        typeof point1y.tree === "number" &&
                        typeof point2x.tree === "number" &&
                        typeof point2y.tree === "number"
                    ) {
                        let numericalPoint1 = [point1x.tree, point1y.tree];
                        let numericalPoint2 = [point2x.tree, point2y.tree];

                        let coeffVar1 = numericalPoint1[1] - numericalPoint2[1];
                        let coeffVar2 = numericalPoint2[0] - numericalPoint1[0];
                        let coeff0 =
                            numericalPoint1[0] * numericalPoint2[1] -
                            numericalPoint1[1] * numericalPoint2[0];

                        let sVCoeffVar1 = await stateValues.coeffVar1;
                        let sVCoeffVar2 = await stateValues.coeffVar2;

                        let prodDiff = Math.abs(
                            coeffVar1 * sVCoeffVar2 - sVCoeffVar1 * coeffVar2,
                        );

                        let instructions = [];

                        if (
                            prodDiff <
                            Math.abs(coeffVar1 * sVCoeffVar2) * 1e-12
                        ) {
                            // the slope didn't change, so line was translated
                            // don't change coeffVar1 or coeffVar2, but just coeff0

                            if (coeffVar1 !== 0) {
                                coeff0 *= sVCoeffVar1 / coeffVar1;
                            } else {
                                coeff0 *= sVCoeffVar2 / coeffVar2;
                            }

                            instructions.push({
                                setDependency: "coeff0",
                                desiredValue: coeff0,
                                additionalDependencyValues: {
                                    coeffVar1: sVCoeffVar1,
                                    coeffVar2: sVCoeffVar2,
                                },
                            });
                        } else {
                            instructions.push({
                                setDependency: "coeff0",
                                desiredValue: coeff0,
                                additionalDependencyValues: {
                                    coeffVar1,
                                    coeffVar2,
                                },
                            });
                        }

                        instructions.push({
                            setDependency: "lastPointsFromInverting",
                            desiredValue: [numericalPoint1, numericalPoint2],
                        });

                        return {
                            success: true,
                            instructions,
                        };
                    }

                    let coeffVar1 = point1y.subtract(point2y).simplify();
                    let coeffVar2 = point2x.subtract(point1x).simplify();
                    let coeff0 = point1x
                        .multiply(point2y)
                        .subtract(point1y.multiply(point2x))
                        .simplify();

                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "coeff0",
                                desiredValue: coeff0,
                                additionalDependencyValues: {
                                    coeffVar1,
                                    coeffVar2,
                                },
                            },
                        ],
                    };
                } else {
                    // no coeff0, so must depend on through points

                    let instructions = [];

                    if (
                        globalDependencyValues.basedOnSlope ||
                        globalDependencyValues.basedOnParallel ||
                        globalDependencyValues.basedOnPerpendicular
                    ) {
                        // populate workspace.desiredPoint1 to be eithier values from desiredStateVariableValues.points
                        // or the current value of point1

                        if (!workspace.desiredPoint1) {
                            workspace.desiredPoint1 = [];
                        }
                        for (let dim = 0; dim < arraySize[1]; dim++) {
                            let desiredP1val =
                                desiredStateVariableValues.points["1," + dim];

                            if (desiredP1val) {
                                if (desiredP1val instanceof me.class) {
                                    desiredP1val =
                                        desiredP1val.evaluate_to_constant();
                                }

                                workspace.desiredPoint1[dim] = desiredP1val;
                            } else if (
                                workspace.desiredPoint1[dim] === undefined
                            ) {
                                workspace.desiredPoint1[dim] = (
                                    await stateValues.points
                                )[1][dim].evaluate_to_constant();
                            }
                        }
                    }

                    // process in reverse order so x-coordinate and first point
                    // are processed last and take precedence
                    for (let arrayKey of Object.keys(
                        desiredStateVariableValues.points,
                    ).reverse()) {
                        let [pointInd, dim] = arrayKey.split(",");
                        let varEnding =
                            Number(pointInd) + 1 + "_" + (Number(dim) + 1);

                        if (
                            dependencyValuesByKey[arrayKey].through !== null &&
                            dependencyValuesByKey[arrayKey].through.stateValues[
                                "pointX" + varEnding
                            ]
                        ) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[arrayKey].through,
                                desiredValue:
                                    desiredStateVariableValues.points[arrayKey],
                                variableIndex: 0,
                            });
                        } else if (
                            globalDependencyValues.basedOnSlope ||
                            globalDependencyValues.basedOnParallel ||
                            globalDependencyValues.basedOnPerpendicular
                        ) {
                            if (pointInd === "0") {
                                instructions.push({
                                    setDependency:
                                        dependencyNamesByKey[arrayKey]
                                            .essentialPoint,
                                    desiredValue:
                                        desiredStateVariableValues.points[
                                            arrayKey
                                        ],
                                    variableIndex: 0,
                                });
                            } else {
                                if (
                                    workspace.desiredPoint1.every(
                                        Number.isFinite,
                                    )
                                ) {
                                    let otherPt = (
                                        await stateValues.points
                                    )[0].map((v) => v.evaluate_to_constant());
                                    if (otherPt.every(Number.isFinite)) {
                                        let dx = workspace.desiredPoint1.map(
                                            (v, i) => v - otherPt[i],
                                        );
                                        let distForSecondPt = Math.sqrt(
                                            dx.reduce((a, c) => a + c * c, 0),
                                        );

                                        if (
                                            globalDependencyValues.basedOnSlope &&
                                            dx[0] !== 0
                                        ) {
                                            distForSecondPt *= Math.sign(dx[0]);
                                        }

                                        instructions.push({
                                            setDependency:
                                                dependencyNamesByKey[arrayKey]
                                                    .distForSecondPt,
                                            desiredValue: distForSecondPt,
                                        });
                                        if (
                                            globalDependencyValues.basedOnSlope
                                        ) {
                                            instructions.push({
                                                setDependency:
                                                    dependencyNamesByKey[
                                                        arrayKey
                                                    ].slopeAttr,
                                                desiredValue: dx[1] / dx[0],
                                                variableIndex: 0,
                                            });
                                        } else if (
                                            globalDependencyValues.basedOnParallel
                                        ) {
                                            let unitVect = dx.map(
                                                (v) => v / distForSecondPt,
                                            );

                                            instructions.push({
                                                setDependency:
                                                    dependencyNamesByKey[
                                                        arrayKey
                                                    ].parallelToAttr,
                                                desiredValue: unitVect.map(
                                                    (v) => me.fromAst(v),
                                                ),
                                                variableIndex: 0,
                                            });
                                        } else {
                                            // based on perpendicular
                                            let unitVect = dx.map(
                                                (v) => v / distForSecondPt,
                                            );
                                            instructions.push({
                                                setDependency:
                                                    dependencyNamesByKey[
                                                        arrayKey
                                                    ].perpendicularToAttr,
                                                desiredValue: [
                                                    me.fromAst(-unitVect[1]),
                                                    me.fromAst(unitVect[0]),
                                                ],
                                                variableIndex: 0,
                                            });
                                        }
                                    }
                                }
                            }
                        } else {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[arrayKey]
                                        .essentialPoint,
                                desiredValue:
                                    desiredStateVariableValues.points[arrayKey],
                            });
                        }
                    }

                    return {
                        success: true,
                        instructions,
                    };
                }
            },
        };

        stateVariableDefinitions.equation = {
            public: true,
            description: "The line's equation as a math expression.",
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            stateVariablesDeterminingDependencies: ["equationIdentity"],
            additionalStateVariablesDefined: [
                {
                    variableName: "coeff0",
                    public: true,
                    shadowingInstructions: {
                        createComponentOfType: "math",
                        addAttributeComponentsShadowingStateVariables:
                            returnNumberDisplayAttributeComponentShadowing(),
                    },
                    description:
                        "The constant term in the implicit line equation coeff0 + coeffVar1·x + coeffVar2·y = 0.",
                },
                {
                    variableName: "coeffVar1",
                    public: true,
                    shadowingInstructions: {
                        createComponentOfType: "math",
                        addAttributeComponentsShadowingStateVariables:
                            returnNumberDisplayAttributeComponentShadowing(),
                    },
                    description:
                        "The coefficient of the first variable in the implicit line equation coeff0 + coeffVar1·x + coeffVar2·y = 0.",
                },
                {
                    variableName: "coeffVar2",
                    public: true,
                    shadowingInstructions: {
                        createComponentOfType: "math",
                        addAttributeComponentsShadowingStateVariables:
                            returnNumberDisplayAttributeComponentShadowing(),
                    },
                    description:
                        "The coefficient of the second variable in the implicit line equation coeff0 + coeffVar1·x + coeffVar2·y = 0.",
                },
            ],
            returnDependencies: function ({ stateValues }) {
                let dependencies = {
                    variables: {
                        dependencyType: "stateVariable",
                        variableName: "variables",
                    },
                };
                if (stateValues.equationIdentity === null) {
                    // whether the points are written in the DoenetML, so a
                    // line they don't determine is a warning, or come from
                    // values that can change, so it is an info (DIAGNOSTICS-2.2)
                    dependencies.pointsDecidedByDoenetML = {
                        dependencyType: "decidedByDoenetML",
                        attributeNames: [
                            "through",
                            "slope",
                            "parallelTo",
                            "perpendicularTo",
                            "variables",
                        ],
                    };
                    dependencies.points = {
                        dependencyType: "stateVariable",
                        variableName: "points",
                    };
                    dependencies.numDimensions = {
                        dependencyType: "stateVariable",
                        variableName: "numDimensions",
                    };
                } else {
                    dependencies.equation = {
                        dependencyType: "attributeComponent",
                        attributeName: "equation",
                        variableNames: ["value"],
                    };
                }
                return dependencies;
            },
            definition: function ({ dependencyValues }) {
                // console.log(`definition of equation for ${componentIdx}`)
                // console.log(dependencyValues);

                let variables = dependencyValues.variables;

                let blankMath = me.fromAst("\uff3f");

                if (dependencyValues.equation) {
                    let equation = dependencyValues.equation.stateValues.value;

                    let result = calculateCoeffsFromEquation({
                        equation,
                        variables,
                    });

                    if (!result.success) {
                        return {
                            setValue: {
                                equation,
                                coeff0: blankMath,
                                coeffVar1: blankMath,
                                coeffVar2: blankMath,
                            },
                            sendDiagnostics: result.sendDiagnostics,
                        };
                    }

                    let { coeff0, coeffVar1, coeffVar2 } = result;
                    return {
                        setValue: {
                            equation,
                            coeff0,
                            coeffVar1,
                            coeffVar2,
                        },
                    };
                }

                // have two points
                let numDimens = dependencyValues.numDimensions;

                if (Number.isNaN(numDimens)) {
                    let warning = codedDiagnostic({
                        type: "warning",
                        code: "doenet-w0001",
                    });
                    return {
                        setValue: {
                            equation: blankMath,
                            coeff0: blankMath,
                            coeffVar1: blankMath,
                            coeffVar2: blankMath,
                        },
                        sendDiagnostics: [warning],
                    };
                }

                const levelDecided = dependencyValues.pointsDecidedByDoenetML;

                if (numDimens < 2) {
                    let diagnostic = codedDiagnostic({
                        type: levelFromSource(levelDecided),
                        code: "doenet-w0002",
                    });
                    return {
                        setValue: {
                            equation: blankMath,
                            coeff0: blankMath,
                            coeffVar1: blankMath,
                            coeffVar2: blankMath,
                        },
                        conditionDiagnostics: [diagnostic],
                    };
                }

                let point1x = dependencyValues.points[0][0];
                let point1y = dependencyValues.points[0][1];
                let point2x = dependencyValues.points[1][0];
                let point2y = dependencyValues.points[1][1];

                let varStrings = [...variables.map((x) => x.toString())];

                for (let i = 0; i < numDimens; i++) {
                    if (
                        point1x.variables().indexOf(varStrings[i]) !== -1 ||
                        point1y.variables().indexOf(varStrings[i]) !== -1 ||
                        point2x.variables().indexOf(varStrings[i]) !== -1 ||
                        point2y.variables().indexOf(varStrings[i]) !== -1
                    ) {
                        let diagnostic = codedDiagnostic({
                            type: levelFromSource(levelDecided),
                            code: "doenet-w0003",
                            // A bare enumeration, not an "and" list: the
                            // message names which variables were seen, it
                            // doesn't conjoin them.
                            args: {
                                variables: {
                                    list: varStrings,
                                    type: "unit",
                                },
                            },
                        });
                        return {
                            setValue: {
                                equation: blankMath,
                                coeff0: blankMath,
                                coeffVar1: blankMath,
                                coeffVar2: blankMath,
                            },
                            conditionDiagnostics: [diagnostic],
                        };
                    }
                }

                if (numDimens !== 2) {
                    // no equation if not in 2D
                    return {
                        setValue: {
                            equation: blankMath,
                            coeff0: blankMath,
                            coeffVar1: blankMath,
                            coeffVar2: blankMath,
                        },
                    };
                }

                if (point1x.equals(point2x) && point1y.equals(point2y)) {
                    // points are equal, so equation is undefined.  Set all coordinates to 0
                    let zero = me.fromAst(0);
                    return {
                        setValue: {
                            equation: blankMath,
                            coeff0: zero,
                            coeffVar1: zero,
                            coeffVar2: zero,
                        },
                    };
                }

                // TODO: somehow normalize the equation for the line
                // at least for case where coeffs are numbers
                // Maybe detect case where coeffs are numbers so can do these calculation faster?

                let coeffVar1 = point1y.subtract(point2y).simplify();
                let coeffVar2 = point2x.subtract(point1x).simplify();
                let coeff0 = point1x
                    .multiply(point2y)
                    .subtract(point1y.multiply(point2x))
                    .simplify();
                // let equation = me.fromAst('ax+by+c=0').substitute({a:coeffVar1, b:coeffVar2, c: coeff0, x: var1, y:var2}).simplify();
                let equation = me
                    .fromAst([
                        "=",
                        ["+", ["*", "a", "x"], ["*", "b", "y"], "c"],
                        0,
                    ])
                    .substitute({
                        a: coeffVar1,
                        b: coeffVar2,
                        c: coeff0,
                        x: variables[0],
                        y: variables[1],
                    })
                    .simplify();

                return {
                    setValue: {
                        equation,
                        coeff0,
                        coeffVar1,
                        coeffVar2,
                    },
                };
            },
            inverseDefinition: function ({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                // console.log(`inverse definition of equation, coeffs`);
                // console.log(desiredStateVariableValues)

                if (dependencyValues.points) {
                    console.log(
                        `Haven't implemented inverse definition of equation of line based on points`,
                    );
                    return { success: false };
                }

                if (desiredStateVariableValues.equation) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "equation",
                                desiredValue:
                                    desiredStateVariableValues.equation,
                                variableIndex: 0,
                            },
                        ],
                    };
                }

                // if not inverting equation, must be inverting coeffs
                if (!(
                    "coeff0" in desiredStateVariableValues &&
                    "coeffVar1" in desiredStateVariableValues &&
                    "coeffVar2" in desiredStateVariableValues
                )) {
                    console.log(
                        `Haven't implemented inverting coeffs if not specifying all of them`,
                    );
                    return { success: false };
                }

                let equation = me
                    .fromAst([
                        "=",
                        0,
                        ["+", ["*", "a", "x"], ["*", "b", "y"], "c"],
                    ])
                    .substitute({
                        a: desiredStateVariableValues.coeffVar1,
                        b: desiredStateVariableValues.coeffVar2,
                        c: desiredStateVariableValues.coeff0,
                        x: dependencyValues.variables[0],
                        y: dependencyValues.variables[1],
                    })
                    .simplify();

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "equation",
                            desiredValue: equation,
                            variableIndex: 0,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.parallelCoords = {
            returnDependencies: () => ({
                points: {
                    dependencyType: "stateVariable",
                    variableName: "points",
                },
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            definition({ dependencyValues }) {
                let parallelCoords = [];

                for (let dim = 0; dim < dependencyValues.numDimensions; dim++) {
                    parallelCoords.push([
                        "+",
                        dependencyValues.points[1][dim].tree,
                        ["-", dependencyValues.points[0][dim].tree],
                    ]);
                }

                parallelCoords = me
                    .fromAst(["vector", ...parallelCoords])
                    .simplify();

                return { setValue: { parallelCoords } };
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                let desiredPoints = {};

                for (let dim = 0; dim < dependencyValues.numDimensions; dim++) {
                    desiredPoints[`1,${dim}`] = me.fromAst([
                        "+",
                        desiredStateVariableValues.parallelCoords.get_component(
                            dim,
                        ).tree,
                        dependencyValues.points[0][dim].tree,
                    ]);
                }

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "points",
                            desiredValue: desiredPoints,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.numericalPoints = {
            isArray: true,
            entryPrefixes: ["numericalPoint"],
            forRenderer: true,
            returnArraySizeDependencies: () => ({
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            returnArraySize({ dependencyValues }) {
                if (Number.isNaN(dependencyValues.numDimensions)) {
                    return [0];
                }
                return [2];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let globalDependencies = {
                    numDimensions: {
                        dependencyType: "stateVariable",
                        variableName: "numDimensions",
                    },
                };
                let dependenciesByKey = {};

                for (let arrayKey of arrayKeys) {
                    dependenciesByKey[arrayKey] = {
                        point: {
                            dependencyType: "stateVariable",
                            variableName: "point" + (Number(arrayKey) + 1),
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
                // console.log(`array definition by key of numericalPoints of ${componentIdx}`)

                // console.log(globalDependencyValues)
                // console.log(dependencyValuesByKey)
                // console.log(arrayKeys);

                if (Number.isNaN(globalDependencyValues.numDimensions)) {
                    return {};
                }

                let numericalPoints = {};
                for (let arrayKey of arrayKeys) {
                    let point = dependencyValuesByKey[arrayKey].point;
                    // if we are in 1 dimensions,
                    // point isn't an array, so make it an array
                    if (!Array.isArray(point)) {
                        point = [point];
                    }
                    let numericalP = [];
                    for (
                        let ind = 0;
                        ind < globalDependencyValues.numDimensions;
                        ind++
                    ) {
                        // `evaluateToNumber`, not a bare
                        // `evaluate_to_constant()`: this array is
                        // `forRenderer`, and neither a `Complex` nor the
                        // `null` the engine used to report for "no numeric
                        // value" survives the crossing as a number.
                        // `Number(null)` was `0`, so an undefined point was
                        // drawn at the origin rather than not drawn. Same
                        // spelling as `Point.js`'s `numericalXs`.
                        numericalP.push(evaluateToNumber(point[ind]));
                    }
                    numericalPoints[arrayKey] = numericalP;
                }

                return { setValue: { numericalPoints } };
            },
        };

        stateVariableDefinitions.numericalCoeff0 = {
            additionalStateVariablesDefined: [
                "numericalCoeffvar1",
                "numericalCoeffvar2",
            ],
            returnDependencies: () => ({
                coeff0: {
                    dependencyType: "stateVariable",
                    variableName: "coeff0",
                },
                coeffVar1: {
                    dependencyType: "stateVariable",
                    variableName: "coeffVar1",
                },
                coeffVar2: {
                    dependencyType: "stateVariable",
                    variableName: "coeffVar2",
                },
            }),
            definition: function ({ dependencyValues }) {
                let numericalCoeff0 =
                    dependencyValues.coeff0.evaluate_to_constant();
                let numericalCoeffvar1 =
                    dependencyValues.coeffVar1.evaluate_to_constant();
                let numericalCoeffvar2 =
                    dependencyValues.coeffVar2.evaluate_to_constant();

                return {
                    setValue: {
                        numericalCoeff0,
                        numericalCoeffvar1,
                        numericalCoeffvar2,
                    },
                };
            },
        };

        stateVariableDefinitions.slope = {
            description: "The slope of the line (2D only).",
            public: true,
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                coeffVar1: {
                    dependencyType: "stateVariable",
                    variableName: "coeffVar1",
                },
                coeffVar2: {
                    dependencyType: "stateVariable",
                    variableName: "coeffVar2",
                },
            }),
            definition: function ({ dependencyValues }) {
                let slope = me
                    .fromAst(["-", ["/", "a", "b"]])
                    .substitute({
                        a: dependencyValues.coeffVar1,
                        b: dependencyValues.coeffVar2,
                    })
                    .simplify();

                return { setValue: { slope } };
            },
        };

        stateVariableDefinitions.xIntercept = {
            description: "The x-intercept of the line.",
            public: true,
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                coeff0: {
                    dependencyType: "stateVariable",
                    variableName: "coeff0",
                },
                coeffVar1: {
                    dependencyType: "stateVariable",
                    variableName: "coeffVar1",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    xIntercept: me
                        .fromAst(["-", ["/", "a", "b"]])
                        .substitute({
                            a: dependencyValues.coeff0,
                            b: dependencyValues.coeffVar1,
                        })
                        .simplify(),
                },
            }),
        };

        stateVariableDefinitions.yIntercept = {
            description: "The y-intercept of the line.",
            public: true,
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                coeff0: {
                    dependencyType: "stateVariable",
                    variableName: "coeff0",
                },
                coeffVar2: {
                    dependencyType: "stateVariable",
                    variableName: "coeffVar2",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    yIntercept: me
                        .fromAst(["-", ["/", "a", "b"]])
                        .substitute({
                            a: dependencyValues.coeff0,
                            b: dependencyValues.coeffVar2,
                        })
                        .simplify(),
                },
            }),
        };

        stateVariableDefinitions.lastPointsFromInverting = {
            defaultValue: null,
            hasEssential: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    lastPointsFromInverting: true,
                },
            }),
            inverseDefinition: ({ desiredStateVariableValues }) => ({
                success: true,
                instructions: [
                    {
                        setEssentialValue: "lastPointsFromInverting",
                        value: desiredStateVariableValues.lastPointsFromInverting,
                    },
                ],
            }),
        };

        stateVariableDefinitions.latex = {
            description: "The line's equation rendered as LaTeX.",
            forRenderer: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "latex",
            },
            returnDependencies: () => ({
                equation: {
                    dependencyType: "stateVariable",
                    variableName: "equation",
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
                let params = buildNumberDisplayParameters({
                    padZeros: dependencyValues.padZeros,
                    displayDigits: dependencyValues.displayDigits,
                    displayDecimals: dependencyValues.displayDecimals,
                    avoidScientificNotation:
                        dependencyValues.avoidScientificNotation,
                });
                let latex = roundForDisplay({
                    value: dependencyValues.equation,
                    dependencyValues,
                }).toLatex(params);

                return { setValue: { latex } };
            },
        };

        stateVariableDefinitions.text = {
            description: "The line's equation rendered as plain text.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                equation: {
                    dependencyType: "stateVariable",
                    variableName: "equation",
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
                let params = buildNumberDisplayParameters({
                    padZeros: dependencyValues.padZeros,
                    displayDigits: dependencyValues.displayDigits,
                    displayDecimals: dependencyValues.displayDecimals,
                    avoidScientificNotation:
                        dependencyValues.avoidScientificNotation,
                });
                let text = roundForDisplay({
                    value: dependencyValues.equation,
                    dependencyValues,
                }).toString(params);

                return { setValue: { text } };
            },
        };

        stateVariableDefinitions.nearestPoint = {
            returnDependencies: () => ({
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
                numericalCoeff0: {
                    dependencyType: "stateVariable",
                    variableName: "numericalCoeff0",
                },
                numericalCoeffvar1: {
                    dependencyType: "stateVariable",
                    variableName: "numericalCoeffvar1",
                },
                numericalCoeffvar2: {
                    dependencyType: "stateVariable",
                    variableName: "numericalCoeffvar2",
                },
            }),
            definition({ dependencyValues }) {
                let a0 = dependencyValues.numericalCoeffvar1;
                let b0 = dependencyValues.numericalCoeffvar2;
                let c = dependencyValues.numericalCoeff0;
                let constantCoeffs =
                    Number.isFinite(a0) &&
                    Number.isFinite(b0) &&
                    Number.isFinite(c);

                // only implement for
                // - 2D
                // - constant coefficients and
                // - non-degenerate parameters
                let skip =
                    dependencyValues.numDimensions !== 2 ||
                    !constantCoeffs ||
                    (a0 === 0 && b0 === 0);

                return {
                    setValue: {
                        nearestPoint: function ({
                            variables,
                            scales = [1, 1],
                        }) {
                            if (skip) {
                                return {};
                            }

                            let xscale = scales[0];
                            let yscale = scales[1];

                            let a = a0 * xscale;
                            let b = b0 * yscale;

                            let denom = a * a + b * b;

                            let x1 = variables.x1?.evaluate_to_constant();
                            let x2 = variables.x2?.evaluate_to_constant();

                            if (!(Number.isFinite(x1) && Number.isFinite(x2))) {
                                return {};
                            }

                            let x1Effective = x1 / xscale;
                            let x2Effective = x2 / yscale;

                            let result = {};
                            result.x1 =
                                ((b * (b * x1Effective - a * x2Effective) -
                                    a * c) *
                                    xscale) /
                                denom;
                            result.x2 =
                                ((a * (-b * x1Effective + a * x2Effective) -
                                    b * c) *
                                    yscale) /
                                denom;

                            if (variables.x3 !== undefined) {
                                result.x3 = 0;
                            }

                            return result;
                        },
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }

    /**
     * The property a message suggests in place of a type change this line
     * doesn't stand in as (REFERENCES-2.2, `valuePropertyFor` in `typeChange.js`).
     */
    static valueProperties = { number: "slope", text: "equation" };

    static adapters = [
        {
            stateVariable: "equation",
            stateVariablesToShadow: Object.keys(
                returnNumberDisplayStateVariableDefinitions(),
            ),
        },
        {
            stateVariable: "parallelCoords",
            componentType: "_directionComponent",
            stateVariablesToShadow: Object.keys(
                returnNumberDisplayStateVariableDefinitions(),
            ),
        },
    ];

    async moveLine({
        point1coords,
        point2coords,
        transient,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        // a whole line with a point that isn't a number doesn't move
        // (`allFinite`)
        if (!allFinite(await this.stateValues.numericalPoints)) {
            return;
        }
        let desiredPoints = {
            "0,0": me.fromAst(point1coords[0]),
            "0,1": me.fromAst(point1coords[1]),
        };
        if (!(
            (await this.stateValues.basedOnSlope) ||
            (await this.stateValues.basedOnParallel) ||
            (await this.stateValues.basedOnPerpendicular)
        )) {
            desiredPoints["1,0"] = me.fromAst(point2coords[0]);
            desiredPoints["1,1"] = me.fromAst(point2coords[1]);
        }

        // Note: we set skipRendererUpdate to true
        // so that we can make further adjustments before the renderers are updated
        if (transient) {
            await this.coreFunctions.performUpdate({
                updateInstructions: [
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "points",
                        value: desiredPoints,
                    },
                ],
                transient: true,
                actionId,
                sourceInformation,
                skipRendererUpdate: true,
            });
        } else {
            await this.coreFunctions.performUpdate({
                updateInstructions: [
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "points",
                        value: desiredPoints,
                    },
                ],
                actionId,
                sourceInformation,
                skipRendererUpdate: true,
                event: {
                    verb: "interacted",
                    object: {
                        componentId: this.componentIdx,
                    },
                    result: {
                        point1: point1coords,
                        point2: point2coords,
                    },
                },
            });
        }

        // we will attempt to keep the slope of the line fixed
        // even if one of the points is constrained
        if (!(
            (await this.stateValues.basedOnSlope) ||
            (await this.stateValues.basedOnParallel) ||
            (await this.stateValues.basedOnPerpendicular)
        )) {
            // based on two points

            let numericalPoints = [point1coords, point2coords];
            let resultingNumericalPoints =
                await this.stateValues.numericalPoints;

            let pointsChanged = [];
            let numPointsChanged = 0;

            for (let [ind, pt] of numericalPoints.entries()) {
                if (
                    !pt.every((v, i) => v === resultingNumericalPoints[ind][i])
                ) {
                    pointsChanged.push(ind);
                    numPointsChanged++;
                }
            }

            if (numPointsChanged === 1) {
                // One point was altered from the requested location
                // while the other point stayed at the requested location.
                // We interpret this as one point being constrained and the second one being free
                // and we move the second point to keep their relative position fixed.

                let changedInd = pointsChanged[0];

                let orig1 = numericalPoints[changedInd];
                let changed1 = resultingNumericalPoints[changedInd];
                let changevec1 = orig1.map((v, i) => v - changed1[i]);

                let newNumericalPoints = [];

                for (let i = 0; i < 2; i++) {
                    if (i === changedInd) {
                        newNumericalPoints.push(resultingNumericalPoints[i]);
                    } else {
                        newNumericalPoints.push(
                            numericalPoints[i].map((v, j) => v - changevec1[j]),
                        );
                    }
                }

                let newPointComponents = {};
                for (let ind in newNumericalPoints) {
                    newPointComponents[ind + ",0"] = me.fromAst(
                        newNumericalPoints[ind][0],
                    );
                    newPointComponents[ind + ",1"] = me.fromAst(
                        newNumericalPoints[ind][1],
                    );
                }

                let newInstructions = [
                    {
                        updateType: "updateValue",
                        componentIdx: this.componentIdx,
                        stateVariable: "points",
                        value: newPointComponents,
                    },
                ];

                return await this.coreFunctions.performUpdate({
                    updateInstructions: newInstructions,
                    transient,
                    actionId,
                    sourceInformation,
                    skipRendererUpdate,
                    // a follow-up whose writes disagree can't make the move rigid,
                    // so the object keeps what the drag's writes gave (#2781 decision 5)
                    cancelIfWritesDisagree: true,
                });
            }
        }

        // if no modifications were made, still need to update renderers
        // as original update was performed with skipping renderer update
        return await this.coreFunctions.updateRenderers({
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    switchLine() {}

    async lineClicked({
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

    async lineFocused({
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
 * The diagnostic raised wherever an `equation` turns out not to be linear in
 * the line's two variables.
 *
 * Four call sites detect that in four different ways but report the same
 * thing, so they share one constructor and cannot drift in what they
 * interpolate.
 */
function invalidEquationFormatDiagnostic(
    var1String,
    var2String,
    type = "warning",
) {
    return codedDiagnostic({
        type,
        code: "doenet-w0004",
        args: { variable1: var1String, variable2: var2String },
    });
}

function calculateCoeffsFromEquation({ equation, variables }) {
    // determine if equation is a linear equation in the variables

    let var1 = variables[0];
    let var2 = variables[1];
    let var1String = var1.toString();
    let var2String = var2.toString();

    // Read the two sides from the equation *as authored*, and orient the
    // difference explicitly rather than by operand position.
    //
    // The coefficients are a public property, so they should be the ones that
    // fall out of the equation the author wrote: everything moved to the left,
    // i.e. LHS - RHS. Position alone cannot deliver that, because `simplify`
    // reorders a relation's operands for some inputs and not others -- it turns
    // `5x-2y=3` into `3 = 5x-2y` but leaves `y=2x+1` alone -- so reading the
    // sides off the simplified tree negated the coefficients of whichever
    // spelling it happened not to swap. `y=x^2` reported the coefficients of
    // `x^2 - y = 0`.
    //
    // The `0 = ax+by+c` form the inverse definition writes below is the one
    // exception: there LHS - RHS would negate everything on the round trip, so
    // a zero side orients to its non-zero partner.
    //
    // This decides the *coefficients* only. The direction a line points is
    // canonicalized separately, in `calculatePointsFromCoeffs`, precisely so
    // that it does not depend on this.
    const tree = equation.tree;

    if (!(Array.isArray(tree) && tree[0] === "=" && tree.length === 3)) {
        return { success: false };
    }

    const difference = me
        .fromAst(tree[1] === 0 ? tree[2] : ["+", tree[1], ["-", tree[2]]])
        .expand()
        .simplify();

    const coeffs = getTermCoeffs(difference.tree);
    if (!coeffs.success) {
        return coeffs;
    }

    return {
        success: true,
        coeff0: coeffs.coeff0.simplify(),
        coeffVar1: coeffs.coeffVar1.simplify(),
        coeffVar2: coeffs.coeffVar2.simplify(),
    };

    /**
     * Split one summand of `difference` into its contributions to the three
     * coefficients, returning each as an `Expression`.
     *
     * Recursive: a summand can itself be a sum, because `simplify` does not
     * guarantee a flat top-level sum.
     */
    function getTermCoeffs(term) {
        let cv1 = 0,
            cv2 = 0,
            c0 = 0;

        if (typeof term === "string") {
            if (term === var1String) {
                cv1 = 1;
            } else if (term === var2String) {
                cv2 = 1;
            } else {
                c0 = term;
            }
        } else if (typeof term === "number") {
            c0 = term;
        } else if (!Array.isArray(term)) {
            return {
                success: false,
                sendDiagnostics: [
                    invalidEquationFormatDiagnostic(var1String, var2String),
                ],
            };
        } else {
            let operator = term[0];
            let operands = term.slice(1);
            if (operator === "-") {
                let coeffs = getTermCoeffs(operands[0]);
                if (!coeffs.success) {
                    return coeffs;
                }
                cv1 = ["-", coeffs.coeffVar1.tree];
                cv2 = ["-", coeffs.coeffVar2.tree];
                c0 = ["-", coeffs.coeff0.tree];
            } else if (operator === "+") {
                // A sum where a single term was expected. `simplify` pulls a
                // common minus sign out of an all-negative sum, so a vertical
                // line's `-5x-15 = 0` comes back spelled `0 = -(5x+15)` and the
                // `-` branch above hands the sum straight here. Recursing keeps
                // that from being reported as a non-linear equation -- which
                // blanked all three coefficients, and with them `slope`, for
                // every line whose equation happened to be all-negative.
                let sum = {
                    success: true,
                    coeffVar1: me.fromAst(0),
                    coeffVar2: me.fromAst(0),
                    coeff0: me.fromAst(0),
                };
                for (const operand of operands) {
                    const coeffs = getTermCoeffs(operand);
                    if (!coeffs.success) {
                        return coeffs;
                    }
                    sum.coeffVar1 = sum.coeffVar1.add(coeffs.coeffVar1);
                    sum.coeffVar2 = sum.coeffVar2.add(coeffs.coeffVar2);
                    sum.coeff0 = sum.coeff0.add(coeffs.coeff0);
                }
                return sum;
            } else if (operator === "*") {
                let var1ind = -1,
                    var2ind = -1;
                for (let i = 0; i < operands.length; i++) {
                    if (var1.equals(me.fromAst(operands[i]))) {
                        var1ind = i;
                        break;
                    } else if (var2.equals(me.fromAst(operands[i]))) {
                        var2ind = i;
                        break;
                    }
                }
                if (var1ind !== -1) {
                    operands.splice(var1ind, 1);
                    if (operands.length === 1) {
                        cv1 = operands[0];
                    } else {
                        cv1 = ["*"].concat(operands);
                    }
                } else if (var2ind !== -1) {
                    operands.splice(var2ind, 1);
                    if (operands.length === 1) {
                        cv2 = operands[0];
                    } else {
                        cv2 = ["*"].concat(operands);
                    }
                } else {
                    c0 = term;
                }
            } else if (operator === "/") {
                let coeffs = getTermCoeffs(operands[0]);
                if (!coeffs.success) {
                    return coeffs;
                }
                cv1 = ["/", coeffs.coeffVar1.tree, operands[1]];
                cv2 = ["/", coeffs.coeffVar2.tree, operands[1]];
                c0 = ["/", coeffs.coeff0.tree, operands[1]];
            } else if (operator === "_") {
                if (var1.equals(me.fromAst(term))) {
                    cv1 = 1;
                } else if (var2.equals(me.fromAst(term))) {
                    cv2 = 1;
                } else {
                    c0 = term;
                }
            } else {
                c0 = term;
            }
        }
        return {
            success: true,
            coeffVar1: me.fromAst(cv1),
            coeffVar2: me.fromAst(cv2),
            coeff0: me.fromAst(c0),
        };
    }
}

function calculatePointsFromCoeffs({
    coeff0,
    coeffVar1,
    coeffVar2,
    variables,
    lastPointsFromInverting,
    equationDecidedByDoenetML,
}) {
    let var1 = variables[0];
    let var2 = variables[1];
    let var1String = var1.toString();
    let var2String = var2.toString();

    // if any of the coefficients have var1 or var2 in them, then it's not a line
    if (
        coeffVar1.variables(true).indexOf(var1String) !== -1 ||
        coeffVar1.variables(true).indexOf(var2String) !== -1 ||
        coeffVar2.variables(true).indexOf(var1String) !== -1 ||
        coeffVar2.variables(true).indexOf(var2String) !== -1 ||
        coeff0.variables(true).indexOf(var1String) !== -1 ||
        coeff0.variables(true).indexOf(var2String) !== -1
    ) {
        return {
            success: false,
            diagnostics: [
                invalidEquationFormatDiagnostic(
                    var1String,
                    var2String,
                    levelFromSource(equationDecidedByDoenetML),
                ),
            ],
        };
    }
    let zero = me.fromAst(0);
    if (coeffVar1.equals(zero) && coeffVar2.equals(zero)) {
        return {
            success: false,
            diagnostics: [
                invalidEquationFormatDiagnostic(
                    var1String,
                    var2String,
                    levelFromSource(equationDecidedByDoenetML),
                ),
            ],
        };
    }

    // console.log("coefficient of " + var1 + " is " + coeffVar1);
    // console.log("coefficient of " + var2 + " is " + coeffVar2);
    // console.log("constant coefficient is " + coeff0);

    let a = coeffVar1.evaluate_to_constant();
    let b = coeffVar2.evaluate_to_constant();
    let c = coeff0.evaluate_to_constant();

    let point1x, point1y, point2x, point2y;
    let points = {};

    if (Number.isFinite(c) && Number.isFinite(a) && Number.isFinite(b)) {
        let denom = a * a + b * b;
        if (denom === 0) {
            return { success: false };
        }

        if (lastPointsFromInverting) {
            let x1 = lastPointsFromInverting[0][0];
            let x2 = lastPointsFromInverting[0][1];
            point1x = (b * (b * x1 - a * x2) - a * c) / denom;
            point1y = (a * (-b * x1 + a * x2) - b * c) / denom;

            x1 = lastPointsFromInverting[1][0];
            x2 = lastPointsFromInverting[1][1];
            point2x = (b * (b * x1 - a * x2) - a * c) / denom;
            point2y = (a * (-b * x1 + a * x2) - b * c) / denom;
        } else {
            // Create two points the equation passes through.
            //
            // This is the one place a line acquires a *direction*: the two
            // points come out ordered, and `point2 - point1` is `(-b, a)`
            // scaled, so negating the coefficients reverses it. The line is the
            // same either way, but `<angle betweenLines>` aims its ray along
            // `points[1] - points[0]`, so the arbitrary sign would be visible
            // on screen.
            //
            // Negating all three coefficients describes the same line, so we
            // are free to choose. Pick the sign that points the line in the +x
            // direction, and +y for a vertical one. Without this, two spellings
            // of one line disagree: `5x-2y=3` and `2y-5x=-3` produced opposite
            // rays.
            //
            // Numeric coefficients only. The symbolic branch below cannot test
            // a sign, so two spellings of a line with symbolic coefficients
            // still disagree about direction.
            //
            // The coefficients themselves are left alone -- they are a public
            // property and stay in the form the author's equation gives.
            //
            // The direction is `(-b, a)`, so `b < 0` already points +x and
            // `b > 0` needs flipping; a vertical line (`b === 0`) orients on
            // `a` to point +y. When neither settles it the line is degenerate
            // and any sign will do, so default to `+1`.
            const sign = b > 0 ? -1 : b < 0 ? 1 : a < 0 ? -1 : 1;
            const [ax, bx, cx] = [a * sign, b * sign, c * sign];
            point1x = (2 * bx - ax * cx) / denom;
            point1y = (-2 * ax - bx * cx) / denom;
            point2x = (bx - ax * cx) / denom;
            point2y = -(ax + bx * cx) / denom;
        }

        points["0,0"] = me.fromAst(point1x);
        points["0,1"] = me.fromAst(point1y);
        points["1,0"] = me.fromAst(point2x);
        points["1,1"] = me.fromAst(point2y);
    } else {
        // create two points that equation passes through
        let denom = coeffVar1.pow(2).add(coeffVar2.pow(2));
        point1x = coeffVar2
            .multiply(2)
            .subtract(coeffVar1.multiply(coeff0))
            .divide(denom);
        point1y = coeffVar1
            .multiply(-2)
            .subtract(coeffVar2.multiply(coeff0))
            .divide(denom);
        point2x = coeffVar2.subtract(coeffVar1.multiply(coeff0)).divide(denom);
        point2y = coeffVar1
            .add(coeffVar2.multiply(coeff0))
            .multiply(-1)
            .divide(denom);

        points["0,0"] = point1x;
        points["0,1"] = point1y;
        points["1,0"] = point2x;
        points["1,1"] = point2y;
    }

    return { success: true, points };
}
