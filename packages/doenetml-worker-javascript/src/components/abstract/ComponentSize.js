import me from "math-expressions";
import BaseComponent from "./BaseComponent";
import InlineComponent from "./InlineComponent";
import {
    returnSelectedStyleStateVariableDefinition,
    returnTextStyleDescriptionDefinitions,
} from "@doenet/utils";
import { mathStateVariableFromNumberStateVariable } from "../../utils/math";
import { returnGroupIntoListEntriesOfComponentType } from "../commonsugar/lists";
import {
    COMPONENT_SIZE_TEXT,
    componentSizeUnitFactor,
    readComponentSize,
    readComponentSizeText,
    unitIsRelative,
} from "../../utils/componentSizeUnits";

// A size is read the same way whether it is written out or comes from a
// reference (VALUES-1.1, #1788), by `readComponentSize` (`componentSizeUnits.ts`):
// the units it reads, in any case; a value with no number, a unit it doesn't
// read and a negative size are read as no size (`null`), which the component
// with the attribute reads as if the attribute weren't written (its
// default); a percentage past 100% is read as 100%. Where the size is
// written out, these are warned of at load (`componentSizesAtLoad.ts`).
//
// An entry of a list of sizes (`<sideBySide widths>`) is read as it was
// before: a unit it doesn't know as pixels, and no size capped or dropped.
// Its parent reads it, and that is not checked at load.
function readAsListEntry(number, unit) {
    if (typeof number !== "number" || !Number.isFinite(number)) {
        return null;
    }
    return {
        size: (componentSizeUnitFactor(unit) ?? 1) * number,
        isAbsolute: !unitIsRelative(unit),
    };
}

/**
 * The number and unit a math read as a size gives: a percentage
 * (`["unit", 50, "%"]`) is in `%`, and any other math is its number, in
 * pixels (`NaN` when it isn't one, which is no size).
 */
function sizeOfMath(value) {
    const tree = value?.tree;
    if (
        Array.isArray(tree) &&
        tree[0] === "unit" &&
        tree[2] === "%" &&
        typeof tree[1] === "number"
    ) {
        return { number: tree[1], unit: "%" };
    }
    const number = value?.evaluate_to_constant?.();
    return {
        number: typeof number === "number" ? number : NaN,
        unit: "",
    };
}

export class ComponentSize extends InlineComponent {
    static componentType = "componentSize";
    static rendererType = "text";

    static excludeFromSchema = true;

    // used when creating new component via adapter or copy prop
    static primaryStateVariableForDefinition = "componentSize";
    static stateVariableToBeShadowed = "componentSize";

