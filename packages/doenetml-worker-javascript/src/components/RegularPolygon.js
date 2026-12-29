import { returnGraphicalStyleDescriptionDefinitions } from "@doenet/utils";
import { returnNumberDisplayAttributeComponentShadowing } from "../utils/numberDisplay";
// Vertices and centers are read through `evaluateToNumber`, never a bare
// `evaluate_to_constant()` — it can answer a math.js `Complex`, which the
// averaging below would carry rather than reject. The engine briefly answered
// `null` for a still-symbolic coordinate too, and `null` is `0` to every
// arithmetic operator here, so a polygon on symbolic vertices came out centered
// on the origin; that is `NaN` at the source now. The two `?.` reads below are
// the exception: `Number.isFinite` rejects a non-number on its own.
import { evaluateToNumber } from "../utils/math";
import Polygon from "./Polygon";
import me from "math-expressions";
import { arrayKeysInFirstWriteOrder } from "../utils/firstWriteOrder";

export default class RegularPolygon extends Polygon {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            movePolygonCenter: this.movePolygonCenter.bind(this),
            changeRadius: this.changeRadius.bind(this),
            movePolygon: this.movePolygon.bind(this),
        });
    }

    static componentType = "regularPolygon";

    // Missing while its center is a missing point (VALUES-2.3, VALUES-1.2;
    // `BaseComponent.missingWhenPointsMissing`).
    static missingWhenPointsMissing = ["center"];

    static componentDocs = {
        summary: "A regular polygon with a given number of sides",
    };
    static rendererType = "polygon";

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        // remove attribute as preserveSimilarity is always true for regular polygons
        delete attributes.preserveSimilarity;

        attributes.numVertices = {
            createComponentOfType: "integer",
            description: "Number of vertices in the regular polygon.",
        };

        attributes.numSides = {
            createComponentOfType: "integer",
            description:
                "Number of sides in the regular polygon (alias for numVertices).",
        };

        // Note: vertices is already an attribute from polygon

        attributes.center = {
            createComponentOfType: "point",
            description: "Center of the regular polygon.",
        };

        // if center and vertex or two vertices are specified
        // then the following size attributes are ignored

        // circumRadius and radius are the same thing and either attribute can be used
        // If both specified, circumRadius is used
        attributes.circumRadius = {
            createComponentOfType: "number",
            description:
                "Distance from center to a vertex (circumscribed-circle radius).",
        };
        attributes.radius = {
            createComponentOfType: "number",
            description: "Alias for circumRadius.",
        };

        // inRadius and apothem are the same thing and either attribute can be used
        // If both specified, inRadius is used.
        // If circumRadius is specified, inRadius is ignored
        attributes.inRadius = {
            createComponentOfType: "number",
            description:
                "Distance from center to the midpoint of a side (inscribed-circle radius).",
        };
        attributes.apothem = {
            createComponentOfType: "number",
            description: "Alias for inRadius.",
        };

        // if circumRadius or inRadius is specified, sideLength is ignored
        attributes.sideLength = {
            createComponentOfType: "number",
            description: "Length of each side of the regular polygon.",
        };

        // if circumRadius, inRadius, or sideLength is specified, perimeter is ignored
        attributes.perimeter = {
            createComponentOfType: "number",
            description: "Total perimeter of the regular polygon.",
        };

        // if circumRadius, inRadius, sideLength, or perimeter is specified, area is ignored
        attributes.area = {
            createComponentOfType: "number",
            description: "Total area enclosed by the regular polygon.",
        };

        attributes.addControls = {
            description: "Whether to render interactive control handles.",
            createComponentOfType: "text",
            createStateVariable: "addControls",
            defaultValue: "centerAndRadius",
            public: true,
            forRenderer: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "center",
                    description:
                        "Show a control handle for moving the polygon's center.",
                },
                {
                    value: "radius",
                    description:
                        "Show a control handle for resizing the polygon's radius.",
                },
                {
                    value: "centerAndRadius",
                    description:
                        "Show control handles for both moving the center and resizing the radius.",
                },
                {
                    value: "none",
                    description: "Show no control handles.",
                },
            ],
            valueForTrue: "centerAndRadius",
            valueForFalse: "none",
        };

        return attributes;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnGraphicalStyleDescriptionDefinitions({
                kind: "closedShape",
                noun: "regular-polygon",
            }),
        );

        // preserveSimilarity is always true for regular polygons
        stateVariableDefinitions.preserveSimilarity = {
            description: "Whether to preserve similarity when dragging.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { preserveSimilarity: true } }),
        };

        stateVariableDefinitions.numVertices = {
            description:
                "The number of vertices (sides) of the regular polygon.",
            isLocation: true,
            hasEssential: true,
            defaultValue: 3,
            public: true,
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({
                numVerticesAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "numVertices",
                    variableNames: ["value"],
                },
                numSidesAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "numSides",
                    variableNames: ["value"],
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.numVerticesAttr) {
                    return {
                        setValue: {
                            numVertices:
                                dependencyValues.numVerticesAttr.stateValues
                                    .value,
                        },
                    };
                } else if (dependencyValues.numSidesAttr) {
                    return {
                        setValue: {
                            numVertices:
                                dependencyValues.numSidesAttr.stateValues.value,
                        },
                    };
                } else {
                    return {
                        useEssentialOrDefaultValue: { numVertices: true },
                    };
                }
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                if (dependencyValues.numVerticesAttr) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "numVerticesAttr",
                                desiredValue:
                                    desiredStateVariableValues.numVertices,
                                variableIndex: 0,
                            },
                        ],
                    };
                } else if (dependencyValues.numSidesAttr) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "numSidesAttr",
                                desiredValue:
                                    desiredStateVariableValues.numVertices,
                                variableIndex: 0,
                            },
                        ],
                    };
                } else {
                    return {
                        success: true,
                        instructions: [
                            {
                                setEssentialValue: "numVertices",
                                value: desiredStateVariableValues.numVertices,
                            },
                        ],
                    };
                }
            },
        };

        stateVariableDefinitions.numSides = {
            isAlias: true,
            targetVariableName: "numVertices",
            description: "The number of sides of the regular polygon.",
        };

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

        stateVariableDefinitions.essentialDirection = {
            isArray: true,
            isLocation: true,
            entryPrefixes: ["essentialVertexX"],
            defaultValueByArrayKey: () => 0,
            hasEssential: true,
            returnArraySizeDependencies: () => ({
                numVerticesSpecified: {
                    dependencyType: "stateVariable",
                    variableName: "numVerticesSpecified",
                },
                haveSpecifiedCenter: {
                    dependencyType: "stateVariable",
                    variableName: "haveSpecifiedCenter",
                },
            }),
            returnArraySize({ dependencyValues }) {
                let needDir =
                    (dependencyValues.haveSpecifiedCenter ? 1 : 0) +
                        dependencyValues.numVerticesSpecified <=
                    1;
                return [needDir ? 2 : 0];
            },

            returnArrayDependenciesByKey() {
                return {};
            },

            arrayDefinitionByKey: function ({ arrayKeys }) {
                let essentialDirection = {};

                for (let arrayKey of arrayKeys) {
                    if (arrayKey === "0") {
                        essentialDirection[arrayKey] = { defaultValue: 1 };
                    } else {
                        // uses defaultValueByArrayKey
                        essentialDirection[arrayKey] = true;
                    }
                }
                return { useEssentialOrDefaultValue: { essentialDirection } };
            },

            inverseArrayDefinitionByKey({ desiredStateVariableValues }) {
                let instructions = [];

                for (let arrayKey in desiredStateVariableValues.essentialDirection) {
                    instructions.push({
                        setEssentialValue: "essentialDirection",
                        value: {
                            [arrayKey]:
                                desiredStateVariableValues.essentialDirection[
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
                        // a missing center has no coordinates: the polygon
                        // is missing (`missingWhenPointsMissing`)
                        const coordinate =
                            dependencyValuesByKey[arrayKey].centerAttr
                                .stateValues["x" + varEnding];
                        specifiedCenter[arrayKey] =
                            coordinate === undefined
                                ? NaN
                                : evaluateToNumber(coordinate);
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

                // the first coordinate (of the first point) lands last, and wins
                // when two reach one value (INTERACTION-2.4)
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
                            desiredValue: me.fromAst(
                                desiredStateVariableValues.specifiedCenter[
                                    arrayKey
                                ],
                            ),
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

        stateVariableDefinitions.essentialCenter = {
            isArray: true,
            isLocation: true,
            entryPrefixes: ["essentialCenterX"],
            defaultValueByArrayKey: () => 0,
            hasEssential: true,
            returnArraySizeDependencies: () => ({
                haveSpecifiedCenter: {
                    dependencyType: "stateVariable",
                    variableName: "haveSpecifiedCenter",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.haveSpecifiedCenter ? 0 : 2];
            },

            returnArrayDependenciesByKey() {
                return {};
            },

            arrayDefinitionByKey: function ({ arrayKeys }) {
                let essentialCenter = {};

                for (let arrayKey of arrayKeys) {
                    essentialCenter[arrayKey] = true;
                }
                return { useEssentialOrDefaultValue: { essentialCenter } };
            },

            inverseArrayDefinitionByKey({ desiredStateVariableValues }) {
                let instructions = [];

                for (let arrayKey in desiredStateVariableValues.essentialCenter) {
                    instructions.push({
                        setEssentialValue: "essentialCenter",
                        value: {
                            [arrayKey]:
                                desiredStateVariableValues.essentialCenter[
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

        stateVariableDefinitions.specifiedCircumradius = {
            isLocation: true,
            returnDependencies() {
                return {
                    circumradiusAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "circumRadius",
                        variableNames: ["value"],
                    },
                    radiusAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "radius",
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
                if (dependencyValues.circumradiusAttr !== null) {
                    return {
                        setValue: {
                            specifiedCircumradius:
                                dependencyValues.circumradiusAttr.stateValues
                                    .value,
                        },
                    };
                } else if (dependencyValues.radiusAttr !== null) {
                    return {
                        setValue: {
                            specifiedCircumradius:
                                dependencyValues.radiusAttr.stateValues.value,
                        },
                    };
                } else {
                    return { setValue: { specifiedCircumradius: null } };
                }
            },

            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                if (dependencyValues.circumradiusAttr !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "circumradiusAttr",
                                desiredValue:
                                    desiredStateVariableValues.specifiedCircumradius,
                                childIndex: 0,
                                variableIndex: 0,
                            },
                        ],
                    };
                } else if (dependencyValues.radiusAttr !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "radiusAttr",
                                desiredValue:
                                    desiredStateVariableValues.specifiedCircumradius,
                                childIndex: 0,
                                variableIndex: 0,
                            },
                        ],
                    };
                } else {
                    return { success: false };
                }
            },
        };

        stateVariableDefinitions.specifiedInradius = {
            isLocation: true,
            returnDependencies() {
                return {
                    inradiusAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "inRadius",
                        variableNames: ["value"],
                    },
                    apothemAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "apothem",
                        variableNames: ["value"],
                    },
                };
            },

            definition({ dependencyValues }) {
                if (dependencyValues.inradiusAttr !== null) {
                    return {
                        setValue: {
                            specifiedInradius:
                                dependencyValues.inradiusAttr.stateValues.value,
                        },
                    };
                } else if (dependencyValues.apothemAttr !== null) {
                    return {
                        setValue: {
                            specifiedInradius:
                                dependencyValues.apothemAttr.stateValues.value,
                        },
                    };
                } else {
                    return { setValue: { specifiedInradius: null } };
                }
            },

            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                if (dependencyValues.inradiusAttr !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "inradiusAttr",
                                desiredValue:
                                    desiredStateVariableValues.specifiedInradius,
                                childIndex: 0,
                                variableIndex: 0,
                            },
                        ],
                    };
                } else if (dependencyValues.apothemAttr !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "apothemAttr",
                                desiredValue:
                                    desiredStateVariableValues.specifiedInradius,
                                childIndex: 0,
                                variableIndex: 0,
                            },
                        ],
                    };
                } else {
                    return { sucess: false };
                }
            },
        };

        stateVariableDefinitions.specifiedSideLength = {
            isLocation: true,
            returnDependencies() {
                return {
                    sideLengthAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "sideLength",
                        variableNames: ["value"],
                    },
                };
            },

            definition({ dependencyValues }) {
                if (dependencyValues.sideLengthAttr !== null) {
                    return {
                        setValue: {
                            specifiedSideLength:
                                dependencyValues.sideLengthAttr.stateValues
                                    .value,
                        },
                    };
                } else {
                    return { setValue: { specifiedSideLength: null } };
                }
            },

            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                if (dependencyValues.sideLengthAttr !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "sideLengthAttr",
                                desiredValue:
                                    desiredStateVariableValues.specifiedSideLength,
                                childIndex: 0,
                                variableIndex: 0,
                            },
                        ],
                    };
                } else {
                    return { sucess: false };
                }
            },
        };

        stateVariableDefinitions.specifiedPerimeter = {
            isLocation: true,
            returnDependencies() {
                return {
                    perimeterAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "perimeter",
                        variableNames: ["value"],
                    },
                };
            },

            definition({ dependencyValues }) {
                if (dependencyValues.perimeterAttr !== null) {
                    return {
                        setValue: {
                            specifiedPerimeter:
                                dependencyValues.perimeterAttr.stateValues
                                    .value,
                        },
                    };
                } else {
                    return { setValue: { specifiedPerimeter: null } };
                }
            },

            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                if (dependencyValues.perimeterAttr !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "perimeterAttr",
                                desiredValue:
                                    desiredStateVariableValues.specifiedPerimeter,
                                childIndex: 0,
                                variableIndex: 0,
                            },
                        ],
                    };
                } else {
                    return { sucess: false };
                }
            },
        };

        stateVariableDefinitions.specifiedArea = {
            isLocation: true,
            returnDependencies() {
                return {
                    areaAttr: {
                        dependencyType: "attributeComponent",
                        attributeName: "area",
                        variableNames: ["value"],
                    },
                };
            },

            definition({ dependencyValues }) {
                if (dependencyValues.areaAttr !== null) {
                    return {
                        setValue: {
                            specifiedArea:
                                dependencyValues.areaAttr.stateValues.value,
                        },
                    };
                } else {
                    return { setValue: { specifiedArea: null } };
                }
            },

            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                if (dependencyValues.areaAttr !== null) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "areaAttr",
                                desiredValue:
                                    desiredStateVariableValues.specifiedArea,
                                childIndex: 0,
                                variableIndex: 0,
                            },
                        ],
                    };
                } else {
                    return { sucess: false };
                }
            },
        };

        stateVariableDefinitions.essentialCircumradius = {
            isLocation: true,
            hasEssential: true,
            defaultValue: 1,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: { essentialCircumradius: true },
            }),
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "essentialCircumradius",
                            value: desiredStateVariableValues.essentialCircumradius,
                        },
                    ],
                };
            },
        };

        // Note: we create the non-array unconstrainedCenterComponents
        // because we currently can't use additionalStateVariablesDefined with arrays
        // unless all state variables are arrays of the same size
        stateVariableDefinitions.unconstrainedCenterComponents = {
            isLocation: true,
            additionalStateVariablesDefined: [
                "unconstrainedDirectionWithRadius",
            ],
            returnDependencies: () => ({
                numVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numVertices",
                },
                numVerticesSpecified: {
                    dependencyType: "stateVariable",
                    variableName: "numVerticesSpecified",
                },
                haveSpecifiedCenter: {
                    dependencyType: "stateVariable",
                    variableName: "haveSpecifiedCenter",
                },

                specifiedCircumradius: {
                    dependencyType: "stateVariable",
                    variableName: "specifiedCircumradius",
                },
                specifiedInradius: {
                    dependencyType: "stateVariable",
                    variableName: "specifiedInradius",
                },
                specifiedSideLength: {
                    dependencyType: "stateVariable",
                    variableName: "specifiedSideLength",
                },
                specifiedPerimeter: {
                    dependencyType: "stateVariable",
                    variableName: "specifiedPerimeter",
                },
                specifiedArea: {
                    dependencyType: "stateVariable",
                    variableName: "specifiedArea",
                },

                essentialCircumradius: {
                    dependencyType: "stateVariable",
                    variableName: "essentialCircumradius",
                },
                essentialDirection: {
                    dependencyType: "stateVariable",
                    variableName: "essentialDirection",
                },

                verticesAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "vertices",
                    variableNames: ["points"],
                },

                specifiedCenter: {
                    dependencyType: "stateVariable",
                    variableName: "specifiedCenter",
                },

                essentialCenter: {
                    dependencyType: "stateVariable",
                    variableName: "essentialCenter",
                },
            }),
            definition({ dependencyValues }) {
                let numVertices = dependencyValues.numVertices;

                let center;
                let unconstrainedDirectionWithRadius;

                if (dependencyValues.numVerticesSpecified === 0) {
                    // with no vertices, use center (specified or essential), direction, and a measure of size

                    if (dependencyValues.haveSpecifiedCenter) {
                        center = dependencyValues.specifiedCenter;
                    } else {
                        center = dependencyValues.essentialCenter;
                    }

                    let circumRadius;

                    if (dependencyValues.specifiedCircumradius !== null) {
                        circumRadius = dependencyValues.specifiedCircumradius;
                    } else if (dependencyValues.specifiedInradius !== null) {
                        circumRadius =
                            dependencyValues.specifiedInradius /
                            Math.cos(Math.PI / numVertices);
                    } else if (dependencyValues.specifiedSideLength !== null) {
                        circumRadius =
                            dependencyValues.specifiedSideLength /
                            (2 * Math.sin(Math.PI / numVertices));
                    } else if (dependencyValues.specifiedPerimeter !== null) {
                        circumRadius =
                            dependencyValues.specifiedPerimeter /
                            (2 * numVertices * Math.sin(Math.PI / numVertices));
                    } else if (dependencyValues.specifiedArea !== null) {
                        circumRadius = Math.sqrt(
                            dependencyValues.specifiedArea /
                                ((numVertices / 2) *
                                    Math.sin((2 * Math.PI) / numVertices)),
                        );
                    } else {
                        circumRadius = dependencyValues.essentialCircumradius;
                    }

                    unconstrainedDirectionWithRadius =
                        dependencyValues.essentialDirection.map(
                            (x) => x * circumRadius,
                        );
                } else if (dependencyValues.haveSpecifiedCenter) {
                    // base polygon on center and first vertex

                    center = dependencyValues.specifiedCenter;

                    let vertex =
                        dependencyValues.verticesAttr.stateValues.points[0].map(
                            (x) => evaluateToNumber(x),
                        );

                    unconstrainedDirectionWithRadius = [
                        vertex[0] - center[0],
                        vertex[1] - center[1],
                    ];
                } else if (dependencyValues.numVerticesSpecified === 1) {
                    // one vertex, no center
                    // use vertex, direction, and a measure of size

                    let circumRadius;

                    if (dependencyValues.specifiedCircumradius !== null) {
                        circumRadius = dependencyValues.specifiedCircumradius;
                    } else if (dependencyValues.specifiedInradius !== null) {
                        circumRadius =
                            dependencyValues.specifiedInradius /
                            Math.cos(Math.PI / numVertices);
                    } else if (dependencyValues.specifiedSideLength !== null) {
                        circumRadius =
                            dependencyValues.specifiedSideLength /
                            (2 * Math.sin(Math.PI / numVertices));
                    } else if (dependencyValues.specifiedPerimeter !== null) {
                        circumRadius =
                            dependencyValues.specifiedPerimeter /
                            (2 * numVertices * Math.sin(Math.PI / numVertices));
                    } else if (dependencyValues.specifiedArea !== null) {
                        circumRadius = Math.sqrt(
                            dependencyValues.specifiedArea /
                                ((numVertices / 2) *
                                    Math.sin((2 * Math.PI) / numVertices)),
                        );
                    } else {
                        circumRadius = dependencyValues.essentialCircumradius;
                    }

                    unconstrainedDirectionWithRadius =
                        dependencyValues.essentialDirection.map(
                            (x) => x * circumRadius,
                        );

                    let vertex =
                        dependencyValues.verticesAttr.stateValues.points[0].map(
                            (x) => evaluateToNumber(x),
                        );

                    center = [
                        vertex[0] - unconstrainedDirectionWithRadius[0],
                        vertex[1] - unconstrainedDirectionWithRadius[1],
                    ];
                } else {
                    // have at least two vertices specified, use the first 2
                    // these vertices are adjacent vertices of the polygon, in counterclockwise order

                    let vertex1 =
                        dependencyValues.verticesAttr.stateValues.points[0].map(
                            (x) => evaluateToNumber(x),
                        );
                    let vertex2 =
                        dependencyValues.verticesAttr.stateValues.points[1].map(
                            (x) => evaluateToNumber(x),
                        );

                    let sideVector = [
                        vertex2[0] - vertex1[0],
                        vertex2[1] - vertex1[1],
                    ];
                    let midpoint = [
                        (vertex1[0] + vertex2[0]) / 2,
                        (vertex1[1] + vertex2[1]) / 2,
                    ];
                    let sideLength = Math.sqrt(
                        sideVector[0] ** 2 + sideVector[1] ** 2,
                    );
                    let inRadius =
                        sideLength / (2 * Math.tan(Math.PI / numVertices));

                    let inradiusDirection = [
                        -sideVector[1] / sideLength,
                        sideVector[0] / sideLength,
                    ];

                    center = [
                        midpoint[0] + inradiusDirection[0] * inRadius,
                        midpoint[1] + inradiusDirection[1] * inRadius,
                    ];

                    unconstrainedDirectionWithRadius = [
                        vertex1[0] - center[0],
                        vertex1[1] - center[1],
                    ];
                }

                return {
                    setValue: {
                        unconstrainedCenterComponents: center,
                        unconstrainedDirectionWithRadius,
                    },
                };
            },
            async inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
                workspace,
                stateValues,
            }) {
                let numVertices = dependencyValues.numVertices;

                let instructions = [];

                let desiredCenter =
                    desiredStateVariableValues.unconstrainedCenterComponents;
                if (!desiredCenter) {
                    desiredCenter = workspace.desiredCenter;
                }
                if (!desiredCenter) {
                    desiredCenter = (await stateValues.center).map((x) =>
                        evaluateToNumber(x),
                    );
                }

                let desiredDirectionWithRadius =
                    desiredStateVariableValues.unconstrainedDirectionWithRadius;
                if (!desiredDirectionWithRadius) {
                    desiredDirectionWithRadius =
                        workspace.desiredDirectionWithRadius;
                }
                if (!desiredDirectionWithRadius) {
                    let center = (await stateValues.center).map((x) =>
                        evaluateToNumber(x),
                    );
                    let vertex1 = (await stateValues.vertices)[0].map((x) =>
                        evaluateToNumber(x),
                    );
                    desiredDirectionWithRadius = [
                        vertex1[0] - center[0],
                        vertex1[1] - center[1],
                    ];
                }

                workspace.desiredCenter = desiredCenter;
                workspace.desiredDirectionWithRadius =
                    desiredDirectionWithRadius;

                if (dependencyValues.numVerticesSpecified === 0) {
                    // with no vertices, use center (specified or essential), direction, and a measure of size

                    if (dependencyValues.haveSpecifiedCenter) {
                        instructions.push({
                            setDependency: "specifiedCenter",
                            desiredValue: desiredCenter,
                        });
                    } else {
                        instructions.push({
                            setDependency: "essentialCenter",
                            desiredValue: desiredCenter,
                        });
                    }

                    let desiredCircumradius = Math.sqrt(
                        desiredDirectionWithRadius[0] ** 2 +
                            desiredDirectionWithRadius[1] ** 2,
                    );
                    let desiredDirection = desiredDirectionWithRadius.map(
                        (x) => x / desiredCircumradius,
                    );

                    if (dependencyValues.specifiedCircumradius !== null) {
                        instructions.push({
                            setDependency: "specifiedCircumradius",
                            desiredValue: desiredCircumradius,
                        });
                    } else if (dependencyValues.specifiedInradius !== null) {
                        instructions.push({
                            setDependency: "specifiedInradius",
                            desiredValue:
                                desiredCircumradius *
                                Math.cos(Math.PI / numVertices),
                        });
                    } else if (dependencyValues.specifiedSideLength !== null) {
                        instructions.push({
                            setDependency: "specifiedSideLength",
                            desiredValue:
                                desiredCircumradius *
                                (2 * Math.sin(Math.PI / numVertices)),
                        });
                    } else if (dependencyValues.specifiedPerimeter !== null) {
                        instructions.push({
                            setDependency: "specifiedPerimeter",
                            desiredValue:
                                desiredCircumradius *
                                (2 *
                                    numVertices *
                                    Math.sin(Math.PI / numVertices)),
                        });
                    } else if (dependencyValues.specifiedArea !== null) {
                        instructions.push({
                            setDependency: "specifiedArea",
                            desiredValue:
                                desiredCircumradius ** 2 *
                                ((numVertices / 2) *
                                    Math.sin((2 * Math.PI) / numVertices)),
                        });
                    } else {
                        instructions.push({
                            setDependency: "essentialCircumradius",
                            desiredValue: desiredCircumradius,
                        });
                    }

                    instructions.push({
                        setDependency: "essentialDirection",
                        desiredValue: desiredDirection,
                    });
                } else if (dependencyValues.haveSpecifiedCenter) {
                    // base polygon on center and first vertex

                    instructions.push({
                        setDependency: "specifiedCenter",
                        desiredValue: desiredCenter,
                    });

                    let desiredVertices = {
                        "0,0": me.fromAst(
                            desiredDirectionWithRadius[0] + desiredCenter[0],
                        ),
                        "0,1": me.fromAst(
                            desiredDirectionWithRadius[1] + desiredCenter[1],
                        ),
                    };

                    instructions.push({
                        setDependency: "verticesAttr",
                        desiredValue: desiredVertices,
                        variableIndex: 0,
                    });
                } else if (dependencyValues.numVerticesSpecified === 1) {
                    // one vertex, no center
                    // use vertex, direction, and a measure of size

                    let desiredCircumradius = Math.sqrt(
                        desiredDirectionWithRadius[0] ** 2 +
                            desiredDirectionWithRadius[1] ** 2,
                    );
                    let desiredDirection = desiredDirectionWithRadius.map(
                        (x) => x / desiredCircumradius,
                    );

                    if (dependencyValues.specifiedCircumradius !== null) {
                        instructions.push({
                            setDependency: "specifiedCircumradius",
                            desiredValue: desiredCircumradius,
                        });
                    } else if (dependencyValues.specifiedInradius !== null) {
                        instructions.push({
                            setDependency: "specifiedInradius",
                            desiredValue:
                                desiredCircumradius *
                                Math.cos(Math.PI / numVertices),
                        });
                    } else if (dependencyValues.specifiedSideLength !== null) {
                        instructions.push({
                            setDependency: "specifiedSideLength",
                            desiredValue:
                                desiredCircumradius *
                                (2 * Math.sin(Math.PI / numVertices)),
                        });
                    } else if (dependencyValues.specifiedPerimeter !== null) {
                        instructions.push({
                            setDependency: "specifiedPerimeter",
                            desiredValue:
                                desiredCircumradius *
                                (2 *
                                    numVertices *
                                    Math.sin(Math.PI / numVertices)),
                        });
                    } else if (dependencyValues.specifiedArea !== null) {
                        instructions.push({
                            setDependency: "specifiedArea",
                            desiredValue:
                                desiredCircumradius ** 2 *
                                ((numVertices / 2) *
                                    Math.sin((2 * Math.PI) / numVertices)),
                        });
                    } else {
                        instructions.push({
                            setDependency: "essentialCircumradius",
                            desiredValue: desiredCircumradius,
                        });
                    }

                    instructions.push({
                        setDependency: "essentialDirection",
                        desiredValue: desiredDirection,
                    });

                    let desiredVertices = {
                        "0,0": me.fromAst(
                            desiredDirectionWithRadius[0] + desiredCenter[0],
                        ),
                        "0,1": me.fromAst(
                            desiredDirectionWithRadius[1] + desiredCenter[1],
                        ),
                    };

                    instructions.push({
                        setDependency: "verticesAttr",
                        desiredValue: desiredVertices,
                        variableIndex: 0,
                    });
                } else {
                    // have at least two vertices specified
                    // these vertices are adjacent vertices of the polygon, in counterclockwise order

                    let angle = (2 * Math.PI) / numVertices;

                    let c = Math.cos(angle);
                    let s = Math.sin(angle);

                    let desiredDirectionWithRadius2 = [
                        desiredDirectionWithRadius[0] * c -
                            desiredDirectionWithRadius[1] * s,
                        desiredDirectionWithRadius[0] * s +
                            desiredDirectionWithRadius[1] * c,
                    ];

                    let desiredVertices = {
                        "0,0": me.fromAst(
                            desiredDirectionWithRadius[0] + desiredCenter[0],
                        ),
                        "0,1": me.fromAst(
                            desiredDirectionWithRadius[1] + desiredCenter[1],
                        ),
                        "1,0": me.fromAst(
                            desiredDirectionWithRadius2[0] + desiredCenter[0],
                        ),
                        "1,1": me.fromAst(
                            desiredDirectionWithRadius2[1] + desiredCenter[1],
                        ),
                    };

                    instructions.push({
                        setDependency: "verticesAttr",
                        desiredValue: desiredVertices,
                        variableIndex: 0,
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        // Variables to store the desired values when inverting unconstrainedVertices.
        // Used in movePolygon to detect if constraints changed these values.
        stateVariableDefinitions.desiredUnconstrainedCenterComponents = {
            additionalStateVariablesDefined: [
                {
                    variableName: "desiredUnconstrainedDirectionWithRadius",
                    hasEssential: true,
                    defaultValue: null,
                },
            ],
            hasEssential: true,
            defaultValue: null,
            returnDependencies: () => ({}),
            definition() {
                return {
                    useEssentialOrDefaultValue: {
                        desiredUnconstrainedCenterComponents: true,
                        desiredUnconstrainedDirectionWithRadius: true,
                    },
                };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                let instructions = [];

                if (
                    desiredStateVariableValues.desiredUnconstrainedCenterComponents
                ) {
                    instructions.push({
                        setEssentialValue:
                            "desiredUnconstrainedCenterComponents",
                        value: desiredStateVariableValues.desiredUnconstrainedCenterComponents,
                    });
                }
                if (
                    desiredStateVariableValues.desiredUnconstrainedDirectionWithRadius
                ) {
                    instructions.push({
                        setEssentialValue:
                            "desiredUnconstrainedDirectionWithRadius",
                        value: desiredStateVariableValues.desiredUnconstrainedDirectionWithRadius,
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.unconstrainedVertices = {
            isLocation: true,
            isArray: true,
            numDimensions: 2,
            hasEssential: true,
            entryPrefixes: ["unconstrainedVertexX", "unconstrainedVertex"],
            returnEntryDimensions: (prefix) =>
                prefix === "unconstrainedVertex" ? 1 : 0,
            getArrayKeysFromVarName({
                arrayEntryPrefix,
                varEnding,
                arraySize,
            }) {
                if (arrayEntryPrefix === "unconstrainedVertexX") {
                    // unconstrainedVertexX1_2 is the 2nd component of the first unconstrainedVertex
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
                    // unconstrainedVertex3 is all components of the third unconstrainedVertex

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
                if (varName === "unconstrainedVertices") {
                    if (propIndex.length === 1) {
                        return "unconstrainedVertex" + propIndex[0];
                    } else {
                        // if propIndex has additional entries, ignore them
                        return `unconstrainedVertexX${propIndex[0]}_${propIndex[1]}`;
                    }
                }
                if (varName.slice(0, 19) === "unconstrainedVertex") {
                    // could be unconstrainedVertex or unconstrainedVertexX
                    let unconstrainedVertexNum = Number(varName.slice(19));
                    if (
                        Number.isInteger(unconstrainedVertexNum) &&
                        unconstrainedVertexNum > 0
                    ) {
                        // if propIndex has additional entries, ignore them
                        return `unconstrainedVertexX${unconstrainedVertexNum}_${propIndex[0]}`;
                    }
                }
                return null;
            },
            returnArraySizeDependencies: () => ({
                numVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numVertices",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numVertices, 2];
            },
            returnArrayDependenciesByKey() {
                let globalDependencies = {
                    numVertices: {
                        dependencyType: "stateVariable",
                        variableName: "numVertices",
                    },
                    unconstrainedCenterComponents: {
                        dependencyType: "stateVariable",
                        variableName: "unconstrainedCenterComponents",
                    },
                    unconstrainedDirectionWithRadius: {
                        dependencyType: "stateVariable",
                        variableName: "unconstrainedDirectionWithRadius",
                    },

                    // just for inverse definition
                    desiredUnconstrainedCenterComponents: {
                        dependencyType: "stateVariable",
                        variableName: "desiredUnconstrainedCenterComponents",
                    },
                    desiredUnconstrainedDirectionWithRadius: {
                        dependencyType: "stateVariable",
                        variableName: "desiredUnconstrainedDirectionWithRadius",
                    },
                };

                return {
                    globalDependencies,
                };
            },
            arrayDefinitionByKey({ globalDependencyValues }) {
                // just compute all vertices every time, as they are all mutually dependent
                // (rather than just computing for the array keys requested)

                let numVertices = globalDependencyValues.numVertices;

                let center =
                    globalDependencyValues.unconstrainedCenterComponents;
                let unconstrainedDirectionWithRadius =
                    globalDependencyValues.unconstrainedDirectionWithRadius;

                let unconstrainedVertices = {};

                if (
                    center.some((x) => !Number.isFinite(x)) ||
                    unconstrainedDirectionWithRadius.some(
                        (x) => !Number.isFinite(x),
                    )
                ) {
                    for (
                        let vertexInd = 0;
                        vertexInd < numVertices;
                        vertexInd++
                    ) {
                        unconstrainedVertices[`${vertexInd},0`] =
                            me.fromAst("\uff3f");
                        unconstrainedVertices[`${vertexInd},1`] =
                            me.fromAst("\uff3f");
                    }
                } else {
                    for (
                        let vertexInd = 0;
                        vertexInd < numVertices;
                        vertexInd++
                    ) {
                        let rotation = (vertexInd * 2 * Math.PI) / numVertices;

                        let s = Math.sin(rotation);
                        let c = Math.cos(rotation);

                        unconstrainedVertices[`${vertexInd},0`] = me.fromAst(
                            center[0] +
                                unconstrainedDirectionWithRadius[0] * c -
                                unconstrainedDirectionWithRadius[1] * s,
                        );
                        unconstrainedVertices[`${vertexInd},1`] = me.fromAst(
                            center[1] +
                                unconstrainedDirectionWithRadius[0] * s +
                                unconstrainedDirectionWithRadius[1] * c,
                        );
                    }
                }

                return { setValue: { unconstrainedVertices } };
            },

            async inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                globalDependencyValues,
                stateValues,
                workspace,
            }) {
                let numVertices = globalDependencyValues.numVertices;

                if (!workspace.desiredVertices) {
                    workspace.desiredVertices = {};
                }
                Object.assign(
                    workspace.desiredVertices,
                    desiredStateVariableValues.unconstrainedVertices,
                );

                let desiredKeys = Object.keys(workspace.desiredVertices);
                let vertexInd1String = desiredKeys[0].split(",")[0];
                let changingJustOneVertex = desiredKeys.every(
                    (v) => v.split(",")[0] === vertexInd1String,
                );

                // record all desired vertices in allVertices,
                // falling back to the original unconstrained vertices,
                if (!workspace.allVertices) {
                    workspace.allVertices = {};
                }

                Object.assign(workspace.allVertices, workspace.desiredVertices);
                let unconstrainedVertices =
                    await stateValues.unconstrainedVertices;

                for (let vertexInd = 0; vertexInd < numVertices; vertexInd++) {
                    for (let dim = 0; dim < 2; dim++) {
                        let arrayKey = vertexInd + "," + dim;
                        if (!workspace.allVertices[arrayKey]) {
                            workspace.allVertices[arrayKey] =
                                unconstrainedVertices[vertexInd][dim];
                        }
                    }
                }

                let desiredCenter;

                if (changingJustOneVertex) {
                    // if change one vertex, then make sure that center stays the same

                    desiredCenter = (await stateValues.center).map((x) =>
                        evaluateToNumber(x),
                    );
                } else {
                    // if change multiple vertices, then calculate center as average of all vertices

                    let center_x = 0,
                        center_y = 0;

                    for (
                        let vertexInd = 0;
                        vertexInd < numVertices;
                        vertexInd++
                    ) {
                        let v_x = workspace.allVertices[vertexInd + ",0"];
                        let v_y = workspace.allVertices[vertexInd + ",1"];

                        center_x += evaluateToNumber(v_x);
                        center_y += evaluateToNumber(v_y);
                    }

                    center_x /= numVertices;
                    center_y /= numVertices;

                    desiredCenter = [center_x, center_y];
                }

                // use the first index found in desired indices to determine unconstrainedDirectionWithRadius
                let vertexInd1 = Number(vertexInd1String);

                let desiredVertex_x =
                    workspace.desiredVertices[vertexInd1String + ",0"];
                if (!desiredVertex_x) {
                    let unconstrainedVertices =
                        await stateValues.unconstrainedVertices;
                    desiredVertex_x = unconstrainedVertices[vertexInd1][0];
                }

                let desiredVertex_y =
                    workspace.desiredVertices[vertexInd1String + ",1"];
                if (!desiredVertex_y) {
                    let unconstrainedVertices =
                        await stateValues.unconstrainedVertices;
                    desiredVertex_y = unconstrainedVertices[vertexInd1][1];
                }

                let desiredVertex = [
                    evaluateToNumber(desiredVertex_x),
                    evaluateToNumber(desiredVertex_y),
                ];

                let centerToVertex = [
                    desiredVertex[0] - desiredCenter[0],
                    desiredVertex[1] - desiredCenter[1],
                ];

                let angle = (-vertexInd1 * 2 * Math.PI) / numVertices;

                let c = Math.cos(angle);
                let s = Math.sin(angle);

                let desiredDirectionWithRadius = [
                    centerToVertex[0] * c - centerToVertex[1] * s,
                    centerToVertex[0] * s + centerToVertex[1] * c,
                ];

                let instructions = [
                    {
                        setDependency: "unconstrainedCenterComponents",
                        desiredValue: desiredCenter,
                    },
                    {
                        setDependency: "unconstrainedDirectionWithRadius",
                        desiredValue: desiredDirectionWithRadius,
                    },
                    {
                        setDependency: "desiredUnconstrainedCenterComponents",
                        desiredValue: desiredCenter,
                    },
                    {
                        setDependency:
                            "desiredUnconstrainedDirectionWithRadius",
                        desiredValue: desiredDirectionWithRadius,
                    },
                ];

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.center = {
            description: "The center coordinates of the regular polygon.",
            isLocation: true,
            public: true,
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

            returnArrayDependenciesByKey() {
                let globalDependencies = {
                    vertices: {
                        dependencyType: "stateVariable",
                        variableName: "vertices",
                    },
                };

                return { globalDependencies };
            },

            arrayDefinitionByKey({ globalDependencyValues }) {
                let centerComponents = [0, 0];

                for (let vertex of globalDependencyValues.vertices) {
                    centerComponents[0] += evaluateToNumber(vertex[0]);
                    centerComponents[1] += evaluateToNumber(vertex[1]);
                }

                let numVertices = globalDependencyValues.vertices.length;
                centerComponents[0] /= numVertices;
                centerComponents[1] /= numVertices;

                return {
                    setValue: {
                        center: centerComponents.map((x) => me.fromAst(x)),
                    },
                };
            },

            async inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                stateValues,
                workspace,
            }) {
                let previous_center = (await stateValues.center).map((v) =>
                    evaluateToNumber(v),
                );

                let desired_center_x =
                    desiredStateVariableValues.center[0]?.evaluate_to_constant();
                if (!Number.isFinite(desired_center_x)) {
                    desired_center_x = workspace.desired_center_x;
                }
                if (!Number.isFinite(desired_center_x)) {
                    desired_center_x = previous_center[0];
                }
                workspace.desired_center_x = desired_center_x;

                let desired_center_y =
                    desiredStateVariableValues.center[1]?.evaluate_to_constant();
                if (!Number.isFinite(desired_center_y)) {
                    desired_center_y = workspace.desired_center_y;
                }
                if (!Number.isFinite(desired_center_y)) {
                    desired_center_y = previous_center[1];
                }
                workspace.desired_center_y = desired_center_y;

                let shift = [
                    desired_center_x - previous_center[0],
                    desired_center_y - previous_center[1],
                ];

                let numericalVertices = await stateValues.numericalVertices;

                let desired_vertices = numericalVertices.map((vertex) =>
                    vertex.map((v, i) => me.fromAst(v + shift[i])),
                );

                let instructions = [
                    {
                        setDependency: "vertices",
                        desiredValue: desired_vertices,
                    },
                ];

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.circumRadius = {
            description: "The radius of the circumscribed circle.",
            isLocation: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                center: {
                    dependencyType: "stateVariable",
                    variableName: "center",
                },
                vertex1: {
                    dependencyType: "stateVariable",
                    variableName: "vertex1",
                },
            }),
            definition({ dependencyValues }) {
                let center = dependencyValues.center.map((x) =>
                    evaluateToNumber(x),
                );

                let vertex1 = dependencyValues.vertex1.map((x) =>
                    evaluateToNumber(x),
                );

                let circumRadius = Math.sqrt(
                    (vertex1[0] - center[0]) ** 2 +
                        (vertex1[1] - center[1]) ** 2,
                );

                return { setValue: { circumRadius } };
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                let center = dependencyValues.center.map((x) =>
                    evaluateToNumber(x),
                );

                let vertex1 = dependencyValues.vertex1.map((x) =>
                    evaluateToNumber(x),
                );

                let directionWithRadius = [
                    vertex1[0] - center[0],
                    vertex1[1] - center[1],
                ];

                let previousRadius = Math.sqrt(
                    directionWithRadius[0] ** 2 + directionWithRadius[1] ** 2,
                );

                let desiredRadius = desiredStateVariableValues.circumRadius;

                let desiredDirectionWithRadius = directionWithRadius.map(
                    (x) => (x / previousRadius) * desiredRadius,
                );

                let desiredVertex1 = [
                    me.fromAst(desiredDirectionWithRadius[0] + center[0]),
                    me.fromAst(desiredDirectionWithRadius[1] + center[1]),
                ];

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "vertex1",
                            desiredValue: desiredVertex1,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.radius = {
            isAlias: true,
            targetVariableName: "circumRadius",
            description:
                "Distance from center to a vertex (alias for circumRadius).",
        };

        stateVariableDefinitions.inRadius = {
            description: "The radius of the inscribed circle.",
            isLocation: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                circumRadius: {
                    dependencyType: "stateVariable",
                    variableName: "circumRadius",
                },
                numVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numVertices",
                },
            }),
            definition({ dependencyValues }) {
                let circumRadius = dependencyValues.circumRadius;
                let numVertices = dependencyValues.numVertices;

                let inRadius = circumRadius * Math.cos(Math.PI / numVertices);

                return { setValue: { inRadius } };
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                let desiredInradius = desiredStateVariableValues.inRadius;
                let numVertices = dependencyValues.numVertices;

                let desiredCircumradius =
                    desiredInradius / Math.cos(Math.PI / numVertices);

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "circumRadius",
                            desiredValue: desiredCircumradius,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.apothem = {
            isAlias: true,
            targetVariableName: "inRadius",
            description:
                "Distance from center to the midpoint of a side (alias for inRadius).",
        };

        stateVariableDefinitions.sideLength = {
            description: "The length of each side.",
            isLocation: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                circumRadius: {
                    dependencyType: "stateVariable",
                    variableName: "circumRadius",
                },
                numVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numVertices",
                },
            }),
            definition({ dependencyValues }) {
                let circumRadius = dependencyValues.circumRadius;
                let numVertices = dependencyValues.numVertices;

                let sideLength =
                    circumRadius * (2 * Math.sin(Math.PI / numVertices));

                return { setValue: { sideLength } };
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                let desiredSideLength = desiredStateVariableValues.sideLength;
                let numVertices = dependencyValues.numVertices;

                let desiredCircumradius =
                    desiredSideLength / (2 * Math.sin(Math.PI / numVertices));

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "circumRadius",
                            desiredValue: desiredCircumradius,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.perimeter = {
            description: "The perimeter of the polygon.",
            isLocation: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                circumRadius: {
                    dependencyType: "stateVariable",
                    variableName: "circumRadius",
                },
                numVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numVertices",
                },
            }),
            definition({ dependencyValues }) {
                let circumRadius = dependencyValues.circumRadius;
                let numVertices = dependencyValues.numVertices;

                let perimeter =
                    circumRadius *
                    (2 * numVertices * Math.sin(Math.PI / numVertices));

                return { setValue: { perimeter } };
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                let desiredPerimeter = desiredStateVariableValues.perimeter;
                let numVertices = dependencyValues.numVertices;

                let desiredCircumradius =
                    desiredPerimeter /
                    (2 * numVertices * Math.sin(Math.PI / numVertices));

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "circumRadius",
                            desiredValue: desiredCircumradius,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.area = {
            description: "The area enclosed by the polygon.",
            isLocation: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                circumRadius: {
                    dependencyType: "stateVariable",
                    variableName: "circumRadius",
                },
                numVertices: {
                    dependencyType: "stateVariable",
                    variableName: "numVertices",
                },
            }),
            definition({ dependencyValues }) {
                let circumRadius = dependencyValues.circumRadius;
                let numVertices = dependencyValues.numVertices;

                let area =
                    circumRadius ** 2 *
                    ((numVertices / 2) * Math.sin((2 * Math.PI) / numVertices));

                return { setValue: { area } };
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                let desiredArea = desiredStateVariableValues.area;
                let numVertices = dependencyValues.numVertices;

                let desiredCircumradius = Math.sqrt(
                    desiredArea /
                        ((numVertices / 2) *
                            Math.sin((2 * Math.PI) / numVertices)),
                );

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "circumRadius",
                            desiredValue: desiredCircumradius,
                        },
                    ],
                };
            },
        };

        return stateVariableDefinitions;
    }

    async movePolygonCenter({
        center,
        transient,
        skippable,
        actionId,
        sourceDetails,
        sourceInformation = {},
        skipRendererUpdate = false,
        pointRole = "regularPolygon",
    }) {
        if (!transient) {
            skippable = false;
        }

        if (pointRole !== "regularPolygon") {
            console.warn(`Invalid pointRole for regular polygon: ${pointRole}`);
            return;
        }

        // Center must be 2D for regular polygon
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

    async changeRadius({
        radius,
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

        if (!Number.isFinite(radius)) {
            console.warn(
                `Invalid radius for regular polygon change: radius=${radius}`,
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
                stateVariable: "circumRadius",
                value: Math.max(1e-15, radius),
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
                    radius,
                },
            };
        }

        return await this.coreFunctions.performUpdate(performUpdateArgs);
    }

    async movePolygon({
        pointCoords,
        transient,
        skippable,
        sourceDetails,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (!transient) {
            skippable = false;
        }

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
        }

        let vertexComponents = {};
        for (let ind in pointCoords) {
            vertexComponents[ind + ",0"] = me.fromAst(pointCoords[ind][0]);
            vertexComponents[ind + ",1"] = me.fromAst(pointCoords[ind][1]);
        }

        // Note: we set skipRendererUpdate to true
        // so that we can make further adjustments before the renderers are updated
        if (transient) {
            await this.coreFunctions.performUpdate({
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
                skippable,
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

        // we will attempt to create a rigid translation of the polygon
        // even if a subset of the vertices are constrained.
        let numVerticesSpecified = await this.stateValues.numVerticesSpecified;
        let haveSpecifiedCenter = await this.stateValues.haveSpecifiedCenter;
        let desiredUnconstrainedCenter =
            await this.stateValues.desiredUnconstrainedCenterComponents;
        let desiredUnconstrainedDirectionWithRadius =
            await this.stateValues.desiredUnconstrainedDirectionWithRadius;

        if (
            desiredUnconstrainedCenter !== null &&
            desiredUnconstrainedDirectionWithRadius !== null
        ) {
            let desiredUnconstrainedVertex1 = [
                desiredUnconstrainedCenter[0] +
                    desiredUnconstrainedDirectionWithRadius[0],
                desiredUnconstrainedCenter[1] +
                    desiredUnconstrainedDirectionWithRadius[1],
            ];

            if (haveSpecifiedCenter) {
                if (numVerticesSpecified >= 1) {
                    // polygon was determined by center and 1 vertex

                    let resultingCenter =
                        await this.stateValues.unconstrainedCenterComponents;

                    let resultingDirectionWithRadius =
                        await this.stateValues.unconstrainedDirectionWithRadius;
                    let resultingVertex1 = [
                        resultingCenter[0] + resultingDirectionWithRadius[0],
                        resultingCenter[1] + resultingDirectionWithRadius[1],
                    ];

                    let tol = 1e-6;

                    let vertex1Changed = !desiredUnconstrainedVertex1.every(
                        (v, i) => Math.abs(v - resultingVertex1[i]) < tol,
                    );
                    let centerChanged = !desiredUnconstrainedCenter.every(
                        (v, i) => Math.abs(v - resultingCenter[i]) < tol,
                    );

                    if (centerChanged) {
                        if (!vertex1Changed) {
                            // only center changed
                            // keep directionWithRadius the same
                            // and use new center position

                            let newInstructions = [
                                {
                                    updateType: "updateValue",
                                    componentIdx: this.componentIdx,
                                    stateVariable:
                                        "unconstrainedCenterComponents",
                                    value: resultingCenter,
                                },
                                {
                                    updateType: "updateValue",
                                    componentIdx: this.componentIdx,
                                    stateVariable:
                                        "unconstrainedDirectionWithRadius",
                                    value: desiredUnconstrainedDirectionWithRadius,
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
                    } else if (vertex1Changed) {
                        // only vertex 1 changed
                        // keep directionWithRadius the same
                        // adjust center to put vertex 1 at its new location

                        let newCenter = [
                            resultingVertex1[0] -
                                desiredUnconstrainedDirectionWithRadius[0],
                            resultingVertex1[1] -
                                desiredUnconstrainedDirectionWithRadius[1],
                        ];

                        let newInstructions = [
                            {
                                updateType: "updateValue",
                                componentIdx: this.componentIdx,
                                stateVariable: "unconstrainedCenterComponents",
                                value: newCenter,
                            },
                            {
                                updateType: "updateValue",
                                componentIdx: this.componentIdx,
                                stateVariable:
                                    "unconstrainedDirectionWithRadius",
                                value: desiredUnconstrainedDirectionWithRadius,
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
            } else if (numVerticesSpecified >= 2) {
                //polygon was determined by two vertices

                // calculate the value of vertex2 calculated from center and vertex1
                let numVertices = await this.stateValues.numVertices;
                let angle = (2 * Math.PI) / numVertices;

                let c = Math.cos(angle);
                let s = Math.sin(angle);

                let directionWithRadius2 = [
                    desiredUnconstrainedDirectionWithRadius[0] * c -
                        desiredUnconstrainedDirectionWithRadius[1] * s,
                    desiredUnconstrainedDirectionWithRadius[0] * s +
                        desiredUnconstrainedDirectionWithRadius[1] * c,
                ];

                let vertex2 = [
                    directionWithRadius2[0] + desiredUnconstrainedCenter[0],
                    directionWithRadius2[1] + desiredUnconstrainedCenter[1],
                ];

                let resultingVertices =
                    await this.stateValues.unconstrainedVertices;
                let resultingVertex1 = resultingVertices[0].map((x) =>
                    evaluateToNumber(x),
                );
                let resultingVertex2 = resultingVertices[1].map((x) =>
                    evaluateToNumber(x),
                );

                let tol = 1e-6;

                let vertex1Changed = !desiredUnconstrainedVertex1.every(
                    (v, i) => Math.abs(v - resultingVertex1[i]) < tol,
                );
                let vertex2Changed = !vertex2.every(
                    (v, i) => Math.abs(v - resultingVertex2[i]) < tol,
                );

                if (vertex1Changed) {
                    if (!vertex2Changed) {
                        // only vertex 1 changed
                        // keep directionWithRadius the same
                        // adjust center to put vertex 1 at its new location

                        let newCenter = [
                            resultingVertex1[0] -
                                desiredUnconstrainedDirectionWithRadius[0],
                            resultingVertex1[1] -
                                desiredUnconstrainedDirectionWithRadius[1],
                        ];

                        let newInstructions = [
                            {
                                updateType: "updateValue",
                                componentIdx: this.componentIdx,
                                stateVariable: "unconstrainedCenterComponents",
                                value: newCenter,
                            },
                            {
                                updateType: "updateValue",
                                componentIdx: this.componentIdx,
                                stateVariable:
                                    "unconstrainedDirectionWithRadius",
                                value: desiredUnconstrainedDirectionWithRadius,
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
                } else if (vertex2Changed) {
                    // only vertex 2 changed
                    // keep directionWithRadius the same
                    // adjust center to put vertex 2 at its new location

                    let newCenter = [
                        resultingVertex2[0] - directionWithRadius2[0],
                        resultingVertex2[1] - directionWithRadius2[1],
                    ];

                    let newInstructions = [
                        {
                            updateType: "updateValue",
                            componentIdx: this.componentIdx,
                            stateVariable: "unconstrainedCenterComponents",
                            value: newCenter,
                        },
                        {
                            updateType: "updateValue",
                            componentIdx: this.componentIdx,
                            stateVariable: "unconstrainedDirectionWithRadius",
                            value: desiredUnconstrainedDirectionWithRadius,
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
