import BaseComponent from "./BaseComponent";
import me from "math-expressions";
import {
    breakIntoBracketedListEntries,
    listBracketsUnmatchedDiagnostic,
    returnGroupIntoListEntriesOfComponentType,
} from "../commonsugar/lists";
import { codedDiagnostic } from "../../utils/diagnostics";
import { convertValueToType } from "../../utils/selectableType";

/**
 * The `type` a child inherits from its parent, as the parent will actually use
 * it.
 *
 * `parentAttributes.type` is the raw authored string: sugar runs before any
 * state variable exists, so the validated value is not available here. When the
 * parent declares `validValues` for its own `type` — `<substitute>` accepts
 * only `math` and `text` — a value outside that set is one the parent will
 * itself replace with its default, and inheriting the raw string instead makes
 * the two disagree.
 *
 * That disagreement is what #1870 was: `<substitute type="banana" match="x"
 * replacement="y">` had `stateValues.type` of `math`, reported as `doenet-i0048`,
 * while `match` and `replacement` were built as `<number>` — the fallback here,
 * reported as `doenet-w0016`. The `math` branch then called
 * `subscripts_to_strings()` on a number and the document did not render. Two
 * contradictory diagnostics and a blank page, for one misspelled attribute.
 *
 * Returning the parent's default rather than adding a third guard: the author
 * is told once, by the parent's own validation, what the value was treated as.
 */
function inheritedType({
    parentAttributes,
    parentComponentType,
    componentInfoObjects,
}) {
    const rawType = parentAttributes.type?.value;
    // Only an absent attribute short-circuits. `type=""` is a value the parent
    // *will* put through `validateAttributeValue` and replace with its default,
    // so treating it as "nothing was written" is the same disagreement again:
    // `<substitute type="" match="x" replacement="y">` gave the parent `math`
    // and the children `number`.
    if (rawType == null || !parentComponentType) {
        return rawType;
    }

    const parentClass =
        componentInfoObjects?.allComponentClasses?.[parentComponentType];
    const parentTypeAttr = parentClass?.createAttributesObject?.()?.type;
    const validValues = parentTypeAttr?.validValues;
    if (!validValues) {
        return rawType;
    }

    // `createAttributesObject()` is read raw here, but every other consumer
    // reads it through `preprocessAttributesObject`, which under `toLowerCase`
    // lower-cases `validValues[].value` and `defaultValue` before
    // `validateAttributeValue` ever sees them. So both sides are lower-cased
    // here too. Comparing a lower-cased authored value against an
    // authored-case `validValues` would never match a valid value spelled with
    // a capital -- `<answer type="videoWatched">` is the shape -- and would
    // hand back the parent's default for a value the parent accepted.
    //
    // No parent that creates a `_componentWithSelectableType` today declares a
    // mixed-case `type` value (the four classes that do -- `answer`,
    // `extractMath`, `sampleRandomNumbers`, `selectRandomNumbers` -- create no
    // such child), so this is fidelity to the rule rather than a live bug.
    const lowerCase = parentTypeAttr.toLowerCase === true;
    const allowed = validValues.map((v) => {
        const value = v.value ?? v;
        return lowerCase ? String(value).toLowerCase() : value;
    });
    const normalized = lowerCase
        ? String(rawType).trim().toLowerCase()
        : String(rawType).trim();
    if (allowed.includes(normalized)) {
        return normalized;
    }

    // What `validateAttributeValue` will fall back to for the parent, spelled
    // the way it spells it: `defaultValue` wins whenever it is not `undefined`
    // -- a `null` default means the attribute is *dropped*, not replaced, and
    // must not fall through -- and `defaultPrimitiveValue` stands in only for
    // an attribute that creates a primitive. `preprocessAttributesObject`
    // lower-cases `defaultValue` under `toLowerCase` and leaves
    // `defaultPrimitiveValue` alone, so match that too.
    const { defaultValue, defaultPrimitiveValue, createPrimitiveOfType } =
        parentTypeAttr;
    if (defaultValue !== undefined) {
        return lowerCase && typeof defaultValue === "string"
            ? defaultValue.toLowerCase()
            : defaultValue;
    }
    return createPrimitiveOfType ? defaultPrimitiveValue : undefined;
}

export class ComponentWithSelectableType extends BaseComponent {
    static componentType = "_componentWithSelectableType";
    static rendererType = undefined;

