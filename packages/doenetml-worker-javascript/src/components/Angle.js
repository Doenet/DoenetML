import GraphicalComponent from "./abstract/GraphicalComponent";
import me from "math-expressions";
import { convertValueToMathExpression, vectorOperators } from "@doenet/utils";
import {
    roundForDisplay,
    isNumericConstant,
    evaluateToNumber,
} from "../utils/math";
import {
    buildNumberDisplayParameters,
    returnNumberDisplayAttributeComponentShadowing,
    returnNumberDisplayAttributes,
    returnNumberDisplayStateVariableDefinitions,
} from "../utils/numberDisplay";
import { returnWrapNonLabelsDescriptionsSugarFunction } from "../utils/label";
import { codedDiagnostic } from "../utils/diagnostics";
import { levelFromSource } from "../utils/decidedByDoenetML";

export default class Angle extends GraphicalComponent {
    static componentType = "angle";
    // Drawn as text outside a graph, in its container's text color
    // (INHERITANCE-1.5).
    static drawnAsTextOutsideGraph = true;
    static missingWhenEntriesMissing = ["through"];
    static styleOverrideCategories = ["fill"];

    static componentDocs = {
        summary: "An angle defined by three points or a measure",
    };
    static canBeInList = true;

    static representsClosedPath = true;