    static returnSugarInstructions() {
        let sugarInstructions = super.returnSugarInstructions();

        let addNumberAroundMultipleComponents = function ({
            matchedChildren,
            nComponents,
            stateIdInfo,
        }) {
            // if last child is a string, extract unit if it exists
            let lastChild = matchedChildren[matchedChildren.length - 1];
            if (typeof lastChild === "string") {
                let lastWordRe = /([a-zA-z]+|%)$/;
                let lastString = lastChild.trim();
                let match = lastString.match(lastWordRe);

                // A word it doesn't read as a unit (`$w furlongs`) is still
                // the unit written, so the size is read as one it can't read,
                // as `300 furlongs` is
                if (match) {
                    let unit = match[1];

                    {
                        let rest = lastString.slice(0, match.index);

                        let childrenForNumber = matchedChildren.slice(
                            0,
                            matchedChildren.length - 1,
                        );
                        if (rest.length > 0) {
                            childrenForNumber.push(rest);
                        }

                        let newChildren = [
                            {
                                type: "serialized",
                                componentType: "number",
                                componentIdx: nComponents++,
                                stateId: stateIdInfo
                                    ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                                    : undefined,
                                children: childrenForNumber,
                                attributes: {},
                                doenetAttributes: {},
                                state: {},
                            },
                            unit,
                        ];

                        return {
                            success: true,
                            newChildren,
                            nComponents,
                        };
                    }
                }
            }

            // if no unit, wrap all children with number
            return {
                success: true,
                newChildren: [
                    {
                        type: "serialized",
                        componentType: "number",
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
                nComponents,
            };
        };

        // add math around multiple children
        // math will be adapted to a number
        sugarInstructions.push({
            childrenRegex: /..+/,
            replacementFunction: addNumberAroundMultipleComponents,
        });

        return sugarInstructions;
    }

    static returnChildGroups() {
        return [
            {
                group: "strings",
                componentTypes: ["string"],
            },
            {
                // `width="$w"`, with `w` a `<text>`: its text is read as the
                // size, as when written out
                group: "texts",
                componentTypes: ["text"],
            },
            {
                group: "numbers",
                componentTypes: ["number"],
            },
            {
                // `width="$m"`, with `m` a `<math>`: its value is read as the
                // size, as when written out, so `50%` is half the space
                // (VALUES-1.1)
                group: "maths",
                componentTypes: ["math"],
            },
            {
                group: "componentSizes",
                componentTypes: ["componentSize"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        let selectedStyleDefinition =
            returnSelectedStyleStateVariableDefinition();
        Object.assign(stateVariableDefinitions, selectedStyleDefinition);

        let styleDescriptionDefinitions =
            returnTextStyleDescriptionDefinitions();
        Object.assign(stateVariableDefinitions, styleDescriptionDefinitions);

        stateVariableDefinitions.componentSize = {
            description:
                "The size value with its associated unit (absolute pixels or relative percent).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "componentSize",
            },
            hasEssential: true,
            returnDependencies: () => ({
                componentSizeChild: {
                    dependencyType: "child",
                    childGroups: ["componentSizes"],
                    variableNames: ["componentSize"],
                },
                numberChild: {
                    dependencyType: "child",
                    childGroups: ["numbers"],
                    variableNames: ["value"],
                },
                stringChild: {
                    dependencyType: "child",
                    childGroups: ["strings"],
                    variableNames: ["value"],
                },
                textChild: {
                    dependencyType: "child",
                    childGroups: ["texts"],
                    variableNames: ["value"],
                },
                mathChild: {
                    dependencyType: "child",
                    childGroups: ["maths"],
                    variableNames: ["value"],
                },
                parentDefaultAbsoluteSize: {
                    dependencyType: "parentStateVariable",
                    variableName: "defaultAbsoluteSize",
                },
                listParent: {
                    dependencyType: "parentIdentity",
                    parentComponentType: "_componentSizeList",
                },
            }),
            definition({ dependencyValues }) {
                let defaultIsAbsolute =
                    dependencyValues.parentDefaultAbsoluteSize === undefined
                        ? false
                        : dependencyValues.parentDefaultAbsoluteSize;

                const read = dependencyValues.listParent
                    ? readAsListEntry
                    : (number, unit) =>
                          readComponentSize(number, unit).componentSize;

                // the text written, or the text of a `<text>` referenced
                const text =
                    dependencyValues.stringChild.length > 0
                        ? dependencyValues.stringChild[0]
                        : dependencyValues.textChild.length > 0
                          ? dependencyValues.textChild[0].stateValues.value
                          : null;

                if (dependencyValues.mathChild.length > 0) {
                    // a percentage (`50%`) is a percentage, a number is
                    // pixels, as each is written out
                    const { number, unit } = sizeOfMath(
                        dependencyValues.mathChild[0].stateValues.value,
                    );
                    return {
                        setValue: { componentSize: read(number, unit) },
                    };
                }

                if (text === null) {
                    if (dependencyValues.numberChild.length === 0) {
                        if (dependencyValues.componentSizeChild.length === 0) {
                            return {
                                useEssentialOrDefaultValue: {
                                    componentSize: {
                                        defaultValue: {
                                            size: 100,
                                            isAbsolute: defaultIsAbsolute,
                                        },
                                    },
                                },
                            };
                        } else {
                            //only componentSize child

                            return {
                                setValue: {
                                    componentSize:
                                        dependencyValues.componentSizeChild[0]
                                            .stateValues.componentSize,
                                },
                            };
                        }
                    } else {
                        //only number child: a size in pixels

                        return {
                            setValue: {
                                componentSize: read(
                                    dependencyValues.numberChild[0].stateValues
                                        .value,
                                    "",
                                ),
                            },
                        };
                    }
                } else if (dependencyValues.numberChild.length > 0) {
                    //string and number child: a number, then its unit

                    return {
                        setValue: {
                            componentSize: read(
                                dependencyValues.numberChild[0].stateValues
                                    .value,
                                text.trim(),
                            ),
                        },
                    };
                } else {
                    // only string child
                    // <width>100</width>
                    // <width>100px</width>
                    // <width>100 px</width>
                    // <width>50%</width>

                    if (!dependencyValues.listParent) {
                        return {
                            setValue: {
                                componentSize:
                                    readComponentSizeText(text).componentSize,
                            },
                        };
                    }
                    let result = text.trim().match(COMPONENT_SIZE_TEXT);
                    return {
                        setValue: {
                            componentSize:
                                result === null
                                    ? null
                                    : read(Number(result[1]), result[2].trim()),
                        },
                    };
                }
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                if (dependencyValues.mathChild.length > 0) {
                    // only a `<math>` child: write a percentage or a number
                    const { size, isAbsolute } =
                        desiredStateVariableValues.componentSize;
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "mathChild",
                                desiredValue: me.fromAst(
                                    isAbsolute ? size : ["unit", size, "%"],
                                ),
                                childIndex: 0,
                                variableIndex: 0,
                            },
                        ],
                    };
                }
                if (
                    dependencyValues.stringChild.length === 0 &&
                    dependencyValues.textChild.length > 0 &&
                    dependencyValues.numberChild.length === 0
                ) {
                    // only a `<text>` child: write its text
                    const { size, isAbsolute } =
                        desiredStateVariableValues.componentSize;
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "textChild",
                                desiredValue: size + (isAbsolute ? "px" : "%"),
                                childIndex: 0,
                                variableIndex: 0,
                            },
                        ],
                    };
                }
                if (dependencyValues.stringChild.length === 0) {
                    if (dependencyValues.numberChild.length === 0) {
                        if (dependencyValues.componentSizeChild.length === 0) {
                            return {
                                success: true,
                                instructions: [
                                    {
                                        setEssentialValue: "componentSize",
                                        value: desiredStateVariableValues.componentSize,
                                    },
                                ],
                            };
                        } else {
                            //only componentSize child

                            return {
                                success: true,
                                instructions: [
                                    {
                                        setDependency: "componentSizeChild",
                                        desiredValue:
                                            desiredStateVariableValues.componentSize,
                                        childIndex: 0,
                                        variableIndex: 0,
                                    },
                                ],
                            };
                        }
                    } else {
                        //only number child

                        if (
                            !desiredStateVariableValues.componentSize.isAbsolute
                        ) {
                            // if have only a number child, then we must have an absolute size
                            return { success: false };
                        }

                        return {
                            success: true,
                            instructions: [
                                {
                                    setDependency: "numberChild",
                                    desiredValue:
                                        desiredStateVariableValues.componentSize
                                            .size,
                                    childIndex: 0,
                                    variableIndex: 0,
                                },
                            ],
                        };
                    }
                } else {
                    //string child

                    if (dependencyValues.numberChild.length > 0) {
                        //string and number child

                        // this is the only case where we use the original unit specified by the string
                        // (since the number could be defined in this context)

                        let originalUnit =
                            dependencyValues.stringChild[0].trim();
                        let originalIsAbsolute = !unitIsRelative(originalUnit);

                        if (
                            desiredStateVariableValues.componentSize
                                .isAbsolute !== originalIsAbsolute
                        ) {
                            // we don't allow changing isAbsolute
                            return { success: false };
                        }

                        let factor = componentSizeUnitFactor(originalUnit);
                        if (factor === undefined) {
                            factor = 1;
                        }

                        let desiredSize =
                            desiredStateVariableValues.componentSize.size /
                            factor;

                        let instructions = [
                            {
                                setDependency: "numberChild",
                                desiredValue: desiredSize,
                                childIndex: 0,
                                variableIndex: 0,
                            },
                        ];

                        return {
                            success: true,
                            instructions,
                        };
                    } else {
                        //only string child

                        let desiredString =
                            desiredStateVariableValues.componentSize.size;
                        if (
                            desiredStateVariableValues.componentSize.isAbsolute
                        ) {
                            desiredString += "px";
                        } else {
                            desiredString += "%";
                        }

                        return {
                            success: true,
                            instructions: [
                                {
                                    setDependency: "stringChild",
                                    desiredValue: desiredString,
                                    childIndex: 0,
                                    variableIndex: 0,
                                },
                            ],
                        };
                    }
                }
            },
        };

        stateVariableDefinitions.number = {
            description: "The numeric portion of the size.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                componentSize: {
                    dependencyType: "stateVariable",
                    variableName: "componentSize",
                },
            }),
            definition({ dependencyValues }) {
                let number = null;

                if (dependencyValues.componentSize) {
                    number = dependencyValues.componentSize.size;
                }

                return { setValue: { number } };
            },
            inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
            }) {
                if (!dependencyValues.componentSize) {
                    return { success: false };
                }
                let desiredComponentSize = {
                    size: desiredStateVariableValues.number,
                    isAbsolute: dependencyValues.componentSize.isAbsolute,
                };

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "componentSize",
                            desiredValue: desiredComponentSize,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.math =
            mathStateVariableFromNumberStateVariable({
                numberVariableName: "number",
                mathVariableName: "math",
                isPublic: true,
            });
        stateVariableDefinitions.math.description =
            "The size as a math expression.";

        stateVariableDefinitions.isAbsolute = {
            description:
                "Whether the size uses absolute units (pixels) rather than relative units (percent).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({
                componentSize: {
                    dependencyType: "stateVariable",
                    variableName: "componentSize",
                },
            }),
            definition({ dependencyValues }) {
                let isAbsolute = null;

                if (dependencyValues.componentSize) {
                    isAbsolute = dependencyValues.componentSize.isAbsolute;
                }

                return { setValue: { isAbsolute } };
            },
        };

        stateVariableDefinitions.text = {
            forRenderer: true,
            returnDependencies: () => ({
                componentSize: {
                    dependencyType: "stateVariable",
                    variableName: "componentSize",
                },
            }),
            definition({ dependencyValues }) {
                let text = "";

                if (dependencyValues.componentSize) {
                    text = dependencyValues.componentSize.size;
                    if (dependencyValues.componentSize.isAbsolute) {
                        text += "px";
                    } else {
                        text += "%";
                    }
                }

                return {
                    setValue: { text },
                };
            },
        };

        return stateVariableDefinitions;
    }

    static adapters = ["number", "math"];
}

