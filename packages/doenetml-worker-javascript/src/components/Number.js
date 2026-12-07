import InlineComponent from "./abstract/InlineComponent";
import me from "math-expressions";
import {
    returnSelectedStyleStateVariableDefinition,
    returnTextStyleDescriptionDefinitions,
} from "@doenet/utils";
import {
    buildParsedExpression,
    COMPARISON_OPERATORS,
    evaluateLogic,
} from "../utils/booleanLogic";
import {
    moveGraphicalObjectWithAnchorAction,
    returnAnchorAttributes,
    returnAnchorStateVariableDefinition,
} from "../utils/graphical";
import {
    returnNumberDisplayAttributeComponentShadowing,
    returnNumberDisplayAttributes,
    returnNumberDisplayStateVariableDefinitions,
} from "../utils/numberDisplay";
import {
    textToAst,
    mathStateVariableFromNumberStateVariable,
    numberToMathExpression,
    plainComplex,
} from "../utils/math";
import { isMissingInput, MISSING_TEXT } from "../utils/missing";
import { codedDiagnostic } from "../utils/diagnostics";
import { addClickTargetStateVariableDefinition } from "../utils/triggering";
import {
    numberDisplayString,
    numberFromDesiredText,
    numberFromDesiredValue,
    numberFromString,
    numberValueForDisplay,
    numberValueFromCodes,
} from "../utils/valueFunctions/number";

/** The connectives of logic, whose operands are each true or false. */
const CONNECTIVES = new Set(["not", "and", "or"]);

/**
 * The operators of logic: the connectives and the comparisons, which
 * `evaluateLogic` decides as true or false.
 */
const LOGIC_OPERATORS = new Set([...CONNECTIVES, ...COMPARISON_OPERATORS]);

/**
 * The words `true` and `false` that `strings`, the text written in the
 * content, holds as words.
 */
function booleanWordsWritten(strings) {
    const text = strings.join(" ");
    const words = new Set();
    if (/\btrue\b/i.test(text)) {
        words.add("true");
    }
    if (/\bfalse\b/i.test(text)) {
        words.add("false");
    }
    return words;
}

/**
 * `tree` with the words `true` and `false` whole again, those of `words`,
 * the ones written as words. Inside arithmetic the parse splits a word into
 * its letters (`($b and true) + 1` holds `["*", "t", "r", "u", "e"]`), which
 * would make the word a product of unknowns rather than a boolean to count.
 * Letters written apart (`t r u e`, `t*r*u*e`) parse the same, so only a
 * word written is rejoined: those stay a product of unknowns.
 */
function withBooleanWords(tree, words) {
    if (!Array.isArray(tree) || words.size === 0) {
        return tree;
    }
    const [operator, ...operands] = tree;
    if (
        operator === "*" &&
        operands.every((x) => typeof x === "string" && x.length === 1)
    ) {
        const word = operands.join("").toLowerCase();
        if (words.has(word)) {
            return word;
        }
    }
    return [operator, ...operands.map((x) => withBooleanWords(x, words))];
}

/** Whether `tree` is a comparison (`=`, `<`, a chain, …). */
function isComparison(tree) {
    return Array.isArray(tree) && COMPARISON_OPERATORS.has(tree[0]);
}

/** Whether `tree` is logic: a comparison, or joined by a connective. */
function isLogic(tree) {
    return Array.isArray(tree) && LOGIC_OPERATORS.has(tree[0]);
}

/** Stands for a missing operand in `numberCountingBooleans`. */
const MISSING_OPERAND = Symbol("missing operand");

/**
 * The value of a `<number convertBoolean>` whose content is an expression:
 * every boolean in it counts as `1` or `0` (D47 decision 3, D67 decision 1,
 * #2656), a boolean child (`$b + 1` is `2` when `b` is true) as well as logic
 * (`($n > 2) + 1`, `$b and not $c`). Anything else is read as a `<number>`
 * reads it. Logic over a blank is two-valued, as in a `<boolean>` (D88): a
 * comparison with a blank operand counts `0`, and a blank operand of a
 * connective is not true (`not $nothing` counts `1`). Arithmetic on a blank
 * (`$nothing + $b`, or a blank a type mix left, VAL-5) makes the value
 * `valueOnNaN`, which `computedFromMissing` then shows as missing, as
 * `<number>$nothing</number>` is.
 */