    // A reference to a state variable that creates an angle (an answer's
    // submitted angle response) gives its value to `radiansShadow`
    static primaryStateVariableForDefinition = "radiansShadow";
    static stateVariableToBeShadowed = "radians";

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["number", "math", "string"];

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.radius = {
            createComponentOfType: "math",
            createStateVariable: "radius",
            defaultValue: me.fromAst(1),
            public: true,
            description: "Radius of the rendered angle arc.",
        };
        attributes.chooseReflexAngle = {
            createComponentOfType: "text",
            createStateVariable: "chooseReflexAngle",
            defaultValue: "never",
            public: true,
            forRenderer: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "never",
                    description:
                        "Always normalize to the non-reflex angle (less than 180°).",
                },
                {
                    value: "allowed",
                    description:
                        "Use a reflex angle (greater than 180°) if it matches the input.",
                },
                {
                    value: "always",
                    description: "Always render the angle as a reflex angle.",
                },
            ],
            description: "How to handle reflex angles.",
        };
        attributes.inDegrees = {
            createComponentOfType: "boolean",
            createStateVariable: "inDegrees",
            defaultValue: false,
            public: true,
            forRenderer: true,
            description:
                "Whether to interpret and display the angle in degrees rather than radians.",
        };

        attributes.radians = {
            createComponentOfType: "math",
            description: "The angle measure in radians.",
        };
        attributes.degrees = {
            createComponentOfType: "math",
            description: "The angle measure in degrees.",
        };
        attributes.through = {
            createComponentOfType: "pointList",
            description:
                "Three points (vertex in the middle) defining the angle.",
        };
        attributes.betweenLines = {
            createComponentOfType: "_lineListComponent",
            description: "Two lines whose intersection forms the angle.",
        };

        Object.assign(attributes, returnNumberDisplayAttributes());

        attributes.emphasizeRightAngle = {
            createComponentOfType: "boolean",
            createStateVariable: "emphasizeRightAngle",
            defaultValue: true,
            public: true,
            forRenderer: true,
            description:
                "Whether to render right angles with the conventional square symbol.",
        };

        return attributes;
    }

    static returnSugarInstructions() {
        let sugarInstructions = super.returnSugarInstructions();

        sugarInstructions.push({
            replacementFunction: returnWrapNonLabelsDescriptionsSugarFunction({
                wrappingComponentType: "math",
                createAttributeOfType: "radians",
            }),
        });

        return sugarInstructions;
    }

    // A copy given this angle's radians (`<repeat copy>`, or an unlinked
    // copy of a reference) is given its `radiansShadow` instead, or nothing
    // when there is none. The copy measures its angle from its own points
    // or lines whenever they determine it, as this angle does.
    async serialize(parameters = {}) {
        const serialized = await super.serialize(parameters);
        if (serialized.state && "radians" in serialized.state) {
            const radiansShadow = await this.stateValues.radiansShadow;
            if (radiansShadow === null) {
                delete serialized.state.radians;
            } else {
                serialized.state.radians = radiansShadow;
            }
        }
        return serialized;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnNumberDisplayStateVariableDefinitions(),
        );

        // set filled to true so a legend shows a filled swath when displayClosedSwatches is set
        stateVariableDefinitions.filled = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { filled: true } }),
        };

        stateVariableDefinitions.betweenLinesName = {
            returnDependencies: () => ({
                betweenLines: {
                    dependencyType: "attributeComponent",
                    attributeName: "betweenLines",
                },
            }),
            definition({ dependencyValues }) {
                let betweenLinesName = null;

                if (dependencyValues.betweenLines !== null) {
                    betweenLinesName =
                        dependencyValues.betweenLines.componentIdx;
                }
                return { setValue: { betweenLinesName } };
            },
        };

        // radiansShadow will be null unless the angle was created
        // from a reference to a state variable or from serialized state
        // with a radians value. For a reference, given the
        // primaryStateVariableForDefinition static variable, the definition
        // of radiansShadow will be changed to be the value it shadows.
        stateVariableDefinitions.radiansShadow = {
            defaultValue: null,
            hasEssential: true,
            essentialVarName: "radians",
            set: convertValueToMathExpression,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    radiansShadow: true,
                },
            }),
            inverseDefinition: async function ({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "radiansShadow",
                            value: desiredStateVariableValues.radiansShadow,
                        },
                    ],
                };
            },
        };

        // Whether `radiansShadow` gives the angle's measure: it does unless
        // three points or two lines determine the angle
        stateVariableDefinitions.measureFromShadow = {
            stateVariablesDeterminingDependencies: ["betweenLinesName"],
            returnDependencies({ stateValues }) {
                const dependencies = {
                    radiansShadow: {
                        dependencyType: "stateVariable",
                        variableName: "radiansShadow",
                    },
                    numPointsSpecified: {
                        dependencyType: "stateVariable",
                        variableName: "numPointsSpecified",
                    },
                };
                if (stateValues.betweenLinesName !== null) {
                    dependencies.lineChildren = {
                        dependencyType: "child",
                        parentIdx: stateValues.betweenLinesName,
                        childGroups: ["lines"],
                    };
                }
                return dependencies;
            },
            definition({ dependencyValues }) {
                let measureFromShadow = dependencyValues.radiansShadow !== null;
                if (dependencyValues.lineChildren) {
                    measureFromShadow &&=
                        dependencyValues.lineChildren.length === 1;
                } else {
                    measureFromShadow &&=
                        dependencyValues.numPointsSpecified < 3;
                }
                return { setValue: { measureFromShadow } };
            },
        };

        stateVariableDefinitions.numPointsSpecified = {
            returnDependencies: () => ({
                through: {
                    dependencyType: "attributeComponent",
                    attributeName: "through",
                    variableNames: ["numPoints"],
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.through !== null) {
                    return {
                        setValue: {
                            numPointsSpecified:
                                dependencyValues.through.stateValues.numPoints,
                        },
                    };
                } else {
                    return { setValue: { numPointsSpecified: 0 } };
                }
            },
        };

        stateVariableDefinitions.points = {
            isArray: true,
            numDimensions: 2,
            entryPrefixes: ["pointX", "point"],
            returnEntryDimensions: (prefix) => (prefix === "point" ? 1 : 0),
            stateVariablesDeterminingDependencies: ["betweenLinesName"],
            returnArraySizeDependencies: () => ({}),
            returnArraySize() {
                return [3, 2];
            },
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
            returnArrayDependenciesByKey({ stateValues }) {
                let globalDependencies = {
                    numPointsSpecified: {
                        dependencyType: "stateVariable",
                        variableName: "numPointsSpecified",
                    },
                    throughAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "through",
                        variableNames: ["points"],
                    },
                    // whether the points are written in the DoenetML, so one
                    // that is not a point is a warning, or come from values
                    // that can change, so it is an info (DIAGNOSTICS-2.2)
                    throughDecidedByDoenetML: {
                        dependencyType: "decidedByDoenetML",
                        attributeNames: ["through"],
                    },
                    radiansAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "radians",
                        variableNames: ["value"],
                    },
                    degreesAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "degrees",
                        variableNames: ["value"],
                    },
                    radiansShadow: {
                        dependencyType: "stateVariable",
                        variableName: "radiansShadow",
                    },
                };

                if (stateValues.betweenLinesName !== null) {
                    globalDependencies.lineChildren = {
                        dependencyType: "child",
                        parentIdx: stateValues.betweenLinesName,
                        childGroups: ["lines"],
                        variableNames: [
                            "points",
                            "numDimensions",
                            "coeff0",
                            "coeffVar1",
                            "coeffVar2",
                            "nearestPoint",
                        ],
                    };
                }

                return { globalDependencies };
            },
            arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
                // what is reported while a point is not one, under each key
                // recalculated, as all are set
                const byKey = (diagnostics) =>
                    Object.fromEntries(
                        arrayKeys.map((arrayKey) => [arrayKey, diagnostics]),
                    );

                if (globalDependencyValues.lineChildren) {
                    if (globalDependencyValues.lineChildren.length > 2) {
                        let warning = codedDiagnostic({
                            type: "info",
                            code: "doenet-i0017",
                            args: {
                                count: globalDependencyValues.lineChildren
                                    .length,
                            },
                        });

                        let points = {};
                        for (let i = 0; i < 3; i++) {
                            for (let j = 0; j < 2; j++) {
                                points[i + "," + j] = me.fromAst("\uff3f");
                            }
                        }
                        return {
                            setValue: { points },
                            sendDiagnostics: [warning],
                        };
                    } else if (
                        globalDependencyValues.lineChildren.length === 1
                    ) {
                        let line1 = globalDependencyValues.lineChildren[0];
                        if (line1.stateValues.numDimensions !== 2) {
                            let points = {};
                            for (let i = 0; i < 3; i++) {
                                for (let j = 0; j < 2; j++) {
                                    points[i + "," + j] = me.fromAst("\uff3f");
                                }
                            }
                            return { setValue: { points } };
                        }

                        // find closest point to origin
                        let pointNearOrigin = line1.stateValues.nearestPoint({
                            variables: {
                                x1: me.fromAst(0),
                                x2: me.fromAst(0),
                            },
                        });

                        // Read through `evaluateToNumber`: a line through
                        // symbolic points has no numeric coordinates, and the
                        // engine used to report those as `null`, which is `0`
                        // to `-`. `Math.atan2(0, 0)` is `0`, so the angle came
                        // out along the positive x-axis and every point below
                        // was a real number placed on it. `NaN` is what "no
                        // angle" has to look like here, and is what the engine
                        // now answers directly.
                        let a1 = evaluateToNumber(
                            line1.stateValues.points[0][0],
                        );
                        let a2 = evaluateToNumber(
                            line1.stateValues.points[0][1],
                        );
                        let b1 = evaluateToNumber(
                            line1.stateValues.points[1][0],
                        );
                        let b2 = evaluateToNumber(
                            line1.stateValues.points[1][1],
                        );

                        let angleOfLine = Math.atan2(b2 - a2, b1 - a1);

                        let points = {
                            "0,0": me.fromAst(
                                pointNearOrigin.x1 + Math.cos(angleOfLine),
                            ),
                            "0,1": me.fromAst(
                                pointNearOrigin.x2 + Math.sin(angleOfLine),
                            ),
                            "1,0": me.fromAst(pointNearOrigin.x1),
                            "1,1": me.fromAst(pointNearOrigin.x2),
                        };

                        let radians = null;
                        if (globalDependencyValues.radiansAttr) {
                            radians =
                                globalDependencyValues.radiansAttr.stateValues.value.evaluate_to_constant();
                            if (!Number.isFinite(radians)) {
                                // the points the line gives stay, as for
                                // `degrees`: an angle with only its third
                                // point set has no first two to draw from
                                points["2,0"] = me.fromAst("\uff3f");
                                points["2,1"] = me.fromAst("\uff3f");
                                return { setValue: { points } };
                            }
                        } else if (globalDependencyValues.degreesAttr) {
                            let degrees =
                                globalDependencyValues.degreesAttr.stateValues.value.evaluate_to_constant();
                            if (Number.isFinite(degrees)) {
                                radians = (degrees / 180) * Math.PI;
                            } else {
                                points["2,0"] = me.fromAst("\uff3f");
                                points["2,1"] = me.fromAst("\uff3f");
                                return { setValue: { points } };
                            }
                        } else if (globalDependencyValues.radiansShadow) {
                            radians =
                                globalDependencyValues.radiansShadow.evaluate_to_constant();
                            if (!Number.isFinite(radians)) {
                                points["2,0"] = me.fromAst("\uff3f");
                                points["2,1"] = me.fromAst("\uff3f");
                                return { setValue: { points } };
                            }
                        } else {
                            // Nothing gives the measure and one line does
                            // not determine it, so it is blank, not a right
                            // angle (VALUES-2.3, #2324).
                            points["2,0"] = me.fromAst("\uff3f");
                            points["2,1"] = me.fromAst("\uff3f");
                            return { setValue: { points } };
                        }

                        let desiredAngle = angleOfLine + radians;

                        points["2,0"] = me.fromAst(
                            pointNearOrigin.x1 + Math.cos(desiredAngle),
                        );
                        points["2,1"] = me.fromAst(
                            pointNearOrigin.x2 + Math.sin(desiredAngle),
                        );
                        return { setValue: { points } };
                    } else {
                        // exactly two line children

                        let line1 = globalDependencyValues.lineChildren[0];
                        let line2 = globalDependencyValues.lineChildren[1];

                        let lineIntersection = calculateLineIntersection(
                            line1,
                            line2,
                        );

                        if (lineIntersection === undefined) {
                            let points = {};
                            for (let i = 0; i < 3; i++) {
                                for (let j = 0; j < 2; j++) {
                                    points[i + "," + j] = me.fromAst("\uff3f");
                                }
                            }
                            return { setValue: { points } };
                        }

                        let point2 = lineIntersection;

                        // See the note in the one-line case: a symbolic
                        // coordinate has no numeric value, and the offsets
                        // below must see `NaN` rather than a number.
                        let a1 = evaluateToNumber(
                            line1.stateValues.points[0][0],
                        );
                        let a2 = evaluateToNumber(
                            line1.stateValues.points[0][1],
                        );
                        let b1 = evaluateToNumber(
                            line1.stateValues.points[1][0],
                        );
                        let b2 = evaluateToNumber(
                            line1.stateValues.points[1][1],
                        );
                        let point1 = [
                            me.fromAst(point2[0].tree + b1 - a1),
                            me.fromAst(point2[1].tree + b2 - a2),
                        ];

                        a1 = evaluateToNumber(line2.stateValues.points[0][0]);
                        a2 = evaluateToNumber(line2.stateValues.points[0][1]);
                        b1 = evaluateToNumber(line2.stateValues.points[1][0]);
                        b2 = evaluateToNumber(line2.stateValues.points[1][1]);
                        let point3 = [
                            me.fromAst(point2[0].tree + b1 - a1),
                            me.fromAst(point2[1].tree + b2 - a2),
                        ];

                        return {
                            setValue: {
                                points: {
                                    "0,0": point1[0],
                                    "0,1": point1[1],
                                    "1,0": point2[0],
                                    "1,1": point2[1],
                                    "2,0": point3[0],
                                    "2,1": point3[1],
                                },
                            },
                        };
                    }
                }

                let numPointsSpecified =
                    globalDependencyValues.numPointsSpecified;
                let prescribedPoints;
                if (globalDependencyValues.throughAttr) {
                    prescribedPoints =
                        globalDependencyValues.throughAttr.stateValues.points;
                } else {
                    prescribedPoints = [];
                }

                let points = {};

                let foundBadThroughPoint = false;
                for (let [ind, prescribedPoint] of prescribedPoints.entries()) {
                    for (let i = 0; i < 2; i++) {
                        // A point list gives a point that is not one (`(,5)`)
                        // the coordinates it has, as one blank coordinate
                        // padded with 0s, so a blank or a tuple for a
                        // coordinate is as bad as a missing one.
                        if (isValidCoordinate(prescribedPoint[i])) {
                            points[`${ind},${i}`] = prescribedPoint[i];
                        } else {
                            points[`${ind},${i}`] = me.fromAst("\uff3f");
                            foundBadThroughPoint = true;
                        }
                    }
                }

                const diagnostics = [];
                if (foundBadThroughPoint) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: levelFromSource(
                                globalDependencyValues.throughDecidedByDoenetML,
                            ),
                            code: "doenet-w0048",
                            position:
                                globalDependencyValues.throughAttr.position ||
                                undefined,
                        }),
                    );
                }

                if (numPointsSpecified === 0) {
                    points["0,0"] = me.fromAst(1);
                    points["0,1"] = me.fromAst(0);
                }

                if (numPointsSpecified < 2) {
                    points["1,0"] = me.fromAst(0);
                    points["1,1"] = me.fromAst(0);
                }

                if (numPointsSpecified < 3) {
                    let radians = null;
                    if (globalDependencyValues.radiansAttr) {
                        radians =
                            globalDependencyValues.radiansAttr.stateValues.value.evaluate_to_constant();
                        if (!Number.isFinite(radians)) {
                            points["2,0"] = me.fromAst("\uff3f");
                            points["2,1"] = me.fromAst("\uff3f");
                            return {
                                setValue: { points },
                                conditionDiagnosticsByKey: byKey(diagnostics),
                            };
                        }
                    } else if (globalDependencyValues.degreesAttr) {
                        let degrees =
                            globalDependencyValues.degreesAttr.stateValues.value.evaluate_to_constant();
                        if (Number.isFinite(degrees)) {
                            radians = (degrees / 180) * Math.PI;
                        } else {
                            points["2,0"] = me.fromAst("\uff3f");
                            points["2,1"] = me.fromAst("\uff3f");
                            return {
                                setValue: { points },
                                conditionDiagnosticsByKey: byKey(diagnostics),
                            };
                        }
                    } else if (globalDependencyValues.radiansShadow) {
                        radians =
                            globalDependencyValues.radiansShadow.evaluate_to_constant();
                        if (!Number.isFinite(radians)) {
                            points["2,0"] = me.fromAst("\uff3f");
                            points["2,1"] = me.fromAst("\uff3f");
                            return {
                                setValue: { points },
                                conditionDiagnosticsByKey: byKey(diagnostics),
                            };
                        }
                    } else {
                        // Nothing gives the measure and fewer than three
                        // points do not determine it, so it is blank, not a
                        // right angle (VALUES-2.3, #2324): `<angle/>`, `<angle
                        // through="$A"/>`, `<angle through="$A $B"/>`.
                        points["2,0"] = me.fromAst("\uff3f");
                        points["2,1"] = me.fromAst("\uff3f");
                        return {
                            setValue: { points },
                            conditionDiagnosticsByKey: byKey(diagnostics),
                        };
                    }

                    // `<angle through="(a,b) (0,0)" />`: the prescribed points
                    // are symbolic, so they have no numeric value and
                    // `Math.atan2` must see `NaN`. While the engine answered
                    // `null` here they subtracted as `0`, and `Math.atan2(0, 0)`
                    // is `0` — the third point came out at a real position on
                    // the unit circle instead of nowhere.
                    let a1 = evaluateToNumber(points["0,0"]);
                    let a2 = evaluateToNumber(points["0,1"]);
                    let b1 = evaluateToNumber(points["1,0"]);
                    let b2 = evaluateToNumber(points["1,1"]);

                    let angleFromTwoPoints = Math.atan2(a2 - b2, a1 - b1);
                    let desiredAngle = angleFromTwoPoints + radians;

                    points["2,0"] = me.fromAst(b1 + Math.cos(desiredAngle));
                    points["2,1"] = me.fromAst(b2 + Math.sin(desiredAngle));
                }

                return {
                    setValue: { points },
                    conditionDiagnosticsByKey: byKey(diagnostics),
                };
            },
        };

        stateVariableDefinitions.radians = {
            description: "The angle measure in radians.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            additionalStateVariablesDefined: [
                {
                    variableName: "swapPointOrder",
                    forRenderer: true,
                },
            ],
            returnDependencies: () => ({
                radians: {
                    dependencyType: "attributeComponent",
                    attributeName: "radians",
                    variableNames: ["value"],
                },
                degrees: {
                    dependencyType: "attributeComponent",
                    attributeName: "degrees",
                    variableNames: ["value"],
                },
                points: {
                    dependencyType: "stateVariable",
                    variableName: "points",
                },
                chooseReflexAngle: {
                    dependencyType: "stateVariable",
                    variableName: "chooseReflexAngle",
                },
                radiansShadow: {
                    dependencyType: "stateVariable",
                    variableName: "radiansShadow",
                },
                measureFromShadow: {
                    dependencyType: "stateVariable",
                    variableName: "measureFromShadow",
                },
            }),
            definition({ dependencyValues }) {
                let swapPointOrder = false;

                if (dependencyValues.radians !== null) {
                    return {
                        setValue: {
                            radians:
                                dependencyValues.radians.stateValues.value.simplify(),
                            swapPointOrder,
                        },
                    };
                } else if (dependencyValues.degrees !== null) {
                    return {
                        setValue: {
                            radians: dependencyValues.degrees.stateValues.value
                                .divide(me.fromAst(180))
                                .simplify()
                                .multiply(me.fromAst("pi"))
                                .simplify(),
                            swapPointOrder,
                        },
                    };
                } else if (dependencyValues.measureFromShadow) {
                    return {
                        setValue: {
                            radians: dependencyValues.radiansShadow.simplify(),
                            swapPointOrder,
                        },
                    };
                }

                let ps = [];
                let foundNaN = false;
                for (let i = 0; i < 3; i++) {
                    ps.push([
                        dependencyValues.points[i][0].evaluate_to_constant(),
                        dependencyValues.points[i][1].evaluate_to_constant(),
                    ]);
                    if (
                        !isNumericConstant(ps[i][0]) ||
                        !isNumericConstant(ps[i][1])
                    ) {
                        foundNaN = true;
                    }
                }

                let radians;

                if (foundNaN) {
                    return {
                        setValue: {
                            radians: me.fromAst("\uff3f"),
                            swapPointOrder,
                        },
                    };
                } else {
                    radians =
                        Math.atan2(ps[2][1] - ps[1][1], ps[2][0] - ps[1][0]) -
                        Math.atan2(ps[0][1] - ps[1][1], ps[0][0] - ps[1][0]);
                }

                // make radians be between 0 and 2pi
                if (radians < 0) {
                    radians += 2 * Math.PI;
                }

                if (radians > Math.PI) {
                    if (dependencyValues.chooseReflexAngle === "never") {
                        radians = 2 * Math.PI - radians;
                        swapPointOrder = true;
                    }
                } else if (dependencyValues.chooseReflexAngle === "always") {
                    radians = 2 * Math.PI - radians;
                    swapPointOrder = true;
                }

                return {
                    setValue: { radians: me.fromAst(radians), swapPointOrder },
                };
            },
            // An edit reaches what gives the measure: the `radians` or
            // `degrees` written, or the value the angle is made from (an
            // angle made from a math is that math, REFERENCES-2.2, INTERACTION-1.1). One
            // measured from three points or two lines is not changed.
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                const desired = convertValueToMathExpression(
                    desiredStateVariableValues.radians,
                );
                if (dependencyValues.radians !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "radians",
                                desiredValue: desired,
                                variableIndex: 0,
                            },
                        ],
                    };
                }
                if (dependencyValues.degrees !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "degrees",
                                desiredValue: desired
                                    .multiply(me.fromAst(["/", 180, "pi"]))
                                    .simplify(),
                                variableIndex: 0,
                            },
                        ],
                    };
                }
                if (dependencyValues.measureFromShadow) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "radiansShadow",
                                desiredValue: desired,
                            },
                        ],
                    };
                }
                return { success: false };
            },
        };

        stateVariableDefinitions.value = {
            isAlias: true,
            targetVariableName: "radians",
            description: "The angle measure in radians.",
        };

        stateVariableDefinitions.angle = {
            isAlias: true,
            targetVariableName: "radians",
            description: "The angle measure in radians.",
        };

        stateVariableDefinitions.degrees = {
            description: "The angle measure in degrees.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                radians: {
                    dependencyType: "stateVariable",
                    variableName: "radians",
                },
            }),
            definition({ dependencyValues }) {
                let degrees;

                if (
                    dependencyValues.radians.tree === "\uff3f" ||
                    Number.isNaN(dependencyValues.radians.tree)
                ) {
                    degrees = dependencyValues.radians;
                } else {
                    // A measure in terms of π (`π/3`, written through
                    // `radians`) is converted exactly, so it is `60`, not
                    // the `60.00000000000001` of its decimal (#2707 item 7).
                    const exact = dependencyValues.radians
                        .multiply(me.fromAst(["/", 180, "pi"]))
                        .simplify();
                    let radNum =
                        dependencyValues.radians.evaluate_to_constant();
                    if (typeof exact.tree === "number") {
                        degrees = exact;
                    } else if (Number.isFinite(radNum)) {
                        degrees = me.fromAst((radNum * 180) / Math.PI);
                    } else {
                        degrees = exact;
                    }
                }
                return { setValue: { degrees } };
            },
        };

        stateVariableDefinitions.latexForRenderer = {
            forRenderer: true,
            returnDependencies: () => ({
                inDegrees: {
                    dependencyType: "stateVariable",
                    variableName: "inDegrees",
                },
                radians: {
                    dependencyType: "stateVariable",
                    variableName: "radians",
                },
                degrees: {
                    dependencyType: "stateVariable",
                    variableName: "degrees",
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

                let value = dependencyValues.inDegrees
                    ? dependencyValues.degrees
                    : dependencyValues.radians;
                let latexForRenderer = roundForDisplay({
                    value,
                    dependencyValues,
                }).toLatex(params);
                if (dependencyValues.inDegrees) {
                    latexForRenderer += "^\\circ";
                }

                return { setValue: { latexForRenderer } };
            },
        };

        stateVariableDefinitions.numericalPoints = {
            isArray: true,
            entryPrefixes: ["numericalPoint"],
            forRenderer: true,
            returnArraySizeDependencies: () => ({}),
            returnArraySize() {
                return [3];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let dependenciesByKey = {};

                for (let arrayKey of arrayKeys) {
                    dependenciesByKey[arrayKey] = {
                        point: {
                            dependencyType: "stateVariable",
                            variableName: "point" + (Number(arrayKey) + 1),
                        },
                    };
                }

                return { dependenciesByKey };
            },

            arrayDefinitionByKey({ dependencyValuesByKey, arrayKeys }) {
                let numericalPoints = {};
                for (let arrayKey of arrayKeys) {
                    let point = dependencyValuesByKey[arrayKey].point;
                    let numericalP = [];
                    for (let ind = 0; ind < 2; ind++) {
                        // `evaluateToNumber`: `numericalPoints` is
                        // `forRenderer` and JSXGraph coerces whatever it is
                        // given, so a complex coordinate has to arrive as NaN.
                        numericalP.push(evaluateToNumber(point[ind]));
                    }
                    numericalPoints[arrayKey] = numericalP;
                }

                return { setValue: { numericalPoints } };
            },
        };

        stateVariableDefinitions.numericalRadius = {
            forRenderer: true,
            returnDependencies: () => ({
                radius: {
                    dependencyType: "stateVariable",
                    variableName: "radius",
                },
            }),
            definition({ dependencyValues }) {
                let numericalRadius =
                    dependencyValues.radius.evaluate_to_constant();
                return { setValue: { numericalRadius } };
            },
        };

        return stateVariableDefinitions;
    }

    static adapters = [
        {
            stateVariable: "radians",
            stateVariablesToShadow: Object.keys(
                returnNumberDisplayStateVariableDefinitions(),
            ),
        },
    ];
}

