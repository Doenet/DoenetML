import InlineComponent from "./abstract/InlineComponent";
import me from "math-expressions";
import { convertValueToMathExpression } from "@doenet/utils";
import { returnGroupIntoListEntriesOfComponentType } from "./commonsugar/lists";
// Control components are read through `evaluateToNumber`. Each of these
// readings is handed straight to `me.fromAst`, and the engine used to answer
// `null` — not `NaN` — for a control vector that is still symbolic.
// `me.fromAst(null)` throws ("unexpected value null"), which out of a
// state-variable definition takes the update with it, and `-null` is `-0`.
// Both the legacy engine and this one answer `NaN`, which `fromAst` accepts;
// the reading stays guarded because `evaluate_to_constant` can also answer a
// `Complex`, which `fromAst` does not accept either.
import { evaluateToNumber } from "../utils/math";

export default class BezierControls extends InlineComponent {
    static componentType = "bezierControls";

    static componentDocs = {
        summary: "Defines Bezier control vectors at points along a curve",
    };
    static rendererType = "containerInline";

    static includeBlankStringChildren = true;
    static removeBlankStringChildrenPostSugar = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        attributes.alwaysVisible = {
            createComponentOfType: "boolean",
            createStateVariable: "alwaysVisible",
            defaultValue: false,
            public: true,
            description:
                "Whether Bezier control handles are always shown (rather than only when the curve is selected).",
        };