function numberCountingBooleans(dependencyValues) {
    const {
        mathChildrenByCode,
        numberChildrenByCode,
        textChildrenByCode,
        valueOnNaN,
    } = dependencyValues;
    // A missing child (a reference that names nothing, which is sorted with
    // the booleans) is a blank math to logic, as it is in a `<boolean>`
    // (`returnChildrenByCodeStateVariableDefinitions`), and not a boolean.
    const logicMathChildrenByCode = { ...mathChildrenByCode };
    const booleanChildrenByCode = {};
    for (const byCode of [
        mathChildrenByCode,
        numberChildrenByCode,
        dependencyValues.booleanChildrenByCode,
    ]) {
        for (const code in byCode) {
            if (byCode[code].stateValues?.valueMissing) {
                logicMathChildrenByCode[code] = {
                    componentType: "math",
                    stateValues: {
                        value: me.fromAst(MISSING_TEXT),
                        valueMissing: true,
                    },
                };
            } else if (byCode === dependencyValues.booleanChildrenByCode) {
                booleanChildrenByCode[code] = byCode[code];
            }
        }
    }
    const logicValues = {
        ...dependencyValues,
        mathChildrenByCode: logicMathChildrenByCode,
        booleanChildrenByCode,
        mathListChildrenByCode: {},
        numberListChildrenByCode: {},
        textListChildrenByCode: {},
        booleanListChildrenByCode: {},
        otherChildrenByCode: {},
    };

    /** Whether the child of `code` is missing. */
    function isMissingCode(code) {
        return [
            mathChildrenByCode,
            numberChildrenByCode,
            dependencyValues.booleanChildrenByCode,
        ].some((byCode) => byCode[code] && isMissingInput(byCode[code]));
    }

    /** Whether `tree` holds a text child, which a comparison compares as text. */
    function holdsText(tree) {
        if (typeof tree === "string") {
            return Boolean(textChildrenByCode[tree]);
        }
        return Array.isArray(tree) && tree.slice(1).some(holdsText);
    }

    /**
     * `tree` with each boolean replaced by `1` or `0`, or `MISSING_OPERAND`
     * if arithmetic in it is computed from an operand that is missing, by
     * `isMissing`. Logic is decided, two-valued, by `evaluateLogic`.
     */
    function counted(tree, isMissing = isMissingCode) {
        if (typeof tree === "string") {
            if (isMissing(tree)) {
                return MISSING_OPERAND;
            }
            const booleanChild = booleanChildrenByCode[tree];
            if (booleanChild) {
                return booleanChild.stateValues.value ? 1 : 0;
            }
            if (textChildrenByCode[tree]) {
                // a text is neither a boolean nor a number
                return NaN;
            }
            const word = tree.toLowerCase();
            if (word === "true" || word === "false") {
                return word === "true" ? 1 : 0;
            }
            return tree;
        }
        if (!Array.isArray(tree)) {
            return tree;
        }
        const [operator, ...operands] = tree;
        if (
            LOGIC_OPERATORS.has(operator) ||
            (operator === "apply" &&
                ["isnumber", "isinteger", "isblank"].includes(operands[0]))
        ) {
            let logicTree = tree;
            if (CONNECTIVES.has(operator)) {
                // each comparison or connective it joins decided as below,
                // as the word `true` or `false` (`($b = 1) or $c`)
                logicTree = [
                    operator,
                    ...operands.map((operand) => {
                        if (!isLogic(operand)) {
                            return operand;
                        }
                        const value = counted(operand);
                        return value === 1
                            ? "true"
                            : value === 0
                              ? "false"
                              : operand;
                    }),
                ];
            } else if (isComparison(tree) && !holdsText(tree)) {
                // A comparison compares counts: a boolean compared with a
                // number is 1 or 0 (`$b = 1`, `$b + 1 = 2`, `$n = true`;
                // `doenet-w0208` at load suggests the plainer form), and
                // two booleans compare as 1 or 0 as they would as booleans.
                // A chain (`lts`, `gts`) counts its operands, not the tuple
                // of whether each ordering is strict. A blank operand stays,
                // and makes the comparison false (`evaluateLogic`).
                const countedOperand = (operand) =>
                    counted(operand, () => false);
                const countedOperands =
                    operator === "lts" || operator === "gts"
                        ? [countedOperand(operands[0]), operands[1]]
                        : operands.map(countedOperand);
                logicTree = [operator, ...countedOperands];
            }
            return evaluateLogic({
                logicTree,
                dependencyValues: logicValues,
                valueOnInvalid: NaN,
            });
        }
        const countedOperands = operands.map((operand) =>
            counted(operand, isMissing),
        );
        if (countedOperands.includes(MISSING_OPERAND)) {
            return MISSING_OPERAND;
        }
        return [operator, ...countedOperands];
    }

    const tree = counted(
        withBooleanWords(
            dependencyValues.parsedExpression.tree,
            booleanWordsWritten(
                dependencyValues.allChildren.filter(
                    (child) => typeof child === "string",
                ),
            ),
        ),
    );
    if (tree === MISSING_OPERAND) {
        return valueOnNaN;
    }
    if (typeof tree === "number") {
        return Number.isNaN(tree) ? valueOnNaN : tree;
    }
    const mathValuesByCode = {};
    for (const code in mathChildrenByCode) {
        mathValuesByCode[code] = mathChildrenByCode[code].stateValues.value;
    }
    const numberValuesByCode = {};
    for (const code in numberChildrenByCode) {
        numberValuesByCode[code] = numberChildrenByCode[code].stateValues.value;
    }
    return (
        numberValueFromCodes({
            parsedExpression: { tree },
            mathValuesByCode,
            numberValuesByCode,
            valueOnNaN,
        }) ?? valueOnNaN
    );
}