function calculateLineIntersection(line1, line2) {
    if (
        line1.stateValues.numDimensions !== 2 ||
        line2.stateValues.numDimensions !== 2
    ) {
        console.log(
            "Calculating angle between two lines implemented only in 2D",
        );
        return;
    }

    // only implement for constant coefficients
    let a1 = line1.stateValues.coeffVar1.evaluate_to_constant();
    let b1 = line1.stateValues.coeffVar2.evaluate_to_constant();
    let c1 = line1.stateValues.coeff0.evaluate_to_constant();
    let a2 = line2.stateValues.coeffVar1.evaluate_to_constant();
    let b2 = line2.stateValues.coeffVar2.evaluate_to_constant();
    let c2 = line2.stateValues.coeff0.evaluate_to_constant();

    if (!(
        Number.isFinite(a1) &&
        Number.isFinite(b1) &&
        Number.isFinite(c1) &&
        Number.isFinite(a2) &&
        Number.isFinite(b2) &&
        Number.isFinite(c2)
    )) {
        console.log(
            "Calculating angle between two lines implemented only for constant coefficients",
        );
        return;
    }

    let d = a1 * b2 - a2 * b1;

    if (Math.abs(d) < 1e-14) {
        if (Math.abs(c2 * a1 - c1 * a2) > 1e-14) {
            console.log("Cannot calculate angle between two parallel lines");
            return;
        } else if (
            (a1 === 0 && b1 === 0 && c1 === 0) ||
            (a2 === 0 && b2 === 0 && c2 === 0)
        ) {
            // at least one line not defined
            return;
        } else {
            // identical lines, return any point on the line
            if (b1 !== 0) {
                return [me.fromAst(0), me.fromAst(-c1 / b1)];
            } else {
                return [me.fromAst(-c1 / a1), me.fromAst(0)];
            }
        }
    }

    // two intersecting lines, return point
    let x = (c2 * b1 - c1 * b2) / d;
    let y = (c1 * a2 - c2 * a1) / d;
    return [me.fromAst(x), me.fromAst(y)];
}

/** Whether `x` is one coordinate: a math that is neither blank nor a tuple. */
function isValidCoordinate(x) {
    if (!x) {
        return false;
    }
    const tree = x.tree;
    if (Array.isArray(tree) && vectorOperators.includes(tree[0])) {
        return false;
    }
    return !JSON.stringify(tree).includes("\uff3f");
}