        return attributes;
    }

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["math", "number", "string"];

    static returnSugarInstructions() {
        let sugarInstructions = super.returnSugarInstructions();

        const groupIntoVectors = returnGroupIntoListEntriesOfComponentType({
            componentType: "vector",
            componentNameForDiagnostics: this.componentType,
        });

        let createControlVectorsList = function ({
            matchedChildren,
            nComponents,
            stateIdInfo,
            componentInfoObjects,
            parentComponentType,
        }) {
            let results = groupIntoVectors({
                matchedChildren,
                componentInfoObjects,
                nComponents,
                stateIdInfo,
                parentComponentType,
            });

            if (!results.success) {
                return { success: false };
            }

            nComponents = results.nComponents;

            return {
                success: true,
                newChildren: results.newChildren.map(function (child) {
                    if (
                        !componentInfoObjects.componentIsSpecifiedType(
                            child,
                            "controlVectors",
                        )
                    ) {
                        return {
                            type: "serialized",
                            componentType: "controlVectors",
                            componentIdx: nComponents++,
                            stateId: stateIdInfo
                                ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                                : undefined,
                            children: [child],
                            attributes: {},
                            doenetAttributes: {},
                            state: {},
                        };
                    } else {
                        return child;
                    }
                }),
                nComponents,
                diagnostics: results.diagnostics,
            };
        };

        // each child but a `<controlVectors>` is read as the vector of one,
        // which a `copy` given children reads (`Copy.js`, `isNotTakenByCopy`)
        createControlVectorsList.wrapsContentAs = "controlVectors";

        sugarInstructions.push({
            replacementFunction: createControlVectorsList,
        });

        return sugarInstructions;
    }

    static returnChildGroups() {
        return [
            {
                group: "controlVectors",
                componentTypes: ["controlVectors"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        stateVariableDefinitions.numControls = {
            returnDependencies: () => ({
                nParentPoints: {
                    dependencyType: "parentStateVariable",
                    variableName: "numThroughPoints",
                    skipComponentIndices: true,
                },
            }),
            definition({ dependencyValues }) {
                let numControls = dependencyValues.nParentPoints;
                if (!(Number.isInteger(numControls) && numControls >= 0)) {
                    numControls = 0;
                }
                return { setValue: { numControls } };
            },
        };

        stateVariableDefinitions.pointIndMap = {
            returnDependencies: () => ({
                controlChildren: {
                    dependencyType: "child",
                    childGroups: ["controlVectors"],
                    variableNames: ["pointNumber"],
                },
            }),
            definition: function ({ dependencyValues }) {
                let pointIndMap = [];
                let currentPointInd = -1;
                for (let [
                    controlInd,
                    controlChild,
                ] of dependencyValues.controlChildren.entries()) {
                    let pointNumber = controlChild.stateValues.pointNumber;
                    if (Number.isFinite(pointNumber)) {
                        currentPointInd = Math.round(pointNumber) - 1;
                    } else {
                        currentPointInd += 1;
                    }
                    pointIndMap[currentPointInd] = controlInd;
                }

                return { setValue: { pointIndMap } };
            },
        };

        stateVariableDefinitions.directions = {
            isArray: true,
            entryPrefixes: ["direction"],
            hasEssential: true,
            isLocation: true,
            defaultValueByArrayKey: () => "none",
            stateVariablesDeterminingDependencies: ["pointIndMap"],
            returnArraySizeDependencies: () => ({
                numControls: {
                    dependencyType: "stateVariable",
                    variableName: "numControls",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numControls];
            },
            returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    let controlInd = stateValues.pointIndMap[arrayKey];
                    if (controlInd !== undefined) {
                        dependenciesByKey[arrayKey] = {
                            controlChild: {
                                dependencyType: "child",
                                childGroups: ["controlVectors"],
                                variableNames: ["direction"],
                                childIndices: [controlInd],
                            },
                        };
                    }
                }

                return { dependenciesByKey };
            },
            arrayDefinitionByKey({ dependencyValuesByKey, arrayKeys }) {
                let directions = {};
                let essentialDirections = {};

                for (let arrayKey of arrayKeys) {
                    let controlChild =
                        dependencyValuesByKey[arrayKey].controlChild;

                    if (controlChild && controlChild.length === 1) {
                        directions[arrayKey] =
                            controlChild[0].stateValues.direction;
                    } else {
                        essentialDirections[arrayKey] = true;
                    }
                }

                return {
                    setValue: { directions },
                    useEssentialOrDefaultValue: {
                        directions: essentialDirections,
                    },
                };
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyNamesByKey,
                dependencyValuesByKey,
                // componentIdx
            }) {
                // console.log(`inverse definition of directions for beziercontrols of ${componentIdx}`)
                // console.log(JSON.parse(JSON.stringify(desiredStateVariableValues)));
                // console.log(JSON.parse(JSON.stringify(dependencyNamesByKey)));
                // console.log(JSON.parse(JSON.stringify(dependencyValuesByKey)));

                let instructions = [];
                let newDirectionValues = {};
                for (let arrayKey in desiredStateVariableValues.directions) {
                    let controlChild =
                        dependencyValuesByKey[arrayKey].controlChild;

                    if (controlChild && controlChild.length === 1) {
                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[arrayKey].controlChild,
                            desiredValue:
                                desiredStateVariableValues.directions[arrayKey],
                            childIndex: 0,
                            variableIndex: 0,
                        });
                    } else {
                        newDirectionValues[arrayKey] =
                            desiredStateVariableValues.directions[arrayKey];
                    }
                }

                if (Object.keys(newDirectionValues).length > 0) {
                    instructions.push({
                        setEssentialValue: "directions",
                        value: newDirectionValues,
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.hiddenControls = {
            isArray: true,
            entryPrefixes: ["hiddenControl"],
            hasEssential: true,
            defaultValueByArrayKey: () => false,
            stateVariablesDeterminingDependencies: ["pointIndMap"],
            returnArraySizeDependencies: () => ({
                numControls: {
                    dependencyType: "stateVariable",
                    variableName: "numControls",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numControls];
            },
            returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    let controlInd = stateValues.pointIndMap[arrayKey];
                    if (controlInd !== undefined) {
                        dependenciesByKey[arrayKey] = {
                            controlChild: {
                                dependencyType: "child",
                                childGroups: ["controlVectors"],
                                variableNames: ["hide"],
                                childIndices: [controlInd],
                            },
                        };
                    }
                }

                return { dependenciesByKey };
            },
            arrayDefinitionByKey({ dependencyValuesByKey, arrayKeys }) {
                let hiddenControls = {};
                let essentialHiddenControls = {};

                for (let arrayKey of arrayKeys) {
                    let controlChild =
                        dependencyValuesByKey[arrayKey].controlChild;

                    if (controlChild && controlChild.length === 1) {
                        hiddenControls[arrayKey] =
                            controlChild[0].stateValues.hide;
                    } else {
                        essentialHiddenControls[arrayKey] = true;
                    }
                }

                return {
                    setValue: { hiddenControls },
                    useEssentialOrDefaultValue: {
                        hiddenControls: essentialHiddenControls,
                    },
                };
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyNamesByKey,
                dependencyValuesByKey,
                // componentIdx
            }) {
                // console.log(`inverse definition of hiddenControls for beziercontrols of ${componentIdx}`)
                // console.log(JSON.parse(JSON.stringify(desiredStateVariableValues)));
                // console.log(JSON.parse(JSON.stringify(dependencyNamesByKey)));
                // console.log(JSON.parse(JSON.stringify(dependencyValuesByKey)));

                let instructions = [];
                let newHiddenControlValues = {};
                for (let arrayKey in desiredStateVariableValues.hiddenControls) {
                    let controlChild =
                        dependencyValuesByKey[arrayKey].controlChild;

                    if (controlChild && controlChild.length === 1) {
                        instructions.push({
                            setDependency:
                                dependencyNamesByKey[arrayKey].controlChild,
                            desiredValue:
                                desiredStateVariableValues.hiddenControls[
                                    arrayKey
                                ],
                            childIndex: 0,
                            variableIndex: 0,
                        });
                    } else {
                        newHiddenControlValues[arrayKey] =
                            desiredStateVariableValues.hiddenControls[arrayKey];
                    }
                }

                if (Object.keys(newHiddenControlValues).length > 0) {
                    instructions.push({
                        setEssentialValue: "hiddenControls",
                        value: newHiddenControlValues,
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.numDimensions = {
            returnDependencies() {
                return {
                    nParentDimensions: {
                        dependencyType: "parentStateVariable",
                        variableName: "numDimensions",
                    },
                };
            },
            definition: function ({ dependencyValues }) {
                let numDimensions = dependencyValues.nParentDimensions;
                if (!(Number.isInteger(numDimensions) && numDimensions >= 0)) {
                    numDimensions = 0;
                }

                return {
                    setValue: { numDimensions },
                    checkForActualChange: { numDimensions: true },
                };
            },
        };

        // if have an essential symmetric control
        // need one vector that both control vectors depend on
        stateVariableDefinitions.essentialSymmetricControls = {
            isArray: true,
            entryPrefixes: ["essentialSymmetricControl"],
            numDimensions: 2,
            hasEssential: true,
            isLocation: true,
            // a save holds a math-expression as its tree, so a restored value
            // must be made a math-expression again
            set: convertValueToMathExpression,
            defaultValueByArrayKey: () => me.fromAst(1),
            returnArraySizeDependencies: () => ({
                numControls: {
                    dependencyType: "stateVariable",
                    variableName: "numControls",
                },
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [
                    dependencyValues.numControls,
                    dependencyValues.numDimensions,
                ];
            },
            returnArrayDependenciesByKey: () => ({}),
            arrayDefinitionByKey({ arrayKeys }) {
                let essentialControls = {};

                for (let arrayKey of arrayKeys) {
                    let arrayIndices = arrayKey
                        .split(",")
                        .map((x) => Number(x));

                    essentialControls[arrayKey] = true;
                }

                return {
                    useEssentialOrDefaultValue: {
                        essentialSymmetricControls: essentialControls,
                    },
                };
            },
            inverseArrayDefinitionByKey({ desiredStateVariableValues }) {
                let instructions = [];
                let newControlValues = {};
                for (let arrayKey in desiredStateVariableValues.essentialSymmetricControls) {
                    newControlValues[arrayKey] =
                        desiredStateVariableValues.essentialSymmetricControls[
                            arrayKey
                        ];
                }

                if (Object.keys(newControlValues).length > 0) {
                    instructions.push({
                        setEssentialValue: "essentialSymmetricControls",
                        value: newControlValues,
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        stateVariableDefinitions.controls = {
            isArray: true,
            entryPrefixes: ["control"],
            numDimensions: 3,
            hasEssential: true,
            shadowVariable: true,
            isLocation: true,
            // a save holds a math-expression as its tree, so a restored value
            // must be made a math-expression again
            set: convertValueToMathExpression,
            defaultValueByArrayKey: () => me.fromAst(1),
            stateVariablesDeterminingDependencies: [
                "pointIndMap",
                "directions",
            ],
            returnArraySizeDependencies: () => ({
                numControls: {
                    dependencyType: "stateVariable",
                    variableName: "numControls",
                },
                numDimensions: {
                    dependencyType: "stateVariable",
                    variableName: "numDimensions",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [
                    dependencyValues.numControls,
                    2,
                    dependencyValues.numDimensions,
                ];
            },
            returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
                let dependenciesByKey = {};

                for (let arrayKey of arrayKeys) {
                    let arrayIndices = arrayKey
                        .split(",")
                        .map((x) => Number(x));
                    let varEndings = arrayIndices.map((x) => x + 1);

                    dependenciesByKey[arrayKey] = {
                        direction: {
                            dependencyType: "stateVariable",
                            variableName: "direction" + varEndings[0],
                        },
                    };

                    let direction = stateValues.directions[arrayIndices[0]];
                    if (
                        direction !== "none" &&
                        (arrayIndices[1] === 0 || arrayIndices[1] === 1)
                    ) {
                        let controlInd =
                            stateValues.pointIndMap[arrayIndices[0]];
                        if (controlInd !== undefined) {
                            if (
                                direction === "symmetric" ||
                                (direction === "previous" &&
                                    arrayIndices[1] === 0) ||
                                (direction === "next" && arrayIndices[1] === 1)
                            ) {
                                dependenciesByKey[arrayKey].controlChild = {
                                    dependencyType: "child",
                                    childGroups: ["controlVectors"],
                                    variableNames: [
                                        "vectorX1_" + varEndings[2],
                                    ],
                                    childIndices: [controlInd],
                                };
                            } else if (direction === "both") {
                                dependenciesByKey[arrayKey].controlChild = {
                                    dependencyType: "child",
                                    childGroups: ["controlVectors"],
                                    variableNames: [
                                        "vectorX" +
                                            varEndings[1] +
                                            "_" +
                                            varEndings[2],
                                    ],
                                    childIndices: [controlInd],
                                };
                            }
                        }

                        if (direction === "symmetric") {
                            dependenciesByKey[
                                arrayKey
                            ].essentialSymmetricControl = {
                                dependencyType: "stateVariable",
                                variableName:
                                    "essentialSymmetricControl" +
                                    varEndings[0] +
                                    "_" +
                                    varEndings[2],
                            };
                        }
                    }
                }

                return { dependenciesByKey };
            },
            arrayDefinitionByKey({
                dependencyValuesByKey,
                arrayKeys,
                componentIdx,
            }) {
                // console.log(`definition of controls for beziercontrols of ${componentIdx}`)
                // console.log(JSON.parse(JSON.stringify(dependencyValuesByKey)));
                // console.log(JSON.parse(JSON.stringify(arrayKeys)))

                let newControlValues = {};
                let essentialControls = {};

                for (let arrayKey of arrayKeys) {
                    let arrayIndices = arrayKey
                        .split(",")
                        .map((x) => Number(x));
                    let varEndings = arrayIndices.map((x) => x + 1);

                    let direction = dependencyValuesByKey[arrayKey].direction;

                    if (arrayIndices[1] === 0) {
                        if (direction === "none" || direction === "next") {
                            newControlValues[arrayKey] = null;
                        } else {
                            let controlChild =
                                dependencyValuesByKey[arrayKey].controlChild;
                            let useEssential = true;
                            if (controlChild && controlChild.length === 1) {
                                let value =
                                    controlChild[0].stateValues[
                                        "vectorX1_" + varEndings[2]
                                    ];
                                if (value) {
                                    useEssential = false;
                                    value = evaluateToNumber(value);
                                    newControlValues[arrayKey] =
                                        me.fromAst(value);
                                }
                            }

                            if (useEssential) {
                                if (direction === "symmetric") {
                                    newControlValues[arrayKey] =
                                        dependencyValuesByKey[
                                            arrayKey
                                        ].essentialSymmetricControl;
                                } else {
                                    essentialControls[arrayKey] = true;
                                }
                            }
                        }
                    } else if (arrayIndices[1] === 1) {
                        if (direction === "none" || direction === "previous") {
                            newControlValues[arrayKey] = null;
                        } else {
                            let controlChild =
                                dependencyValuesByKey[arrayKey].controlChild;
                            let useEssential = true;
                            if (controlChild && controlChild.length === 1) {
                                if (direction === "both") {
                                    let value =
                                        controlChild[0].stateValues[
                                            "vectorX2_" + varEndings[2]
                                        ];
                                    if (value) {
                                        useEssential = false;
                                        value = evaluateToNumber(value);
                                        newControlValues[arrayKey] =
                                            me.fromAst(value);
                                    }
                                } else {
                                    let value =
                                        controlChild[0].stateValues[
                                            "vectorX1_" + varEndings[2]
                                        ];
                                    if (value) {
                                        useEssential = false;
                                        value = evaluateToNumber(value);
                                        if (direction === "symmetric") {
                                            newControlValues[arrayKey] =
                                                me.fromAst(-value);
                                        } else {
                                            newControlValues[arrayKey] =
                                                me.fromAst(value);
                                        }
                                    }
                                }
                            }

                            if (useEssential) {
                                if (direction === "symmetric") {
                                    if (
                                        dependencyValuesByKey[arrayKey]
                                            .essentialSymmetricControl
                                    ) {
                                        newControlValues[arrayKey] = me.fromAst(
                                            -dependencyValuesByKey[arrayKey]
                                                .essentialSymmetricControl.tree,
                                        );
                                    }
                                } else {
                                    essentialControls[arrayKey] = true;
                                }
                            }
                        }
                    }
                }
                return {
                    setValue: {
                        controls: newControlValues,
                    },
                    useEssentialOrDefaultValue: {
                        controls: essentialControls,
                    },
                };
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                dependencyNamesByKey,
                dependencyValuesByKey,
            }) {
                // console.log('inverse definition of controls for beziercontrols')
                // console.log(JSON.parse(JSON.stringify(desiredStateVariableValues)));
                // console.log(JSON.parse(JSON.stringify(dependencyNamesByKey)));
                // console.log(JSON.parse(JSON.stringify(dependencyValuesByKey)));

                let instructions = [];
                let newControlValues = {};
                for (let arrayKey in desiredStateVariableValues.controls) {
                    let arrayIndices = arrayKey
                        .split(",")
                        .map((x) => Number(x));
                    let varEndings = arrayIndices.map((x) => x + 1);

                    let direction = dependencyValuesByKey[arrayKey].direction;
                    if (direction) {
                        if (arrayIndices[1] === 0) {
                            if (!(
                                direction === "none" || direction === "next"
                            )) {
                                let controlChild =
                                    dependencyValuesByKey[arrayKey]
                                        .controlChild;
                                let useEssential = true;
                                if (controlChild && controlChild.length === 1) {
                                    let value =
                                        controlChild[0].stateValues[
                                            "vectorX1_" + varEndings[2]
                                        ];
                                    if (value) {
                                        useEssential = false;
                                        instructions.push({
                                            setDependency:
                                                dependencyNamesByKey[arrayKey]
                                                    .controlChild,
                                            desiredValue:
                                                desiredStateVariableValues
                                                    .controls[arrayKey],
                                            childIndex: 0,
                                            variableIndex: 0,
                                        });
                                    }
                                }

                                if (useEssential) {
                                    // make sure essential values are numeric
                                    let desiredValue = me.fromAst(
                                        evaluateToNumber(
                                            desiredStateVariableValues.controls[
                                                arrayKey
                                            ],
                                        ),
                                    );
                                    if (direction === "symmetric") {
                                        instructions.push({
                                            setDependency:
                                                dependencyNamesByKey[arrayKey]
                                                    .essentialSymmetricControl,
                                            desiredValue,
                                        });
                                    } else {
                                        newControlValues[arrayKey] =
                                            desiredValue;
                                    }
                                }
                            }
                        } else if (arrayIndices[1] === 1) {
                            if (!(
                                direction === "none" || direction === "previous"
                            )) {
                                let controlChild =
                                    dependencyValuesByKey[arrayKey]
                                        .controlChild;
                                let useEssential = true;
                                if (controlChild && controlChild.length === 1) {
                                    if (direction === "both") {
                                        let value =
                                            controlChild[0].stateValues[
                                                "vectorX2_" + varEndings[2]
                                            ];
                                        if (value) {
                                            useEssential = false;
                                        }
                                    } else {
                                        let value =
                                            controlChild[0].stateValues[
                                                "vectorX1_" + varEndings[2]
                                            ];
                                        if (value) {
                                            useEssential = false;
                                        }
                                    }
                                }

                                let desiredValue;
                                if (direction === "symmetric") {
                                    desiredValue = me.fromAst([
                                        "-",
                                        desiredStateVariableValues.controls[
                                            arrayKey
                                        ].tree,
                                    ]);
                                } else {
                                    desiredValue =
                                        desiredStateVariableValues.controls[
                                            arrayKey
                                        ];
                                }

                                if (useEssential) {
                                    // make sure essential values are numeric
                                    desiredValue = me.fromAst(
                                        evaluateToNumber(desiredValue),
                                    );
                                    if (direction === "symmetric") {
                                        instructions.push({
                                            setDependency:
                                                dependencyNamesByKey[arrayKey]
                                                    .essentialSymmetricControl,
                                            desiredValue,
                                        });
                                    } else {
                                        newControlValues[arrayKey] =
                                            desiredValue;
                                    }
                                } else {
                                    instructions.push({
                                        setDependency:
                                            dependencyNamesByKey[arrayKey]
                                                .controlChild,
                                        desiredValue,
                                        childIndex: 0,
                                        variableIndex: 0,
                                    });
                                }
                            }
                        }
                    }
                }

                if (Object.keys(newControlValues).length > 0) {
                    instructions.push({
                        setEssentialValue: "controls",
                        value: newControlValues,
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        return stateVariableDefinitions;
    }
}