/**
 * Whether `children`, the children a `<number>` computes its value from
 * (with `value`, `valueMissing` and a text's `number`), make a `NaN` value
 * blank (D40, VAL-5, #2460, D88): one is a missing input (`isMissingInput`),
 * or a text that isn't a number, which is returned as `notANumber` for its
 * info.
 */
function blankInputOf(children, componentInfoObjects) {
    if (children.some(isMissingInput)) {
        return { blank: true };
    }
    const notANumber = children.find(
        (child) =>
            typeof child === "object" &&
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: child.componentType,
                baseComponentType: "text",
            }) &&
            typeof child.stateValues.value === "string" &&
            Number.isNaN(child.stateValues.number),
    );
    return { blank: notANumber !== undefined, notANumber };
}

/**
 * `definition`, the `value` of a `<number>`, with `valueOnBlank` (D88 item
 * 7): while the value would be blank (a `NaN` computed from a blank,
 * `blankInputOf`), it is `valueOnBlank` instead, when one is given. It is
 * decided before `valueOnNaN`, which covers any other `NaN` (`0/0`), and,
 * with no `valueOnBlank`, a blank too.
 */
function withValueOnBlank(definition) {
    return {
        ...definition,
        returnDependencies(args) {
            return {
                ...definition.returnDependencies(args),
                __valueOnBlank: {
                    dependencyType: "stateVariable",
                    variableName: "valueOnBlank",
                },
                __blankCheckChildren: {
                    dependencyType: "child",
                    childGroups: [
                        "strings",
                        "numbers",
                        "maths",
                        "texts",
                        "booleans",
                    ],
                    variableNames: ["value", "valueMissing", "number"],
                    variablesOptional: true,
                },
            };
        },
        definition(args) {
            const {
                __valueOnBlank,
                __blankCheckChildren,
                ...dependencyValues
            } = args.dependencyValues;
            const result = definition.definition({
                ...args,
                dependencyValues,
            });
            if (
                __valueOnBlank === null ||
                !blankInputOf(__blankCheckChildren, args.componentInfoObjects)
                    .blank
            ) {
                return result;
            }
            // the value before `valueOnNaN` takes the place of a `NaN`
            const beforeValueOnNaN = Number.isNaN(dependencyValues.valueOnNaN)
                ? result
                : definition.definition({
                      ...args,
                      dependencyValues: {
                          ...dependencyValues,
                          valueOnNaN: NaN,
                      },
                  });
            const value = beforeValueOnNaN?.setValue?.value;
            if (typeof value === "number" && Number.isNaN(value)) {
                return {
                    ...result,
                    setValue: { ...result.setValue, value: __valueOnBlank },
                };
            }
            return result;
        },
    };
}

