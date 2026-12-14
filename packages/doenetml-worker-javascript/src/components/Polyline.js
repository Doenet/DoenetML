import {
    convertValueToMathExpression,
    returnGraphicalStyleDescriptionDefinitions,
} from "@doenet/utils";
import {
    returnNumberDisplayAttributeComponentShadowing,
    returnNumberDisplayAttributes,
    returnNumberDisplayStateVariableDefinitions,
} from "../utils/numberDisplay";
import GraphicalComponent from "./abstract/GraphicalComponent";
import me from "math-expressions";
import { returnStickyGroupDefinitions } from "../utils/constraints";
import { evaluateToNumber } from "../utils/math";
import { allFinite } from "../utils/graphical";
import { arrayKeysInFirstWriteOrder } from "../utils/firstWriteOrder";

export default class Polyline extends GraphicalComponent {
    static missingWhenEntriesMissing = ["vertices"];
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            movePolyline: this.movePolyline.bind(this),
            movePolylineCenter: this.movePolylineCenter.bind(this),
            finalizePolylinePosition: this.finalizePolylinePosition.bind(this),
            reflectPolyline: this.reflectPolyline.bind(this),
            polylineClicked: this.polylineClicked.bind(this),
            polylineFocused: this.polylineFocused.bind(this),
        });
    }
    static componentType = "polyline";

    // missing while its content is only missing children (VALUES-2.3,
    // `BaseComponent.missingWhenContentMissing`)
    static missingWhenContentMissing = true;
    static styleOverrideCategories = ["line"];

    static componentDocs = {
        summary: "A polyline (open polygon) defined by a list of vertices",
    };
    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.draggable = {
            description: "Whether the polyline can be dragged on a graph.",
            createComponentOfType: "boolean",
            createStateVariable: "draggable",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };

        attributes.verticesDraggable = {
            createComponentOfType: "boolean",
            description:
                "Whether individual vertices may be dragged independently.",
        };

        attributes.vertices = {
            createComponentOfType: "pointList",
            description: "The list of vertex points that define the shape.",
        };

        attributes.showCoordsWhenDragging = {
            description: "Whether to show coordinate labels while dragging.",
            createComponentOfType: "boolean",
            createStateVariable: "showCoordsWhenDragging",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };

        attributes.rigid = {
            description:
                "Whether the polyline is treated as rigid (preserves shape under drag).",
            createComponentOfType: "boolean",
            createStateVariable: "rigid",
            defaultValue: false,
            public: true,
        };

        attributes.preserveSimilarity = {
            createComponentOfType: "boolean",
            description:
                "Whether the shape is preserved up to similarity (uniform scaling) under drag.",
        };

        // Vertices displayed for rotations when rigid/preserveSimilarity.
        // Entries that don't correspond to vertex indices are ignored.
        // If no entries match a vertex, then all vertices are used
        attributes.rotationHandleVertices = {
            createComponentOfType: "numberList",
            createStateVariable: "rotationHandleVertices",
            defaultValue: [1],
            description:
                "Vertex indices that should display rotation handles when the shape is rigid or preserves similarity.",
        };

        attributes.rotateAround = {
            createComponentOfType: "text",
            createStateVariable: "rotateAround",
            toLowerCase: true,
            validValues: [
                {
                    value: "centroid",
                    description: "Rotate around the centroid of the shape.",
                },
                {
                    value: "vertex",
                    description:
                        "Rotate around the vertex specified by `rotationVertex`.",
                },
                {
                    value: "point",
                    description:
                        "Rotate around the explicit point given by `rotationCenter`.",
                },
            ],
            defaultValue: "centroid",
            description: "What point to rotate the shape around.",
        };

        attributes.rotationCenter = {
            createComponentOfType: "point",
            createStateVariable: "rotationCenterPrescribed",
            defaultValue: null,
            description:
                "The point to rotate around when rotateAround is 'point'.",
        };

        attributes.rotationVertex = {
            createComponentOfType: "integer",
            createStateVariable: "rotationVertex",
            defaultValue: 1,
            description:
                "The vertex index to rotate around when rotateAround is 'vertex'.",
        };

        attributes.allowRotation = {
            description: "Whether the polyline can be rotated under drag.",
            createComponentOfType: "boolean",
            createStateVariable: "allowRotation",
            defaultValue: true,
            public: true,
        };

        attributes.allowTranslation = {
            description: "Whether the polyline can be translated under drag.",
            createComponentOfType: "boolean",
            createStateVariable: "allowTranslation",
            defaultValue: true,
            public: true,
        };

        attributes.allowDilation = {
            createComponentOfType: "boolean",
            description:
                "Whether the shape can be dilated (scaled) under drag.",
        };

        attributes.minShrink = {
            createComponentOfType: "number",
            createStateVariable: "minShrink",
            defaultValue: 0.1,
            description:
                "Minimum distance from the dragged vertex to the rotation center when a drag dilates the polyline (a distance, not a scaling factor).",
        };

        attributes.allowReflection = {
            description:
                "Whether the polyline can be reflected by the reflect action (`reflectPolyline`, or `reflectPolygon` on a polygon). Drags don't check it: a drag of a polyline that is `rigid` or has `preserveSimilarity` never reflects it.",
            createComponentOfType: "boolean",
            createStateVariable: "allowReflection",
            defaultValue: true,
            public: true,
        };

        Object.assign(attributes, returnNumberDisplayAttributes());

        return attributes;
    }

    static returnChildGroups() {
        let groups = super.returnChildGroups();
        // groups.push({
        //     group: "vertexConstraints",
        //     componentTypes: ["vertexConstraints"],
        // });
        // groups.push({
        //     group: "edgeConstraints",
        //     componentTypes: ["edgeConstraints"],
        // });

        return groups;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnNumberDisplayStateVariableDefinitions(),
        );

        Object.assign(stateVariableDefinitions, returnStickyGroupDefinitions());

        Object.assign(
            stateVariableDefinitions,
            returnGraphicalStyleDescriptionDefinitions({
                kind: "stroke",
                noun: "polyline",
            }),
        );

        stateVariableDefinitions.preserveSimilarity = {
            description:
                "Whether the polyline preserves its shape (up to similarity).",
            public: true,
            hasEssential: true,
            defaultValue: false,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({
                preserveSimilarityAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "preserveSimilarity",
                    variableNames: ["value"],
                },
                rigid: {
                    dependencyType: "stateVariable",
                    variableName: "rigid",
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.rigid) {
                    return { setValue: { preserveSimilarity: true } };
                }

                if (dependencyValues.preserveSimilarityAttr !== null) {
                    return {
                        setValue: {
                            preserveSimilarity:
                                dependencyValues.preserveSimilarityAttr
                                    .stateValues.value,
                        },
                    };
                }

                return {
                    useEssentialOrDefaultValue: { preserveSimilarity: true },
                };
            },
        };

        stateVariableDefinitions.allowDilation = {
            description: "Whether the polyline can be dilated under drag.",
            public: true,
            hasEssential: true,
            defaultValue: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({
                allowDilationAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "allowDilation",
                    variableNames: ["value"],
                },
                rigid: {
                    dependencyType: "stateVariable",
                    variableName: "rigid",
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.rigid) {
                    return { setValue: { allowDilation: false } };
                }

                if (dependencyValues.allowDilationAttr !== null) {
                    return {
                        setValue: {
                            allowDilation:
                                dependencyValues.allowDilationAttr.stateValues
                                    .value,
                        },
                    };
                }

                return { useEssentialOrDefaultValue: { allowDilation: true } };
            },
        };

        stateVariableDefinitions.verticesDraggable = {
            description: "Whether each vertex can be dragged independently.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            hasEssential: true,
            forRenderer: true,
            returnDependencies: () => ({
                verticesDraggableAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "verticesDraggable",
                    variableNames: ["value"],
                },
                draggable: {
                    dependencyType: "stateVariable",
                    variableName: "draggable",
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.verticesDraggableAttr) {
                    return {
                        setValue: {
                            verticesDraggable:
                                dependencyValues.verticesDraggableAttr
                                    .stateValues.value,
                        },
                    };
                } else {
                    return {
                        useEssentialOrDefaultValue: {
                            verticesDraggable: {
                                defaultValue: dependencyValues.draggable,
                            },
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.vertexIndicesDraggable = {
            forRenderer: true,
            returnDependencies: () => ({
                verticesDraggable: {
                    dependencyType: "stateVariable",
                    variableName: "verticesDraggable",
                },
                numVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numVertices",
                },
                rigid: {
                    dependencyType: "stateVariable",
                    variableName: "rigid",
                },
                preserveSimilarity: {
                    dependencyType: "stateVariable",
                    variableName: "preserveSimilarity",
                },
                rotationHandleVertices: {
                    dependencyType: "stateVariable",
                    variableName: "rotationHandleVertices",
                },
                rotateAround: {
                    dependencyType: "stateVariable",
                    variableName: "rotateAround",
                },
                rotationVertex: {
                    dependencyType: "stateVariable",
                    variableName: "rotationVertex",
                },
            }),
            definition({ dependencyValues }) {
                let vertexIndicesDraggable = [];

                if (dependencyValues.verticesDraggable) {
                    if (
                        dependencyValues.rigid ||
                        dependencyValues.preserveSimilarity
                    ) {
                        let rotationVertex =
                            dependencyValues.rotateAround === "vertex"
                                ? dependencyValues.rotationVertex
                                : null;
                        for (let vertexNum of dependencyValues.rotationHandleVertices) {
                            if (
                                Number.isInteger(vertexNum) &&
                                vertexNum > 0 &&
                                vertexNum <= dependencyValues.numVertices &&
                                vertexNum !== rotationVertex
                            ) {
                                vertexIndicesDraggable.push(vertexNum - 1);
                            }
                        }

                        if (vertexIndicesDraggable.length === 0) {
                            vertexIndicesDraggable = [
                                ...Array(dependencyValues.numVertices).keys(),
                            ].filter((x) => x !== rotationVertex - 1);
                        }
                    } else {
                        vertexIndicesDraggable = [
                            ...Array(dependencyValues.numVertices).keys(),
                        ];
                    }
                }
                return { setValue: { vertexIndicesDraggable } };
            },
        };

        stateVariableDefinitions.numVertices = {
            description: "The number of vertices in the polyline.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            forRenderer: true,
            returnDependencies: () => ({
                vertices: {
                    dependencyType: "attributeComponent",
                    attributeName: "vertices",
                    variableNames: ["numPoints"],
                },
            }),
            definition: function ({ dependencyValues }) {
                if (dependencyValues.vertices !== null) {
                    return {
                        setValue: {
                            numVertices:
                                dependencyValues.vertices.stateValues.numPoints,
                        },
                    };
                } else {
                    return { setValue: { numVertices: 0 } };
                }
            },
        };

        stateVariableDefinitions.numDimensions = {
            description: "The number of dimensions the polyline lives in.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies() {
                return {
                    vertices: {
                        dependencyType: "attributeComponent",
                        attributeName: "vertices",
                        variableNames: ["numDimensions"],
                    },
                };
            },
            definition: function ({ dependencyValues }) {
                if (dependencyValues.vertices !== null) {
                    let numDimensions =
                        dependencyValues.vertices.stateValues.numDimensions;
                    return {
                        setValue: { numDimensions: Math.max(2, numDimensions) },
                        checkForActualChange: { numDimensions: true },
                    };
                } else {
                    // polyline through zero vertices
                    return { setValue: { numDimensions: 2 } };
                }
            },
        };

        // Variable to store the desired value when inverting unconstrainedVertices.
        // Used in movePolygon to detect if constraints changed a value.
        stateVariableDefinitions.desiredUnconstrainedVertices = {
            isArray: true,
            numDimensions: 2,
            hasEssential: true,
            doNotShadowEssential: true,
            // a save holds a math-expression as its tree, so a restored value
            // must be made a math-expression again
            set: (x) => (x === null ? null : convertValueToMathExpression(x)),
            entryPrefixes: [
                "desiredUnconstrainedVertexX",
                "desiredUnconstrainedVertex",
            ],
            defaultValueByArrayKey: () => null,
            getArrayKeysFromVarName({
                arrayEntryPrefix,
                varEnding,
                arraySize,
            }) {
                if (arrayEntryPrefix === "desiredUnconstrainedVertexX") {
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
            returnArraySizeDependencies: () => ({
                numVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numVertices",
                },
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [
                    dependencyValues.numVertices,
                    dependencyValues.numDimensions,
                ];
            },
            returnArrayDependenciesByKey() {
                return { dependenciesByKey: {} };
            },
            arrayDefinitionByKey({ arrayKeys }) {
                let useEssential = {};

                for (let arrayKey of arrayKeys) {
                    useEssential[arrayKey] = true;
                }

                return {
                    useEssentialOrDefaultValue: {
                        desiredUnconstrainedVertices: useEssential,
                    },
                };
            },
            async inverseArrayDefinitionByKey({ desiredStateVariableValues }) {
                let essentialVertices = {};

                for (let arrayKey in desiredStateVariableValues.desiredUnconstrainedVertices) {
                    essentialVertices[arrayKey] =
                        desiredStateVariableValues.desiredUnconstrainedVertices[
                            arrayKey
                        ];
                }

                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "desiredUnconstrainedVertices",
                            value: essentialVertices,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.unconstrainedVertices = {
            isLocation: true,
            isArray: true,
            numDimensions: 2,
            entryPrefixes: ["unconstrainedVertexX", "unconstrainedVertex"],
            returnEntryDimensions: (prefix) =>
                prefix === "unconstrainedVertex" ? 1 : 0,
            set: (x) => (x === null ? null : convertValueToMathExpression(x)),
            getArrayKeysFromVarName({
                arrayEntryPrefix,
                varEnding,
                arraySize,
            }) {
                if (arrayEntryPrefix === "unconstrainedVertexX") {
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
            getAllArrayKeys(arraySize, flatten = true, desiredSize) {
                function getAllArrayKeysSub(subArraySize) {
                    if (subArraySize.length === 1) {
                        // array of numbers from 0 to subArraySize[0], cast to strings
                        return Array.from(Array(subArraySize[0]), (_, i) =>
                            String(i),
                        );
                    } else {
                        let currentSize = subArraySize[0];
                        let subSubKeys = getAllArrayKeysSub(
                            subArraySize.slice(1),
                        );
                        let subKeys = [];
                        for (let ind = 0; ind < currentSize; ind++) {
                            if (flatten) {
                                subKeys.push(
                                    ...subSubKeys.map((x) => ind + "," + x),
                                );
                            } else {
                                subKeys.push(
                                    subSubKeys.map((x) => ind + "," + x),
                                );
                            }
                        }
                        return subKeys;
                    }
                }

                if (desiredSize) {
                    // if have desired size, then assume specify size after wrapping components
                    // I.e., use actual array size, with first component
                    // replaced with desired size
                    if (desiredSize.length === 0 || !arraySize) {
                        return [];
                    } else {
                        let desiredSizeOfWholeArray = [...arraySize];
                        desiredSizeOfWholeArray[0] = desiredSize[0];
                        return getAllArrayKeysSub(desiredSizeOfWholeArray);
                    }
                } else if (!arraySize || arraySize.length === 0) {
                    return [];
                } else {
                    return getAllArrayKeysSub(arraySize);
                }
            },
            arrayVarNameFromPropIndex(propIndex, varName) {
                if (varName === "unconstrainedVertices") {
                    if (propIndex.length === 1) {
                        return "unconstrainedVertex" + propIndex[0];
                    } else {
                        // if propIndex has additional entries, ignore them
                        return `unconstrainedVertexX${propIndex[0]}_${propIndex[1]}`;
                    }
                }
                if (varName.slice(0, 19) === "unconstrainedVertex") {
                    // could be vertex or vertexX
                    let vertexNum = Number(varName.slice(19));
                    if (Number.isInteger(vertexNum) && vertexNum > 0) {
                        // if propIndex has additional entries, ignore them
                        return `unconstrainedVertexX${vertexNum}_${propIndex[0]}`;
                    }
                }
                return null;
            },
            returnArraySizeDependencies: () => ({
                numVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numVertices",
                },
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [
                    dependencyValues.numVertices,
                    dependencyValues.numDimensions,
                ];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    let [pointInd, dim] = arrayKey.split(",");
                    let varEnding =
                        Number(pointInd) + 1 + "_" + (Number(dim) + 1);

                    dependenciesByKey[arrayKey] = {
                        vertices: {
                            dependencyType: "attributeComponent",
                            attributeName: "vertices",
                            variableNames: ["pointX" + varEnding],
                        },
                        // just for inverse definition
                        desiredUnconstrainedVertices: {
                            dependencyType: "stateVariable",
                            variableName:
                                "desiredUnconstrainedVertexX" + varEnding,
                        },
                    };
                }
                return { dependenciesByKey };
            },
            arrayDefinitionByKey({ dependencyValuesByKey, arrayKeys }) {
                // console.log('array definition of polyline unconstrainedVertices');
                // console.log(JSON.parse(JSON.stringify(dependencyValuesByKey)))
                // console.log(arrayKeys);

                let unconstrainedVertices = {};

                for (let arrayKey of arrayKeys) {
                    let [pointInd, dim] = arrayKey.split(",");
                    let varEnding =
                        Number(pointInd) + 1 + "_" + (Number(dim) + 1);

                    let verticesAttr = dependencyValuesByKey[arrayKey].vertices;
                    if (
                        verticesAttr !== null &&
                        verticesAttr.stateValues["pointX" + varEnding]
                    ) {
                        unconstrainedVertices[arrayKey] =
                            verticesAttr.stateValues["pointX" + varEnding];
                    } else {
                        unconstrainedVertices[arrayKey] = me.fromAst("\uff3f");
                    }
                }

                return { setValue: { unconstrainedVertices } };
            },
            async inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
                initialChange,
                stateValues,
            }) {
                // console.log(`inverseArrayDefinition of unconstrainedVertices of polyline`);
                // console.log(desiredStateVariableValues)
                // console.log(JSON.parse(JSON.stringify(stateValues)))
                // console.log(dependencyValuesByKey);

                let instructions = [];

                // The first coordinate's write, of the first vertex, lands
                // last: the core keeps the write that lands last, so when two
                // reach one value (`vertices="($x, $x+1) …"`), the first
                // wins (INTERACTION-2.4), as for a point.
                for (let arrayKey of arrayKeysInFirstWriteOrder(
                    desiredStateVariableValues.unconstrainedVertices,
                )) {
                    let [pointInd, dim] = arrayKey.split(",");
                    let varEnding =
                        Number(pointInd) + 1 + "_" + (Number(dim) + 1);

                    if (
                        dependencyValuesByKey[arrayKey].vertices !== null &&
                        dependencyValuesByKey[arrayKey].vertices.stateValues[
                            "pointX" + varEnding
                        ]
                    ) {
                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[arrayKey].vertices,
                            desiredValue:
                                desiredStateVariableValues
                                    .unconstrainedVertices[arrayKey],
                            variableIndex: 0,
                        });

                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[arrayKey]
                                    .desiredUnconstrainedVertices,
                            desiredValue:
                                desiredStateVariableValues
                                    .unconstrainedVertices[arrayKey],
                        });
                    } else {
                        return { success: false };
                    }
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.haveConstrainedVertices = {
            returnDependencies: () => ({
                // vertexConstraintsChild: {
                //     dependencyType: "child",
                //     childGroups: ["vertexConstraints"],
                // },
                // edgeConstraintsChild: {
                //     dependencyType: "child",
                //     childGroups: ["edgeConstraints"],
                // },
                inStickyGroup: {
                    dependencyType: "stateVariable",
                    variableName: "inStickyGroup",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        haveConstrainedVertices:
                            // dependencyValues.vertexConstraintsChild.length >
                            //     0 ||
                            // dependencyValues.edgeConstraintsChild.length > 0 ||
                            dependencyValues.inStickyGroup,
                    },
                };
            },
        };

        stateVariableDefinitions.vertices = {
            public: true,
            description: "The vertices of the polyline.",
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
            getAllArrayKeys(arraySize, flatten = true, desiredSize) {
                function getAllArrayKeysSub(subArraySize) {
                    if (subArraySize.length === 1) {
                        // array of numbers from 0 to subArraySize[0], cast to strings
                        return Array.from(Array(subArraySize[0]), (_, i) =>
                            String(i),
                        );
                    } else {
                        let currentSize = subArraySize[0];
                        let subSubKeys = getAllArrayKeysSub(
                            subArraySize.slice(1),
                        );
                        let subKeys = [];
                        for (let ind = 0; ind < currentSize; ind++) {
                            if (flatten) {
                                subKeys.push(
                                    ...subSubKeys.map((x) => ind + "," + x),
                                );
                            } else {
                                subKeys.push(
                                    subSubKeys.map((x) => ind + "," + x),
                                );
                            }
                        }
                        return subKeys;
                    }
                }

                if (desiredSize) {
                    // if have desired size, then assume specify size after wrapping components
                    // I.e., use actual array size, with first component
                    // replaced with desired size
                    if (desiredSize.length === 0 || !arraySize) {
                        return [];
                    } else {
                        let desiredSizeOfWholeArray = [...arraySize];
                        desiredSizeOfWholeArray[0] = desiredSize[0];
                        return getAllArrayKeysSub(desiredSizeOfWholeArray);
                    }
                } else if (!arraySize || arraySize.length === 0) {
                    return [];
                } else {
                    return getAllArrayKeysSub(arraySize);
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
            returnArraySizeDependencies: () => ({
                numVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numVertices",
                },
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [
                    dependencyValues.numVertices,
                    dependencyValues.numDimensions,
                ];
            },
            stateVariablesDeterminingDependencies: [
                "preserveSimilarity",
                "haveConstrainedVertices",
            ],
            returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
                let globalDependencies = {
                    preserveSimilarity: {
                        dependencyType: "stateVariable",
                        variableName: "preserveSimilarity",
                    },
                    closed: {
                        dependencyType: "stateVariable",
                        variableName: "closed",
                    },
                    haveConstrainedVertices: {
                        dependencyType: "stateVariable",
                        variableName: "haveConstrainedVertices",
                    },
                    // used only in the inverse definition
                    rotationReferenceMapping: {
                        dependencyType: "stateVariable",
                        variableName: "rotationReferenceMapping",
                    },
                };
                let dependenciesByKey = {};
                if (
                    stateValues.haveConstrainedVertices ||
                    stateValues.preserveSimilarity
                ) {
                    globalDependencies.unconstrainedVertices = {
                        dependencyType: "stateVariable",
                        variableName: "unconstrainedVertices",
                    };
                    // globalDependencies.vertexConstraintsChild = {
                    //     dependencyType: "child",
                    //     childGroups: ["vertexConstraints"],
                    //     variableNames: ["constraintFunction"],
                    // };
                    // globalDependencies.edgeConstraintsChild = {
                    //     dependencyType: "child",
                    //     childGroups: ["edgeConstraints"],
                    //     variableNames: ["constraintFunction"],
                    // };
                } else {
                    for (let arrayKey of arrayKeys) {
                        let [pointInd, dim] = arrayKey.split(",");
                        let varEnding =
                            Number(pointInd) + 1 + "_" + (Number(dim) + 1);

                        dependenciesByKey[arrayKey] = {
                            unconstrainedVertex: {
                                dependencyType: "stateVariable",
                                variableName:
                                    "unconstrainedVertexX" + varEnding,
                            },
                        };
                    }
                }
                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({
                globalDependencyValues,
                dependencyValuesByKey,
                arrayKeys,
                arraySize,
            }) {
                // console.log("array definition of polyline vertices");
                // console.log(JSON.parse(JSON.stringify(globalDependencyValues)));
                // console.log(JSON.parse(JSON.stringify(dependencyValuesByKey)));
                // console.log(arrayKeys);
                // console.log(arraySize);

                let vertices = {};

                if (globalDependencyValues.haveConstrainedVertices) {
                    let constrainedVertices =
                        globalDependencyValues.unconstrainedVertices;

                    // if (
                    //     globalDependencyValues.edgeConstraintsChild.length > 0
                    // ) {
                    //     constrainedVertices =
                    //         globalDependencyValues.edgeConstraintsChild[0].stateValues.constraintFunction(
                    //             {
                    //                 unconstrainedVertices: constrainedVertices,
                    //                 closed: globalDependencyValues.closed,
                    //                 enforceRigid: true,
                    //                 allowRotation: false,
                    //             },
                    //         );
                    // }
                    // if (
                    //     globalDependencyValues.vertexConstraintsChild.length > 0
                    // ) {
                    //     constrainedVertices =
                    //         globalDependencyValues.vertexConstraintsChild[0].stateValues.constraintFunction(
                    //             constrainedVertices,
                    //             true,
                    //         );
                    // }

                    for (
                        let pointInd = 0;
                        pointInd < arraySize[0];
                        pointInd++
                    ) {
                        for (let dim = 0; dim < arraySize[1]; dim++) {
                            let arrayKey = pointInd + "," + dim;
                            vertices[arrayKey] =
                                constrainedVertices[pointInd][dim];
                        }
                    }
                } else if (globalDependencyValues.preserveSimilarity) {
                    // No constraints, so just give the unconstrained vertices.
                    // Since we preserve similarity, use global dependency values
                    for (
                        let pointInd = 0;
                        pointInd < arraySize[0];
                        pointInd++
                    ) {
                        for (let dim = 0; dim < arraySize[1]; dim++) {
                            let arrayKey = pointInd + "," + dim;
                            vertices[arrayKey] =
                                globalDependencyValues.unconstrainedVertices[
                                    pointInd
                                ][dim];
                        }
                    }
                } else {
                    // if we don't have constrainedVertices and not preserveSimilarity
                    // just copy the unconstrained vertices from the dependency values by key
                    for (let arrayKey of arrayKeys) {
                        vertices[arrayKey] =
                            dependencyValuesByKey[arrayKey].unconstrainedVertex;
                    }
                }

                return { setValue: { vertices } };
            },
            async inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                globalDependencyValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
                initialChange,
                stateValues,
                arraySize,
                workspace,
                overrides,
            }) {
                // console.log(`inverseArrayDefinition of vertices of polyline`);
                // console.log(desiredStateVariableValues);
                // console.log(globalDependencyValues);

                let instructions = [];

                let movedJustOneVertex = false;
                let vertexIndMoved;

                // We have to accumulate changed vertices in workspace
                // as in some cases (such as when moving via an attached point)
                // the instructions for the components come in separately
                Object.assign(workspace, desiredStateVariableValues.vertices);

                let nMoved = Object.keys(workspace).length;
                if (nMoved === 1) {
                    movedJustOneVertex = true;
                    vertexIndMoved = Number(
                        Object.keys(workspace)[0].split(",")[0],
                    );
                } else if (nMoved === 2) {
                    let pointInd1 = Object.keys(workspace)[0].split(",")[0];
                    let pointInd2 = Object.keys(workspace)[1].split(",")[0];
                    if (pointInd1 === pointInd2) {
                        movedJustOneVertex = true;
                        vertexIndMoved = Number(pointInd1);
                    }
                }

                if (globalDependencyValues.preserveSimilarity) {
                    if (arraySize[1] !== 2) {
                        console.error(
                            "Moving a rigid/preserveSimilarity polyline in inverse direction not implemented in other than 2D",
                        );
                        return { success: false };
                    }

                    // A shape of one vertex has nothing to turn or scale: a
                    // drag of its vertex moves it.
                    const turnsOrScales =
                        movedJustOneVertex && arraySize[0] > 1;
                    let allowRotation =
                        turnsOrScales && (await stateValues.allowRotation);
                    let allowDilation =
                        turnsOrScales && (await stateValues.allowDilation);
                    let allowTranslation = await stateValues.allowTranslation;

                    let rotateOrDilate = allowRotation || allowDilation;

                    const isReflection = Boolean(overrides?.isReflection);

                    if (!(rotateOrDilate || allowTranslation || isReflection)) {
                        // Since preserve similarity,
                        // there are no changes possible if don't allow reflection, rotation, dilation or translation
                        return { success: false };
                    }

                    if (isReflection) {
                        let desired_vertices = [];

                        for (
                            let pointInd = 0;
                            pointInd < arraySize[0];
                            pointInd++
                        ) {
                            desired_vertices.push([]);

                            for (let dim = 0; dim < arraySize[1]; dim++) {
                                desired_vertices[pointInd].push(
                                    convertValueToMathExpression(
                                        workspace[`${pointInd},${dim}`],
                                    ),
                                );
                            }
                        }

                        if (globalDependencyValues.haveConstrainedVertices) {
                            if (await stateValues.inStickyGroup) {
                                let stickyObjectIndex =
                                    await stateValues.stickyObjectIndex;
                                let stickyVerticesConstraintFunction =
                                    await stateValues.stickyVerticesConstraintFunction;

                                desired_vertices =
                                    stickyVerticesConstraintFunction(
                                        {
                                            unconstrainedVertices:
                                                desired_vertices,
                                            closed: globalDependencyValues.closed,
                                            enforceRigid: true,
                                            allowRotation: false,
                                            shrinkThreshold: false,
                                        },
                                        { objectInd: stickyObjectIndex },
                                    );
                            }
                        }

                        instructions.push({
                            setDependency: "unconstrainedVertices",
                            desiredValue: desired_vertices,
                        });
                    } else if (rotateOrDilate) {
                        // we keep the rotation point fixed and rotate and/or dilate around the rotation point

                        // Note: we need to use the rotation point and vertices that are unaffected by the constraints.
                        // Otherwise, the rotation point will move around when rotating through a constraint,
                        // causing strange behavior.
                        // The downside is that a rotation starting in a constrained configuration
                        // may translate when the constraint is released.

                        let numericalCentroidUnconstrained =
                            await stateValues.numericalCentroidUnconstrained;
                        let rotationReferenceMapping =
                            globalDependencyValues.rotationReferenceMapping;

                        // We use rotationReferenceMapping to attempt to find the centroid/vertices
                        // from before any shift due to constraints.
                        let referenceCentroid;
                        let referenceVertices;
                        if (
                            Array.isArray(rotationReferenceMapping[0]) &&
                            rotationReferenceMapping[0][0] ===
                                numericalCentroidUnconstrained[0] &&
                            rotationReferenceMapping[0][1] ===
                                numericalCentroidUnconstrained[1]
                        ) {
                            // The numerical centroid is still the same as it was when created rotationReferenceMapping.
                            // Therefore use the centroid and vertices from the mapping
                            // (which would be the values before any shift due to a constraint)
                            referenceCentroid = rotationReferenceMapping[1];
                            referenceVertices = rotationReferenceMapping[2];
                        } else {
                            referenceCentroid = numericalCentroidUnconstrained;
                            referenceVertices =
                                globalDependencyValues.unconstrainedVertices.map(
                                    // `evaluateToNumber`: these are rotated and
                                    // dilated about a finite point below, so a
                                    // vertex with no numeric value must stay
                                    // undefined rather than be swung about the
                                    // origin and written back as a number.
                                    (v) => v.map(evaluateToNumber),
                                );
                        }

                        // Find the rotation point based on the referenceVertices and referenceCentroid.
                        // Calculation is based on the value of rotateAround
                        // - rotateAround is "vertex": if rotationVertex-1 is an index of referenceVertices,
                        //   then use the corresponding vertex from referenceVertices as the rotation point,
                        //   otherwise fall back to referenceCentroid
                        // - rotationAround is "point": rotate around the point defined by `rotationCenterPrescribed`,
                        //   falling back to the referenceCentroid if the point is not a valid point
                        // - rotationAround is "centroid": use referenceCentroid
                        let rotateAround = await stateValues.rotateAround;
                        let rotationPoint;
                        if (rotateAround === "vertex") {
                            let rotationVertex =
                                await stateValues.rotationVertex;
                            rotationPoint =
                                referenceVertices[rotationVertex - 1];

                            if (!rotationPoint) {
                                rotationPoint = referenceCentroid;
                            }
                        } else if (rotateAround === "point") {
                            let rotationCenter =
                                await stateValues.rotationCenterPrescribed;
                            if (
                                rotationCenter &&
                                ["vector", "tuple"].includes(
                                    rotationCenter.tree[0],
                                ) &&
                                rotationCenter.tree.length === 3
                            ) {
                                rotationPoint = [
                                    rotationCenter
                                        .get_component(0)
                                        .evaluate_to_constant(),
                                    rotationCenter
                                        .get_component(1)
                                        .evaluate_to_constant(),
                                ];

                                if (
                                    !rotationPoint.every((v) =>
                                        Number.isFinite(v),
                                    )
                                ) {
                                    rotationPoint = referenceCentroid;
                                }
                            } else {
                                rotationPoint = referenceCentroid;
                            }
                        } else {
                            rotationPoint = referenceCentroid;
                        }

                        let [pointInd1, dim1] =
                            Object.keys(workspace)[0].split(",");

                        let original_vertex = referenceVertices[pointInd1];

                        let moved_vertex = [...original_vertex];
                        for (let arrayKey in workspace) {
                            let moved_x = convertValueToMathExpression(
                                workspace[arrayKey],
                            ).evaluate_to_constant();
                            if (!Number.isFinite(moved_x)) {
                                return { success: false };
                            }

                            let dim = arrayKey.split(",")[1];
                            moved_vertex[dim] = moved_x;
                        }

                        let moved_rel = [
                            moved_vertex[0] - rotationPoint[0],
                            moved_vertex[1] - rotationPoint[1],
                        ];
                        let orig_rel = [
                            original_vertex[0] - rotationPoint[0],
                            original_vertex[1] - rotationPoint[1],
                        ];

                        let orig_mag2;

                        if (allowDilation) {
                            orig_mag2 = orig_rel[0] ** 2 + orig_rel[1] ** 2;
                        }

                        let desired_vertices = [];

                        if (allowRotation) {
                            let theta =
                                Math.atan2(moved_rel[1], moved_rel[0]) -
                                Math.atan2(orig_rel[1], orig_rel[0]);

                            let stretchFactor = 1;

                            if (allowDilation) {
                                stretchFactor = Math.sqrt(
                                    (moved_rel[0] ** 2 + moved_rel[1] ** 2) /
                                        orig_mag2,
                                );
                            }

                            let c_sin_theta = stretchFactor * Math.sin(theta);
                            let c_cos_theta = stretchFactor * Math.cos(theta);

                            // rotate all vertices by theta around centroid,
                            // possibly stretching by stretch factor

                            for (
                                let pointInd = 0;
                                pointInd < arraySize[0];
                                pointInd++
                            ) {
                                desired_vertices.push([]);

                                let original_vertex =
                                    referenceVertices[pointInd];
                                let orig_rel = [
                                    original_vertex[0] - rotationPoint[0],
                                    original_vertex[1] - rotationPoint[1],
                                ];
                                let rot_rel = [
                                    c_cos_theta * orig_rel[0] -
                                        c_sin_theta * orig_rel[1],
                                    c_sin_theta * orig_rel[0] +
                                        c_cos_theta * orig_rel[1],
                                ];

                                for (let dim = 0; dim < arraySize[1]; dim++) {
                                    desired_vertices[pointInd].push(
                                        me.fromAst(
                                            rot_rel[dim] + rotationPoint[dim],
                                        ),
                                    );
                                }
                            }
                        } else {
                            // project moved_rel onto orig_rel
                            let dot_prod =
                                moved_rel[0] * orig_rel[0] +
                                moved_rel[1] * orig_rel[1];

                            let orig_mag = Math.sqrt(orig_mag2);

                            let minShrink = await stateValues.minShrink;
                            let factor;

                            if (orig_mag === 0) {
                                factor = 1;
                            } else if (!(dot_prod >= minShrink * orig_mag)) {
                                // don't allow it to shrink so that the distance between dragged vertex and rotation point
                                // drops below minShrink
                                factor = minShrink / orig_mag;
                            } else {
                                factor = dot_prod / orig_mag2;
                            }

                            for (
                                let pointInd = 0;
                                pointInd < arraySize[0];
                                pointInd++
                            ) {
                                let dilated = referenceVertices[pointInd].map(
                                    (x, i) =>
                                        me.fromAst(
                                            (x - rotationPoint[i]) * factor +
                                                rotationPoint[i],
                                        ),
                                );

                                desired_vertices.push(dilated);
                            }
                        }

                        if (globalDependencyValues.haveConstrainedVertices) {
                            // if (
                            //     globalDependencyValues.edgeConstraintsChild
                            //         .length > 0
                            // ) {
                            //     desired_vertices =
                            //         globalDependencyValues.edgeConstraintsChild[0].stateValues.constraintFunction(
                            //             {
                            //                 unconstrainedVertices:
                            //                     desired_vertices,
                            //                 closed: globalDependencyValues.closed,
                            //                 enforceRigid: true,
                            //                 allowRotation,
                            //             },
                            //         );
                            // }
                            // if (
                            //     globalDependencyValues.vertexConstraintsChild
                            //         .length > 0
                            // ) {
                            //     desired_vertices =
                            //         globalDependencyValues.vertexConstraintsChild[0].stateValues.constraintFunction(
                            //             desired_vertices,
                            //             true,
                            //         );
                            // }

                            if (await stateValues.inStickyGroup) {
                                let stickyObjectIndex =
                                    await stateValues.stickyObjectIndex;
                                let stickyVerticesConstraintFunction =
                                    await stateValues.stickyVerticesConstraintFunction;

                                desired_vertices =
                                    stickyVerticesConstraintFunction(
                                        {
                                            unconstrainedVertices:
                                                desired_vertices,
                                            closed: globalDependencyValues.closed,
                                            enforceRigid: true,
                                            allowRotation,
                                            shrinkThreshold: true,
                                            rotationPoint,
                                        },
                                        { objectInd: stickyObjectIndex },
                                    );
                            }

                            let constrainedCentroid =
                                calculateNumericalCentroid(desired_vertices);

                            // we record the mapping from the newly constrained centroid
                            // onto the centroid and vertices that existed before the constraints were applied
                            instructions.push({
                                setDependency: "rotationReferenceMapping",
                                desiredValue: [
                                    constrainedCentroid,
                                    referenceCentroid,
                                    referenceVertices,
                                ],
                            });
                        }
                        instructions.push({
                            setDependency: "unconstrainedVertices",
                            desiredValue: desired_vertices,
                        });
                    } else {
                        // If not rotate or dilate, then translate whole polygon
                        // by the smallest movement in x and in y
                        let min_dx = Infinity;
                        let min_dy = Infinity;

                        // Note: here we're using the (constrained) numericalVertices,
                        // unlike the case of rotating around one point,
                        // as the distinction doesn't matter in this case
                        let numericalVertices =
                            await stateValues.numericalVertices;

                        for (let arrayKey in workspace) {
                            let [pointInd, dim] = arrayKey.split(",");

                            let moved_val = convertValueToMathExpression(
                                workspace[arrayKey],
                            ).evaluate_to_constant();
                            let d =
                                moved_val - numericalVertices[pointInd][dim];

                            if (dim === "0") {
                                if (Math.abs(d) < Math.abs(min_dx)) {
                                    min_dx = d;
                                }
                            } else if (Math.abs(d) < Math.abs(min_dy)) {
                                min_dy = d;
                            }
                        }

                        if (min_dx === Infinity) {
                            min_dx = 0;
                        }
                        if (min_dy === Infinity) {
                            min_dy = 0;
                        }

                        // translate all vertices by (min_dx, min_dy)

                        let desired_vertices = [];
                        let min_d = [min_dx, min_dy];

                        for (
                            let pointInd = 0;
                            pointInd < arraySize[0];
                            pointInd++
                        ) {
                            desired_vertices.push([]);

                            let original_vertex = numericalVertices[pointInd];

                            for (let dim = 0; dim < arraySize[1]; dim++) {
                                desired_vertices[pointInd].push(
                                    me.fromAst(
                                        original_vertex[dim] + min_d[dim],
                                    ),
                                );
                            }
                        }

                        if (globalDependencyValues.haveConstrainedVertices) {
                            // if (
                            //     globalDependencyValues.edgeConstraintsChild
                            //         .length > 0
                            // ) {
                            //     desired_vertices =
                            //         globalDependencyValues.edgeConstraintsChild[0].stateValues.constraintFunction(
                            //             {
                            //                 unconstrainedVertices:
                            //                     desired_vertices,
                            //                 closed: globalDependencyValues.closed,
                            //                 enforceRigid: true,
                            //                 allowRotation: false,
                            //             },
                            //         );
                            // }
                            // if (
                            //     globalDependencyValues.vertexConstraintsChild
                            //         .length > 0
                            // ) {
                            //     desired_vertices =
                            //         globalDependencyValues.vertexConstraintsChild[0].stateValues.constraintFunction(
                            //             desired_vertices,
                            //             true,
                            //         );
                            // }

                            if (await stateValues.inStickyGroup) {
                                let stickyObjectIndex =
                                    await stateValues.stickyObjectIndex;
                                let stickyVerticesConstraintFunction =
                                    await stateValues.stickyVerticesConstraintFunction;

                                desired_vertices =
                                    stickyVerticesConstraintFunction(
                                        {
                                            unconstrainedVertices:
                                                desired_vertices,
                                            closed: globalDependencyValues.closed,
                                            enforceRigid: true,
                                            allowRotation: false,
                                            shrinkThreshold: false,
                                        },
                                        { objectInd: stickyObjectIndex },
                                    );
                            }

                            // Since we moved all the vertices,
                            // we reset to rotation reference mapping
                            // so that the actual centroid will be used for the next rotation.
                            instructions.push({
                                setDependency: "rotationReferenceMapping",
                                desiredValue: [null, null, null],
                            });
                        }
                        instructions.push({
                            setDependency: "unconstrainedVertices",
                            desiredValue: desired_vertices,
                        });
                    }
                } else {
                    // non-rigid/preserveSimilarity
                    if (globalDependencyValues.haveConstrainedVertices) {
                        // for non-rigid/preserveSimilarity case with constraints,
                        // go through the constraints so that will set the vertices
                        // to their constrained values

                        let vertices = await stateValues.vertices;
                        let desired_vertices = [];

                        for (
                            let pointInd = 0;
                            pointInd < arraySize[0];
                            pointInd++
                        ) {
                            let desired_vertex = [];

                            let original_vertex = vertices[pointInd];

                            for (let dim = 0; dim < arraySize[1]; dim++) {
                                let arrayKey = pointInd + "," + dim;
                                if (arrayKey in workspace) {
                                    desired_vertex.push(workspace[arrayKey]);
                                } else {
                                    desired_vertex.push(original_vertex[dim]);
                                }
                            }
                            desired_vertices.push(desired_vertex);
                        }

                        // If moved just one vertex, allow the shape to distort due to constraints and the edges to rotate.
                        // Otherwise, just shift the polyline due to the constraints
                        let enforceRigid = !movedJustOneVertex;
                        let allowRotation = movedJustOneVertex;

                        // if (
                        //     globalDependencyValues.edgeConstraintsChild.length >
                        //     0
                        // ) {
                        //     desired_vertices =
                        //         globalDependencyValues.edgeConstraintsChild[0].stateValues.constraintFunction(
                        //             {
                        //                 unconstrainedVertices: desired_vertices,
                        //                 closed: globalDependencyValues.closed,
                        //                 enforceRigid,
                        //                 allowRotation,
                        //             },
                        //         );
                        // }
                        // if (
                        //     globalDependencyValues.vertexConstraintsChild
                        //         .length > 0
                        // ) {
                        //     desired_vertices =
                        //         globalDependencyValues.vertexConstraintsChild[0].stateValues.constraintFunction(
                        //             desired_vertices,
                        //             enforceRigid,
                        //         );
                        // }

                        if (await stateValues.inStickyGroup) {
                            let stickyObjectIndex =
                                await stateValues.stickyObjectIndex;
                            let stickyVerticesConstraintFunction =
                                await stateValues.stickyVerticesConstraintFunction;

                            desired_vertices = stickyVerticesConstraintFunction(
                                {
                                    unconstrainedVertices: desired_vertices,
                                    closed: globalDependencyValues.closed,
                                    enforceRigid,
                                    allowRotation,
                                    shrinkThreshold: false,
                                    vertexIndMoved,
                                },
                                { objectInd: stickyObjectIndex },
                            );
                        }

                        instructions.push({
                            setDependency: "unconstrainedVertices",
                            desiredValue: desired_vertices,
                        });
                    } else {
                        // for non-constrained non-rigid/preserveSimilarity case, we just move the unconstrained vertices
                        // according to how the vertices were moved

                        for (let arrayKey in desiredStateVariableValues.vertices) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[arrayKey]
                                        .unconstrainedVertex,
                                desiredValue:
                                    desiredStateVariableValues.vertices[
                                        arrayKey
                                    ],
                            });
                        }
                    }
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.numericalVertices = {
            isArray: true,
            entryPrefixes: ["numericalVertex"],
            forRenderer: true,
            returnArraySizeDependencies: () => ({
                numVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numVertices",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numVertices];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let dependenciesByKey = {};

                for (let arrayKey of arrayKeys) {
                    dependenciesByKey[arrayKey] = {
                        vertex: {
                            dependencyType: "stateVariable",
                            variableName: "vertex" + (Number(arrayKey) + 1),
                        },
                    };
                }

                return { dependenciesByKey };
            },
            arrayDefinitionByKey({ dependencyValuesByKey, arrayKeys }) {
                let numericalVertices = {};

                for (let arrayKey of arrayKeys) {
                    let vert = dependencyValuesByKey[arrayKey].vertex.map((x) =>
                        x.evaluate_to_constant(),
                    );
                    if (!vert.every((x) => Number.isFinite(x))) {
                        vert = Array(vert.length).fill(NaN);
                    }
                    numericalVertices[arrayKey] = vert;
                }

                return { setValue: { numericalVertices } };
            },
        };

        stateVariableDefinitions.nearestPoint = {
            returnDependencies: () => ({
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
                numericalVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numericalVertices",
                },
                numVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numVertices",
                },
            }),
            definition({ dependencyValues }) {
                let numDimensions = dependencyValues.numDimensions;
                let numVertices = dependencyValues.numVertices;
                let numericalVertices = dependencyValues.numericalVertices;

                let vals = [];
                let prPtx, prPty;
                let nxPtx = numericalVertices[0]?.[0];
                let nxPty = numericalVertices[0]?.[1];

                for (let i = 1; i < numVertices; i++) {
                    prPtx = nxPtx;
                    prPty = nxPty;

                    nxPtx = numericalVertices[i]?.[0];
                    nxPty = numericalVertices[i]?.[1];

                    // only implement for constants
                    if (!(
                        Number.isFinite(prPtx) &&
                        Number.isFinite(prPty) &&
                        Number.isFinite(nxPtx) &&
                        Number.isFinite(nxPty)
                    )) {
                        vals.push(null);
                    } else {
                        let BA1sub = nxPtx - prPtx;
                        let BA2sub = nxPty - prPty;

                        if (BA1sub === 0 && BA2sub === 0) {
                            vals.push(null);
                        } else {
                            vals.push([BA1sub, BA2sub]);
                        }
                    }
                }

                return {
                    setValue: {
                        nearestPoint: function ({ variables, scales }) {
                            let xscale = scales[0];
                            let yscale = scales[1];

                            // only implemented in 2D for now
                            if (numDimensions !== 2 || numVertices === 0) {
                                return {};
                            }

                            let closestDistance2 = Infinity;
                            let closestResult = {};

                            let x1 = variables.x1?.evaluate_to_constant();
                            let x2 = variables.x2?.evaluate_to_constant();

                            // A point with a non-numeric coordinate has no
                            // nearest point; leave it where it is. See the
                            // note on `<polygon>`'s `nearestPoint` for why the
                            // guard was added and why it stays now that the
                            // engine answers `NaN` rather than `null`.
                            if (!(Number.isFinite(x1) && Number.isFinite(x2))) {
                                return {};
                            }

                            let prevPtx, prevPty;
                            let nextPtx = numericalVertices[0][0];
                            let nextPty = numericalVertices[0][1];

                            for (let i = 1; i < numVertices; i++) {
                                prevPtx = nextPtx;
                                prevPty = nextPty;

                                nextPtx = numericalVertices[i][0];
                                nextPty = numericalVertices[i][1];

                                let val = vals[i - 1];
                                if (val === null) {
                                    continue;
                                }

                                let BA1 = val[0] / xscale;
                                let BA2 = val[1] / yscale;
                                let denom = BA1 * BA1 + BA2 * BA2;

                                let t =
                                    (((x1 - prevPtx) / xscale) * BA1 +
                                        ((x2 - prevPty) / yscale) * BA2) /
                                    denom;

                                let result;

                                if (t <= 0) {
                                    result = { x1: prevPtx, x2: prevPty };
                                } else if (t >= 1) {
                                    result = { x1: nextPtx, x2: nextPty };
                                } else {
                                    result = {
                                        x1: prevPtx + t * BA1 * xscale,
                                        x2: prevPty + t * BA2 * yscale,
                                    };
                                }

                                let distance2 =
                                    Math.pow((x1 - result.x1) / xscale, 2) +
                                    Math.pow((x2 - result.x2) / yscale, 2);

                                if (distance2 < closestDistance2) {
                                    closestDistance2 = distance2;
                                    closestResult = result;
                                }
                            }

                            if (
                                variables.x3 !== undefined &&
                                Object.keys(closestResult).length > 0
                            ) {
                                closestResult.x3 = 0;
                            }

                            return closestResult;
                        },
                    },
                };
            },
        };

        stateVariableDefinitions.length = {
            description: "The total length of the polyline.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                numericalVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numericalVertices",
                },
            }),
            definition({ dependencyValues }) {
                let length = 0;
                let verts = dependencyValues.numericalVertices;
                let numVertices = dependencyValues.numericalVertices.length;
                for (let i = 0; i < numVertices - 1; i++) {
                    let dx = verts[i + 1][0] - verts[i][0];
                    let dy = verts[i + 1][1] - verts[i][1];
                    length += Math.sqrt(dx * dx + dy * dy);
                }

                return { setValue: { length } };
            },
        };

        stateVariableDefinitions.center = {
            description: "The centroid of the polyline's vertices.",
            public: true,
            forRenderer: true,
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
                    vertices: {
                        dependencyType: "stateVariable",
                        variableName: "vertices",
                    },
                    numVertices: {
                        dependencyType: "stateVariable",
                        variableName: "numVertices",
                    },
                };

                return { globalDependencies };
            },

            arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
                let center = {};
                let numVertices = globalDependencyValues.numVertices;

                for (let arrayKey of arrayKeys) {
                    let dim = Number(arrayKey);

                    if (!(numVertices > 0)) {
                        center[arrayKey] = me.fromAst(NaN);
                        continue;
                    }

                    let centerComponent =
                        globalDependencyValues.vertices[0][dim];

                    for (let pointInd = 1; pointInd < numVertices; pointInd++) {
                        centerComponent = centerComponent.add(
                            globalDependencyValues.vertices[pointInd][dim],
                        );
                    }

                    center[arrayKey] = centerComponent
                        .divide(numVertices)
                        .simplify();
                }

                return { setValue: { center } };
            },

            async inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                globalDependencyValues,
                stateValues,
            }) {
                let center = await stateValues.center;

                let desiredVertices = globalDependencyValues.vertices.map(
                    (v) => [...v],
                );

                for (let arrayKey in desiredStateVariableValues.center) {
                    let dim = Number(arrayKey);

                    let offset = desiredStateVariableValues.center[arrayKey]
                        .subtract(center[dim])
                        .simplify();

                    for (
                        let pointInd = 0;
                        pointInd < desiredVertices.length;
                        pointInd++
                    ) {
                        desiredVertices[pointInd][dim] = desiredVertices[
                            pointInd
                        ][dim]
                            .add(offset)
                            .simplify();
                    }
                }

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "vertices",
                            desiredValue: desiredVertices,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.numericalCentroidUnconstrained = {
            returnDependencies: () => ({
                unconstrainedVertices: {
                    dependencyType: "stateVariable",
                    variableName: "unconstrainedVertices",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        numericalCentroidUnconstrained:
                            calculateNumericalCentroid(
                                dependencyValues.unconstrainedVertices,
                            ),
                    },
                };
            },
        };

        // A mapping from a shifted numerical centroid (first entry)
        // onto an original unconstrained centroid (second entry)
        // and original unconstrained vertex location (third entry) used for rotating a rigid/preserveSimilarity polygon.
        // Used so that if a polygon is shifted from the effective centroid
        // onto the shifted numerical centroid, the original centroid and vertices
        // will be used to calculate the rotation in the inverseDefinition of vertices.
        stateVariableDefinitions.rotationReferenceMapping = {
            hasEssential: true,
            defaultValue: [null, null, null],
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: { rotationReferenceMapping: true },
            }),
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "rotationReferenceMapping",
                            value: desiredStateVariableValues.rotationReferenceMapping,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.closed = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { closed: false } }),
        };

        return stateVariableDefinitions;
    }

    /**
     * After a move action has been applied, checks whether constraints caused
     * a strict subset of vertices to land at positions other than the ones
     * requested.  If so, and if all displaced vertices share the same
     * translational offset (i.e. the displacement is a rigid translation),
     * the remaining (unconstrained) vertices are adjusted by that same offset
     * so the polyline moves as a rigid body.
     *
     * Returns the result of the follow-up `performUpdate` call when a
     * correction was applied, or `null` when no correction was needed.
     */
    async _attemptConstrainedRigidTranslationReconciliation({
        transient,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        let desiredUnconstrainedVertices =
            await this.stateValues.desiredUnconstrainedVertices;
        let resultingNumericalVertices =
            await this.stateValues.numericalVertices;
        let numVertices = await this.stateValues.numVertices;

        // Nothing to reconcile when the drag asked for no vertex, or when it
        // changed how many vertices there are (a vertex reading a value that
        // decides how many points a repeat makes): the vertices asked for
        // are not the vertices now (DIAGNOSTICS-2.5: no throw).
        if (
            desiredUnconstrainedVertices.length === 0 ||
            desiredUnconstrainedVertices.length !== numVertices ||
            resultingNumericalVertices.length !== numVertices ||
            desiredUnconstrainedVertices.some((vertex) =>
                vertex.some((v) => v == null),
            )
        ) {
            return null;
        }

        let desiredNumericalVertices = desiredUnconstrainedVertices.map(
            (vertex) => vertex.map((v) => v.evaluate_to_constant()),
        );

        let verticesChanged = [];
        let numVerticesChanged = 0;
        let tol = 1e-6;

        for (let [ind, vrtx] of desiredNumericalVertices.entries()) {
            if (
                !vrtx.every(
                    (v, i) =>
                        Math.abs(v - resultingNumericalVertices[ind][i]) < tol,
                )
            ) {
                verticesChanged.push(ind);
                numVerticesChanged++;
            }
        }

        if (!(numVerticesChanged > 0 && numVerticesChanged < numVertices)) {
            return null;
        }

        // A subset of points were altered from the requested location.
        // Check to see if the relationship among them is preserved
        let changedInd1 = verticesChanged[0];
        let relationshipPreserved = true;

        let orig1 = desiredNumericalVertices[changedInd1];
        let changed1 = resultingNumericalVertices[changedInd1];
        let changevec1 = orig1.map((v, i) => v - changed1[i]);

        if (numVerticesChanged > 1) {
            for (let ind of verticesChanged.slice(1)) {
                let orig2 = desiredNumericalVertices[ind];
                let changed2 = resultingNumericalVertices[ind];
                let changevec2 = orig2.map((v, i) => v - changed2[i]);

                if (
                    !changevec1.every(
                        (v, i) => Math.abs(v - changevec2[i]) < tol,
                    )
                ) {
                    relationshipPreserved = false;
                    break;
                }
            }
        }

        if (!relationshipPreserved) {
            return null;
        }

        // All the vertices that were altered from their requested location
        // were altered in a way consistent with a rigid translation.
        // Attempt to move the remaining vertices to achieve a rigid translation
        // of the whole polyline.
        let newNumericalVertices = [];

        for (let i = 0; i < numVertices; i++) {
            if (verticesChanged.includes(i)) {
                newNumericalVertices.push(resultingNumericalVertices[i]);
            } else {
                newNumericalVertices.push(
                    desiredNumericalVertices[i].map(
                        (v, j) => v - changevec1[j],
                    ),
                );
            }
        }

        let newVertexComponents = {};
        for (let ind in newNumericalVertices) {
            for (let dim = 0; dim < newNumericalVertices[ind].length; dim++) {
                newVertexComponents[`${ind},${dim}`] = me.fromAst(
                    newNumericalVertices[ind][dim],
                );
            }
        }

        return await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "unconstrainedVertices",
                    value: newVertexComponents,
                },
            ],
            transient,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            // A follow-up whose writes disagree (vertices that read one value
            // in different ways) can't make the move rigid, so the polyline
            // keeps what the drag's writes gave (#2781 decision 5).
            cancelIfWritesDisagree: true,
        });
    }

    /** The vertices now, as numbers (copied: the array is updated in place). */
    async _numericalVerticesNow() {
        return (await this.stateValues.numericalVertices).map((v) => [...v]);
    }

    /**
     * Where the drag just made asked the vertices to be, before their
     * constraints (`desiredUnconstrainedVertices`), or `null`.
     */
    async _askedVertices() {
        const desired = await this.stateValues.desiredUnconstrainedVertices;
        const numVertices = await this.stateValues.numVertices;
        if (!Array.isArray(desired) || desired.length !== numVertices) {
            return null;
        }
        const asked = desired.map((vertex) =>
            vertex.map((x) => (x ? evaluateToNumber(x) : NaN)),
        );
        return allFinite(asked) ? asked : null;
    }

    /**
     * What a drag of a polyline with `preserveSimilarity` (which `rigid`
     * turns on) is checked against (`_keepSimilar`): its vertices before the
     * drag, the moves its attributes allow, and the drag asked for.
     * `draggedVertex` is the vertex a one-vertex drag moves (a turn or a
     * scale), `askedTranslation` whether the drag asked for a translation.
     */
    async _similarDragContext({ draggedVertex = null, askedTranslation }) {
        // copied: the array the state variable gives is updated in place
        const originalVertices = (await this.stateValues.numericalVertices).map(
            (v) => [...v],
        );
        return {
            originalVertices,
            draggedVertex,
            askedTranslation,
            allowTranslation: await this.stateValues.allowTranslation,
            allowRotation: await this.stateValues.allowRotation,
            allowDilation: await this.stateValues.allowDilation,
            minShrink: await this.stateValues.minShrink,
            centers: await this._turnCenters(originalVertices),
        };
    }

    /**
     * The points a turn or scale of the polyline may be about, the chosen
     * one (`rotateAround`, `rotationVertex`, `rotationCenter`) first: also
     * the centroids the rigid inverse of `vertices` may turn about (of the
     * vertices before their constraints, and the one kept from before a
     * shift by a constraint, `rotationReferenceMapping`).
     */
    async _turnCenters(originalVertices) {
        const centers = [];
        const rotateAround = await this.stateValues.rotateAround;
        if (rotateAround === "vertex") {
            const rotationVertex = await this.stateValues.rotationVertex;
            centers.push(originalVertices[rotationVertex - 1]);
            const unconstrained = (
                await this.stateValues.unconstrainedVertices
            )[rotationVertex - 1];
            centers.push(unconstrained?.map(evaluateToNumber));
        } else if (rotateAround === "point") {
            const rotationCenter =
                await this.stateValues.rotationCenterPrescribed;
            if (
                rotationCenter &&
                ["vector", "tuple"].includes(rotationCenter.tree[0]) &&
                rotationCenter.tree.length === 3
            ) {
                centers.push(
                    [0, 1].map((i) =>
                        rotationCenter.get_component(i).evaluate_to_constant(),
                    ),
                );
            }
        }
        centers.push(
            [0, 1].map(
                (dim) =>
                    originalVertices.reduce((sum, v) => sum + v[dim], 0) /
                    originalVertices.length,
            ),
        );
        centers.push(await this.stateValues.numericalCentroidUnconstrained);
        const mapping = await this.stateValues.rotationReferenceMapping;
        if (Array.isArray(mapping?.[1])) {
            centers.push(mapping[1]);
        }
        return centers.filter(
            (c) =>
                Array.isArray(c) && c.length === 2 && c.every(Number.isFinite),
        );
    }

    /**
     * After a drag of a polyline with `preserveSimilarity` (which `rigid`
     * turns on, with `allowDilation` off), make sure it ended in a move its
     * attributes allow, measured from its vertices before and after the drag
     * (`allowedSimilarMove`): a translation only with `allowTranslation`, a
     * turn only with `allowRotation`, a uniform scale only with
     * `allowDilation` and not past `minShrink`, a turn or scale only about
     * the chosen center unless it may also translate, and never a flip (the
     * reflect action, which flips, doesn't come here). `rigid` means it never
     * ends a drag deformed (INTERACTION-1.4, #2781 decision 5).
     *
     * If the drag ended in a move that isn't allowed (its constraints moved
     * some vertices differently, or its writes disagreed), try the allowed
     * moves its constrained vertices landed on, in `verticesSeen` (the
     * vertices after the drag's update and after the follow-up), nearest to
     * what the drag asked for (`askedVertices`) first. For a drag that asked
     * for a translation: each vertex's displacement applied to every vertex
     * (a grid vertex and one on a grid offset by a third move together by a
     * whole step, say). For a drag of one vertex (a turn or a scale): the turn
     * and scale about the chosen center that takes the vertex where it
     * landed, kept to what the attributes allow. The first under which every
     * vertex lands where it was moved (its constraints accept it) is kept.
     *
     * Otherwise the drag is refused: its writes are undone (`tentative`, from
     * `beginTentativeWrites`), so what the vertices read is as it was, in the
     * form it was written (`1/3` stays `1/3`), and no trigger fires.
     */
    async _keepSimilar({
        context,
        verticesSeen,
        askedVertices,
        tentative,
        transient,
        actionId,
        sourceInformation,
    }) {
        const { originalVertices } = context;
        if (
            allowedSimilarMove(
                context,
                await this.stateValues.numericalVertices,
            )
        ) {
            return;
        }

        const is2D = originalVertices.every((v) => v.length === 2);
        if (tentative && is2D && originalVertices.length > 0) {
            const candidates = [];
            const addCandidate = (z, t) => {
                const targets = originalVertices.map((v) =>
                    applySimilarity(z, t, v),
                );
                if (
                    allFinite(targets) &&
                    allowedSimilarMove(context, targets) &&
                    !(askedVertices && sameVertices(targets, askedVertices)) &&
                    !candidates.some((c) => sameVertices(c, targets))
                ) {
                    candidates.push(targets);
                }
            };
            const center = context.centers[0];
            for (const vertices of verticesSeen) {
                if (vertices.length !== originalVertices.length) {
                    // the drag changed how many vertices there are
                    continue;
                }
                for (const [ind, vertex] of vertices.entries()) {
                    const before = originalVertices[ind];
                    if (!vertex.every(Number.isFinite)) {
                        continue;
                    }
                    if (context.askedTranslation) {
                        addCandidate(
                            [1, 0],
                            vertex.map((v, dim) => v - before[dim]),
                        );
                    } else if (context.draggedVertex !== null && center) {
                        // the turn and scale about the center taking this
                        // vertex where it landed
                        const from = [
                            before[0] - center[0],
                            before[1] - center[1],
                        ];
                        const to = [
                            vertex[0] - center[0],
                            vertex[1] - center[1],
                        ];
                        const fromSquared = from[0] ** 2 + from[1] ** 2;
                        if (!(fromSquared > 0)) {
                            continue;
                        }
                        let z = [
                            (to[0] * from[0] + to[1] * from[1]) / fromSquared,
                            (to[1] * from[0] - to[0] * from[1]) / fromSquared,
                        ];
                        if (!context.allowDilation) {
                            const size = Math.hypot(...z);
                            if (!(size > 0)) {
                                continue;
                            }
                            z = [z[0] / size, z[1] / size];
                        }
                        if (!context.allowRotation) {
                            if (!(z[0] > 0)) {
                                continue;
                            }
                            z = [z[0], 0];
                        }
                        // a scale not past `minShrink`
                        const draggedFrom =
                            context.originalVertices[context.draggedVertex];
                        const draggedDistance = Math.hypot(
                            draggedFrom[0] - center[0],
                            draggedFrom[1] - center[1],
                        );
                        const scale = Math.hypot(...z);
                        if (
                            context.allowDilation &&
                            scale < 1 &&
                            scale * draggedDistance < context.minShrink &&
                            scale > 0
                        ) {
                            const factor =
                                Math.min(
                                    1,
                                    context.minShrink / draggedDistance,
                                ) / scale;
                            z = [z[0] * factor, z[1] * factor];
                        }
                        addCandidate(z, [
                            center[0] - (z[0] * center[0] - z[1] * center[1]),
                            center[1] - (z[1] * center[0] + z[0] * center[1]),
                        ]);
                    }
                }
            }
            const reference = askedVertices ?? verticesSeen[0];
            const farFromAsked = (targets) =>
                targets.reduce(
                    (sum, v, ind) =>
                        sum +
                        (v[0] - reference[ind][0]) ** 2 +
                        (v[1] - reference[ind][1]) ** 2,
                    0,
                );
            candidates.sort((c1, c2) => farFromAsked(c1) - farFromAsked(c2));

            for (const targets of candidates) {
                await this.coreFunctions.undoTentativeWrites({ tentative });
                const vertexComponents = {};
                for (const [ind, vertex] of targets.entries()) {
                    for (const [dim, v] of vertex.entries()) {
                        vertexComponents[`${ind},${dim}`] = me.fromAst(v);
                    }
                }
                await this.coreFunctions.performUpdate({
                    updateInstructions: [
                        {
                            updateType: "updateValue",
                            componentIdx: this.componentIdx,
                            // as the follow-up writes (past the inverse of
                            // `vertices`, which would turn or translate)
                            stateVariable: "unconstrainedVertices",
                            value: vertexComponents,
                        },
                    ],
                    transient,
                    actionId,
                    sourceInformation,
                    skipRendererUpdate: true,
                });
                if (
                    sameVertices(
                        await this.stateValues.numericalVertices,
                        targets,
                    )
                ) {
                    return;
                }
            }
        }

        if (tentative) {
            // Undo the drag's writes: the values the vertices read keep the
            // form they were written in (`1/3` stays `1/3`).
            await this.coreFunctions.endTentativeWrites({
                tentative,
                undo: true,
            });
            return;
        }

        // Writes were already tentative (`beginTentativeWrites`), so write
        // the vertices back.
        const vertexComponents = {};
        for (const [ind, vertex] of originalVertices.entries()) {
            for (const [dim, v] of vertex.entries()) {
                vertexComponents[`${ind},${dim}`] = me.fromAst(v);
            }
        }
        await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    // past the rigid inverse of `vertices`, which would move the
                    // deformed shape rather than restore it
                    stateVariable: "unconstrainedVertices",
                    value: vertexComponents,
                },
            ],
            transient,
            actionId,
            sourceInformation,
            skipRendererUpdate: true,
        });
    }

    async movePolylineCenter({
        center,
        transient,
        skippable,
        actionId,
        sourceDetails,
        sourceInformation = {},
        skipRendererUpdate = false,
        pointRole = "polyline",
    }) {
        if (!transient) {
            skippable = false;
        }

        if (!["polyline", "polygon", "triangle"].includes(pointRole)) {
            console.warn(`Invalid pointRole for polyline: ${pointRole}`);
            return;
        }

        let numDimensions = await this.stateValues.numDimensions;

        // Center must match the polyline dimensionality exactly.
        if (!Array.isArray(center) || center.length !== numDimensions) {
            return;
        }

        if (!center.every((x) => Number.isFinite(x))) {
            console.warn(
                `Invalid center coordinates for ${pointRole} move: ${center.join(", ")}`,
            );
            return;
        }

        // Polyline must be draggable for center movement to work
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

        // Note: we set skipRendererUpdate to true
        // so that renderer updates are consolidated at the end of the action.
        const performUpdateArgs = {
            updateInstructions,
            actionId,
            sourceInformation,
            skipRendererUpdate: true,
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

        // A drag of a polyline with `preserveSimilarity` (`rigid` included)
        // that would end in a move its attributes don't allow moves it by
        // one they allow that its constraints accept, or is undone.
        const preserveSimilarity = await this.stateValues.preserveSimilarity;
        const context = preserveSimilarity
            ? await this._similarDragContext({ askedTranslation: true })
            : null;
        const tentative = preserveSimilarity
            ? this.coreFunctions.beginTentativeWrites()
            : null;
        try {
            const updateResult =
                await this.coreFunctions.performUpdate(performUpdateArgs);
            const verticesSeen = preserveSimilarity
                ? [await this._numericalVerticesNow()]
                : null;
            const askedVertices = preserveSimilarity
                ? await this._askedVertices()
                : null;

            // Attempt to preserve rigid translation when constraints alter
            // a subset of vertices during a center move.
            // E.g., if moving center causes some vertices to snap to a grid,
            // we adjust other vertices to maintain the translation offset.
            // (Not for a shape that may not translate.)
            let reconciliationResult = null;
            if (!preserveSimilarity || context.allowTranslation) {
                reconciliationResult =
                    await this._attemptConstrainedRigidTranslationReconciliation(
                        {
                            transient,
                            actionId,
                            sourceInformation,
                            skipRendererUpdate:
                                preserveSimilarity || skipRendererUpdate,
                        },
                    );
            }

            // A polyline with `preserveSimilarity` ends a drag only in a move
            // its attributes allow (#2781 decision 5): checked after every
            // drag of one whose vertices are numbers, and after any drag whose
            // writes disagreed or whose follow-up was cancelled.
            if (
                preserveSimilarity &&
                (updateResult?.writesDisagreed ||
                    reconciliationResult?.cancelled ||
                    allFinite(context.originalVertices))
            ) {
                verticesSeen.push(await this._numericalVerticesNow());
                await this._keepSimilar({
                    context,
                    verticesSeen,
                    askedVertices,
                    tentative,
                    transient,
                    actionId,
                    sourceInformation,
                });
            } else if (reconciliationResult !== null && !preserveSimilarity) {
                return reconciliationResult;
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

    async movePolyline({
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
            // whole polyline dragged
            if (!(await this.stateValues.draggable)) {
                return;
            }
            // one with a vertex that isn't a number doesn't move
            // (`allFinite`)
            if (!allFinite(await this.stateValues.numericalVertices)) {
                return;
            }
        }

        let vertexComponents = {};
        for (let ind in pointCoords) {
            vertexComponents[ind + ",0"] = me.fromAst(pointCoords[ind][0]);
            vertexComponents[ind + ",1"] = me.fromAst(pointCoords[ind][1]);
        }

        // A drag of a polyline with `preserveSimilarity` (`rigid` included)
        // that would end in a move its attributes don't allow moves it by
        // one they allow that its constraints accept, or is undone.
        const preserveSimilarity = await this.stateValues.preserveSimilarity;
        let context = null;
        if (preserveSimilarity) {
            // one vertex dragged turns or scales the shape, unless it may do
            // neither: then, as several vertices dragged, it translates
            const draggedVertex =
                numVerticesMoved === 1
                    ? Number(Object.keys(pointCoords)[0])
                    : null;
            context = await this._similarDragContext({
                draggedVertex,
                askedTranslation: false,
            });
            // (a shape of one vertex, which has nothing to turn or scale,
            // translates too)
            context.askedTranslation =
                numVerticesMoved > 1 ||
                context.originalVertices.length <= 1 ||
                !(context.allowRotation || context.allowDilation);
        }
        const tentative = preserveSimilarity
            ? this.coreFunctions.beginTentativeWrites()
            : null;
        try {
            // Note: we set skipRendererUpdate to true
            // so that we can make further adjustments before the renderers are updated
            let updateResult;
            if (transient) {
                updateResult = await this.coreFunctions.performUpdate({
                    updateInstructions: [
                        {
                            updateType: "updateValue",
                            componentIdx: this.componentIdx,
                            stateVariable: "vertices",
                            value: vertexComponents,
                            sourceDetails,
                        },
                    ],
                    transient,
                    actionId,
                    sourceInformation,
                    skipRendererUpdate: true,
                });
            } else {
                updateResult = await this.coreFunctions.performUpdate({
                    updateInstructions: [
                        {
                            updateType: "updateValue",
                            componentIdx: this.componentIdx,
                            stateVariable: "vertices",
                            value: vertexComponents,
                            sourceDetails,
                        },
                    ],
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
                            pointCoordinates: pointCoords,
                        },
                    },
                });
            }

            // we will attempt to preserve the relationship among all the vertices
            // so that we have a rigid translation
            // when the whole polyline is moved or preserveSimilarity is true.
            // This procedure may preserve the rigid/similarity transformation
            // even if a subset of the vertices are constrained.
            // Note: If desiredUnconstrainedVertices has null components,
            // then the original update was not successful.
            const verticesSeen = preserveSimilarity
                ? [await this._numericalVerticesNow()]
                : null;
            const askedVertices = preserveSimilarity
                ? await this._askedVertices()
                : null;
            let reconciliationResult = null;
            if (
                (numVerticesMoved > 1 || preserveSimilarity) &&
                // not for a shape that may not translate
                !(preserveSimilarity && !context.allowTranslation)
            ) {
                reconciliationResult =
                    await this._attemptConstrainedRigidTranslationReconciliation(
                        {
                            transient,
                            actionId,
                            sourceInformation,
                            skipRendererUpdate:
                                preserveSimilarity || skipRendererUpdate,
                        },
                    );

                if (reconciliationResult !== null && !preserveSimilarity) {
                    return reconciliationResult;
                }
            }

            // A polyline with `preserveSimilarity` ends a drag only in a move
            // its attributes allow (#2781 decision 5): checked after every
            // drag of one whose vertices are numbers (a turn about a vertex
            // included), and after any drag whose writes disagreed or whose
            // follow-up was cancelled. A turn of a shape with a vertex that
            // isn't a number keeps what it gives.
            if (
                preserveSimilarity &&
                (updateResult?.writesDisagreed ||
                    reconciliationResult?.cancelled ||
                    allFinite(context.originalVertices))
            ) {
                verticesSeen.push(await this._numericalVerticesNow());
                await this._keepSimilar({
                    context,
                    verticesSeen,
                    askedVertices,
                    tentative,
                    transient,
                    actionId,
                    sourceInformation,
                });
            }
        } finally {
            if (tentative) {
                await this.coreFunctions.endTentativeWrites({
                    tentative,
                    undo: false,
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

    async finalizePolylinePosition({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        // trigger a movePolyline
        // to send the final values with transient=false
        // so that the final position will be recorded

        return await this.actions.movePolyline({
            pointCoords: await this.stateValues.numericalVertices,
            transient: false,
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }

    async reflectPolyline({
        sourceDetails,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (!(await this.stateValues.allowReflection)) {
            return;
        }

        const vertices = await this.stateValues.vertices;

        const centroid = calculateNumericalCentroid(vertices);

        const numericalVertices = await this.stateValues.numericalVertices;

        const reflectedVertices = numericalVertices.map((vert) => [
            2 * centroid[0] - vert[0],
            // 2 * centroid[1] - vert[1],
            vert[1],
        ]);

        let vertexComponents = {};

        for (const [idx, vert] of reflectedVertices.entries()) {
            vertexComponents[idx + ",0"] = me.fromAst(vert[0]);
            vertexComponents[idx + ",1"] = me.fromAst(vert[1]);
        }

        await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "vertices",
                    value: vertexComponents,
                    sourceDetails,
                    overrides: { isReflection: true },
                },
            ],
            actionId,
            sourceInformation,
            skipRendererUpdate,
            event: {
                verb: "interacted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                },
                result: {
                    pointCoordinates: reflectedVertices,
                },
            },
        });
    }

    async polylineClicked({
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

    async polylineFocused({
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
 * The mean of `vertices`, as a `[x, y]` pair of plain numbers.
 *
 * `NaN` in either coordinate if any vertex is not numeric. That has to be
 * spelled out: while `evaluate_to_constant()` reported a still-symbolic
 * coordinate as `null`, `null` was `0` to `+=`, so a polygon with one symbolic
 * vertex came out with a centroid pulled towards the origin — a
 * plausible-looking number where the legacy engine gave `NaN`. The engine
 * answers `NaN` again, so `evaluateToNumber` here is the convention rather
 * than the only thing holding the sum together: a `Complex` coordinate reaches
 * `+=` as a string and divides back to `NaN` either way. It is the centroid
 * the rotation, dilation and reflection actions all measure from.
 */
function calculateNumericalCentroid(vertices) {
    let x = 0,
        y = 0;
    let numVertices = vertices.length;

    for (let i = 0; i < numVertices; i++) {
        x += evaluateToNumber(vertices[i][0]);
        y += evaluateToNumber(vertices[i][1]);
    }

    x /= numVertices;
    y /= numVertices;

    return [x, y];
}

/** Whether two lists of vertices are equal, up to rounding. */
function sameVertices(a, b) {
    return (
        a.length === b.length &&
        a.every((vertex, i) => sameNumbers(vertex, b[i]))
    );
}

/**
 * The image of `point` (2D) under the similarity `x -> z x + t`, with `x`
 * and `z` read as complex numbers: a turn and uniform scale (`z`) then a
 * translation (`t`). It keeps orientation.
 */
function applySimilarity(z, t, point) {
    return [
        z[0] * point[0] - z[1] * point[1] + t[0],
        z[1] * point[0] + z[0] * point[1] + t[1],
    ];
}

/**
 * Whether `vertices` are `context.originalVertices` (before a drag) moved
 * as the polyline's attributes allow (`Polyline._keepSimilar`): by a
 * similarity that keeps orientation (a turn and a uniform scale, `z`, then
 * a translation), up to rounding, with a translation only if
 * `allowTranslation` (else a turn or scale must keep one of `centers`
 * fixed), a turn only if `allowRotation`, and a scale only if
 * `allowDilation`, shrinking only while the dragged vertex (or, in a whole
 * drag, the farthest) stays at least `minShrink` from the chosen center, as
 * the inverse of `vertices` keeps it. Vertices not in 2D (no turn there) are
 * checked for a translation alone.
 */
export function allowedSimilarMove(context, vertices) {
    const {
        originalVertices,
        allowTranslation,
        allowRotation,
        allowDilation,
        minShrink,
        centers,
        draggedVertex,
    } = context;
    const n = originalVertices.length;
    if (vertices.length !== n || !allFinite(vertices)) {
        return false;
    }
    if (n === 0) {
        return true;
    }
    if (!originalVertices.every((v) => v.length === 2)) {
        const displacement = vertices[0].map(
            (v, dim) => v - originalVertices[0][dim],
        );
        return (
            (allowTranslation ||
                displacement.every((d) => Math.abs(d) <= 1e-6)) &&
            sameVertices(
                vertices,
                originalVertices.map((v) =>
                    v.map((x, dim) => x + displacement[dim]),
                ),
            )
        );
    }

    const mean = (points) =>
        [0, 1].map((dim) => points.reduce((sum, p) => sum + p[dim], 0) / n);
    const meanBefore = mean(originalVertices);
    const meanAfter = mean(vertices);
    const a = originalVertices.map((p) => [
        p[0] - meanBefore[0],
        p[1] - meanBefore[1],
    ]);
    const b = vertices.map((p) => [p[0] - meanAfter[0], p[1] - meanAfter[1]]);
    const size = Math.max(
        1,
        ...a.map((p) => Math.hypot(...p)),
        ...b.map((p) => Math.hypot(...p)),
    );
    const tol = 1e-6 * size;

    // the turn and scale that best take `a` to `b`, keeping orientation
    let z;
    const aSquared = a.reduce((sum, p) => sum + p[0] ** 2 + p[1] ** 2, 0);
    if (aSquared <= 1e-24) {
        z = [1, 0];
    } else {
        z = [
            a.reduce((sum, p, i) => sum + p[0] * b[i][0] + p[1] * b[i][1], 0) /
                aSquared,
            a.reduce((sum, p, i) => sum + p[0] * b[i][1] - p[1] * b[i][0], 0) /
                aSquared,
        ];
    }
    // a flip, or a change of shape, leaves some vertex off
    for (let i = 0; i < n; i++) {
        const image = applySimilarity(z, [0, 0], a[i]);
        if (Math.hypot(image[0] - b[i][0], image[1] - b[i][1]) > tol) {
            return false;
        }
    }

    const scale = Math.hypot(...z);
    const turned = Math.abs(z[1]) > 1e-6 * scale || z[0] < 0;
    const scaled = Math.abs(scale - 1) > 1e-6;
    if (turned && !allowRotation) {
        return false;
    }
    if (scaled) {
        if (!allowDilation) {
            return false;
        }
        if (scale < 1 && centers.length > 0) {
            const center = centers[0];
            const distance = (p) =>
                Math.hypot(p[0] - center[0], p[1] - center[1]);
            const before =
                draggedVertex !== null && originalVertices[draggedVertex]
                    ? distance(originalVertices[draggedVertex])
                    : Math.max(...originalVertices.map(distance));
            if (scale * before < minShrink * (1 - 1e-6)) {
                return false;
            }
        }
    }
    if (!allowTranslation) {
        // `x -> c + z (x - c)` for one of the centers `c`
        const fixesACenter = (turned || scaled ? centers : [meanBefore]).some(
            (c) => {
                const image = applySimilarity(
                    z,
                    [0, 0],
                    [meanBefore[0] - c[0], meanBefore[1] - c[1]],
                );
                return (
                    Math.hypot(
                        c[0] + image[0] - meanAfter[0],
                        c[1] + image[1] - meanAfter[1],
                    ) <= tol
                );
            },
        );
        if (!fixesACenter) {
            return false;
        }
    }
    return true;
}

/** Whether two lists of numbers are equal, up to rounding. */
function sameNumbers(a, b) {
    return (
        a.length === b.length &&
        a.every((v, i) => Math.abs(v - b[i]) <= 1e-6 * Math.max(1, Math.abs(v)))
    );
}