export class ComponentSizeList extends BaseComponent {
    static componentType = "_componentSizeList";
    static rendererType = "asList";
    static renderChildren = true;

    // when another component has a attribute that is a componentSizeList,
    // use the componentSizes state variable to populate that attribute
    static stateVariableToBeShadowed = "componentSizes";

    // Include children that can be added due to sugar
    static additionalSchemaChildren = ["string", "number"];

    static returnSugarInstructions() {
        let sugarInstructions = super.returnSugarInstructions();

        // Break the children into the entries of a list by the one rule for
        // lists (Doenet/DoenetML#2492), `30% 70%` or `30%, 70%`, and wrap
        // each in a componentSize. A component written in the text is part
        // of the size it is written in (`$w%`).
        const groupIntoListEntries = returnGroupIntoListEntriesOfComponentType({
            componentType: "componentSize",
            forceComponentType: true,
            includeNonMacros: true,
        });

        let breakIntoComponentSizesByEmbeddedSpaces = function ({
            matchedChildren,
            componentInfoObjects,
            nComponents,
            stateIdInfo,
            parentComponentType,
        }) {
            return groupIntoListEntries({
                matchedChildren,
                componentInfoObjects,
                nComponents,
                stateIdInfo,
                parentComponentType,
            });
        };

        sugarInstructions.push({
            replacementFunction: breakIntoComponentSizesByEmbeddedSpaces,
        });

        return sugarInstructions;
    }