export default class NumberComponent extends InlineComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            moveNumber: this.moveNumber.bind(this),
            numberClicked: this.numberClicked.bind(this),
            numberFocused: this.numberFocused.bind(this),
        });
    }
    static componentType = "number";
    // A value, of its value's type (COLL-4, D46; `utils/componentKinds.ts`).
    static isValue = true;

    // missing while its content is only missing children (D40,
    // `BaseComponent.missingWhenContentMissing`)
    static missingWhenContentMissing = true;

    // missing while it is computed from a missing input, as a number can't
    // hold a blank (D40, `BaseComponent.missingWhenComputedFromMissing`)
    static missingWhenComputedFromMissing = true;

    // a value instead of a blank (D88, `BaseComponent.takesValueOnBlank`),
    // on `<number>` and `<integer>`, not the tags built on them
    static get takesValueOnBlank() {
        return (
            this.componentType === "number" || this.componentType === "integer"
        );
    }

    static componentDocs = {
        summary: "A numeric floating point value",
    };
    static variableForImplicitProp = "value";
    static implicitPropReturnsSameType = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();

        Object.assign(attributes, returnNumberDisplayAttributes());

        attributes.renderAsMath = {
            description: "Whether to render the number using math typography.",
            createComponentOfType: "boolean",
            createStateVariable: "renderAsMath",
            defaultValue: false,
            public: true,
            forRenderer: true,
        };
        attributes.convertBoolean = {
            createPrimitiveOfType: "boolean",
            createStateVariable: "convertBoolean",
            defaultValue: false,
            description:
                "Whether to count every boolean in the content (a boolean or a comparison) as 1 when true and 0 when false. It is the one place a boolean counts as a number: without it, a boolean in a number is a blank, with a warning.",
        };
        attributes.valueOnNaN = {
            createPrimitiveOfType: "number",
            createStateVariable: "valueOnNaN",
            defaultValue: NaN,
            description:
                "Numeric value to use when the input cannot be parsed.",
        };
        if (this.takesValueOnBlank) {
            attributes.valueOnBlank = {
                createComponentOfType: "number",
                createStateVariable: "valueOnBlank",
                defaultValue: null,
                description:
                    "Value to use instead of a blank, when the number would have no value because what it is computed from is blank (an empty input, a response not yet given, a reference that names nothing, text that isn't a number). Unlike valueOnNaN, it does not replace a NaN computed from values that are there, such as 0/0.",
            };
        }

        attributes.draggable = {
            description: "Whether the number can be dragged on a graph.",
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

    static returnSugarInstructions() {
        let sugarInstructions = super.returnSugarInstructions();

        // if not convertBoolean, then
        // add math around multiple children
        // so that can invert value
        sugarInstructions.push({
            childrenRegex: /..+/,
            replacementFunction: ({
                matchedChildren,
                componentAttributes,
                nComponents,
                stateIdInfo,
            }) => ({
                success: !componentAttributes.convertBoolean?.value,
                newChildren: [
                    {
                        type: "serialized",
                        componentType: "math",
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
            }),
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
                group: "numbers",
                componentTypes: ["number"],
            },
            {
                group: "maths",
                // `_missing`: a blank for an item lacking a property
                // (`$s.x` of picks one of which lacks `x`, D40 decision 5)
                // or a reference to one thing that names nothing, which
                // makes the number missing (D40 decision 1)
                componentTypes: ["math", "_missing"],
            },
            {
                group: "texts",
                componentTypes: ["text"],
            },
            {
                group: "booleans",
                componentTypes: ["boolean"],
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
            childGroupsIfSingleMatch: ["maths", "numbers"],
            childGroupsToStopSingleMatch: ["strings", "texts", "booleans"],
        });
        Object.assign(stateVariableDefinitions, roundingDefinitions);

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

        stateVariableDefinitions.singleNumberOrStringChild = {
            additionalStateVariablesDefined: ["singleMathChild"],
            returnDependencies: () => ({
                numberChildren: {
                    dependencyType: "child",
                    childGroups: ["numbers"],
                },
                stringChildren: {
                    dependencyType: "child",
                    childGroups: ["strings"],
                },
                mathChildren: {
                    dependencyType: "child",
                    childGroups: ["maths"],
                },
                booleanChildren: {
                    dependencyType: "child",
                    childGroups: ["booleans"],
                },
                textChildren: {
                    dependencyType: "child",
                    childGroups: ["texts"],
                },
                convertBoolean: {
                    dependencyType: "stateVariable",
                    variableName: "convertBoolean",
                },
            }),
            definition({ dependencyValues }) {
                let nNumberStrings =
                    dependencyValues.numberChildren.length +
                    dependencyValues.stringChildren.length;
                let nMaths = dependencyValues.mathChildren.length;
                let nOthers = dependencyValues.booleanChildren.length;

                if (dependencyValues.convertBoolean) {
                    nOthers += dependencyValues.textChildren.length;
                } else {
                    // if don't convert boolean, then we'll convert text children to numbers
                    nNumberStrings += dependencyValues.textChildren.length;
                }

                let singleNumberOrStringChild =
                    nNumberStrings <= 1 && nMaths + nOthers === 0;
                let singleMathChild =
                    nMaths === 1 && nNumberStrings + nOthers === 0;

                return {
                    setValue: { singleNumberOrStringChild, singleMathChild },
                };
            },
        };

        stateVariableDefinitions.parsedExpression = {
            additionalStateVariablesDefined: ["codePre"],
            returnDependencies: () => ({
                allChildren: {
                    dependencyType: "child",
                    childGroups: [
                        "strings",
                        "numbers",
                        "maths",
                        "texts",
                        "booleans",
                    ],
                },
                stringChildren: {
                    dependencyType: "child",
                    childGroups: ["strings"],
                    variableNames: ["value"],
                },
                convertBoolean: {
                    dependencyType: "stateVariable",
                    variableName: "convertBoolean",
                },
            }),
            definition({ dependencyValues, componentInfoObjects }) {
                if (!dependencyValues.convertBoolean) {
                    // if don't convert boolean, then we'll treat texts as numbers
                    dependencyValues = { ...dependencyValues };
                    dependencyValues.allChildren =
                        dependencyValues.allChildren.map((child) => {
                            if (
                                componentInfoObjects.isInheritedComponentType({
                                    inheritedComponentType: child.componentType,
                                    baseComponentType: "text",
                                })
                            ) {
                                child = { componentType: "number" };
                            }
                            return child;
                        });
                }

                return buildParsedExpression({
                    dependencyValues,
                    componentInfoObjects,
                });
            },
        };

        stateVariableDefinitions.mathChildrenByCode = {
            additionalStateVariablesDefined: [
                "textChildrenByCode",
                "numberChildrenByCode",
                "booleanChildrenByCode",
            ],
            returnDependencies: () => ({
                allChildren: {
                    dependencyType: "child",
                    childGroups: [
                        "strings",
                        "numbers",
                        "maths",
                        "texts",
                        "booleans",
                    ],
                    variableNames: [
                        "value",
                        "texts",
                        "maths",
                        "booleans",
                        "number",
                        "valueMissing",
                    ],
                    variablesOptional: true,
                },
                codePre: {
                    dependencyType: "stateVariable",
                    variableName: "codePre",
                },
                convertBoolean: {
                    dependencyType: "stateVariable",
                    variableName: "convertBoolean",
                },
            }),
            definition({ dependencyValues, componentInfoObjects }) {
                let mathChildrenByCode = {};
                let numberChildrenByCode = {};
                let textChildrenByCode = {};
                let booleanChildrenByCode = {};
                let subnum = 0;

                let codePre = dependencyValues.codePre;

                for (let child of dependencyValues.allChildren) {
                    if (typeof child !== "string") {
                        // a math, number, text, or boolean
                        let code = codePre + subnum;

                        if (
                            componentInfoObjects.isInheritedComponentType({
                                inheritedComponentType: child.componentType,
                                baseComponentType: "math",
                            })
                        ) {
                            mathChildrenByCode[code] = child;
                        } else if (
                            componentInfoObjects.isInheritedComponentType({
                                inheritedComponentType: child.componentType,
                                baseComponentType: "number",
                            })
                        ) {
                            numberChildrenByCode[code] = child;
                        } else if (
                            componentInfoObjects.isInheritedComponentType({
                                inheritedComponentType: child.componentType,
                                baseComponentType: "text",
                            })
                        ) {
                            if (dependencyValues.convertBoolean) {
                                textChildrenByCode[code] = child;
                            } else {
                                // treat child like a number
                                child = {
                                    componentType: "number",
                                    stateValues: {
                                        value: child.stateValues.number,
                                    },
                                };
                                numberChildrenByCode[code] = child;
                            }
                        } else {
                            booleanChildrenByCode[code] = child;
                        }
                        subnum += 1;
                    }
                }

                return {
                    setValue: {
                        mathChildrenByCode,
                        numberChildrenByCode,
                        textChildrenByCode,
                        booleanChildrenByCode,
                    },
                };
            },
        };

        // Whether the value is a `NaN` that comes from a missing input
        // (D40, VAL-5, #2460): `<number>$nothing + 1</number>`,
        // `<number>$l[5] + 1</number>`, or `<number><math>＿</math>+1</number>`.
        // A number can't hold a blank, so it is missing (`valueMissing`),
        // shown as `＿`, rather than `NaN`. A `NaN` from present inputs
        // (`<number>x</number>`, `<number>0/0</number>`) stays `NaN`.
        //
        // So is a `NaN` from a text that isn't a number (`<number>$t</number>`
        // of `hello`), with an info while it isn't, as `<number
        // extend="$t"/>` is (REF-5, VAL-5, `doenet-i0053`).
        stateVariableDefinitions.computedFromMissing = {
            returnDependencies: () => ({
                value: {
                    dependencyType: "stateVariable",
                    variableName: "value",
                },
                children: {
                    dependencyType: "child",
                    childGroups: [
                        "strings",
                        "numbers",
                        "maths",
                        "texts",
                        "booleans",
                    ],
                    // a text's `number`, as the value reads it
                    variableNames: ["value", "valueMissing", "number"],
                    variablesOptional: true,
                },
            }),
            definition({ dependencyValues, componentInfoObjects }) {
                if (!Number.isNaN(dependencyValues.value)) {
                    return { setValue: { computedFromMissing: false } };
                }
                const { blank, notANumber } = blankInputOf(
                    dependencyValues.children,
                    componentInfoObjects,
                );
                if (!blank) {
                    return { setValue: { computedFromMissing: false } };
                }
                if (notANumber === undefined) {
                    return { setValue: { computedFromMissing: true } };
                }
                return {
                    setValue: { computedFromMissing: true },
                    conditionDiagnostics: [
                        codedDiagnostic({
                            type: "info",
                            code: "doenet-i0053",
                            args: {
                                componentType: "number",
                                valueCheck: "numberInContent",
                                value: notANumber.stateValues.value,
                                source: "",
                                sourceType: "text",
                            },
                        }),
                    ],
                };
            },
        };

        stateVariableDefinitions.value = {
            public: true,
            description: "The numeric value.",
            shadowingInstructions: {
                createComponentOfType: this.componentType,
                addAttributeComponentsShadowingStateVariables: {
                    ...returnNumberDisplayAttributeComponentShadowing(),
                },
            },
            hasEssential: true,
            defaultValue: NaN,
            stateVariablesDeterminingDependencies: [
                "singleNumberOrStringChild",
            ],
            returnDependencies({ stateValues }) {
                if (stateValues.singleNumberOrStringChild) {
                    return {
                        singleNumberOrStringChild: {
                            dependencyType: "stateVariable",
                            variableName: "singleNumberOrStringChild",
                        },
                        convertBoolean: {
                            dependencyType: "stateVariable",
                            variableName: "convertBoolean",
                        },
                        numberChild: {
                            dependencyType: "child",
                            childGroups: ["numbers"],
                            variableNames: ["value"],
                        },
                        textChild: {
                            dependencyType: "child",
                            childGroups: ["texts"],
                            // `value` to write back to
                            variableNames: ["number", "value"],
                        },
                        stringChild: {
                            dependencyType: "child",
                            childGroups: ["strings"],
                            variableNames: ["value"],
                        },
                        valueOnNaN: {
                            dependencyType: "stateVariable",
                            variableName: "valueOnNaN",
                        },
                    };
                } else {
                    return {
                        singleNumberOrStringChild: {
                            dependencyType: "stateVariable",
                            variableName: "singleNumberOrStringChild",
                        },
                        singleMathChild: {
                            dependencyType: "stateVariable",
                            variableName: "singleMathChild",
                        },
                        convertBoolean: {
                            dependencyType: "stateVariable",
                            variableName: "convertBoolean",
                        },
                        parsedExpression: {
                            dependencyType: "stateVariable",
                            variableName: "parsedExpression",
                        },
                        allChildren: {
                            dependencyType: "child",
                            childGroups: [
                                "strings",
                                "numbers",
                                "maths",
                                "texts",
                                "booleans",
                            ],
                            variableNames: [
                                "value",
                                "texts",
                                "maths",
                                "unordered",
                            ],
                            variablesOptional: true,
                        },
                        booleanChildrenByCode: {
                            dependencyType: "stateVariable",
                            variableName: "booleanChildrenByCode",
                        },
                        textChildrenByCode: {
                            dependencyType: "stateVariable",
                            variableName: "textChildrenByCode",
                        },
                        mathChildrenByCode: {
                            dependencyType: "stateVariable",
                            variableName: "mathChildrenByCode",
                        },
                        numberChildrenByCode: {
                            dependencyType: "stateVariable",
                            variableName: "numberChildrenByCode",
                        },
                        valueOnNaN: {
                            dependencyType: "stateVariable",
                            variableName: "valueOnNaN",
                        },
                    };
                }
            },
            definition({ dependencyValues, componentInfoObjects }) {
                if (dependencyValues.singleNumberOrStringChild) {
                    if (
                        dependencyValues.numberChild.length +
                            dependencyValues.textChild.length ===
                        0
                    ) {
                        if (dependencyValues.stringChild.length === 0) {
                            return {
                                useEssentialOrDefaultValue: {
                                    value: {
                                        defaultValue:
                                            dependencyValues.valueOnNaN,
                                    },
                                },
                            };
                        }
                        const text = dependencyValues.stringChild[0];
                        if (dependencyValues.convertBoolean) {
                            // content all literal (`(1 < 2) + 1`, `true + 1`)
                            // counts its booleans as an expression does
                            const number = numberFromString(text, {
                                valueOnNaN: NaN,
                                componentInfoObjects,
                            });
                            if (!Number.isNaN(number)) {
                                return {
                                    setValue: { value: plainComplex(number) },
                                };
                            }
                            const { parsedExpression } = buildParsedExpression({
                                dependencyValues: {
                                    stringChildren: [text],
                                    allChildren: [text],
                                },
                                componentInfoObjects,
                            }).setValue;
                            return {
                                setValue: {
                                    value:
                                        parsedExpression === null
                                            ? dependencyValues.valueOnNaN
                                            : numberCountingBooleans({
                                                  parsedExpression,
                                                  allChildren: [text],
                                                  mathChildrenByCode: {},
                                                  numberChildrenByCode: {},
                                                  booleanChildrenByCode: {},
                                                  textChildrenByCode: {},
                                                  valueOnNaN:
                                                      dependencyValues.valueOnNaN,
                                              }),
                                },
                            };
                        }
                        const number = numberFromString(text, {
                            valueOnNaN: dependencyValues.valueOnNaN,
                            componentInfoObjects,
                        });
                        return { setValue: { value: plainComplex(number) } };
                    } else {
                        let number =
                            dependencyValues.numberChild.length === 1
                                ? dependencyValues.numberChild[0].stateValues
                                      .value
                                : dependencyValues.textChild[0].stateValues
                                      .number;
                        if (Number.isNaN(number)) {
                            number = dependencyValues.valueOnNaN;
                        }
                        // `plainComplex` here too: `<text>`'s `.number` can be
                        // a math.js `Complex` (`<number><text>3+4i</text></number>`),
                        // and this was the one branch of this definition that
                        // let the class instance reach the state variable.
                        return { setValue: { value: plainComplex(number) } };
                    }
                } else {
                    if (dependencyValues.parsedExpression === null) {
                        // if don't have parsed expression
                        // (which could occur if have invalid form)
                        // return dependencyValues.valueOnNaN
                        return {
                            setValue: { value: dependencyValues.valueOnNaN },
                        };
                    }

                    if (dependencyValues.convertBoolean) {
                        return {
                            setValue: {
                                value: numberCountingBooleans(dependencyValues),
                            },
                        };
                    }

                    if (
                        Object.keys(dependencyValues.textChildrenByCode)
                            .length === 0 &&
                        Object.keys(dependencyValues.booleanChildrenByCode)
                            .length === 0
                    ) {
                        // just have strings, numbers, and math, evaluate expression
                        const mathValuesByCode = {};
                        for (let code in dependencyValues.mathChildrenByCode) {
                            mathValuesByCode[code] =
                                dependencyValues.mathChildrenByCode[
                                    code
                                ].stateValues.value;
                        }
                        const numberValuesByCode = {};
                        for (let code in dependencyValues.numberChildrenByCode) {
                            numberValuesByCode[code] =
                                dependencyValues.numberChildrenByCode[
                                    code
                                ].stateValues.value;
                        }
                        const number = numberValueFromCodes({
                            parsedExpression: dependencyValues.parsedExpression,
                            mathValuesByCode,
                            numberValuesByCode,
                            valueOnNaN: dependencyValues.valueOnNaN,
                        });
                        if (number !== null) {
                            return { setValue: { value: number } };
                        }
                    }

                    return {
                        setValue: { value: dependencyValues.valueOnNaN },
                    };
                }
            },
            set: function (value) {
                // this function is called when
                // - definition is overridden by a copy prop
                // - when processing new state variable values
                //   (which could be from outside sources)

                // TODO: we can't access the state variable valueOnNaN here
                // so we can set value to NaN
                // Is there a way to use valueOnNaN?  Is there a case where we'd need to?
                if (value === null) {
                    return NaN;
                }
                if (
                    typeof value === "number" ||
                    (typeof value?.re === "number" &&
                        typeof value?.im === "number")
                ) {
                    return value;
                }

                let number = Number(value);
                if (Number.isNaN(number)) {
                    try {
                        // `?? NaN` is belt and braces: `plainComplex` passes
                        // anything that is not a `Complex` straight through, and
                        // `evaluate_to_constant()` used to hand it a `null` for
                        // a free variable or a blank, which coerces to `0`. It
                        // answers `NaN` for those now.
                        number =
                            plainComplex(
                                me
                                    .fromAst(textToAst.convert(value))
                                    .evaluate_to_constant(),
                            ) ?? NaN;
                    } catch (e) {
                        number = NaN;
                    }
                }
                return number;
            },
            inverseDefinition: async function ({
                desiredStateVariableValues,
                dependencyValues,
                stateValues,
                overrideFixed,
                componentInfoObjects,
            }) {
                if (!(await stateValues.canBeModified) && !overrideFixed) {
                    return { success: false };
                }

                let desiredValue = numberFromDesiredValue(
                    desiredStateVariableValues.value,
                    dependencyValues.valueOnNaN,
                );

                if (!dependencyValues.singleNumberOrStringChild) {
                    // invert only if have just a single math child
                    if (dependencyValues.singleMathChild) {
                        return {
                            success: true,
                            instructions: [
                                {
                                    setDependency: "allChildren",
                                    desiredValue:
                                        numberToMathExpression(desiredValue),
                                    childIndex: 0,
                                    variableIndex: 0,
                                },
                            ],
                        };
                    } else if (
                        dependencyValues.convertBoolean &&
                        dependencyValues.allChildren.length === 1 &&
                        componentInfoObjects.isInheritedComponentType({
                            inheritedComponentType:
                                dependencyValues.allChildren[0].componentType,
                            baseComponentType: "boolean",
                        }) &&
                        (desiredValue === 0 || desiredValue === 1)
                    ) {
                        // a boolean read as `1` or `0` (`convertBoolean`),
                        // which is `true` or `false` written back
                        return {
                            success: true,
                            instructions: [
                                {
                                    setDependency: "allChildren",
                                    desiredValue: desiredValue === 1,
                                    childIndex: 0,
                                    variableIndex: 0,
                                },
                            ],
                        };
                    } else {
                        // for any other combination that isn't single number or string,
                        // we can't invert
                        return { success: false };
                    }
                }

                let instructions;

                if (dependencyValues.textChild.length === 1) {
                    // A number made from a text (`<number extend="$t"/>`,
                    // `<number>$ti</number>`) writes the text of the number
                    // back to it, as a value made from another does (INT-1).
                    // Not a `NaN` (`x` typed into an input bound to it): a
                    // text that isn't a number makes a missing number, not
                    // `NaN` (VAL-5), and would leave the text unreadable to
                    // a number made from it, so the input snaps back.
                    if (
                        typeof desiredValue === "number" &&
                        Number.isNaN(desiredValue)
                    ) {
                        return { success: false };
                    }
                    instructions = [
                        {
                            setDependency: "textChild",
                            desiredValue:
                                numberToMathExpression(desiredValue).toString(),
                            childIndex: 0,
                            variableIndex: 1,
                        },
                    ];
                } else if (dependencyValues.numberChild.length === 0) {
                    if (dependencyValues.stringChild.length === 0) {
                        instructions = [
                            {
                                setEssentialValue: "value",
                                value: plainComplex(
                                    numberToMathExpression(
                                        desiredValue,
                                    ).evaluate_to_constant(),
                                ), // to normalize form
                            },
                        ];
                    } else {
                        // TODO: would it be more efficient to defer setting value of string?
                        instructions = [
                            {
                                setDependency: "stringChild",
                                desiredValue:
                                    numberToMathExpression(
                                        desiredValue,
                                    ).toString(),
                                childIndex: 0,
                                variableIndex: 0,
                            },
                        ];
                    }
                } else {
                    instructions = [
                        {
                            setDependency: "numberChild",
                            desiredValue: desiredValue,
                            childIndex: 0,
                            variableIndex: 0,
                        },
                    ];
                }

                return {
                    success: true,
                    instructions,
                };
            },
        };

        // a value instead of a blank, when `valueOnBlank` is given (D88)
        if (this.takesValueOnBlank) {
            stateVariableDefinitions.value = withValueOnBlank(
                stateVariableDefinitions.value,
            );
        }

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
                displaySmallAsZero: {
                    dependencyType: "stateVariable",
                    variableName: "displaySmallAsZero",
                },
                displayDecimals: {
                    dependencyType: "stateVariable",
                    variableName: "displayDecimals",
                },
            }),
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        valueForDisplay:
                            numberValueForDisplay(dependencyValues),
                    },
                };
            },
        };

        stateVariableDefinitions.text = {
            description: "The number rendered as plain text.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            forRenderer: true,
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
            }),
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        text: numberDisplayString({
                            ...dependencyValues,
                            format: "text",
                        }),
                    },
                };
            },
            inverseDefinition({ desiredStateVariableValues }) {
                const desiredNumber = numberFromDesiredText(
                    desiredStateVariableValues.text,
                );
                if (desiredNumber === null) {
                    return { success: false };
                }
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "value",
                            desiredValue: desiredNumber,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.math =
            mathStateVariableFromNumberStateVariable({
                numberVariableName: "value",
                mathVariableName: "math",
                isPublic: true,
            });

        stateVariableDefinitions.math.description =
            "The number's value as a math expression.";

        stateVariableDefinitions.math.shadowingInstructions.addAttributeComponentsShadowingStateVariables =
            returnNumberDisplayAttributeComponentShadowing();

        stateVariableDefinitions.latex = {
            description: "The number rendered as LaTeX.",
            public: true,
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
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        latex: numberDisplayString({
                            ...dependencyValues,
                            format: "latex",
                        }),
                    },
                };
            },
        };

        stateVariableDefinitions.canBeModified = {
            returnDependencies: () => ({
                numberChildModifiable: {
                    dependencyType: "child",
                    childGroups: ["numbers"],
                    variableNames: ["canBeModified"],
                },
                fixed: {
                    dependencyType: "stateVariable",
                    variableName: "fixed",
                },
                singleNumberOrStringChild: {
                    dependencyType: "stateVariable",
                    variableName: "singleNumberOrStringChild",
                },
                singleMathChild: {
                    dependencyType: "stateVariable",
                    variableName: "singleMathChild",
                },
                convertBoolean: {
                    dependencyType: "stateVariable",
                    variableName: "convertBoolean",
                },
                allChildren: {
                    dependencyType: "child",
                    childGroups: [
                        "strings",
                        "numbers",
                        "maths",
                        "texts",
                        "booleans",
                    ],
                },
                booleanChildModifiable: {
                    dependencyType: "child",
                    childGroups: ["booleans"],
                    variableNames: ["canBeModified"],
                    variablesOptional: true,
                },
            }),
            definition: function ({ dependencyValues }) {
                // A boolean read as `1` or `0` (`convertBoolean`) is written
                // back as `true` or `false` (`value`'s inverse).
                const singleBooleanChild =
                    dependencyValues.convertBoolean &&
                    dependencyValues.allChildren.length === 1 &&
                    dependencyValues.booleanChildModifiable.length === 1;
                if (singleBooleanChild) {
                    return {
                        setValue: {
                            canBeModified:
                                !dependencyValues.fixed &&
                                dependencyValues.booleanChildModifiable[0]
                                    .stateValues.canBeModified !== false,
                        },
                    };
                }
                if (
                    dependencyValues.fixed ||
                    !(
                        dependencyValues.singleNumberOrStringChild ||
                        dependencyValues.singleMathChild
                    )
                ) {
                    return { setValue: { canBeModified: false } };
                }

                if (
                    dependencyValues.numberChildModifiable.length === 1 &&
                    !dependencyValues.numberChildModifiable[0].stateValues
                        .canBeModified
                ) {
                    return { setValue: { canBeModified: false } };
                }

                return { setValue: { canBeModified: true } };
            },
        };

        addClickTargetStateVariableDefinition(stateVariableDefinitions);

        return stateVariableDefinitions;
    }

    // returnSerializeInstructions() {
    //   let stringMatches = this.childLogic.returnMatches("atMostOneString");
    //   let skipChildren = stringMatches && stringMatches.length === 1;
    //   if (skipChildren) {
    //     let stateVariables = ["value"];
    //     return { skipChildren, stateVariables };
    //   }
    //   return {};
    // }

    static adapters = [
        {
            stateVariable: "math",
            stateVariablesToShadow: Object.keys(
                returnNumberDisplayStateVariableDefinitions(),
            ),
        },
        "text",
    ];

    async moveNumber({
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

    async numberClicked({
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

    async numberFocused({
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
