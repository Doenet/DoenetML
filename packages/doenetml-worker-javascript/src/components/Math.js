import { arrayKeysInFirstWriteOrder } from "../utils/firstWriteOrder";
import {
    contentMissingDefinition,
    contentNamesNothingDefinition,
    holdsNaN,
} from "../utils/missing";
import InlineComponent from "./abstract/InlineComponent";
import { codedDiagnostic } from "../utils/diagnostics";
import me from "math-expressions";
import {
    normalizeMathExpression,
    convertValueToMathExpression,
    vectorOperators,
    flattenDeep,
    returnSelectedStyleStateVariableDefinition,
    returnTextStyleDescriptionDefinitions,
    deepCompare,
} from "@doenet/utils";
import {
    moveGraphicalObjectWithAnchorAction,
    returnAnchorAttributes,
    returnAnchorStateVariableDefinition,
} from "../utils/graphical";
import {
    returnNumberDisplayAttributes,
    returnNumberDisplayStateVariableDefinitions,
    returnNumberDisplayAttributeComponentShadowing,
} from "../utils/numberDisplay";
import {
    textToMathFactory,
    unicodeToSuperSubscripts,
    plainComplex,
    preprocessMathInverseDefinition,
    withEmptyListsRestored,
} from "../utils/math";
import { withBracketsSpelledOneWay } from "../utils/parseMath";
import {
    invertMathValue,
    mathCodePre,
    mathCodesAdjacentToStrings,
    mathDisplayString,
    mathExpressionWithCodes,
    mathInverseAnalysis,
    mathStringsFromExpressionWithCodes,
    mathValueForDisplay,
    mathValueFromCodes,
    endpointsOfIntervalWritten,
} from "../utils/valueFunctions/math";
import {
    returnMathVectorMatrixStateVariableDefinitions,
    returnValueEntriesStateVariableDefinitions,
    VALUE_ENTRIES,
} from "../utils/mathVectorMatrixStateVariables";