    static returnChildGroups() {
        return [
            {
                group: "componentSizes",
                componentTypes: ["componentSize"],
            },
            {
                group: "componentSizeLists",
                componentTypes: ["_componentSizeList"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        // set overrideChildHide so that children are hidden
        // only based on whether or not the list is hidden
        // so that can't have a list with partially hidden components
        stateVariableDefinitions.overrideChildHide = {
            returnDependencies: () => ({}),
            definition: () => ({ setValue: { overrideChildHide: true } }),
        };

        stateVariableDefinitions.numComponents = {
            description: "The number of size values in the list.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            additionalStateVariablesDefined: ["childIndexByArrayKey"],
            returnDependencies() {
                return {
                    componentSizeListChildren: {
                        dependencyType: "child",
                        childGroups: ["componentSizeLists"],
                        variableNames: ["numComponents"],
                    },
                    componentSizeAndComponentSizeListChildren: {
                        dependencyType: "child",
                        childGroups: ["componentSizes", "componentSizeLists"],
                        skipComponentIndices: true,
                    },
                };
            },
            definition: function ({ dependencyValues, componentInfoObjects }) {
                let numComponents = 0;
                let childIndexByArrayKey = [];

                let nComponentSizeLists = 0;
                for (let [
                    childInd,
                    child,
                ] of dependencyValues.componentSizeAndComponentSizeListChildren.entries()) {
                    if (
                        componentInfoObjects.isInheritedComponentType({
                            inheritedComponentType: child.componentType,
                            baseComponentType: "_componentSizeList",
                        })
                    ) {
                        let componentSizeListChild =
                            dependencyValues.componentSizeListChildren[
                                nComponentSizeLists
                            ];
                        nComponentSizeLists++;
                        for (
                            let i = 0;
                            i <
                            componentSizeListChild.stateValues.numComponents;
                            i++
                        ) {
                            childIndexByArrayKey[numComponents + i] = [
                                childInd,
                                i,
                            ];
                        }
                        numComponents +=
                            componentSizeListChild.stateValues.numComponents;
                    } else {
                        childIndexByArrayKey[numComponents] = [childInd, 0];
                        numComponents += 1;
                    }
                }

                return {
                    setValue: { numComponents, childIndexByArrayKey },
                    checkForActualChange: { numComponents: true },
                };
            },
        };

        stateVariableDefinitions.componentSizes = {
            description: "The list of component sizes.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "componentSize",
            },
            isArray: true,
            entryPrefixes: ["componentSize"],
            stateVariablesDeterminingDependencies: ["childIndexByArrayKey"],
            returnArraySizeDependencies: () => ({
                numComponents: {
                    dependencyType: "stateVariable",
                    variableName: "numComponents",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numComponents];
            },

            returnArrayDependenciesByKey({ arrayKeys, stateValues }) {
                let dependenciesByKey = {};
                let globalDependencies = {
                    childIndexByArrayKey: {
                        dependencyType: "stateVariable",
                        variableName: "childIndexByArrayKey",
                    },
                };

                for (let arrayKey of arrayKeys) {
                    let childIndices = [];
                    let componentSizeIndex = "1";
                    if (stateValues.childIndexByArrayKey[arrayKey]) {
                        childIndices = [
                            stateValues.childIndexByArrayKey[arrayKey][0],
                        ];
                        componentSizeIndex =
                            stateValues.childIndexByArrayKey[arrayKey][1] + 1;
                    }
                    dependenciesByKey[arrayKey] = {
                        componentSizeAndComponentSizeListChildren: {
                            dependencyType: "child",
                            childGroups: [
                                "componentSizes",
                                "componentSizeLists",
                            ],
                            variableNames: [
                                "componentSize",
                                "componentSize" + componentSizeIndex,
                            ],
                            variablesOptional: true,
                            childIndices,
                        },
                    };
                }

                return { globalDependencies, dependenciesByKey };
            },
            arrayDefinitionByKey({
                globalDependencyValues,
                dependencyValuesByKey,
                arrayKeys,
                componentInfoObjects,
            }) {
                let componentSizes = {};

                for (let arrayKey of arrayKeys) {
                    let child =
                        dependencyValuesByKey[arrayKey]
                            .componentSizeAndComponentSizeListChildren[0];

                    if (child) {
                        if (
                            componentInfoObjects.isInheritedComponentType({
                                inheritedComponentType: child.componentType,
                                baseComponentType: "_componentSizeList",
                            })
                        ) {
                            let componentSizeIndex =
                                globalDependencyValues.childIndexByArrayKey[
                                    arrayKey
                                ][1] + 1;
                            componentSizes[arrayKey] =
                                child.stateValues[
                                    "componentSize" + componentSizeIndex
                                ];
                        } else {
                            componentSizes[arrayKey] =
                                child.stateValues.componentSize;
                        }
                    }
                }

                return { setValue: { componentSizes } };
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                globalDependencyValues,
                dependencyValuesByKey,
                dependencyNamesByKey,
                arraySize,
                componentInfoObjects,
            }) {
                let instructions = [];

                for (let arrayKey in desiredStateVariableValues.componentSizes) {
                    if (!dependencyValuesByKey[arrayKey]) {
                        continue;
                    }

                    let child =
                        dependencyValuesByKey[arrayKey]
                            .componentSizeAndComponentSizeListChildren[0];

                    if (child) {
                        if (
                            componentInfoObjects.isInheritedComponentType({
                                inheritedComponentType: child.componentType,
                                baseComponentType: "_componentSizeList",
                            })
                        ) {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[arrayKey]
                                        .componentSizeAndComponentSizeListChildren,
                                desiredValue:
                                    desiredStateVariableValues.componentSizes[
                                        arrayKey
                                    ],
                                childIndex: 0,
                                variableIndex: 1,
                            });
                        } else {
                            instructions.push({
                                setDependency:
                                    dependencyNamesByKey[arrayKey]
                                        .componentSizeAndComponentSizeListChildren,
                                desiredValue:
                                    desiredStateVariableValues.componentSizes[
                                        arrayKey
                                    ],
                                childIndex: 0,
                                variableIndex: 0,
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

        stateVariableDefinitions.numValues = {
            isAlias: true,
            targetVariableName: "numComponents",
            description: "The number of component sizes in the list.",
        };

        stateVariableDefinitions.values = {
            isAlias: true,
            targetVariableName: "componentSizes",
            description: "The list's component sizes.",
        };

        return stateVariableDefinitions;
    }
}