    static includeBlankStringChildren = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.type = {
            createPrimitiveOfType: "string",
            description:
                "The data type of the value: number, math, text, letters, or boolean.",
        };
        return attributes;
    }

    static returnSugarInstructions() {
        let sugarInstructions = [];

        function addType({
            matchedChildren,
            componentAttributes,
            parentAttributes,
            parentComponentType,
            componentInfoObjects,
            nComponents,
            stateIdInfo,
        }) {
            let diagnostics = [];
            let type = componentAttributes.type?.value;
            if (!type) {
                type = inheritedType({
                    parentAttributes,
                    parentComponentType,
                    componentInfoObjects,
                });
            }
            if (!type) {
                type = "number";
            } else if (
                !["number", "letters", "math", "text", "boolean"].includes(type)
            ) {
                diagnostics.push(
                    codedDiagnostic({
                        type: "warning",
                        code: "doenet-w0016",
                        args: { type },
                    }),
                );
                type = "number";
            }

            let componentType = type === "letters" ? "text" : type;

            // remove blank string if componentType isn't text
            if (componentType !== "text") {
                matchedChildren = matchedChildren.filter(
                    (x) => typeof x !== "string" || x.trim() !== "",
                );
            }

            return {
                success: true,
                newChildren: [
                    {
                        type: "serialized",
                        componentType,
                        componentIdx: nComponents++,
                        stateId: stateIdInfo
                            ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                            : undefined,
                        children: matchedChildren,
                        attributes: {},
                        doenetAttributes: {},
                        state: {},
                    },
                ],
                diagnostics,
                nComponents,
            };
        }

        sugarInstructions.push({
            replacementFunction: addType,
        });

        return sugarInstructions;
    }

    static returnChildGroups() {
        return [
            {
                group: "anything",
                componentTypes: ["_base"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        stateVariableDefinitions.type = {
            shadowVariable: true,
            returnDependencies: () => ({
                type: {
                    dependencyType: "doenetAttribute",
                    attributeName: "type",
                },
                parentType: {
                    dependencyType: "parentStateVariable",
                    variableName: "type",
                },
            }),
            definition: function ({ dependencyValues }) {
                let diagnostics = [];
                let type = dependencyValues.type;
                if (!type) {
                    type = dependencyValues.parentType;
                }
                if (!type) {
                    type = "number";
                } else if (
                    !["number", "letters", "math", "text", "boolean"].includes(
                        type,
                    )
                ) {
                    diagnostics.push(
                        codedDiagnostic({
                            // A warning, as at the other three call sites:
                            // the type is a primitive, written in the
                            // DoenetML, here or on the parent (DIAGNOSTICS-2.2). The
                            // sugar above reports the same type first; this
                            // catches a parent whose own `type` is not one,
                            // which every current parent's `validValues`
                            // rules out.
                            type: "warning",
                            code: "doenet-w0016",
                            args: { type },
                        }),
                    );
                    type = "number";
                }

                return { setValue: { type }, sendDiagnostics: diagnostics };
            },
        };

        stateVariableDefinitions.value = {
            description:
                "The selected value, with type determined by the type attribute.",
            public: true,
            // of its `type`, decided when the document loads (TYPES-2.1,
            // `propertyTypesAtLoad.ts`)
            shadowingInstructions: {},
            shadowVariable: true,
            returnDependencies: () => ({
                type: {
                    dependencyType: "stateVariable",
                    variableName: "type",
                },
                atMostOneChild: {
                    dependencyType: "child",
                    childGroups: ["anything"],
                    variableNames: ["value"],
                },
            }),
            definition({ dependencyValues }) {
                let value;

                if (dependencyValues.atMostOneChild.length > 0) {
                    // value = convertValueToType(
                    //   dependencyValues.atMostOneChild[0].stateValues.value,
                    //   dependencyValues.type
                    // );
                    value =
                        dependencyValues.atMostOneChild[0].stateValues.value;
                } else {
                    // use the behavior of the different types
                    if (
                        dependencyValues.type === "text" ||
                        dependencyValues.type === "letters"
                    ) {
                        value = "";
                    } else if (dependencyValues.type === "boolean") {
                        value = false;
                    } else if (dependencyValues.type === "number") {
                        value = NaN;
                    } else {
                        value = me.fromAst("\uff3f");
                    }
                }

                return { setValue: { value } };
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                if (dependencyValues.atMostOneChild.length > 0) {
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "atMostOneChild",
                                desiredValue: desiredStateVariableValues.value,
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

        return stateVariableDefinitions;
    }
}

export class ComponentListWithSelectableType extends ComponentWithSelectableType {
    static componentType = "_componentListWithSelectableType";

    static includeBlankStringChildren = true;
    static removeBlankStringChildrenPostSugar = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.type = {
            createPrimitiveOfType: "string",
            description:
                "The data type of the values: number, math, text, letters, or boolean.",
        };
        return attributes;
    }

    static returnSugarInstructions() {
        let sugarInstructions = [];

        sugarInstructions.push({
            replacementFunction: function ({
                matchedChildren,
                componentAttributes,
                parentAttributes,
                parentComponentType,
                componentInfoObjects,
                nComponents,
                stateIdInfo,
            }) {
                let diagnostics = [];

                let type = componentAttributes.type?.value;
                if (!type) {
                    type = parentAttributes.type?.value;
                }
                if (!type) {
                    type = "number";
                } else if (
                    !["number", "letters", "math", "text", "boolean"].includes(
                        type,
                    )
                ) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0016",
                            args: { type },
                        }),
                    );
                    type = "number";
                }

                let componentType = type === "letters" ? "text" : type;

                const groupIntoListEntries =
                    returnGroupIntoListEntriesOfComponentType({
                        componentType,
                    });

                const result = groupIntoListEntries({
                    matchedChildren,
                    componentInfoObjects,
                    nComponents,
                    stateIdInfo,
                    parentComponentType,
                });
                result.diagnostics = [...diagnostics, ...result.diagnostics];
                return result;
            },
        });

        return sugarInstructions;
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        delete stateVariableDefinitions.value;

        stateVariableDefinitions.numValues = {
            additionalStateVariablesDefined: ["childForValue"],
            returnDependencies: () => ({
                anythingForSelectedType: {
                    dependencyType: "child",
                    childGroups: ["anything"],
                    variableNames: ["numValues"],
                    variablesOptional: true,
                },
            }),
            definition({ dependencyValues }) {
                let numValues = 0;
                let childForValue = [];
                for (let [
                    ind,
                    child,
                ] of dependencyValues.anythingForSelectedType.entries()) {
                    let n = Number.isInteger(child.stateValues.numValues)
                        ? child.stateValues.numValues
                        : 1;
                    numValues += n;
                    for (let i = 0; i < n; i++) {
                        childForValue.push({ child: ind, valueIndex: i });
                    }
                }
                return {
                    setValue: { numValues, childForValue },
                };
            },
        };

        // The component type each value came from, before it was converted
        // to `type`: `text` for text written in the list, or the type of a
        // component referenced on its own (`$c`). `<tally>` reads a category
        // written as text as a math, but not a `<math>` it was given, whose
        // own settings (`splitSymbols`) the text it converts to has lost.
        stateVariableDefinitions.componentTypesOfValues = {
            returnDependencies: () => ({
                anythingForSelectedType: {
                    dependencyType: "child",
                    childGroups: ["anything"],
                },
                childForValue: {
                    dependencyType: "stateVariable",
                    variableName: "childForValue",
                },
            }),
            definition({ dependencyValues }) {
                const children = dependencyValues.anythingForSelectedType;
                return {
                    setValue: {
                        componentTypesOfValues:
                            dependencyValues.childForValue.map(
                                ({ child }) => children[child]?.componentType,
                            ),
                    },
                };
            },
        };

        stateVariableDefinitions.values = {
            description:
                "The list of values, with type determined by the type attribute.",
            public: true,
            isArray: true,
            // of its `type`, decided when the document loads (TYPES-2.1,
            // `propertyTypesAtLoad.ts`)
            shadowingInstructions: {},
            entryPrefixes: ["value"],
            stateVariablesDeterminingDependencies: ["childForValue"],
            returnArraySizeDependencies: () => ({
                numValues: {
                    dependencyType: "stateVariable",
                    variableName: "numValues",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numValues];
            },
            returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
                let globalDependencies = {
                    type: {
                        dependencyType: "stateVariable",
                        variableName: "type",
                    },
                };

                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    let childInfo = stateValues.childForValue[arrayKey];
                    dependenciesByKey[arrayKey] = {
                        anythingForSelectedType: {
                            dependencyType: "child",
                            childGroups: ["anything"],
                            variableNames: ["value", "values"],
                            childIndices: [childInfo.child],
                            variablesOptional: true,
                        },
                        valueIndex: {
                            dependencyType: "value",
                            value: childInfo.valueIndex,
                        },
                    };
                }

                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({
                globalDependencyValues,
                dependencyValuesByKey,
                arrayKeys,
                componentIdx,
            }) {
                // console.log(`array definition for value of component list with selectable type, ${componentIdx}`)
                // console.log(globalDependencyValues)
                // console.log(dependencyValuesByKey);
                // console.log(arrayKeys)

                let values = {};

                for (let arrayKey of arrayKeys) {
                    if (
                        dependencyValuesByKey[arrayKey]
                            .anythingForSelectedType &&
                        dependencyValuesByKey[arrayKey].anythingForSelectedType
                            .length === 1
                    ) {
                        let child =
                            dependencyValuesByKey[arrayKey]
                                .anythingForSelectedType[0];
                        let value;
                        if (child.stateValues.values) {
                            value =
                                child.stateValues.values[
                                    dependencyValuesByKey[arrayKey].valueIndex
                                ];
                        } else {
                            value = child.stateValues.value;
                        }
                        values[arrayKey] = convertValueToType(
                            value,
                            globalDependencyValues.type,
                        );
                    }
                }

                return { setValue: { values } };
            },
        };

        return stateVariableDefinitions;
    }
}