export default class MathComponent extends InlineComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            moveMath: this.moveMath.bind(this),
            mathClicked: this.mathClicked.bind(this),
            mathFocused: this.mathFocused.bind(this),
        });
    }
    static componentType = "math";
    // A value, of its value's type (COLL-4, D46; `utils/componentKinds.ts`).
    static isValue = true;

    static componentDocs = {
        summary: "A math expression",
    };
    // used when creating new component via adapter or copy prop
    static primaryStateVariableForDefinition = "unnormalizedValue";

    // for a `copy` of a property,
    // make sure it doesn't use the essential state variable unnormalizedValue
    static primaryEssentialStateVariable = "value";

    static variableForImplicitProp = "value";
    static implicitPropReturnsSameType = true;
    // An index selects the entries of the value: a tuple's entries or a
    // matrix's rows (D27).
    static variableForIndexAsProp = VALUE_ENTRIES;

    static descendantCompositesMustHaveAReplacement = true;
    static descendantCompositesDefaultReplacementType = "math";

    /**
     * Whether the value is a location (`isLocation`), which `fixLocation`
     * keeps from changing. A math's value is not: `fixLocation` keeps it
     * where it is drawn (its `anchor`), not at its value. A `<coords>`'s
     * value is the coordinates of the point it belongs to.
     */
    static valueIsLocation = false;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        attributes.format = {
            description: "Input format.",
            createComponentOfType: "text",
            createStateVariable: "format",
            defaultValue: "text",
            public: true,
            highlighted: true,
            toLowerCase: true,
            validValues: [
                {
                    value: "text",
                    description: "Plain-text math notation (e.g., `x^2 + 1`).",
                },
                {
                    value: "latex",
                    description: "LaTeX-formatted math (e.g., `x^{2} + 1`).",
                },
            ],
        };
        // let simplify="" or simplify="true" be full simplify
        attributes.simplify = {
            description: "Level of simplification applied to the expression.",
            createComponentOfType: "text",
            createStateVariable: "simplify",
            defaultValue: "none",
            public: true,
            highlighted: true,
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
                    description: "Fully simplify the expression.",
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
        };
        attributes.expand = {
            description: "Whether to expand the expression.",
            createComponentOfType: "boolean",
            createStateVariable: "expand",
            defaultValue: false,
            public: true,
        };

        Object.assign(attributes, returnNumberDisplayAttributes());
        // Highlight the most commonly tuned number-display attribute. Because
        // it keeps its `groupName`, it appears both in the Highlighted section
        // and in the "Number display" group.
        attributes.displayDigits.highlighted = true;

        attributes.renderMode = {
            description: "How the math is rendered.",
            createComponentOfType: "text",
            createStateVariable: "renderMode",
            defaultValue: "inline",
            toLowerCase: true,
            // The math renderer understands two further modes, neither of
            // which `<math>` can reach. `numbered` needs an `equationTag` state
            // variable to fill its `\tag{}`, and only the equation components
            // (`<me>`, `<men>`, `<odeSystem>`) define one. `align` needs `&`
            // alignment markers in the LaTeX, which the math-expressions
            // expression underlying `<math>` cannot carry — that mode is
            // reached through components like `<md>` instead.
            validValues: [
                {
                    value: "inline",
                    description: "Render inline with the surrounding text.",
                },
                {
                    value: "display",
                    description:
                        "Render as a centered equation on its own line.",
                },
            ],
            public: true,
            forRenderer: true,
        };
        attributes.unordered = {
            createComponentOfType: "boolean",
            description:
                "Whether tuple- or list-like math expressions should be treated as unordered for comparison.",
        };
        attributes.createVectors = {
            description:
                "Whether tuple-like expressions are interpreted as vectors.",
            createComponentOfType: "boolean",
            createStateVariable: "createVectors",
            defaultValue: false,
            public: true,
        };
        attributes.createIntervals = {
            description:
                "Whether range expressions are interpreted as intervals.",
            createComponentOfType: "boolean",
            createStateVariable: "createIntervals",
            defaultValue: false,
            public: true,
        };

        attributes.functionSymbols = {
            description: "Symbols treated as function names when parsing.",
            createComponentOfType: "textList",
            createStateVariable: "functionSymbols",
            defaultValue: ["f", "g"],
            public: true,
            fallBackToParentStateVariable: "functionSymbols",
            fallBackToSourceCompositeStateVariable: "functionSymbols",
        };

        attributes.referencesAreFunctionSymbols = {
            createReferences: true,
            createStateVariable: "referencesAreFunctionSymbols",
            defaultValue: [],
            fallBackToParentStateVariable: "referencesAreFunctionSymbols",
            fallBackToSourceCompositeStateVariable:
                "referencesAreFunctionSymbols",
            description:
                "References whose names should be treated as function symbols when parsing.",
        };

        attributes.splitSymbols = {
            description:
                "Whether multi-character symbols are split into a product of variables.",
            createComponentOfType: "boolean",
            createStateVariable: "splitSymbols",
            defaultValue: true,
            public: true,
            fallBackToParentStateVariable: "splitSymbols",
            fallBackToSourceCompositeStateVariable: "splitSymbols",
        };

        attributes.parseScientificNotation = {
            description:
                "Whether to parse expressions like 1e3 as scientific notation.",
            createComponentOfType: "boolean",
            createStateVariable: "parseScientificNotation",
            defaultValue: false,
            public: true,
            fallBackToParentStateVariable: "parseScientificNotation",
        };

        attributes.displayBlanks = {
            description: "Whether blanks (placeholders) are visibly rendered.",
            createComponentOfType: "boolean",
            createStateVariable: "displayBlanks",
            defaultValue: true,
            public: true,
        };

        attributes.assumptions = {
            description: "Assumptions applied when simplifying or comparing.",
            createComponentOfType: "math",
            createStateVariable: "assumptions",
            defaultValue: me.fromAst("\uff3f"), // long underscore
            public: true,
        };

        attributes.draggable = {
            description:
                "Whether the math component can be dragged on a graph.",
            createComponentOfType: "boolean",
            createStateVariable: "draggable",
            defaultValue: true,
            public: true,
            forRenderer: true,
        };

        attributes.layer = {
            description: "Z-order layer index when shown on a graph.",
            createComponentOfType: "number",
            createStateVariable: "layer",
            defaultValue: 0,
            public: true,
            forRenderer: true,
        };

        Object.assign(attributes, returnAnchorAttributes());

        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "maths",
                componentTypes: ["math"],
            },
            {
                group: "strings",
                componentTypes: ["string"],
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

        let anchorDefinition = returnAnchorStateVariableDefinition();
        Object.assign(stateVariableDefinitions, anchorDefinition);

        let roundingDefinitions = returnNumberDisplayStateVariableDefinitions({
            childGroupsIfSingleMatch: ["maths"],
            childGroupsToStopSingleMatch: ["strings"],
        });
        Object.assign(stateVariableDefinitions, roundingDefinitions);

        // valueShadow will be long underscore unless math was created
        // from serialized state with unnormalizedValue
        stateVariableDefinitions.valueShadow = {
            defaultValue: me.fromAst("\uff3f"), // long underscore
            hasEssential: true,
            essentialVarName: "value",
            // a save holds a math-expression as its tree, so a restored value
            // must be made a math-expression again
            set: convertValueToMathExpression,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    valueShadow: true,
                },
            }),
            inverseDefinition: function ({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "valueShadow",
                            value: desiredStateVariableValues.valueShadow,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.unordered = {
            description: "Whether list-like values are treated as unordered.",
            defaultValue: false,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            hasEssential: true,
            returnDependencies: () => ({
                unorderedAttr: {
                    dependencyType: "attributeComponent",
                    attributeName: "unordered",
                    variableNames: ["value"],
                },
                mathChildren: {
                    dependencyType: "child",
                    childGroups: ["maths"],
                    variableNames: ["unordered"],
                },
            }),
            definition({ dependencyValues }) {
                if (dependencyValues.unorderedAttr === null) {
                    if (dependencyValues.mathChildren.length > 0) {
                        let unordered = dependencyValues.mathChildren.every(
                            (x) => x.stateValues.unordered,
                        );
                        return { setValue: { unordered } };
                    } else {
                        return {
                            useEssentialOrDefaultValue: {
                                unordered: true,
                            },
                        };
                    }
                } else {
                    return {
                        setValue: {
                            unordered:
                                dependencyValues.unorderedAttr.stateValues
                                    .value,
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.inUnorderedList = {
            returnDependencies: () => ({
                sourceCompositeUnordered: {
                    dependencyType: "sourceCompositeStateVariable",
                    variableName: "unordered",
                    skipCopies: true,
                },
            }),
            definition({ dependencyValues, usedDefault }) {
                if (
                    dependencyValues.sourceCompositeUnordered !== null &&
                    !usedDefault.sourceCompositeUnordered
                ) {
                    return {
                        setValue: {
                            inUnorderedList: Boolean(
                                dependencyValues.sourceCompositeUnordered,
                            ),
                        },
                    };
                } else {
                    return {
                        setValue: {
                            inUnorderedList: false,
                        },
                    };
                }
            },
        };

        stateVariableDefinitions.codePre = {
            // deferCalculation: false,
            returnDependencies: () => ({
                stringChildren: {
                    dependencyType: "child",
                    childGroups: ["strings"],
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        codePre: mathCodePre(dependencyValues.stringChildren),
                    },
                };
            },
        };

        // Whether the math is one list and nothing else (`$l`,
        // `<sequence/>`), and if so how many items it has, read from the
        // children as the child dependency presents them (one child per
        // entry of the list, or one blank child marked `emptyList` for a
        // list with none), not from their values (D79). A list of
        // coordinates (`coordinateChildren` in `AuthoredValueList`) takes
        // the items of such a coordinate as coordinates (D82): `($l, 7)` is
        // the point `(1, 2, 7)` for `l` of `1 2`. `null` for any other math.
        // (Only for a class with the children it reads: not, for instance,
        // a `<matrix>`.)
        const childGroupNames = this.returnChildGroups().map(
            (childGroup) => childGroup.group,
        );
        if (
            childGroupNames.includes("strings") &&
            childGroupNames.includes("maths")
        ) {
            // Only a math written as one component (white space aside) can
            // be one list: its children are read only then, as reading them
            // expands every reference among them, which a point's
            // coordinates must not do for `($n, $n $Q.x)` where `Q` reads
            // this point.
            const childrenIfOneComponent = (variableNames) =>
                function returnDependencies() {
                    const definingChildren =
                        this.svComponent?.definingChildren ?? [];
                    const written = definingChildren.filter(
                        (child) =>
                            typeof child !== "string" || child.trim() !== "",
                    );
                    if (
                        written.length !== 1 ||
                        typeof written[0] === "string"
                    ) {
                        return {};
                    }
                    return {
                        stringMathChildren: {
                            dependencyType: "child",
                            childGroups: ["strings", "maths"],
                            ...(variableNames ? { variableNames } : {}),
                        },
                    };
                };
            stateVariableDefinitions.listContent = {
                returnDependencies: childrenIfOneComponent(),
                definition({ dependencyValues }) {
                    const entries = entriesOfOneList(
                        dependencyValues.stringMathChildren,
                    );
                    return {
                        setValue: {
                            listContent: entries && {
                                numItems: entries.items.length,
                                emptyLists: entries.emptyLists,
                                listIdx: entries.listIdx,
                            },
                        },
                    };
                },
            };
            // A math that is one list (`listContent`) written as a whole, a
            // list of values of another count included (D85): the list
            // decides (`wholeListWrite`): any count when its entries are its
            // own, the same count when they come from elsewhere, none for a
            // fixed list or one that takes no whole write. Only written to,
            // by a `<mathInput list>` bound to the math (`MathListInput`).
            stateVariableDefinitions.oneListWrite = {
                stateVariablesDeterminingDependencies: ["listContent"],
                returnDependencies({ stateValues }) {
                    const listIdx = stateValues.listContent?.listIdx;
                    if (listIdx === undefined) {
                        return {};
                    }
                    return {
                        list: {
                            dependencyType: "stateVariable",
                            componentIdx: listIdx,
                            variableName: "wholeListWrite",
                            variablesOptional: true,
                        },
                    };
                },
                definition: () => ({ setValue: { oneListWrite: null } }),
                inverseDefinition({
                    desiredStateVariableValues,
                    dependencyValues,
                }) {
                    // a list without `wholeListWrite` (a `<sequence>`,
                    // `<repeat>` or chooser) reads as `null`: it takes no
                    // write as a whole
                    if (dependencyValues.list !== true) {
                        return { success: false };
                    }
                    return {
                        success: true,
                        instructions: [
                            {
                                setDependency: "list",
                                desiredValue:
                                    desiredStateVariableValues.oneListWrite,
                            },
                        ],
                    };
                },
            };
            // The value of each item `listContent` counts, read only for an
            // item placed by it (a coordinate), as a math's own value merges
            // an item whose value is itself a list (`1, 2`) into the others.
            stateVariableDefinitions.listItems = {
                returnDependencies: childrenIfOneComponent(["value"]),
                definition({ dependencyValues }) {
                    const entries = entriesOfOneList(
                        dependencyValues.stringMathChildren,
                    );
                    return {
                        setValue: {
                            listItems: entries
                                ? entries.items.map(
                                      (child) => child.stateValues.value,
                                  )
                                : null,
                        },
                    };
                },
            };
        }

        stateVariableDefinitions.mathChildrenFunctionSymbols = {
            returnDependencies: () => ({
                referencesAreFunctionSymbols: {
                    dependencyType: "stateVariable",
                    variableName: "referencesAreFunctionSymbols",
                },
                mathChildren: {
                    dependencyType: "child",
                    childGroups: ["maths"],
                },
            }),
            definition({ dependencyValues }) {
                let mathChildrenFunctionSymbols = [];
                if (dependencyValues.mathChildren.compositeReplacementRange) {
                    for (let compositeInfo of dependencyValues.mathChildren
                        .compositeReplacementRange) {
                        if (
                            dependencyValues.referencesAreFunctionSymbols.some(
                                (reference) =>
                                    reference.componentIdx ===
                                        compositeInfo.extendIdx &&
                                    deepCompare(
                                        reference.unresolvedPath,
                                        compositeInfo.unresolvedPath,
                                    ),
                            )
                        ) {
                            for (
                                let ind = compositeInfo.firstInd;
                                ind <= compositeInfo.lastInd;
                                ind++
                            ) {
                                mathChildrenFunctionSymbols.push(ind);
                            }
                        }
                    }
                }

                return { setValue: { mathChildrenFunctionSymbols } };
            },
        };

        stateVariableDefinitions.expressionWithCodes = {
            hasEssential: true,
            doNotShadowEssential: true,
            returnDependencies: () => ({
                stringMathChildren: {
                    dependencyType: "child",
                    childGroups: ["strings", "maths"],
                },
                // have stringChildren and mathChildren just for inverse definition
                stringChildren: {
                    dependencyType: "child",
                    childGroups: ["strings"],
                },
                mathChildren: {
                    dependencyType: "child",
                    childGroups: ["maths"],
                },
                format: {
                    dependencyType: "stateVariable",
                    variableName: "format",
                },
                codePre: {
                    dependencyType: "stateVariable",
                    variableName: "codePre",
                },
                functionSymbols: {
                    dependencyType: "stateVariable",
                    variableName: "functionSymbols",
                },
                mathChildrenFunctionSymbols: {
                    dependencyType: "stateVariable",
                    variableName: "mathChildrenFunctionSymbols",
                },
                splitSymbols: {
                    dependencyType: "stateVariable",
                    variableName: "splitSymbols",
                },
                parseScientificNotation: {
                    dependencyType: "stateVariable",
                    variableName: "parseScientificNotation",
                },
                // a copy, linked or not (`copy="$m"`), shows its source's
                // content, which the source reports (DIAG-4)
                shadowSource: {
                    dependencyType: "shadowSource",
                },
                unlinkedCopySource: {
                    dependencyType: "unlinkedCopySource",
                },
            }),
            set: (x) => (x === null ? null : convertValueToMathExpression(x)),
            definition: calculateExpressionWithCodes,
            async inverseDefinition({
                desiredStateVariableValues,
                dependencyValues,
                stateValues,
            }) {
                let newExpressionWithCodes =
                    desiredStateVariableValues.expressionWithCodes;

                let instructions = [
                    {
                        setEssentialValue: "expressionWithCodes",
                        value: newExpressionWithCodes,
                    },
                ];

                let nStringChildren = dependencyValues.stringChildren.length;

                if (nStringChildren === 0) {
                    // don't use expressionWithCodes if no children
                    // and expressionWithCodes will not change if no string children
                    return { success: false };
                }

                const strings = mathStringsFromExpressionWithCodes({
                    expressionWithCodes: newExpressionWithCodes,
                    format: await stateValues.format,
                    numStrings: nStringChildren,
                    numMaths: dependencyValues.mathChildren.length,
                    codesAdjacentToStrings:
                        dependencyValues.mathChildren.length === 0
                            ? []
                            : await stateValues.codesAdjacentToStrings,
                });

                for (let [ind, desiredValue] of strings.entries()) {
                    instructions.push({
                        setDependency: "stringChildren",
                        desiredValue,
                        childIndex: ind,
                        variableIndex: 0,
                        ignoreChildChangeForComponent: true,
                    });
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        // Whether the value is one `<vector>`, taken whole: adapted from
        // a vector (`$vl[1]`, `$V`), or one child that is, with no text
        // beside it. A vector whose displacement is such a value (`<vector
        // displacement="$vl[1]"/>`, `<vector>$vl[1]</vector>`) writes an
        // edit to it as given, for that vector to judge by its own
        // dimension (D53 item 1, #2775).
        // A tag deriving from `<math>` with children of its own kinds (an
        // operator, `<matrix>`) is not one vector taken whole.
        const readsChildren =
            childGroupNames.includes("maths") &&
            childGroupNames.includes("strings");
        stateVariableDefinitions.valueIsOneVector = {
            returnDependencies: () => ({
                adapterSource: {
                    dependencyType: "adapterSource",
                },
                ...(readsChildren
                    ? {
                          mathChildren: {
                              dependencyType: "child",
                              childGroups: ["maths"],
                              variableNames: ["valueIsOneVector"],
                              variablesOptional: true,
                          },
                          stringChildren: {
                              dependencyType: "child",
                              childGroups: ["strings"],
                          },
                      }
                    : {}),
            }),
            definition({ dependencyValues, componentInfoObjects }) {
                const source = dependencyValues.adapterSource;
                if (source) {
                    return {
                        setValue: {
                            valueIsOneVector:
                                componentInfoObjects.isInheritedComponentType({
                                    inheritedComponentType:
                                        source.componentType,
                                    baseComponentType: "vector",
                                }),
                        },
                    };
                }
                const valueIsOneVector =
                    readsChildren &&
                    dependencyValues.mathChildren.length === 1 &&
                    dependencyValues.mathChildren[0].stateValues
                        .valueIsOneVector === true &&
                    dependencyValues.stringChildren.every(
                        (child) =>
                            String(
                                child?.stateValues?.value ?? child,
                            ).trim() === "",
                    );
                return { setValue: { valueIsOneVector } };
            },
        };

        stateVariableDefinitions.mathChildrenWithCanBeModified = {
            returnDependencies: () => ({
                mathChildren: {
                    dependencyType: "child",
                    childGroups: ["maths"],
                    variableNames: ["value", "canBeModified"],
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    mathChildrenWithCanBeModified:
                        dependencyValues.mathChildren,
                },
            }),
        };

        stateVariableDefinitions.unnormalizedValue = {
            isLocation: this.valueIsLocation,
            returnDependencies: () => ({
                mathChildren: {
                    dependencyType: "child",
                    childGroups: ["maths"],
                    variableNames: ["value", "valueMissing"],
                    variablesOptional: true,
                },
                // Note: need stringChildren for inverse definition
                // (even though not in definition)
                stringChildren: {
                    dependencyType: "child",
                    childGroups: ["strings"],
                    variableNames: ["value"],
                },
                expressionWithCodes: {
                    dependencyType: "stateVariable",
                    variableName: "expressionWithCodes",
                },
                codePre: {
                    dependencyType: "stateVariable",
                    variableName: "codePre",
                },
                valueShadow: {
                    dependencyType: "stateVariable",
                    variableName: "valueShadow",
                },
            }),
            set: convertValueToMathExpression,
            hasEssential: true,
            defaultValue: me.fromAst("\uff3f"), // long underscore
            // A missing child holding `NaN` takes part as a blank (D37, D40,
            // #2516): `<math><number>$nothing</number></math>` and
            // `<math><math extend="$n"/></math>` of a missing `n` are `＿`,
            // not the `NaN` the missing number holds. One holding a value
            // keeps it: an input bound to nothing holds what was typed.
            //
            // A list with no entries, which stands here as one blank child
            // (`emptyList`), gives no items (D82): its value is the empty
            // list, which `mathValueFromCodes` takes out of the brackets
            // around it, so `{$l}` is `{}` and `($l, 7)` is `7`.
            definition(args) {
                const mathChildren = args.dependencyValues.mathChildren;
                const blankInstead = (child) =>
                    child.stateValues.valueMissing &&
                    holdsNaN(child.stateValues.value);
                const valueInstead = (child) =>
                    child.emptyList
                        ? me.fromAst(["list"])
                        : blankInstead(child)
                          ? me.fromAst("\uff3f")
                          : null;
                if (!mathChildren.some(valueInstead)) {
                    return calculateMathValue(args);
                }
                return calculateMathValue({
                    ...args,
                    dependencyValues: {
                        ...args.dependencyValues,
                        mathChildren: mathChildren.map((child) => {
                            const value = valueInstead(child);
                            return value
                                ? {
                                      ...child,
                                      stateValues: {
                                          ...child.stateValues,
                                          value,
                                      },
                                  }
                                : child;
                        }),
                    },
                });
            },
            inverseDefinition: invertMath,
        };

        // Whether its content is only missing children (`<math>$nothing</math>`).
        // It is not missing then, since a blank takes part in a math (D37),
        // but a component made from it is: a `<function>` or a `<number>`
        // whose children a sugar wrapped in a math (D40).
        stateVariableDefinitions.contentMissing = contentMissingDefinition();
        // Whether it holds only references that name nothing, which makes a
        // shape whose point it gives missing (`center="$nothing"`, D40).
        stateVariableDefinitions.contentNamesNothing =
            contentNamesNothingDefinition();

        stateVariableDefinitions.value = {
            description: "The math expression value.",
            isLocation: this.valueIsLocation,
            public: true,
            shadowingInstructions: {
                createComponentOfType: this.componentType,
                attributesToShadow: ["unordered", "simplify", "expand"],
                addAttributeComponentsShadowingStateVariables: {
                    ...returnNumberDisplayAttributeComponentShadowing(),
                },
            },
            returnDependencies: () => ({
                unnormalizedValue: {
                    dependencyType: "stateVariable",
                    variableName: "unnormalizedValue",
                },
                simplify: {
                    dependencyType: "stateVariable",
                    variableName: "simplify",
                },
                expand: {
                    dependencyType: "stateVariable",
                    variableName: "expand",
                },
                createVectors: {
                    dependencyType: "stateVariable",
                    variableName: "createVectors",
                },
                createIntervals: {
                    dependencyType: "stateVariable",
                    variableName: "createIntervals",
                },
                assumptions: {
                    dependencyType: "stateVariable",
                    variableName: "assumptions",
                },
            }),
            definition: function ({ dependencyValues }) {
                let value = dependencyValues.unnormalizedValue;

                let {
                    simplify,
                    expand,
                    createVectors,
                    createIntervals,
                    assumptions,
                } = dependencyValues;

                value = normalizeMathExpression({
                    value,
                    simplify,
                    expand,
                    createVectors,
                    createIntervals,
                    assumptions,
                });

                return { setValue: { value } };
            },
            inverseDefinition: function ({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "unnormalizedValue",
                            desiredValue: desiredStateVariableValues.value,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.number = {
            description:
                "The numeric value of the expression (NaN if not a number).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
                addAttributeComponentsShadowingStateVariables:
                    returnNumberDisplayAttributeComponentShadowing(),
            },
            returnDependencies: () => ({
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
                },
            }),
            definition: function ({ dependencyValues }) {
                // `plainComplex` because a math.js `Complex` does not survive
                // the structured clone to the main thread with its prototype,
                // and `?? NaN` as belt and braces: `plainComplex` passes
                // anything that is not a `Complex` straight through, and this
                // variable's own description promises NaN for anything that is
                // not a number. `evaluate_to_constant()` reports `x+y` as
                // `NaN` itself, so the `??` no longer has a case it must catch.
                let number =
                    plainComplex(
                        dependencyValues.value.evaluate_to_constant(),
                    ) ?? NaN;
                return { setValue: { number } };
            },
            inverseDefinition: function ({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "value",
                            desiredValue: me.fromAst(
                                desiredStateVariableValues.number,
                            ),
                        },
                    ],
                };
            },
        };

        // isNumber is true if the value of the math is an actual number
        stateVariableDefinitions.isNumber = {
            description: "Whether the expression evaluates to a finite number.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
                },
            }),
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        isNumber: Number.isFinite(dependencyValues.value.tree),
                    },
                };
            },
        };

        // isNumeric is weaker than isNumber
        // isNumeric is true if the value can be evaluated as a number,
        // i.e., if the number state variable is a number
        stateVariableDefinitions.isNumeric = {
            description:
                "Whether the expression evaluates to any number (including infinities).",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            returnDependencies: () => ({
                number: {
                    dependencyType: "stateVariable",
                    variableName: "number",
                },
            }),
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        isNumeric: Number.isFinite(dependencyValues.number),
                    },
                };
            },
        };

        stateVariableDefinitions.valueForDisplay = {
            returnDependencies: () => ({
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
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
                simplify: {
                    dependencyType: "stateVariable",
                    variableName: "simplify",
                },
                expand: {
                    dependencyType: "stateVariable",
                    variableName: "expand",
                },
            }),
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        valueForDisplay: mathValueForDisplay(dependencyValues),
                    },
                };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "value",
                            desiredValue:
                                desiredStateVariableValues.valueForDisplay,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.latex = {
            description: "The expression rendered as a LaTeX string.",
            public: true,
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "latex",
            },
            returnDependencies: () => ({
                valueForDisplay: {
                    dependencyType: "stateVariable",
                    variableName: "valueForDisplay",
                },
                padZeros: {
                    dependencyType: "stateVariable",
                    variableName: "padZeros",
                },
                avoidScientificNotation: {
                    dependencyType: "stateVariable",
                    variableName: "avoidScientificNotation",
                },
                displayDigits: {
                    dependencyType: "stateVariable",
                    variableName: "displayDigits",
                },
                displayDecimals: {
                    dependencyType: "stateVariable",
                    variableName: "displayDecimals",
                },
                displayBlanks: {
                    dependencyType: "stateVariable",
                    variableName: "displayBlanks",
                },
            }),
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        latex: mathDisplayString({
                            ...dependencyValues,
                            format: "latex",
                        }),
                    },
                };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                let value;
                try {
                    value = me.fromLatex(desiredStateVariableValues.latex);
                } catch (e) {
                    return { success: false };
                }
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "valueForDisplay",
                            desiredValue: value,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.text = {
            description: "The expression rendered as a plain text string.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                valueForDisplay: {
                    dependencyType: "stateVariable",
                    variableName: "valueForDisplay",
                },
                padZeros: {
                    dependencyType: "stateVariable",
                    variableName: "padZeros",
                },
                avoidScientificNotation: {
                    dependencyType: "stateVariable",
                    variableName: "avoidScientificNotation",
                },
                displayDigits: {
                    dependencyType: "stateVariable",
                    variableName: "displayDigits",
                },
                displayDecimals: {
                    dependencyType: "stateVariable",
                    variableName: "displayDecimals",
                },
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
                    onlyToSetInInverseDefinition: true,
                },
                displayBlanks: {
                    dependencyType: "stateVariable",
                    variableName: "displayBlanks",
                },
            }),
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        text: mathDisplayString({
                            ...dependencyValues,
                            format: "text",
                        }),
                    },
                };
            },
            async inverseDefinition({
                desiredStateVariableValues,
                stateValues,
            }) {
                let fromText = textToMathFactory({
                    functionSymbols: await stateValues.functionSymbols,
                    splitSymbols: await stateValues.splitSymbols,
                    parseScientificNotation:
                        await stateValues.parseScientificNotation,
                });

                let expr;
                try {
                    expr = fromText(
                        unicodeToSuperSubscripts(
                            desiredStateVariableValues.text,
                        ),
                    );
                } catch (e) {
                    return { success: false };
                }

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "value",
                            desiredValue: expr,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.codesAdjacentToStrings = {
            returnDependencies: () => ({
                stringMathChildren: {
                    dependencyType: "child",
                    childGroups: ["strings", "maths"],
                },
                codePre: {
                    dependencyType: "stateVariable",
                    variableName: "codePre",
                },
                format: {
                    dependencyType: "stateVariable",
                    variableName: "format",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: {
                    codesAdjacentToStrings: mathCodesAdjacentToStrings({
                        content: dependencyValues.stringMathChildren,
                        codePre: dependencyValues.codePre,
                        format: dependencyValues.format,
                    }),
                },
            }),
        };

        const valueIsLocation = this.valueIsLocation;
        stateVariableDefinitions.canBeModified = {
            additionalStateVariablesDefined: [
                "constantChildIndices",
                "codeForExpression",
                "inverseMaps",
                "template",
                "mathChildrenMapped",
            ],
            returnDependencies: () => ({
                mathChildrenModifiable: {
                    dependencyType: "child",
                    childGroups: ["maths"],
                    variableNames: ["canBeModified"],
                },
                expressionWithCodes: {
                    dependencyType: "stateVariable",
                    variableName: "expressionWithCodes",
                },
                fixed: {
                    dependencyType: "stateVariable",
                    variableName: "fixed",
                },
                // only a value that is a location stays put under
                // `fixLocation`
                ...(valueIsLocation
                    ? {
                          fixLocation: {
                              dependencyType: "stateVariable",
                              variableName: "fixLocation",
                          },
                      }
                    : {}),
                codePre: {
                    dependencyType: "stateVariable",
                    variableName: "codePre",
                },
            }),
            definition: ({ dependencyValues }) => ({
                setValue: mathInverseAnalysis({
                    expressionWithCodes: dependencyValues.expressionWithCodes,
                    codePre: dependencyValues.codePre,
                    childCanBeModified:
                        dependencyValues.mathChildrenModifiable.map(
                            (child) => child.stateValues.canBeModified,
                        ),
                    fixed: dependencyValues.fixed,
                    fixLocation: Boolean(dependencyValues.fixLocation),
                }),
            }),
        };

        stateVariableDefinitions.mathChildrenByVectorComponent = {
            returnDependencies: () => ({
                codePre: {
                    dependencyType: "stateVariable",
                    variableName: "codePre",
                },
                mathChildren: {
                    dependencyType: "child",
                    childGroups: ["maths"],
                },
                expressionWithCodes: {
                    dependencyType: "stateVariable",
                    variableName: "expressionWithCodes",
                },
            }),
            definition: function ({ dependencyValues }) {
                if (dependencyValues.expressionWithCodes === null) {
                    return {
                        setValue: { mathChildrenByVectorComponent: null },
                    };
                }
                let expressionWithCodesTree =
                    dependencyValues.expressionWithCodes.tree;
                let nMathChildren = dependencyValues.mathChildren.length;

                if (
                    nMathChildren === 0 ||
                    !Array.isArray(expressionWithCodesTree) ||
                    !vectorOperators.includes(expressionWithCodesTree[0])
                ) {
                    return {
                        setValue: { mathChildrenByVectorComponent: null },
                    };
                }

                let mathChildrenByVectorComponent = {};

                let childInd = 0;
                let childCode = dependencyValues.codePre + childInd;

                for (let ind = 1; ind < expressionWithCodesTree.length; ind++) {
                    let exprComp = expressionWithCodesTree[ind];
                    let mc = (mathChildrenByVectorComponent[ind] = []);

                    if (Array.isArray(exprComp)) {
                        let flattenedComp = flattenDeep(exprComp);
                        while (flattenedComp.includes(childCode)) {
                            mc.push(childInd);
                            childInd++;
                            childCode = dependencyValues.codePre + childInd;
                        }
                    } else {
                        if (exprComp === childCode) {
                            mc.push(childInd);
                            childInd++;
                            childCode = dependencyValues.codePre + childInd;
                        }
                    }

                    if (childInd >= nMathChildren) {
                        break;
                    }
                }

                return { setValue: { mathChildrenByVectorComponent } };
            },
        };

        Object.assign(
            stateVariableDefinitions,
            returnMathVectorMatrixStateVariableDefinitions(),
            returnValueEntriesStateVariableDefinitions(),
        );

        return stateVariableDefinitions;
    }

    static adapters = [
        {
            stateVariable: "number",
            stateVariablesToShadow: Object.keys(
                returnNumberDisplayStateVariableDefinitions(),
            ),
        },
        "text",
        { componentType: "point", stateVariable: "value" },
        { componentType: "vector", stateVariable: "value" },
        {
            componentType: "subsetOfReals",
            stateVariable: "value",
            substituteForPrimaryStateVariable: "subsetValue",
        },
        {
            stateVariable: "value",
            componentType: "_directionComponent",
            stateVariablesToShadow: Object.keys(
                returnNumberDisplayStateVariableDefinitions(),
            ),
        },
    ];

    async moveMath({
        x,
        y,
        z,
        transient,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        return await moveGraphicalObjectWithAnchorAction({
            x,
            y,
            z,
            transient,
            actionId,
            sourceInformation,
            skipRendererUpdate,
            componentIdx: this.componentIdx,
            component: this,
            componentType: this.componentType,
            coreFunctions: this.coreFunctions,
        });
    }

    async mathClicked({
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

    async mathFocused({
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

function calculateExpressionWithCodes({ dependencyValues, changes }) {
    if (!(
        ("stringMathChildren" in changes &&
            changes.stringMathChildren.componentIdentitiesChanged) ||
        "format" in changes ||
        "splitSymbols" in changes ||
        "parseScientificNotation" in changes ||
        "functionSymbols" in changes ||
        "mathChildrenFunctionSymbols" in changes
    )) {
        // if component identities of stringMathChildren didn't change
        // and format didn't change
        // then expressionWithCodes remains unchanged.
        // (We assume that the value of string children cannot change on their own.)
        return {
            useEssentialOrDefaultValue: { expressionWithCodes: true },
            conditionDiagnostics: writtenContentDiagnostics(dependencyValues),
        };
    }

    // `null` if there are no string or math children,
    // which will indicate that value should use valueShadow
    const expressionWithCodes = mathExpressionWithCodes({
        content: dependencyValues.stringMathChildren,
        codePre: dependencyValues.codePre,
        format: dependencyValues.format,
        functionSymbols: dependencyValues.functionSymbols,
        functionSymbolChildIndices:
            dependencyValues.mathChildrenFunctionSymbols,
        splitSymbols: dependencyValues.splitSymbols,
        parseScientificNotation: dependencyValues.parseScientificNotation,
    });

    return {
        setValue: { expressionWithCodes },
        setEssentialValue: { expressionWithCodes },
        conditionDiagnostics: writtenContentDiagnostics(dependencyValues),
    };
}

/**
 * The diagnostics of the content as written: an info at each list with no
 * items that brackets alone hold (`emptyListsInBracketsDiagnostics`), and a
 * warning for an interval written with more than two endpoints, which is a
 * blank (`[1, 2, 7)`, and `[$l, 7)` of a list of two; VAL-5), which a copy
 * leaves to its source.
 */
function writtenContentDiagnostics(dependencyValues) {
    const content = dependencyValues.stringMathChildren;
    const diagnostics = emptyListsInBracketsDiagnostics(
        content,
        dependencyValues.format,
    );
    if (dependencyValues.shadowSource || dependencyValues.unlinkedCopySource) {
        return diagnostics;
    }
    const endpoints = endpointsOfIntervalWritten({
        content,
        codePre: dependencyValues.codePre,
        format: dependencyValues.format,
    });
    if (endpoints !== null) {
        diagnostics.push(
            codedDiagnostic({
                type: "warning",
                code: "doenet-w0225",
                args: { count: endpoints },
            }),
        );
    }
    return diagnostics;
}

/**
 * An info at each list with no items that is all a pair of round, square or
 * angle brackets holds, alone or with other empty lists: `($l)`, `[$l]`,
 * `⟨$l⟩`, `($l, $m)`. A list in brackets is its items written there, and
 * there is no empty tuple, array or vector, so they are a blank (D82,
 * #2711). Brackets around one value only group it, as the parser reads
 * them, so `(($l), 7)` is `($l, 7)`, which is `7`, and has no info, while
 * `(($l))` is `($l)`. Braces make a set, which is empty (`{$l}`); in LaTeX
 * only `\{` and `\}` do, and `{` and `}` group, as they do in `\frac{($l)}{2}`.
 * Decided again whenever the children change (a child for a list that has
 * items now is no longer marked `emptyList`), so it goes away once the list
 * has items.
 *
 * Read from the children as written, since the parser takes away brackets
 * around one value: `($l)` and `$l` parse alike.
 */
function emptyListsInBracketsDiagnostics(content, format) {
    if (!content.some((child) => child?.emptyList)) {
        return [];
    }
    // One piece per bracket, comma and empty list, and `"x"` for anything
    // else (white space left out).
    const pieces = [];
    for (const child of content) {
        if (typeof child === "string") {
            // in LaTeX, `{` and `}` group: only `\{` and `\}` are braces
            const text = withBracketsSpelledOneWay(
                format === "latex" ? child.replace(/(?<!\\)[{}]/g, "x") : child,
            );
            for (const char of text) {
                if (char.trim() === "") {
                    continue;
                }
                if ("([{⟨)]}⟩,".includes(char)) {
                    pieces.push(char);
                } else {
                    pieces.push("x");
                }
            }
        } else {
            pieces.push(child?.emptyList ? child : "x");
        }
    }

    const diagnostics = [];
    function report(emptyLists) {
        for (const child of emptyLists) {
            const { position, sourceDoc, reference } = child.emptyList;
            diagnostics.push(
                codedDiagnostic({
                    type: "info",
                    code: "doenet-i0064",
                    args: reference
                        ? { hasReference: "yes", reference }
                        : { hasReference: "no" },
                    ...(position ? { position, sourceDoc } : {}),
                }),
            );
        }
    }
    // An item, between brackets and commas, is its pieces; a piece is a
    // string, an empty list, or `{ group }`, the empty lists of brackets
    // that held only one and so only group it. An item that is one empty
    // list or one group gives no items. A group among other pieces is a
    // blank there (`(($l) + 1, 7)`).
    function closeItem(item) {
        if (item.length > 1) {
            for (const piece of item) {
                if (piece.group) {
                    report(piece.group);
                }
            }
        }
    }
    const emptyListsOf = (piece) =>
        piece.group ?? (piece.emptyList ? [piece] : null);
    const frames = [{ open: null, items: [[]] }];
    for (const piece of pieces) {
        const frame = frames[frames.length - 1];
        const item = frame.items[frame.items.length - 1];
        if (typeof piece !== "string") {
            item.push(piece);
        } else if ("([{⟨".includes(piece)) {
            frames.push({ open: piece, items: [[]] });
        } else if (piece === ",") {
            closeItem(item);
            frame.items.push([]);
        } else if (")]}⟩".includes(piece) && frames.length > 1) {
            closeItem(item);
            frames.pop();
            const parentItems = frames[frames.length - 1].items;
            const parentItem = parentItems[parentItems.length - 1];
            const emptyLists = frame.items.every(
                (item) => item.length === 1 && emptyListsOf(item[0]),
            )
                ? frame.items.flatMap((item) => emptyListsOf(item[0]))
                : null;
            if (emptyLists === null || frame.open === "{") {
                // a value, or the empty set
                parentItem.push("x");
            } else if (frame.items.length === 1 && frames.length > 1) {
                // only groups: what it is depends on the brackets around
                parentItem.push({ group: emptyLists });
            } else {
                report(emptyLists);
                parentItem.push("x");
            }
        } else {
            item.push(piece);
        }
    }
    // brackets left open, and the math's own content
    for (const frame of frames) {
        for (const item of frame.items) {
            for (const piece of item) {
                if (piece.group) {
                    report(piece.group);
                }
            }
        }
    }
    return diagnostics;
}

function calculateMathValue({ dependencyValues } = {}) {
    // if expressionWithCodes is null, there were no string or math children
    if (dependencyValues.expressionWithCodes === null) {
        return {
            setValue: { unnormalizedValue: dependencyValues.valueShadow },
        };
    }

    return {
        setValue: {
            unnormalizedValue: mathValueFromCodes({
                expressionWithCodes: dependencyValues.expressionWithCodes,
                codePre: dependencyValues.codePre,
                codeValues: dependencyValues.mathChildren.map(
                    (child) => child.stateValues.value,
                ),
            }),
        },
    };
}

async function invertMath({
    desiredStateVariableValues,
    dependencyValues,
    stateValues,
    workspace,
    overrideFixed,
}) {
    if (!(await stateValues.canBeModified) && !overrideFixed) {
        return { success: false };
    }

    let mathChildren = dependencyValues.mathChildren;
    let nStringChildren = dependencyValues.stringChildren.length;

    if (mathChildren.length === 1 && nStringChildren === 0) {
        // if only child is a math, just send instructions to change it to desired value
        return {
            success: true,
            instructions: [
                {
                    setDependency: "mathChildren",
                    desiredValue: desiredStateVariableValues.unnormalizedValue,
                    childIndex: 0,
                    variableIndex: 0,
                },
            ],
        };
    }

    let desiredExpression = convertValueToMathExpression(
        desiredStateVariableValues.unnormalizedValue,
    );

    let result = await preprocessMathInverseDefinition({
        desiredValue: desiredExpression,
        stateValues,
        variableName: "value",
        workspace,
    });

    let vectorComponentsNotAffected = result.vectorComponentsNotAffected;
    desiredExpression = result.desiredValue;

    // Entries this write only carries, from the value before the update:
    // the update's writes are compared without them (`EssentialValueWriter`,
    // #2781 decision 5). They are found in what the math's whole value is
    // written as; its children of those entries are not written, when it
    // can tell which children they are (`mathChildrenByVectorComponent`).
    let entriesCarried = result.entriesCarried?.length
        ? {
              entries: result.entriesCarried,
              numEntries: desiredExpression.tree.length - 1,
              ownVariables: ["expressionWithCodes", "valueShadow"],
              childrenWrittenOnlyWithEntriesSet: mathChildren.length === 0,
          }
        : undefined;

    let childrenToSkip = [];
    if (
        mathChildren.length > 0 &&
        vectorComponentsNotAffected &&
        (await stateValues.mathChildrenByVectorComponent)
    ) {
        if (entriesCarried) {
            entriesCarried.childrenWrittenOnlyWithEntriesSet = true;
        }
        let mathChildrenByVectorComponent =
            await stateValues.mathChildrenByVectorComponent;
        for (let ind of vectorComponentsNotAffected) {
            if (mathChildrenByVectorComponent[ind]) {
                childrenToSkip.push(...mathChildrenByVectorComponent[ind]);
            }
        }
    }

    // A list with no entries is taken out of the brackets around it
    // (`withoutEmptyLists`), so the value shown can have another shape than
    // `expressionWithCodes`: `($l, x)` of an empty `l` is `x`. Put a blank
    // back where each one stood, so the value shown can be typed over, as
    // before (INT-1). The empty lists take nothing; the indices of the
    // vector components not affected are of the shape shown, so are not used.
    const emptyListInds = mathChildren.flatMap((child, ind) =>
        child.emptyList ? [ind] : [],
    );
    if (
        emptyListInds.length > 0 &&
        dependencyValues.expressionWithCodes !== null
    ) {
        const codePre = dependencyValues.codePre;
        const restored = withEmptyListsRestored(
            dependencyValues.expressionWithCodes.tree,
            new Set(emptyListInds.map((ind) => codePre + ind)),
            desiredExpression.tree,
        );
        if (restored === null) {
            return { success: false };
        }
        desiredExpression = me.fromAst(restored);
        childrenToSkip = emptyListInds;
        if (entriesCarried) {
            // the entries are of the shape shown, not of what is written
            entriesCarried.ownVariables = [];
            entriesCarried.childrenWrittenOnlyWithEntriesSet = false;
        }
    }

    let analysis = {};
    let childCanBeModified = [];
    if (mathChildren.length > 0) {
        analysis = {
            template: await stateValues.template,
            inverseMaps: await stateValues.inverseMaps,
            codeForExpression: await stateValues.codeForExpression,
            constantChildIndices: await stateValues.constantChildIndices,
            mathChildrenMapped: await stateValues.mathChildrenMapped,
        };
        childCanBeModified = (
            await stateValues.mathChildrenWithCanBeModified
        ).map((child) => child.stateValues.canBeModified);
    }

    const inverse = invertMathValue({
        desiredValue: desiredExpression,
        numStrings: nStringChildren,
        codeValues: mathChildren.map((child) => child.stateValues.value),
        childCanBeModified,
        childrenToSkip,
        analysis,
        expressionWithCodes: dependencyValues.expressionWithCodes,
        codePre: dependencyValues.codePre,
        simplify: await stateValues.simplify,
        expand: await stateValues.expand,
        createVectors: await stateValues.createVectors,
        createIntervals: await stateValues.createIntervals,
    });

    if (!inverse.success) {
        return { success: false };
    }

    let instructions = [];

    // Two children reading one value, as `($x, $x+1)` does, each write it:
    // the first child's write lands last and wins (D65 decision 2).
    // `childValues` is absent when the math has no math children.
    for (const childInd of arrayKeysInFirstWriteOrder(
        inverse.childValues ?? {},
    )) {
        instructions.push({
            setDependency: "mathChildren",
            desiredValue: inverse.childValues[childInd],
            childIndex: Number(childInd),
            variableIndex: 0,
        });
    }
    if (inverse.expressionWithCodes) {
        instructions.push({
            setDependency: "expressionWithCodes",
            desiredValue: inverse.expressionWithCodes,
        });
    }
    if (inverse.valueShadow) {
        instructions.push({
            setDependency: "valueShadow",
            desiredValue: inverse.valueShadow,
        });
    }

    return {
        success: true,
        instructions,
        entriesCarried,
    };
}

/**
 * The entries of one list that are all of `children` (white space aside),
 * as the child dependency presents them (one child per entry of the list, or
 * one blank child marked `emptyList` for a list with none): the entries
 * (`items`) and the empty lists' marks; `null` for any other children.
 */
function entriesOfOneList(children) {
    if (!children) {
        return null;
    }
    let listIdx;
    const items = [];
    const emptyLists = [];
    for (const child of children) {
        if (typeof child === "string") {
            if (child.trim() === "") {
                continue;
            }
            return null;
        }
        if (
            (child.listEntryIndex === undefined && !child.emptyList) ||
            child.componentIdx === undefined ||
            (listIdx !== undefined && listIdx !== child.componentIdx)
        ) {
            return null;
        }
        listIdx = child.componentIdx;
        if (child.emptyList) {
            emptyLists.push(child.emptyList);
        } else {
            items.push(child);
        }
    }
    return listIdx === undefined ? null : { items, emptyLists, listIdx };
}
