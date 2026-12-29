import { returnGraphicalStyleDescriptionDefinitions } from "@doenet/utils";
import Polygon from "./Polygon";
import me from "math-expressions";
import { arrayKeysInFirstWriteOrder } from "../utils/firstWriteOrder";

export default class Triangle extends Polygon {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            moveTriangleCenter: this.moveTriangleCenter.bind(this),
        });
    }

    static componentType = "triangle";

    static componentDocs = {
        summary: "A triangle defined by three vertices",
    };
    static rendererType = "polygon";

    /**
     * Delegates to parent Polygon's movePolygonCenter action.
     * Provides triangle-specific naming for semantic clarity.
     */
    get moveTriangleCenter() {
        return this.movePolygonCenter;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        // A triangle is a polygon that names itself differently, which is a
        // different noun and not a search-and-replace on the finished sentence.
        Object.assign(
            stateVariableDefinitions,
            returnGraphicalStyleDescriptionDefinitions({
                kind: "closedShape",
                noun: "triangle",
            }),
        );

        stateVariableDefinitions.unconstrainedVertices.hasEssential = true;

        stateVariableDefinitions.unconstrainedVertices.defaultValueByArrayKey =
            function (arrayKey) {
                if (["0,1", "1,0"].includes(arrayKey)) {
                    return me.fromAst(1);
                } else {
                    return me.fromAst(0);
                }
            };

        stateVariableDefinitions.unconstrainedVertices.returnArraySizeDependencies =
            () => ({
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            });
        stateVariableDefinitions.unconstrainedVertices.returnArraySize =
            function ({ dependencyValues }) {
                return [3, dependencyValues.numDimensions];
            };

        stateVariableDefinitions.unconstrainedVertices.arrayDefinitionByKey =
            function ({ dependencyValuesByKey, arrayKeys }) {
                // console.log('array definition of triangle unconstrainedVertices');
                // console.log(JSON.parse(JSON.stringify(dependencyValuesByKey)))
                // console.log(arrayKeys);

                let unconstrainedVertices = {};
                let useEssential = {};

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
                        useEssential[arrayKey] = true;
                    }
                }

                return {
                    setValue: { unconstrainedVertices },
                    useEssentialOrDefaultValue: {
                        unconstrainedVertices: useEssential,
                    },
                };
            };

        stateVariableDefinitions.unconstrainedVertices.inverseArrayDefinitionByKey =
            async function ({
                desiredStateVariableValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
                initialChange,
                stateValues,
            }) {
                // console.log(`inverseArrayDefinition of unconstrainedVertices of triangle`);
                // console.log(desiredStateVariableValues)
                // console.log(JSON.parse(JSON.stringify(stateValues)))
                // console.log(dependencyValuesByKey);

                // if not draggable, then disallow initial change
                if (initialChange && !(await stateValues.draggable)) {
                    return { success: false };
                }

                let instructions = [];
                let essentialVertices = {};
                // the first coordinate's write lands last, so wins when two
                // reach one value (`($x, $x+1)`, INTERACTION-2.4), as in a
                // polyline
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
                    } else {
                        essentialVertices[arrayKey] =
                            desiredStateVariableValues.unconstrainedVertices[
                                arrayKey
                            ].simplify();
                    }

                    instructions.push({
                        setDependency:
                            dependencyNamesByKey[arrayKey]
                                .desiredUnconstrainedVertices,
                        desiredValue:
                            desiredStateVariableValues.unconstrainedVertices[
                                arrayKey
                            ],
                    });
                }

                instructions.push({
                    setEssentialValue: "unconstrainedVertices",
                    value: essentialVertices,
                });

                return {
                    success: true,
                    instructions,
                };
            };

        stateVariableDefinitions.numVertices = {
            description: "The number of vertices (always 3 for a triangle).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            forRenderer: true,
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { numVertices: 3 } }),
        };

        return stateVariableDefinitions;
    }
}
