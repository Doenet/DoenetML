import {
    convertValueToMathExpression,
    returnGraphicalStyleDescriptionDefinitions,
} from "@doenet/utils";
import { returnNumberDisplayAttributeComponentShadowing } from "../utils/numberDisplay";
// Every vertex read below goes through `evaluateToNumber`, never a bare
// `evaluate_to_constant()` — it can answer a math.js `Complex`, which
// `Math.abs(v0 - v2)` would turn into `NaN` only by accident. The engine
// briefly answered `null` for a still-symbolic vertex too, and `null` is `0` to
// every arithmetic operator, so `<rectangle vertices="(a,b) (c,d)" />` reported
// a width of exactly 0; that is `NaN` at the source now.
import { evaluateToNumber } from "../utils/math";
import { allFinite } from "../utils/graphical";
import Polygon from "./Polygon";
import { allowedSimilarMove } from "./Polyline";
import me from "math-expressions";
import { arrayKeysInFirstWriteOrder } from "../utils/firstWriteOrder";

export default class Rectangle extends Polygon {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            changeWidth: this.changeWidth.bind(this),
            changeHeight: this.changeHeight.bind(this),
            movePolygon: this.movePolygon.bind(this),
            moveRectangleCenter: this.moveRectangleCenter.bind(this),
        });
    }
    static componentType = "rectangle";

    // Missing while its center is a missing point (D40, VAL-5;
    // `BaseComponent.missingWhenPointsMissing`).
    static missingWhenPointsMissing = ["center"];

    static componentDocs = {
        summary:
            "A rectangle, potentially defined by width, height, center and/or corner vertices",
    };
    static rendererType = "polygon";

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.addControls = {
            description: "Whether to render interactive control handles.",
            createComponentOfType: "text",
            createStateVariable: "addControls",
            defaultValue: "centerWidthAndHeight",
            public: true,
            forRenderer: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "center",
                    description:
                        "Show a single control handle for moving the rectangle's center.",
                },
                {
                    value: "widthAndHeight",
                    description:
                        "Show control handles for resizing width and height.",
                },
                {
                    value: "centerWidthAndHeight",
                    description:
                        "Show control handles for both moving the center and resizing.",
                },
                {
                    value: "none",
                    description: "Show no control handles.",
                },
            ],
            valueForTrue: "centerWidthAndHeight",
            valueForFalse: "none",
        };

        attributes.center = {
            createComponentOfType: "point",
            description: "The rectangle's center point.",
        };
        attributes.width = {
            createComponentOfType: "number",
            description: "The rectangle's width.",
        };
        attributes.height = {
            createComponentOfType: "number",
            description: "The rectangle's height.",
        };

        return attributes;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnGraphicalStyleDescriptionDefinitions({
                kind: "closedShape",
                noun: "rectangle",
            }),
        );

        stateVariableDefinitions.numVerticesSpecified = {
            returnDependencies: () => ({
                verticesAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "vertices",
                    variableNames: ["numPoints"],
                },
            }),
            definition: function ({ dependencyValues }) {
                if (dependencyValues.verticesAttr !== null) {
                    return {
                        setValue: {
                            numVerticesSpecified:
                                dependencyValues.verticesAttr.stateValues
                                    .numPoints,
                        },
                    };
                } else {
                    return { setValue: { numVerticesSpecified: 0 } };
                }
            },
        };

        stateVariableDefinitions.essentialVertex = {
            isArray: true,
            isLocation: true,
            entryPrefixes: ["essentialVertexX"],
            defaultValueByArrayKey: () => me.fromAst(0),
            hasEssential: true,
            // a save holds a math-expression as its tree, so a restored value
            // must be made a math-expression again
            set: convertValueToMathExpression,
            returnArraySizeDependencies: () => ({
                numVerticesSpecified: {
                    dependencyType: "stateVariable",
                    variableName: "numVerticesSpecified",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numVerticesSpecified === 0 ? 2 : 0];
            },

            returnArrayDependenciesByKey() {
                return {};
            },

            arrayDefinitionByKey: function ({ arrayKeys }) {
                let essentialVertex = {};

                for (let arrayKey of arrayKeys) {
                    essentialVertex[arrayKey] = true;
                }
                return { useEssentialOrDefaultValue: { essentialVertex } };
            },

            inverseArrayDefinitionByKey({ desiredStateVariableValues }) {
                let instructions = [];

                for (let arrayKey in desiredStateVariableValues.essentialVertex) {
                    instructions.push({
                        setEssentialValue: "essentialVertex",
                        value: {
                            [arrayKey]:
                                desiredStateVariableValues.essentialVertex[
                                    arrayKey
                                ],
                        },
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.haveSpecifiedCenter = {
            returnDependencies: () => ({
                centerAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "center",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    haveSpecifiedCenter: dependencyValues.centerAttr !== null,
                },
            }),
        };

        stateVariableDefinitions.specifiedCenter = {
            isArray: true,
            isLocation: true,
            entryPrefixes: ["specifiedCenterX"],
            returnArraySizeDependencies: () => ({
                haveSpecifiedCenter: {
                    dependencyType: "stateVariable",
                    variableName: "haveSpecifiedCenter",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.haveSpecifiedCenter ? 2 : 0];
            },

            returnArrayDependenciesByKey({ arrayKeys }) {
                let dependenciesByKey = {};

                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;
                    dependenciesByKey[arrayKey] = {
                        centerAttr: {
                            dependencyType: "attributeComponent",
                            attributeName: "center",
                            variableNames: ["x" + varEnding],
                        },
                    };
                }

                return { dependenciesByKey };
            },

            arrayDefinitionByKey: function ({
                dependencyValuesByKey,
                arrayKeys,
            }) {
                let specifiedCenter = {};

                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;

                    if (dependencyValuesByKey[arrayKey].centerAttr !== null) {
                        // a missing center has no coordinates: a blank, and
                        // the rectangle is missing (`missingWhenPointsMissing`)
                        specifiedCenter[arrayKey] =
                            dependencyValuesByKey[arrayKey].centerAttr
                                .stateValues["x" + varEnding] ??
                            me.fromAst("\uff3f");
                    }
                }

                return { setValue: { specifiedCenter } };
            },

            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
            }) {
                let instructions = [];

                // the first coordinate lands last, and wins when two reach
                // one value (D65 decision 2)
                for (let arrayKey of arrayKeysInFirstWriteOrder(
                    desiredStateVariableValues.specifiedCenter,
                )) {
                    if (
                        dependencyValuesByKey[arrayKey].centerAttr &&
                        dependencyValuesByKey[arrayKey].centerAttr !== null
                    ) {
                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[arrayKey].centerAttr,
                            desiredValue:
                                desiredStateVariableValues.specifiedCenter[
                                    arrayKey
                                ],
                            variableIndex: 0,
                        });
                    }
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.specifiedWidth = {
            defaultValue: 1,
            isLocation: true,
            hasEssential: true,
            essentialVarName: "width",
            returnDependencies() {
                return {
                    widthAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "width",
                        variableNames: ["value"],
                    },
                    numVerticesSpecified: {
                        dependencyType: "stateVariable",
                        variableName: "numVerticesSpecified",
                    },
                    haveSpecifiedCenter: {
                        dependencyType: "stateVariable",
                        variableName: "haveSpecifiedCenter",
                    },
                };
            },

            definition({ dependencyValues }) {
                if (dependencyValues.widthAttr !== null) {
                    return {
                        setValue: {
                            specifiedWidth:
                                dependencyValues.widthAttr.stateValues.value,
                        },
                    };
                } else if (
                    (dependencyValues.haveSpecifiedCenter ? 1 : 0) +
                        dependencyValues.numVerticesSpecified <=
                    1
                ) {
                    return {
                        useEssentialOrDefaultValue: { specifiedWidth: true },
                    };
                }
                return { setValue: { specifiedWidth: null } };
            },

            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                if (dependencyValues.widthAttr !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "widthAttr",
                                desiredValue:
                                    desiredStateVariableValues.specifiedWidth,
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
                                setEssentialValue: "specifiedWidth",
                                value: desiredStateVariableValues.specifiedWidth,
                            },
                        ],
                    };
                }
            },
        };

        stateVariableDefinitions.specifiedHeight = {
            defaultValue: 1,
            isLocation: true,
            hasEssential: true,
            essentialVarName: "height",
            returnDependencies() {
                return {
                    heightAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "height",
                        variableNames: ["value"],
                    },
                    numVerticesSpecified: {
                        dependencyType: "stateVariable",
                        variableName: "numVerticesSpecified",
                    },
                    haveSpecifiedCenter: {
                        dependencyType: "stateVariable",
                        variableName: "haveSpecifiedCenter",
                    },
                };
            },

            definition({ dependencyValues }) {
                if (dependencyValues.heightAttr !== null) {
                    return {
                        setValue: {
                            specifiedHeight:
                                dependencyValues.heightAttr.stateValues.value,
                        },
                    };
                } else if (
                    (dependencyValues.haveSpecifiedCenter ? 1 : 0) +
                        dependencyValues.numVerticesSpecified <=
                    1
                ) {
                    return {
                        useEssentialOrDefaultValue: { specifiedHeight: true },
                    };
                }
                return { setValue: { specifiedHeight: null } };
            },

            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                if (dependencyValues.heightAttr !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "heightAttr",
                                desiredValue:
                                    desiredStateVariableValues.specifiedHeight,
                                variableIndex: 0,
                            },
                        ],
                    };
                } else {
                    return {
                        success: true,
                        instructions: [
                            {
                                setEssentialValue: "specifiedHeight",
                                value: desiredStateVariableValues.specifiedHeight,
                            },
                        ],
                    };
                }
            },
        };

        stateVariableDefinitions.center = {
            description: "The rectangle's center coordinates.",
            public: true,
            isLocation: true,
            isArray: true,
            entryPrefixes: ["centerX"],
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
                returnWrappingComponents(prefix) {
                    if (prefix === "centerX") {
                        return [];
                    } else {
                        // entire array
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
                    }
                },
            },

            returnArraySizeDependencies: () => ({}),
            returnArraySize: () => [2],

            returnArrayDependenciesByKey({ arrayKeys }) {
                let dependenciesByKey = {};

                for (let arrayKey of arrayKeys) {
                    let varEnding = Number(arrayKey) + 1;

                    dependenciesByKey[arrayKey] = {
                        vertex0: {
                            dependencyType: "stateVariable",
                            variableName: "vertexX1_" + varEnding,
                        },
                        vertex2: {
                            dependencyType: "stateVariable",
                            variableName: "vertexX3_" + varEnding,
                        },
                    };
                }

                return { dependenciesByKey };
            },

            arrayDefinitionByKey({ dependencyValuesByKey, arrayKeys }) {
                let center = {};

                for (let arrayKey of arrayKeys) {
                    let v0 = dependencyValuesByKey[arrayKey].vertex0;
                    let v2 = dependencyValuesByKey[arrayKey].vertex2;

                    center[arrayKey] = v0.add(v2).divide(2).simplify();
                }

                return { setValue: { center } };
            },

            async inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
                stateValues,
            }) {
                // console.log("center inverse", desiredStateVariableValues, dependencyValuesByKey, stateValues);

                let instructions = [];

                let center = await stateValues.center;
                // the first coordinate lands last, and wins when two reach
                // one value (D65 decision 2)
                for (let arrayKey of arrayKeysInFirstWriteOrder(
                    desiredStateVariableValues.center,
                )) {
                    let dim = Number(arrayKey);

                    let v0 = dependencyValuesByKey[arrayKey].vertex0;
                    let v2 = dependencyValuesByKey[arrayKey].vertex2;

                    let offset = desiredStateVariableValues.center[
                        dim
                    ].subtract(center[dim]);

                    let desiredV0 = v0.add(offset).simplify();
                    let desiredV2 = v2.add(offset).simplify();

                    instructions.push(
                        {
                            setDependency:
                                dependencyNamesByKey[arrayKey].vertex0,
                            desiredValue: desiredV0,
                        },
                        {
                            setDependency:
                                dependencyNamesByKey[arrayKey].vertex2,
                            desiredValue: desiredV2,
                        },
                    );
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.width = {
            description: "The rectangle's width.",
            public: true,
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },

            returnDependencies() {
                return {
                    vertex0: {
                        dependencyType: "stateVariable",
                        variableName: "vertexX1_1",
                    },
                    vertex2: {
                        dependencyType: "stateVariable",
                        variableName: "vertexX3_1",
                    },
                };
            },

            definition({ dependencyValues }) {
                let v0 = evaluateToNumber(dependencyValues.vertex0);
                let v2 = evaluateToNumber(dependencyValues.vertex2);
                let width = Math.abs(v0 - v2);

                return { setValue: { width } };
            },

            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                let v0 = evaluateToNumber(dependencyValues.vertex0);
                let v2 = evaluateToNumber(dependencyValues.vertex2);
                let center = (v2 + v0) / 2;

                let widthSign = v2 - v0 < 0 ? -1 : 1;
                let offset =
                    (widthSign *
                        Math.max(0, desiredStateVariableValues.width)) /
                    2;

                let desiredV0 = me.fromAst(center - offset);
                let desiredV2 = me.fromAst(center + offset);

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "vertex0",
                            desiredValue: desiredV0,
                        },
                        {
                            setDependency: "vertex2",
                            desiredValue: desiredV2,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.height = {
            description: "The rectangle's height.",
            public: true,
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },

            returnDependencies() {
                return {
                    vertex0: {
                        dependencyType: "stateVariable",
                        variableName: "vertexX1_2",
                    },
                    vertex2: {
                        dependencyType: "stateVariable",
                        variableName: "vertexX3_2",
                    },
                };
            },

            definition({ dependencyValues }) {
                let v0 = evaluateToNumber(dependencyValues.vertex0);
                let v2 = evaluateToNumber(dependencyValues.vertex2);

                let height = Math.abs(v0 - v2);

                return { setValue: { height } };
            },

            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                let v0 = evaluateToNumber(dependencyValues.vertex0);
                let v2 = evaluateToNumber(dependencyValues.vertex2);
                let center = (v2 + v0) / 2;

                let heightSign = v2 - v0 < 0 ? -1 : 1;
                let offset =
                    (heightSign *
                        Math.max(0, desiredStateVariableValues.height)) /
                    2;

                let desiredV0 = me.fromAst(center - offset);
                let desiredV2 = me.fromAst(center + offset);

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "vertex0",
                            desiredValue: desiredV0,
                        },
                        {
                            setDependency: "vertex2",
                            desiredValue: desiredV2,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.vertices = {
            public: true,
            description: "The four corner vertices of the rectangle.",
            isLocation: true,
            shadowingInstructions: {
                createComponentOfType: "math",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
                returnWrappingComponents(prefix) {
                    if (prefix === "vertexX") {
                        return [];
                    } else {
                        // vertex or entire array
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
            entryPrefixes: ["vertexX", "vertex"],
            returnEntryDimensions: (prefix) => (prefix === "vertex" ? 1 : 0),
            getArrayKeysFromVarName({
                arrayEntryPrefix,
                varEnding,
                arraySize,
            }) {
                if (arrayEntryPrefix === "vertexX") {
                    // vertexX1_2 is the 2nd component of the first vertex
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
                    // vertex3 is all components of the third vertex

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
                if (varName === "vertices") {
                    if (propIndex.length === 1) {
                        return "vertex" + propIndex[0];
                    } else {
                        // if propIndex has additional entries, ignore them
                        return `vertexX${propIndex[0]}_${propIndex[1]}`;
                    }
                }
                if (varName.slice(0, 6) === "vertex") {
                    // could be vertex or vertexX
                    let vertexNum = Number(varName.slice(6));
                    if (Number.isInteger(vertexNum) && vertexNum > 0) {
                        // if propIndex has additional entries, ignore them
                        return `vertexX${vertexNum}_${propIndex[0]}`;
                    }
                }
                return null;
            },
            stateVariablesDeterminingDependencies: [
                "numVerticesSpecified",
                "haveSpecifiedCenter",
            ],
            returnArraySizeDependencies: () => ({}),
            returnArraySize() {
                return [4, 2];
            },
            returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
                let dependenciesByKey = {};
                let globalDependencies = {
                    numVerticesSpecified: {
                        dependencyType: "stateVariable",
                        variableName: "numVerticesSpecified",
                    },
                };

                if (stateValues.numVerticesSpecified === 0) {
                    globalDependencies.haveSpecifiedCenter = {
                        dependencyType: "stateVariable",
                        variableName: "haveSpecifiedCenter",
                    };

                    if (stateValues.haveSpecifiedCenter) {
                        // center, width, height

                        for (let arrayKey of arrayKeys) {
                            let [vertexInd, dim] = arrayKey.split(",");

                            dependenciesByKey[arrayKey] = {
                                specifiedCenter: {
                                    dependencyType: "stateVariable",
                                    variableName:
                                        "specifiedCenterX" + (Number(dim) + 1),
                                },
                            };

                            if (dim === "0") {
                                dependenciesByKey[arrayKey].specifiedWidth = {
                                    dependencyType: "stateVariable",
                                    variableName: "specifiedWidth",
                                };
                            } else {
                                dependenciesByKey[arrayKey].specifiedHeight = {
                                    dependencyType: "stateVariable",
                                    variableName: "specifiedHeight",
                                };
                            }
                        }
                    } else {
                        // essential vertex, width, height

                        for (let arrayKey of arrayKeys) {
                            let [vertexInd, dim] = arrayKey.split(",");

                            dependenciesByKey[arrayKey] = {
                                essentialVertex: {
                                    dependencyType: "stateVariable",
                                    variableName:
                                        "essentialVertexX" + (Number(dim) + 1),
                                },
                            };

                            if (dim === "0") {
                                if (vertexInd === "1" || vertexInd === "2") {
                                    dependenciesByKey[arrayKey].specifiedWidth =
                                        {
                                            dependencyType: "stateVariable",
                                            variableName: "specifiedWidth",
                                        };
                                }
                            } else {
                                if (vertexInd === "2" || vertexInd === "3") {
                                    dependenciesByKey[
                                        arrayKey
                                    ].specifiedHeight = {
                                        dependencyType: "stateVariable",
                                        variableName: "specifiedHeight",
                                    };
                                }
                            }
                        }
                    }
                } else if (stateValues.numVerticesSpecified === 1) {
                    globalDependencies.haveSpecifiedCenter = {
                        dependencyType: "stateVariable",
                        variableName: "haveSpecifiedCenter",
                    };

                    if (stateValues.haveSpecifiedCenter) {
                        // 1 point, center

                        for (let arrayKey of arrayKeys) {
                            let [vertexInd, dim] = arrayKey.split(",");
                            let varEnding = "1_" + (Number(dim) + 1);

                            dependenciesByKey[arrayKey] = {
                                verticesAttr: {
                                    dependencyType: "attributeComponent",
                                    attributeName: "vertices",
                                    variableNames: ["pointX" + varEnding],
                                },
                            };

                            if (
                                (dim === "0" && vertexInd === "1") ||
                                vertexInd === "2" ||
                                (dim === "1" && vertexInd === "2") ||
                                vertexInd === "3"
                            ) {
                                dependenciesByKey[arrayKey].specifiedCenter = {
                                    dependencyType: "stateVariable",
                                    variableName:
                                        "specifiedCenterX" + (Number(dim) + 1),
                                };
                            }
                        }
                    } else {
                        // 1 point, width and height

                        for (let arrayKey of arrayKeys) {
                            let [vertexInd, dim] = arrayKey.split(",");
                            let varEnding = "1_" + (Number(dim) + 1);

                            dependenciesByKey[arrayKey] = {
                                verticesAttr: {
                                    dependencyType: "attributeComponent",
                                    attributeName: "vertices",
                                    variableNames: ["pointX" + varEnding],
                                },
                            };

                            if (dim === "0") {
                                if (vertexInd === "1" || vertexInd === "2")
                                    dependenciesByKey[arrayKey].specifiedWidth =
                                        {
                                            dependencyType: "stateVariable",
                                            variableName: "specifiedWidth",
                                        };
                            } else {
                                if (vertexInd === "2" || vertexInd === "3") {
                                    dependenciesByKey[
                                        arrayKey
                                    ].specifiedHeight = {
                                        dependencyType: "stateVariable",
                                        variableName: "specifiedHeight",
                                    };
                                }
                            }
                        }
                    }
                } else {
                    // 2 points

                    for (let arrayKey of arrayKeys) {
                        let [vertexInd, dim] = arrayKey.split(",");
                        let varEnding1 = "1_" + (Number(dim) + 1);
                        let varEnding2 = "2_" + (Number(dim) + 1);

                        let varEnding;
                        if (vertexInd === "0") {
                            varEnding = varEnding1;
                        } else if (vertexInd === "2") {
                            varEnding = varEnding2;
                        } else if (vertexInd === "1") {
                            if (dim === "0") {
                                varEnding = varEnding2;
                            } else {
                                varEnding = varEnding1;
                            }
                        } else {
                            if (dim === "0") {
                                varEnding = varEnding1;
                            } else {
                                varEnding = varEnding2;
                            }
                        }

                        dependenciesByKey[arrayKey] = {
                            verticesAttr: {
                                dependencyType: "attributeComponent",
                                attributeName: "vertices",
                                variableNames: ["pointX" + varEnding],
                            },
                        };
                    }
                }

                return {
                    dependenciesByKey,
                    globalDependencies,
                };
            },
            arrayDefinitionByKey({
                dependencyValuesByKey,
                arrayKeys,
                globalDependencyValues,
            }) {
                let vertices = {};

                if (globalDependencyValues.numVerticesSpecified === 0) {
                    if (globalDependencyValues.haveSpecifiedCenter) {
                        // width, height, center

                        for (let arrayKey of arrayKeys) {
                            let [vertexInd, dim] = arrayKey.split(",");

                            let centerComponent =
                                dependencyValuesByKey[arrayKey].specifiedCenter;

                            if (dim === "0") {
                                let width =
                                    dependencyValuesByKey[arrayKey]
                                        .specifiedWidth;

                                if (vertexInd === "0" || vertexInd === "3") {
                                    vertices[arrayKey] = centerComponent
                                        .subtract(width / 2)
                                        .simplify();
                                } else {
                                    vertices[arrayKey] = centerComponent
                                        .add(width / 2)
                                        .simplify();
                                }
                            } else {
                                let height =
                                    dependencyValuesByKey[arrayKey]
                                        .specifiedHeight;

                                if (vertexInd === "0" || vertexInd === "1") {
                                    vertices[arrayKey] = centerComponent
                                        .subtract(height / 2)
                                        .simplify();
                                } else {
                                    vertices[arrayKey] = centerComponent
                                        .add(height / 2)
                                        .simplify();
                                }
                            }
                        }
                    } else {
                        // width, height, essential vertex

                        for (let arrayKey of arrayKeys) {
                            let [vertexInd, dim] = arrayKey.split(",");

                            let vertComponent =
                                dependencyValuesByKey[arrayKey].essentialVertex;

                            if (dim === "0") {
                                if (vertexInd === "0" || vertexInd === "3") {
                                    vertices[arrayKey] = vertComponent;
                                } else {
                                    let width =
                                        dependencyValuesByKey[arrayKey]
                                            .specifiedWidth;
                                    vertices[arrayKey] = vertComponent
                                        .add(width)
                                        .simplify();
                                }
                            } else {
                                if (vertexInd === "0" || vertexInd === "1") {
                                    vertices[arrayKey] = vertComponent;
                                } else {
                                    let height =
                                        dependencyValuesByKey[arrayKey]
                                            .specifiedHeight;
                                    vertices[arrayKey] = vertComponent
                                        .add(height)
                                        .simplify();
                                }
                            }
                        }
                    }
                } else if (globalDependencyValues.numVerticesSpecified === 1) {
                    if (globalDependencyValues.haveSpecifiedCenter) {
                        // 1 vertex, center

                        for (let arrayKey of arrayKeys) {
                            let [vertexInd, dim] = arrayKey.split(",");

                            let verticesAttr =
                                dependencyValuesByKey[arrayKey].verticesAttr;
                            let vertComponent;

                            if (
                                verticesAttr !== null &&
                                Object.keys(verticesAttr.stateValues).length ===
                                    1
                            ) {
                                vertComponent = Object.values(
                                    verticesAttr.stateValues,
                                )[0];
                            } else {
                                vertComponent = me.fromAst("\uff3f");
                            }

                            if (
                                (dim === "0" &&
                                    (vertexInd === "0" || vertexInd === "3")) ||
                                (dim === "1" &&
                                    (vertexInd === "0" || vertexInd === "1"))
                            ) {
                                vertices[arrayKey] = vertComponent;
                            } else {
                                let centerComponent =
                                    dependencyValuesByKey[arrayKey]
                                        .specifiedCenter;
                                vertices[arrayKey] = vertComponent.add(
                                    centerComponent
                                        .subtract(vertComponent)
                                        .multiply(2)
                                        .simplify(),
                                );
                            }
                        }
                    } else {
                        // 1 vertex, width and height

                        for (let arrayKey of arrayKeys) {
                            let [vertexInd, dim] = arrayKey.split(",");

                            let verticesAttr =
                                dependencyValuesByKey[arrayKey].verticesAttr;
                            let vertComponent;

                            if (
                                verticesAttr !== null &&
                                Object.keys(verticesAttr.stateValues).length ===
                                    1
                            ) {
                                vertComponent = Object.values(
                                    verticesAttr.stateValues,
                                )[0];
                            } else {
                                vertComponent = me.fromAst("\uff3f");
                            }

                            if (dim === "0") {
                                if (vertexInd === "0" || vertexInd === "3") {
                                    vertices[arrayKey] = vertComponent;
                                } else {
                                    let width =
                                        dependencyValuesByKey[arrayKey]
                                            .specifiedWidth;
                                    vertices[arrayKey] = vertComponent
                                        .add(width)
                                        .simplify();
                                }
                            } else {
                                if (vertexInd === "0" || vertexInd === "1") {
                                    vertices[arrayKey] = vertComponent;
                                } else {
                                    let height =
                                        dependencyValuesByKey[arrayKey]
                                            .specifiedHeight;
                                    vertices[arrayKey] = vertComponent
                                        .add(height)
                                        .simplify();
                                }
                            }
                        }
                    }
                } else {
                    // 2 vertices

                    for (let arrayKey of arrayKeys) {
                        let verticesAttr =
                            dependencyValuesByKey[arrayKey].verticesAttr;

                        if (
                            verticesAttr !== null &&
                            Object.keys(verticesAttr.stateValues).length === 1
                        ) {
                            vertices[arrayKey] = Object.values(
                                verticesAttr.stateValues,
                            )[0];
                        } else {
                            vertices[arrayKey] = me.fromAst("\uff3f");
                        }
                    }
                }

                return { setValue: { vertices } };
            },

            async inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyValuesByKey,
                globalDependencyValues,
                stateValues,
                workspace,
                initialChange,
                dependencyNamesByKey,
            }) {
                // console.log("inverse definition of vertices of rectangle",
                //   desiredStateVariableValues, dependencyValuesByKey, stateValues);

                if (!workspace.v0) {
                    let vertices = await stateValues.vertices;
                    workspace.v0 = [...vertices[0]];
                    workspace.v2 = [...vertices[2]];
                }

                let keyX, keyY, keyV0X, keyV0Y, keyV2X, keyV2Y;

                for (let arrayKey in desiredStateVariableValues.vertices) {
                    let [vertexInd, dim] = arrayKey.split(",");

                    let desiredValue =
                        desiredStateVariableValues.vertices[arrayKey];

                    if (vertexInd === "0") {
                        workspace.v0[Number(dim)] = desiredValue;
                    } else if (vertexInd === "2") {
                        workspace.v2[Number(dim)] = desiredValue;
                    } else if (vertexInd === "1") {
                        if (dim === "0") {
                            workspace.v2[Number(dim)] = desiredValue;
                        } else {
                            workspace.v0[Number(dim)] = desiredValue;
                        }
                    } else {
                        if (dim === "0") {
                            workspace.v0[Number(dim)] = desiredValue;
                        } else {
                            workspace.v2[Number(dim)] = desiredValue;
                        }
                    }

                    if (dim === "0") {
                        keyX = arrayKey;
                        if (vertexInd === "0" || vertexInd === "3") {
                            keyV0X = arrayKey;
                        } else {
                            keyV2X = arrayKey;
                        }
                    } else {
                        keyY = arrayKey;
                        if (vertexInd === "0" || vertexInd === "1") {
                            keyV0Y = arrayKey;
                        } else {
                            keyV2Y = arrayKey;
                        }
                    }
                }

                let instructions = [];

                // Reconciling sizes with a position, when a size may be a
                // self-reference, or when both sizes read one value.
                //
                // A size attribute may refer back to the rectangle's other
                // dimension, as in `<rectangle name="R" width="4"
                // height="$R.width" />`. Writing a size drives that attribute's
                // inverse, which for such a self-reference comes back around into
                // the *other* public size's inverse — and that re-derives both
                // vertices from the rectangle's PRE-UPDATE center, fighting
                // whatever this update is doing to its position. Three rules
                // keep the rectangle in step:
                //
                //   1. Do not request the sizes if neither changed
                //      (`pushSizes`). An exact translation leaves both sizes
                //      alone, so it drives no write-back at all. The comparison
                //      is exact, so rounding in the dragged coordinates can
                //      still let a nominally-unchanged size through; rule 2 is
                //      what keeps the result correct when it does.
                //   2. Request the position — the anchor vertex or the center —
                //      for every dimension this update touches, AFTER the sizes.
                //      Landing last, it wins over the stale position the
                //      write-back derives. It must not be gated on the anchor
                //      itself having moved: dragging the far corner alone changes
                //      a size without moving the anchor, and an unrequested
                //      anchor is one the write-back is free to re-center.
                //   3. If either size changed, request both, the width last.
                //      When both sizes read one value (`width="$l"
                //      height="$l"`, or a self-reference), a corner drag writes
                //      it twice, and the first coordinate's write wins (D65
                //      decision 2), as for a point at `($l, $l)`. The core keeps
                //      the write that lands last, so the width is requested
                //      after the height. Requesting only the size that changed
                //      would let the height win whenever the width happened not
                //      to, so the size flashed between the two as a corner was
                //      dragged, and jumped on release (#1510).
                //
                // Rule 2 also settles which constraint gives when a corner drag
                // over-constrains a self-referential rectangle — i.e. the pointer
                // is off the square's diagonal, so "follow the pointer" and "hold
                // the opposite corner" cannot both hold. The anchor request lands
                // last and wins, so the outcome falls out of what anchors the
                // rectangle, and is a consequence of the anchoring rather than a
                // free choice. When the anchor is a vertex (the essential- and
                // specified-vertex branches, anchored on v0): dragging V0/V1/V3
                // moves the anchor itself, so the pointer is followed exactly and
                // the opposite corner slides; dragging V2 leaves the anchor at the
                // opposite corner, so that corner holds and the pointer is not
                // reached. When the anchor is the center, it is the center that
                // holds, and both the pointer and the opposite corner give. The
                // rectangle stays square in every case.
                //
                // Each caller below is ordered and gated accordingly.

                // The center that `workspace` implies along dimension `dim`.
                const centerComponent = (dim) =>
                    workspace.v2[dim]
                        .add(workspace.v0[dim])
                        .divide(2)
                        .simplify();

                // Request `specifiedHeight` (off array key `heightKey`) and
                // then `specifiedWidth` (off `widthKey`), for the dimensions
                // this update touches, if either size changed (rules 1 and 3).
                const sizeVarNames = ["specifiedWidth", "specifiedHeight"];
                const pushSizes = async (widthKey, heightKey) => {
                    const sizes = [];
                    let changed = false;
                    for (const [dim, arrayKey] of [
                        [1, heightKey],
                        [0, widthKey],
                    ]) {
                        if (arrayKey === undefined) {
                            continue;
                        }
                        const sizeVarName = sizeVarNames[dim];
                        const size = evaluateToNumber(
                            workspace.v2[dim].subtract(workspace.v0[dim]),
                        );
                        if (size !== (await stateValues[sizeVarName])) {
                            changed = true;
                        }
                        sizes.push({
                            setDependency:
                                dependencyNamesByKey[arrayKey][sizeVarName],
                            desiredValue: size,
                        });
                    }
                    if (changed) {
                        instructions.push(...sizes);
                    }
                };

                if (globalDependencyValues.numVerticesSpecified === 0) {
                    if (globalDependencyValues.haveSpecifiedCenter) {
                        // width, height, center

                        await pushSizes(keyX, keyY);

                        // Rule 2: the center lands after the sizes.
                        // y before x, so the first coordinate lands last,
                        // and wins when two reach one value (D65 decision 2)
                        if (keyY !== undefined) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[keyY].specifiedCenter,
                                desiredValue: centerComponent(1),
                            });
                        }
                        if (keyX !== undefined) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[keyX].specifiedCenter,
                                desiredValue: centerComponent(0),
                            });
                        }
                    } else {
                        // width, height, essential vertex

                        await pushSizes(keyV2X, keyV2Y);

                        // Rule 2: the anchor lands after the sizes. Every array
                        // key in this branch carries the `essentialVertex`
                        // dependency for its dimension, so the anchor can be
                        // pinned off whichever key touched the dimension.
                        // y before x, so the first coordinate lands last,
                        // and wins when two reach one value (D65 decision 2)
                        if (keyY !== undefined) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[keyY].essentialVertex,
                                desiredValue: workspace.v0[1].simplify(),
                            });
                        }
                        if (keyX !== undefined) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[keyX].essentialVertex,
                                desiredValue: workspace.v0[0].simplify(),
                            });
                        }
                    }
                } else if (globalDependencyValues.numVerticesSpecified === 1) {
                    if (globalDependencyValues.haveSpecifiedCenter) {
                        // 1 vertex, center
                        //
                        // The center's writes, y before x, then the vertex's:
                        // the vertex's first coordinate lands last, and wins
                        // when two reach one value (D65 decision 2).

                        if (keyV2Y !== undefined) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[keyV2Y]
                                        .specifiedCenter,
                                desiredValue: centerComponent(1),
                            });
                        }
                        if (keyV2X !== undefined) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[keyV2X]
                                        .specifiedCenter,
                                desiredValue: centerComponent(0),
                            });
                        }
                        if (keyV0Y !== undefined) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[keyV0Y].verticesAttr,
                                desiredValue: workspace.v0[1].simplify(),
                                variableIndex: 0,
                            });
                        }
                        if (keyV0X !== undefined) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[keyV0X].verticesAttr,
                                desiredValue: workspace.v0[0].simplify(),
                                variableIndex: 0,
                            });
                        }
                    } else {
                        // 1 vertex, width, height
                        //
                        // A size attribute here can be a self-reference just as in
                        // the `numVerticesSpecified === 0` cases above, so the same
                        // rules apply.

                        await pushSizes(keyV2X, keyV2Y);

                        // Rule 2: the anchor lands after the sizes. Every array
                        // key in this branch carries the `verticesAttr`
                        // dependency for its dimension, so the anchor can be
                        // pinned off whichever key touched the dimension.
                        // y before x, so the first coordinate lands last,
                        // and wins when two reach one value (D65 decision 2)
                        if (keyY !== undefined) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[keyY].verticesAttr,
                                desiredValue: workspace.v0[1].simplify(),
                                variableIndex: 0,
                            });
                        }
                        if (keyX !== undefined) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[keyX].verticesAttr,
                                desiredValue: workspace.v0[0].simplify(),
                                variableIndex: 0,
                            });
                        }
                    }
                } else {
                    // 2 vertices
                    //
                    // The far vertex's writes, y before x, then the first
                    // vertex's: its first coordinate lands last, and wins
                    // when two reach one value (D65 decision 2).

                    if (keyV2Y !== undefined) {
                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[keyV2Y].verticesAttr,
                            desiredValue: workspace.v2[1],
                            variableIndex: 0,
                        });
                    }
                    if (keyV2X !== undefined) {
                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[keyV2X].verticesAttr,
                            desiredValue: workspace.v2[0],
                            variableIndex: 0,
                        });
                    }
                    if (keyV0Y !== undefined) {
                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[keyV0Y].verticesAttr,
                            desiredValue: workspace.v0[1],
                            variableIndex: 0,
                        });
                    }
                    if (keyV0X !== undefined) {
                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[keyV0X].verticesAttr,
                            desiredValue: workspace.v0[0],
                            variableIndex: 0,
                        });
                    }
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.numVertices = {
            description: "The number of vertices (always 4 for a rectangle).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            forRenderer: true,
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { numVertices: 4 } }),
        };

        return stateVariableDefinitions;
    }

    async moveRectangleCenter({
        center,
        transient,
        skippable,
        actionId,
        sourceDetails,
        sourceInformation = {},
        skipRendererUpdate = false,
        pointRole = "rectangle",
    }) {
        if (!transient) {
            skippable = false;
        }

        if (pointRole !== "rectangle") {
            console.warn(`Invalid pointRole for rectangle: ${pointRole}`);
            return;
        }

        // Center must be 2D for rectangle
        if (!Array.isArray(center) || center.length !== 2) {
            return;
        }

        if (!center.every((x) => Number.isFinite(x))) {
            console.warn(
                `Invalid center coordinates for ${pointRole} move: ${center.join(", ")}`,
            );
            return;
        }

        if (!(await this.stateValues.draggable)) {
            return;
        }

        let updateInstructions = [
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "center",
                value: center.map((x) => me.fromAst(x)),
                sourceDetails,
            },
        ];

        const performUpdateArgs = {
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate,
        };

        if (transient) {
            performUpdateArgs.transient = true;
            performUpdateArgs.skippable = skippable;
        } else {
            performUpdateArgs.event = {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: {
                    center,
                },
            };
        }

        return await this.coreFunctions.performUpdate(performUpdateArgs);
    }

    async changeWidth({
        width,
        transient,
        skippable,
        actionId,
        sourceDetails,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (!transient) {
            skippable = false;
        }

        if (!Number.isFinite(width)) {
            console.warn(`Invalid width for rectangle change: width=${width}`);
            return;
        }

        if (!(await this.stateValues.verticesDraggable)) {
            return;
        }

        let updateInstructions = [
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "width",
                value: Math.max(0, width),
                sourceDetails,
            },
        ];

        const performUpdateArgs = {
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate,
        };

        if (transient) {
            performUpdateArgs.transient = true;
            performUpdateArgs.skippable = skippable;
        } else {
            performUpdateArgs.event = {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: {
                    width,
                },
            };
        }

        return await this.coreFunctions.performUpdate(performUpdateArgs);
    }

    async changeHeight({
        height,
        transient,
        skippable,
        actionId,
        sourceDetails,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (!transient) {
            skippable = false;
        }

        if (!Number.isFinite(height)) {
            console.warn(
                `Invalid height for rectangle change: height=${height}`,
            );
            return;
        }

        if (!(await this.stateValues.verticesDraggable)) {
            return;
        }

        let updateInstructions = [
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "height",
                value: Math.max(0, height),
                sourceDetails,
            },
        ];

        const performUpdateArgs = {
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate,
        };

        if (transient) {
            performUpdateArgs.transient = true;
            performUpdateArgs.skippable = skippable;
        } else {
            performUpdateArgs.event = {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: {
                    height,
                },
            };
        }

        return await this.coreFunctions.performUpdate(performUpdateArgs);
    }

    async movePolygon({
        pointCoords,
        transient,
        sourceDetails,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        let numVerticesMoved = Object.keys(pointCoords).length;

        if (numVerticesMoved === 1) {
            // single vertex dragged
            if (!(await this.stateValues.verticesDraggable)) {
                return;
            }
        } else {
            // whole rectangle dragged
            if (!(await this.stateValues.draggable)) {
                return;
            }
            // one with a vertex that isn't a number doesn't move
            // (`allFinite`)
            if (!allFinite(await this.stateValues.numericalVertices)) {
                return;
            }
        }

        if (!(await this.stateValues.preserveSimilarity)) {
            return await this._moveRectangleVertices({
                pointCoords,
                transient,
                sourceDetails,
                actionId,
                sourceInformation,
                skipRendererUpdate,
            });
        }

        // A rectangle that is `rigid` or has `preserveSimilarity` ends a drag
        // only in a move its attributes allow, as a polygon does (INT-4,
        // `Polyline._keepSimilar`). It stays upright, so it never turns: a
        // drag of a vertex scales it about its center (`rotateAround`) when
        // it may dilate, else translates it, as a polygon that may not turn
        // does. When its writes or its constraints would end the drag
        // otherwise, the drag is refused.
        const context = await this._rectangleDragContext(
            numVerticesMoved === 1 ? Number(Object.keys(pointCoords)[0]) : null,
        );
        if (!context) {
            // a vertex that isn't a number: nothing to keep
            return await this._moveRectangleVertices({
                pointCoords,
                transient,
                sourceDetails,
                actionId,
                sourceInformation,
                skipRendererUpdate,
            });
        }
        let movedCoords = pointCoords;
        if (numVerticesMoved === 1) {
            const targets = rectangleVertexDragMove(
                context,
                pointCoords[context.draggedVertex],
            );
            if (!targets) {
                // no move it allows: it stays
                return await this.coreFunctions.updateRenderers({
                    actionId,
                    sourceInformation,
                    skipRendererUpdate,
                });
            }
            movedCoords = { ...targets };
        }

        const tentative = this.coreFunctions.beginTentativeWrites();
        try {
            await this._moveRectangleVertices({
                pointCoords: movedCoords,
                transient,
                sourceDetails,
                actionId,
                sourceInformation,
                skipRendererUpdate: true,
                eventPointCoords: pointCoords,
            });
            if (
                !allowedSimilarMove(
                    context,
                    await this.stateValues.numericalVertices,
                )
            ) {
                if (tentative) {
                    // what the vertices read stays as written
                    await this.coreFunctions.endTentativeWrites({
                        tentative,
                        undo: true,
                    });
                } else {
                    // writes were already tentative: write the vertices back
                    const vertexComponents = {};
                    for (const [
                        ind,
                        vertex,
                    ] of context.originalVertices.entries()) {
                        vertexComponents[ind + ",0"] = me.fromAst(vertex[0]);
                        vertexComponents[ind + ",1"] = me.fromAst(vertex[1]);
                    }
                    await this.coreFunctions.performUpdate({
                        updateInstructions: [
                            {
                                updateType: "updateValue",
                                componentIdx: this.componentIdx,
                                stateVariable: "vertices",
                                value: vertexComponents,
                            },
                        ],
                        transient,
                        actionId,
                        sourceInformation,
                        skipRendererUpdate: true,
                    });
                }
            }
        } finally {
            if (tentative) {
                await this.coreFunctions.endTentativeWrites({
                    tentative,
                    undo: false,
                });
            }
        }

        return await this.coreFunctions.updateRenderers({
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    /**
     * What a drag of a rectangle with `preserveSimilarity` (which `rigid`
     * turns on) is checked against (`allowedSimilarMove`): its vertices
     * before the drag and the moves its attributes allow, never a turn.
     * `null` when a vertex isn't a number.
     */
    async _rectangleDragContext(draggedVertex) {
        // copied: the array the state variable gives is updated in place
        const originalVertices = (await this.stateValues.numericalVertices).map(
            (v) => [...v],
        );
        if (
            !allFinite(originalVertices) ||
            !originalVertices.every((v) => v.length === 2)
        ) {
            return null;
        }
        const centroid = [0, 1].map(
            (dim) =>
                originalVertices.reduce((sum, v) => sum + v[dim], 0) /
                originalVertices.length,
        );
        let center = centroid;
        const rotateAround = await this.stateValues.rotateAround;
        if (rotateAround === "vertex") {
            const vertex =
                originalVertices[(await this.stateValues.rotationVertex) - 1];
            if (vertex) {
                center = vertex;
            }
        } else if (rotateAround === "point") {
            const rotationCenter =
                await this.stateValues.rotationCenterPrescribed;
            const tree = rotationCenter?.tree;
            if (
                Array.isArray(tree) &&
                ["vector", "tuple"].includes(tree[0]) &&
                tree.length === 3
            ) {
                const point = [1, 2].map((i) => evaluateToNumber(tree[i]));
                if (point.every(Number.isFinite)) {
                    center = point;
                }
            }
        }
        return {
            originalVertices,
            draggedVertex,
            askedTranslation: draggedVertex === null,
            allowTranslation: await this.stateValues.allowTranslation,
            allowRotation: false,
            allowDilation: await this.stateValues.allowDilation,
            minShrink: await this.stateValues.minShrink,
            centers: [center],
        };
    }

    /**
     * Write a drag of the rectangle's vertices (`pointCoords`, by index),
     * with the rigid-translation follow-up after a whole drag.
     * `eventPointCoords` is what the reader asked for, recorded with the
     * drag.
     */
    async _moveRectangleVertices({
        pointCoords,
        transient,
        sourceDetails,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
        eventPointCoords = pointCoords,
    }) {
        const numVerticesMoved = Object.keys(pointCoords).length;

        let updateInstructions = [];

        let vertexComponents = {};

        for (let ind in pointCoords) {
            vertexComponents[ind + ",0"] = me.fromAst(pointCoords[ind][0]);
            vertexComponents[ind + ",1"] = me.fromAst(pointCoords[ind][1]);
        }

        if (numVerticesMoved === 1) {
            // When dragging a rectangle corner, add additional instructions
            // if they are needed to ensure the opposite corner doesn't move

            let ind = Number(Object.keys(pointCoords)[0]);
            let vertexX = me.fromAst(pointCoords[ind][0]);
            let vertexY = me.fromAst(pointCoords[ind][1]);

            let oppositeInd = (ind + 2) % 4;
            let vertices = await this.stateValues.vertices;
            let oppositeX = vertices[oppositeInd][0];
            let oppositeY = vertices[oppositeInd][1];

            if ((await this.stateValues.numVerticesSpecified) < 2) {
                if (await this.stateValues.haveSpecifiedCenter) {
                    // 1 vertex (or essential vertex) and center

                    let centerX, centerY;
                    if (ind === 0) {
                        centerX = vertexX.add(oppositeX).divide(2);
                        centerY = vertexY.add(oppositeY).divide(2);
                    } else if (ind === 1) {
                        centerY = vertexY.add(oppositeY).divide(2);
                    } else if (ind === 3) {
                        centerX = vertexX.add(oppositeX).divide(2);
                    }

                    if (centerX !== undefined) {
                        updateInstructions.push({
                            updateType: "updateValue",
                            componentIdx: this.componentIdx,
                            stateVariable: "specifiedCenter",
                            value: { 0: centerX.simplify() },
                        });
                    }
                    if (centerY !== undefined) {
                        updateInstructions.push({
                            updateType: "updateValue",
                            componentIdx: this.componentIdx,
                            stateVariable: "specifiedCenter",
                            value: { 1: centerY.simplify() },
                        });
                    }
                } else {
                    // 1 vertex (or essential vertex), width and height

                    let width, height;
                    if (ind === 0) {
                        width = oppositeX.subtract(vertexX);
                        height = oppositeY.subtract(vertexY);
                    } else if (ind === 1) {
                        height = oppositeY.subtract(vertexY);
                    } else if (ind === 3) {
                        width = oppositeX.subtract(vertexX);
                    }

                    if (width !== undefined) {
                        updateInstructions.push({
                            updateType: "updateValue",
                            componentIdx: this.componentIdx,
                            stateVariable: "specifiedWidth",
                            value: width.simplify(),
                        });
                    }
                    if (height !== undefined) {
                        updateInstructions.push({
                            updateType: "updateValue",
                            componentIdx: this.componentIdx,
                            stateVariable: "specifiedHeight",
                            value: height.simplify(),
                        });
                    }
                }
            }
        }

        // The vertices go last, for the same reason the inverse of `vertices`
        // requests the sizes before the position: a size set just above may be a
        // self-reference such as height="$R.width", whose write-back re-derives
        // the vertices from the rectangle's pre-update center. Requesting the
        // dragged vertices afterwards puts the drag's own position last, so it
        // wins over that stale one.
        updateInstructions.push({
            updateType: "updateValue",
            componentIdx: this.componentIdx,
            stateVariable: "vertices",
            value: vertexComponents,
            sourceDetails,
        });

        // Note: we set skipRendererUpdate to true
        // so that we can make further adjustments before the renderers are updated
        if (transient) {
            await this.coreFunctions.performUpdate({
                updateInstructions,
                transient,
                actionId,
                sourceInformation,
                skipRendererUpdate: true,
            });
        } else {
            await this.coreFunctions.performUpdate({
                updateInstructions,
                actionId,
                sourceInformation,
                skipRendererUpdate: true,
                event: {
                    verb: "interacted",
                    object: {
                        componentIdx: this.componentIdx,
                        componentType: this.componentType,
                    },
                    result: {
                        pointCoordinates: eventPointCoords,
                    },
                },
            });
        }

        // we will attempt to preserve the relationship among all the vertices
        // so that we have a rigid translation
        // when the whole rectangle is moved.
        // This procedure may preserve the rigid translation
        // even if a subset of the vertices are constrained.

        // if dragged the whole rectangle that is based on two points (vertices and/or center),
        // address case where only one point is constrained
        // to make rectangle just translate in this case
        if (numVerticesMoved > 1) {
            let numVerticesSpecified =
                await this.stateValues.numVerticesSpecified;

            if (
                numVerticesSpecified > 1 ||
                (numVerticesSpecified === 1 &&
                    (await this.stateValues.haveSpecifiedCenter))
            ) {
                let resultingNumericalVertices =
                    await this.stateValues.numericalVertices;

                let numericalPoints, resultingNumericalPoints;

                if (numVerticesSpecified > 1) {
                    // just look at first and third vertex
                    numericalPoints = [pointCoords[0], pointCoords[2]];
                    resultingNumericalPoints = [
                        resultingNumericalVertices[0],
                        resultingNumericalVertices[2],
                    ];
                } else {
                    // just look at center and first vertex
                    // (calculate center from first and third vertex)

                    let numericalCenter = [
                        (pointCoords[0][0] + pointCoords[2][0]) / 2,
                        (pointCoords[0][1] + pointCoords[2][1]) / 2,
                    ];

                    let resultingNumericalCenter = [
                        (resultingNumericalVertices[0][0] +
                            resultingNumericalVertices[2][0]) /
                            2,
                        (resultingNumericalVertices[0][1] +
                            resultingNumericalVertices[2][1]) /
                            2,
                    ];

                    numericalPoints = [numericalCenter, pointCoords[0]];
                    resultingNumericalPoints = [
                        resultingNumericalCenter,
                        resultingNumericalVertices[0],
                    ];
                }

                let pointsChanged = [];
                let numPointsChanged = 0;

                for (let [ind, pt] of numericalPoints.entries()) {
                    if (
                        !pt.every(
                            (v, i) => v === resultingNumericalPoints[ind][i],
                        )
                    ) {
                        pointsChanged.push(ind);
                        numPointsChanged++;
                    }
                }

                if (numPointsChanged === 1) {
                    // One of the defining points (center or vertex)
                    // was altered from the requested location
                    // while the other point stayed at the requested location.
                    // We interpret this as one point being constrained and the second one being free
                    // and we move the second point to keep their relative position fixed.

                    let changedInd = pointsChanged[0];

                    let orig1 = numericalPoints[changedInd];
                    let changed1 = resultingNumericalPoints[changedInd];
                    let changevec1 = orig1.map((v, i) => v - changed1[i]);

                    let newNumericalVertices = [];

                    for (let i = 0; i < 4; i++) {
                        newNumericalVertices.push(
                            pointCoords[i].map((v, j) => v - changevec1[j]),
                        );
                    }

                    let newVertexComponents = {};

                    for (let ind in newNumericalVertices) {
                        newVertexComponents[ind + ",0"] = me.fromAst(
                            newNumericalVertices[ind][0],
                        );
                        newVertexComponents[ind + ",1"] = me.fromAst(
                            newNumericalVertices[ind][1],
                        );
                    }

                    let newInstructions = [
                        {
                            updateType: "updateValue",
                            componentIdx: this.componentIdx,
                            stateVariable: "vertices",
                            value: newVertexComponents,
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
        }

        // if no modifications were made, still need to update renderers
        // as original update was performed with skipping renderer update
        return await this.coreFunctions.updateRenderers({
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }
}

/**
 * Where a drag of vertex `context.draggedVertex` of a rectangle with
 * `preserveSimilarity` to `to` takes its vertices (`Rectangle.movePolygon`):
 * a uniform scale about the center (`context.centers[0]`) that brings the
 * vertex nearest `to`, no nearer the center than `minShrink`, when it may
 * dilate; else a translation by as much as the vertex was dragged, when it
 * may translate. `null` when it allows neither (the drag is refused).
 */
function rectangleVertexDragMove(context, to) {
    const { originalVertices, draggedVertex } = context;
    const from = originalVertices[draggedVertex];
    if (!from || !Array.isArray(to) || !to.every(Number.isFinite)) {
        return null;
    }
    if (context.allowDilation) {
        const center = context.centers[0];
        const fromCenter = [from[0] - center[0], from[1] - center[1]];
        const toCenter = [to[0] - center[0], to[1] - center[1]];
        const distanceSquared = fromCenter[0] ** 2 + fromCenter[1] ** 2;
        if (!(distanceSquared > 0)) {
            return null;
        }
        let scale =
            (toCenter[0] * fromCenter[0] + toCenter[1] * fromCenter[1]) /
            distanceSquared;
        // as near the center as `minShrink` allows, and never through it
        // (that would be a half turn)
        const distance = Math.sqrt(distanceSquared);
        if (scale < 1 && scale * distance < context.minShrink) {
            scale = Math.min(1, context.minShrink / distance);
        }
        if (!(scale > 0)) {
            return null;
        }
        return originalVertices.map((v) => [
            center[0] + scale * (v[0] - center[0]),
            center[1] + scale * (v[1] - center[1]),
        ]);
    }
    if (context.allowTranslation) {
        const shift = [to[0] - from[0], to[1] - from[1]];
        return originalVertices.map((v) => [v[0] + shift[0], v[1] + shift[1]]);
    }
    return null;
}