export class ComponentListOfListsWithSelectableType extends ComponentWithSelectableType {
    static componentType = "_componentListOfListsWithSelectableType";

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["_base"];

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.type = {
            createPrimitiveOfType: "string",
            description:
                "The data type of the values: number, math, text, letters, or boolean.",
        };
        return attributes;
    }

    static returnSugarInstructions() {
        let sugarInstructions = [];

        let breakIntoListsByParensAndAddType = function ({
            matchedChildren,
            componentAttributes,
            parentAttributes,
            nComponents,
            stateIdInfo,
            isAttributeComponent,
            parentComponentType,
        }) {
            let results = breakIntoBracketedListEntries({
                componentList: matchedChildren,
                removeBrackets: true,
            });

            if (results.success !== true) {
                // With its brackets ignored, the text is not a list of
                // lists, which is reported as invalid; explain why.
                return {
                    success: false,
                    diagnostics: results.unmatchedBrackets
                        ? [
                              listBracketsUnmatchedDiagnostic(
                                  isAttributeComponent
                                      ? parentComponentType
                                      : "_componentListOfListsWithSelectableType",
                                  componentAttributes.type?.value === "text",
                              ),
                          ]
                        : [],
                };
            }

            let diagnostics = [];
            let type = componentAttributes.type?.value;
            if (!type) {
                type = parentAttributes.type?.value;
            }
            if (!type) {
                type = "number";
            } else if (
                !["number", "letters", "math", "text", "boolean"].includes(type)
            ) {
                diagnostics.push(
                    codedDiagnostic({
                        type: "warning",
                        code: "doenet-w0016",
                        args: { type },
                    }),
                );
                type = "number";
            }

            const newChildren = results.pieces.map((x) => ({
                type: "serialized",
                componentType: "_componentListWithSelectableType",
                componentIdx: nComponents++,
                stateId: stateIdInfo
                    ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                    : undefined,
                attributes: {
                    type: {
                        type: "primitive",
                        name: "type",
                        primitive: { type: "string", value: type },
                    },
                },
                doenetAttributes: {},
                children: x,
                state: {},
            }));

            return {
                success: true,
                newChildren,
                diagnostics,
                nComponents,
            };
        };

        sugarInstructions.push({
            replacementFunction: breakIntoListsByParensAndAddType,
        });

        return sugarInstructions;
    }

    static returnChildGroups() {
        return [
            {
                group: "lists",
                componentTypes: ["_componentListWithSelectableType"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        delete stateVariableDefinitions.value;

        stateVariableDefinitions.numLists = {
            returnDependencies: () => ({
                listChildren: {
                    dependencyType: "child",
                    childGroups: ["lists"],
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        numLists: dependencyValues.listChildren.length,
                    },
                };
            },
        };

        stateVariableDefinitions.lists = {
            isArray: true,
            entryPrefixes: ["list"],
            returnArraySizeDependencies: () => ({
                numLists: {
                    dependencyType: "stateVariable",
                    variableName: "numLists",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numLists];
            },
            returnArrayDependenciesByKey({ arrayKeys }) {
                let globalDependencies = {
                    type: {
                        dependencyType: "stateVariable",
                        variableName: "type",
                    },
                };

                let dependenciesByKey = {};
                for (let arrayKey of arrayKeys) {
                    dependenciesByKey[arrayKey] = {
                        listChildren: {
                            dependencyType: "child",
                            childGroups: ["lists"],
                            variableNames: ["values", "type"],
                            childIndices: [arrayKey],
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
                let lists = {};

                for (let arrayKey of arrayKeys) {
                    if (
                        dependencyValuesByKey[arrayKey].listChildren &&
                        dependencyValuesByKey[arrayKey].listChildren.length ===
                            1
                    ) {
                        let listChild =
                            dependencyValuesByKey[arrayKey].listChildren[0];
                        if (
                            listChild.stateValues.type ===
                            globalDependencyValues.type
                        ) {
                            lists[arrayKey] = listChild.stateValues.values;
                        } else {
                            // have a list child of the wrong type, attempt to convert
                            lists[arrayKey] = listChild.stateValues.values.map(
                                (x) =>
                                    convertValueToType(
                                        x,
                                        globalDependencyValues.type,
                                    ),
                            );
                        }
                    }
                }

                return {
                    setValue: { lists },
                };
            },
        };

        return stateVariableDefinitions;
    }
}
