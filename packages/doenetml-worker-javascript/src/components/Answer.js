import InlineComponent from "./abstract/InlineComponent";
import { renameStateVariable } from "../utils/stateVariables";
import me from "math-expressions";
import { convertValueToMathExpression } from "@doenet/utils";
import {
    returnSimplifyExpandOnCompareWarning,
    returnStandardAnswerAttributes,
    returnStandardAnswerStateVariableDefinition,
    attemptCountsForEvent,
} from "../utils/answer";
import {
    returnLabelAttributes,
    returnLabelStateVariableDefinitions,
    returnLabelChildIndDefinition,
} from "../utils/label";
import { answerContentType } from "../utils/answerContentType";
import { codedDiagnostic } from "../utils/diagnostics";
import { missingResponseValue } from "./abstract/referenceSlotDefinitions";
import { MISSING_TEXT, textIsBlank } from "../utils/missing";
import {
    childRendersSomething,
    listItemChildVisibilityDependency,
} from "../utils/listItemChild";

/**
 * How far short of 1 a sum of award credits may fall and still count as full
 * credit. Far larger than the round-off of any realistic number of additions,
 * and far smaller than any credit an author would write.
 */
const CREDIT_ROUNDOFF_TOLERANCE = 1e-12;

/**
 * The types of response whose values are math-expressions, with the types
 * that inherit from them (other than a `subsetOfReals`, which inherits from
 * `math` but holds a subset). A response of any other type (a `text`, a
 * `label`, …) is kept as it was submitted.
 */
const MATH_RESPONSE_TYPES = ["math", "point", "vector", "matrix", "angle"];

/**
 * The `set` of `submittedResponses`: an entry written to it, as the value of
 * its type, the one the DoenetML decides (`propertyTypes`, TYPES-2.2). A saved
 * type never decides it (TYPES-2.4), and none is saved.
 *
 * A save holds a math-expression as its tree
 * (`removeFunctionsMathExpressionClass`), so an entry restored from one is a
 * bare tree until it is made a math-expression again here. Anything reading
 * the entry directly — `$ans.submittedResponse` in an expression such as
 * `<feedback condition="$ans.submittedResponse = z">` — needs one. An entry
 * whose type the DoenetML doesn't decide is read as a `math`: no reference
 * reads it (`doenet-e0091`), and it is blank or not as before
 * (`responseIsBlank`). An entry that is not a bare tree, or whose type
 * neither is in `MATH_RESPONSE_TYPES` nor inherits from one of them, is
 * returned unchanged.
 */
function submittedResponseOfItsType(value, context) {
    return responseOfItsType(value, context, "submittedResponses");
}

/**
 * The `set` of `_submittedResponseFields`, as `submittedResponseOfItsType`,
 * with the type of each field slot (ANSWERS-1.2).
 */
function submittedFieldOfItsType(value, context) {
    return responseOfItsType(value, context, "_submittedResponseFields");
}

/**
 * An entry written to the array `variableName` of the `<answer>`
 * `component`, as the value of its type (`submittedResponseOfItsType`). A
 * response of a list type (a `<mathList>`, ANSWERS-1.2) is the list of its
 * entries, each of the list's entry type.
 */
function responseOfItsType(value, { arrayKey, component }, variableName) {
    const atLoad = component.doenetAttributes?.propertyTypes?.[variableName];
    const componentType =
        (typeof atLoad === "string" ? atLoad : atLoad?.[arrayKey]) ?? "math";
    const entryType =
        component.componentInfoObjects.allComponentClasses[componentType]
            ?.listEntryComponentType;
    if (entryType !== undefined) {
        // A value that isn't a list (one saved before ANSWERS-1.2, when a
        // `<choiceInput selectMultiple>` was several responses and a
        // `<mathInput list>` one math) is a list of that one value, so
        // the document loads.
        const entries = Array.isArray(value)
            ? value
            : value === undefined || value === null
              ? []
              : [value];
        return entries.map((entry) =>
            valueOfType(entry, entryType, component.componentInfoObjects),
        );
    }
    return valueOfType(value, componentType, component.componentInfoObjects);
}

/**
 * `value` as a value of `componentType`: a bare tree made a math-expression
 * when the type holds math (`MATH_RESPONSE_TYPES`), else unchanged.
 */
function valueOfType(value, componentType, componentInfoObjects) {
    if (
        Array.isArray(value) &&
        value.some((entry) => entry instanceof me.class)
    ) {
        // a list response, whose type isn't decided
        return value.map((entry) =>
            valueOfType(entry, componentType, componentInfoObjects),
        );
    }
    // only a bare tree is made a math-expression: a `subsetOfReals`, which
    // inherits from `math`, holds a subset, and a save restores it as one
    if (
        typeof value !== "string" &&
        typeof value !== "number" &&
        !Array.isArray(value)
    ) {
        return value;
    }
    const holdsMath = MATH_RESPONSE_TYPES.some((baseComponentType) =>
        componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType,
        }),
    );
    return holdsMath ? convertValueToMathExpression(value) : value;
}

/**
 * What an entry of `variableName` (`submittedResponses`, or its field
 * slots) of the `<answer>` whose state variable is `stateVarObj` holds
 * before anything is submitted: a missing value of the entry's type
 * (TYPES-2.2), an empty list for a response of a list type (ANSWERS-1.2), and the
 * blank `＿` when the type isn't known.
 */
function noSubmittedResponse(stateVarObj, arrayKey, variableName) {
    const component = stateVarObj?.svComponent;
    const atLoad = component?.doenetAttributes?.propertyTypes?.[variableName];
    const componentType =
        typeof atLoad === "string" ? atLoad : atLoad?.[arrayKey];
    if (!componentType || !component?.componentInfoObjects) {
        return "\uFF3F";
    }
    return missingValueOfType(componentType, component.componentInfoObjects);
}

/**
 * The types of `numEntries` responses decided from the DoenetML when the
 * document loaded (`propertyTypes`, `propertyTypesAtLoad.ts`, TYPES-2.2): the
 * one type they share, or the type of each when they are as many as it
 * decided. `undefined` when it decided none, or for another number of them.
 */
function responseTypesAtLoad(atLoad, numEntries) {
    if (typeof atLoad === "string") {
        return Array(numEntries).fill(atLoad);
    }
    if (Array.isArray(atLoad) && atLoad.length === numEntries) {
        return [...atLoad];
    }
    return undefined;
}

/**
 * Whether `response`, one of an `<answer>`'s responses, is wholly blank, as
 * `<isBlank>` tests a value (VALUES-2.5, VALUES-2.4): a math that is `＿` (an
 * input left empty, a response not yet given), a text that is empty or `＿`,
 * a number with no value (`NaN`, as a missing number response is recorded),
 * or a list none of whose entries is given (a `<choiceInput selectMultiple>`
 * with nothing selected). A boolean never is, nor a value holding a blank
 * part (`x + ＿`).
 */
function responseIsBlank(response) {
    if (Array.isArray(response)) {
        return response.every(responseIsBlank);
    }
    if (response instanceof me.class) {
        return response.tree === MISSING_TEXT;
    }
    if (typeof response === "string") {
        return textIsBlank(response);
    }
    if (typeof response === "number") {
        return Number.isNaN(response);
    }
    return false;
}

/**
 * The responses `components` give, in order, as an `<answer>` records them
 * (`responsesWithSources`), with the index of each one's source (ANSWERS-1.2): the
 * component itself, or what a value reference to a whole component (`$mi`)
 * reads; `null` for a reference to a property (`$P.x`), which has none.
 *
 * - A value reference is recorded as the referenced value as it is on the
 *   referent, not what the reference presents (`$n` in a `<math>` is the
 *   number), and a missing value of its type when it has nothing to read.
 *   The value references a reference to a list input or a list made, one
 *   for each entry (`$mi` of a `<mathInput list>`), are one response
 *   holding the list of them.
 * - A component with several values (a `<choiceInput selectMultiple>`, a
 *   `<mathInput list>`, a list) is one response holding the list of them
 *   (ANSWERS-1.2).
 * - A missing component (VALUES-1.2) is one missing value of its type
 *   (TYPES-2.2).
 */
function responsesOfComponents(
    components,
    { componentInfoObjects, typesAtLoad },
) {
    const values = [];
    const sources = [];
    // the responses that are missing (VALUES-1.2), by place
    const missingAt = [];
    const inherits = (componentType, baseComponentType) =>
        componentType !== undefined &&
        componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType,
        });

    for (let ind = 0; ind < components.length; ind++) {
        const component = components[ind];
        const stateValues = component.stateValues;

        if (stateValues.componentTypeAsResponse !== undefined) {
            const referent = stateValues.referentInfo;
            const positionOf = (info) =>
                info?.listEntryPosition ??
                implicitEntryPosition(info, componentInfoObjects);
            if (positionOf(referent) === 1) {
                // the entries of one list, one value reference each
                const entries = [stateValues.valueAsResponse];
                // made by one reference (not `$l[1] $l[2]`, two
                // references, nor the `$l[$v]` of each iteration of a
                // `<repeat>`, written in one place)
                const madeBy = (c) => c?.stateValues.responseMadeBy ?? null;
                const maker = madeBy(component);
                while (
                    maker !== null &&
                    madeBy(components[ind + 1]) === maker &&
                    components[ind + 1]?.stateValues.componentTypeAsResponse !==
                        undefined &&
                    components[ind + 1].stateValues.referentInfo
                        ?.componentIdx === referent.componentIdx &&
                    positionOf(components[ind + 1].stateValues.referentInfo) ===
                        entries.length + 1
                ) {
                    ind++;
                    entries.push(components[ind].stateValues.valueAsResponse);
                }
                if (
                    entries.length === 1 &&
                    referent.entryOfWholeArray &&
                    referent.wholeArrayHoldsOneValue
                ) {
                    // the one value of its referent, read whole (`$ci` of
                    // a `<choiceInput>` selecting one)
                    if (stateValues.valueMissing) {
                        missingAt.push(values.length);
                    }
                    values.push(stateValues.valueAsResponse);
                    sources.push(referent.componentIdx);
                    continue;
                }
                if (
                    entries.length > 1 ||
                    (referent.entryOfWholeArray && !stateValues.valueMissing)
                ) {
                    // A list of one entry, read whole (`$mi` of a
                    // `<mathInput list>` holding one, not `$mi[1]`), is a
                    // list of that one, not the entry.
                    values.push(entries);
                    sources.push(referent.componentIdx);
                    continue;
                }
            }
            if (stateValues.valueMissing) {
                missingAt.push(values.length);
            }
            values.push(stateValues.valueAsResponse);
            sources.push(
                referent?.referencedWholeComponent ||
                    referent?.referencedPrimaryValue
                    ? referent.componentIdx
                    : null,
            );
            continue;
        }

        let ct = stateValues.componentType ?? component.componentType;
        sources.push(component.componentIdx);

        if (stateValues.valueMissing) {
            // A missing component (REFERENCES-1.1), such as
            // `<boolean extend="$nothing"/>`, is recorded as one missing
            // value of its type (TYPES-2.2), as a value reference with
            // nothing to read is: its own, else, with no value, a math for a
            // function and an empty text for anything else.
            const missingType =
                stateValues.value !== undefined ||
                Array.isArray(stateValues.values)
                    ? ct
                    : stateValues.formula instanceof me.class
                      ? "math"
                      : "text";
            missingAt.push(values.length);
            values.push(missingValueOfType(missingType, componentInfoObjects));
            continue;
        }

        if (stateValues.subsetValue !== undefined) {
            // A subset of the reals is recorded as its subset, not as the
            // math it inherits from.
            values.push(stateValues.subsetValue);
        } else if (Array.isArray(stateValues.items)) {
            // a `<mathInput list>`: the list of its entries
            values.push([...stateValues.items]);
        } else if (inherits(component.componentType, "choiceInput")) {
            const selected = stateValues.values ?? [];
            if (stateValues.selectMultiple) {
                values.push([...selected]);
            } else if (selected.length > 0) {
                values.push(selected[0]);
            } else {
                // nothing selected
                missingAt.push(values.length);
                values.push(me.fromAst("\uff3f"));
            }
        } else if (Array.isArray(stateValues.values)) {
            // a list: the list of its entries
            values.push([...stateValues.values]);
        } else if (stateValues.value !== undefined) {
            values.push(stateValues.value);
        } else if (stateValues.formula instanceof me.class) {
            values.push(stateValues.formula);
        } else {
            values.push("");
        }
    }

    // Each response's type is decided from the DoenetML when the document
    // loads (TYPES-2.2, `propertyTypesAtLoad.ts`), and a reference to them
    // makes components of those types (`StateVariableInitializer.ts`); none
    // is worked out here. A missing response is a missing value of the type
    // the DoenetML gives it (TYPES-2.2), which a reference with nothing
    // to read may not know (`$ci` of a `<choiceInput>` with nothing
    // selected).
    const types = responseTypesAtLoad(typesAtLoad, values.length);
    if (types) {
        for (const ind of missingAt) {
            values[ind] = missingValueOfType(types[ind], componentInfoObjects);
        }
    }
    return { values, sources };
}

/**
 * The position of the entry a value reference reads (`referent`, its
 * `referentInfo`), when it reads an entry of the array its referent's value
 * is (`item2` of a `<mathInput list>`, whose value is its `items`): a
 * reference to the whole input made one value reference per entry. From 1;
 * `undefined` for any other.
 */
function implicitEntryPosition(referent, componentInfoObjects) {
    if (!referent?.componentType || !referent.referencedVariable) {
        return undefined;
    }
    const implicit =
        componentInfoObjects.allComponentClasses[referent.componentType]
            ?.variableForImplicitProp;
    const prefixes =
        componentInfoObjects.publicStateVariableInfo[referent.componentType]
            ?.arrayEntryPrefixes ?? {};
    for (const [prefix, entry] of Object.entries(prefixes)) {
        if (
            entry.arrayVariableName === implicit &&
            referent.referencedVariable.startsWith(prefix)
        ) {
            const ending = referent.referencedVariable.slice(prefix.length);
            if (/^[1-9]\d*$/.test(ending)) {
                return Number(ending);
            }
        }
    }
    return undefined;
}

/**
 * A missing value of `componentType` (TYPES-2.2): of a list type (a
 * `<mathList>`), an empty list.
 */
function missingValueOfType(componentType, componentInfoObjects) {
    if (
        componentType &&
        componentInfoObjects.allComponentClasses[componentType]
            ?.listEntryComponentType !== undefined
    ) {
        return [];
    }
    return missingResponseValue(componentType, componentInfoObjects);
}

/**
 * The type of each of `responses`, for the `submitted` event, which a host
 * reads to show them (the editor's responses tab, `formatResponse`): those
 * decided from the DoenetML when the document loaded (TYPES-2.2), one per
 * entry. Where the DoenetML doesn't decide them (no reference may read them,
 * `doenet-e0091`), each is named by the kind of value it holds, only to show
 * it: a math-expression a `math`, else a `text`, `number` or `boolean`.
 */
function responseTypesForEvent(atLoad, responses) {
    const decided = responseTypesAtLoad(atLoad, responses.length);
    if (decided) {
        return decided;
    }
    return responses.map((response) =>
        Array.isArray(response)
            ? response.some((entry) => entry instanceof me.class)
                ? "mathList"
                : "textList"
            : response instanceof me.class
              ? "math"
              : typeof response === "number"
                ? "number"
                : typeof response === "boolean"
                  ? "boolean"
                  : "text",
    );
}

/**
 * The position of the content the `<answer>`'s sugar wraps in an award of its
 * own (`wrapped`), as `{ position, sourceDoc }`, or `{}` when it can't be
 * told: from the first to the last component in it that has a position, or,
 * for text alone, which keeps no position, from the end of the component
 * written before the text to the start of the one written after it.
 *
 * `children` are the answer's children as written, labels and descriptions
 * included, and `previousSibling` and `nextSibling` the components the
 * sugar leaves unwrapped just before and after `wrapped` (not a label, which
 * may be written anywhere, so may come after the text: `<answer>1 and
 * true<label>L</label><booleanInput/></answer>`).
 */
function wrappedContentPosition({
    children,
    previousSibling,
    wrapped,
    nextSibling,
}) {
    function hasPosition(child) {
        return typeof child === "object" && Boolean(child.position);
    }
    const positioned = wrapped.filter(hasPosition);
    if (positioned.length > 0) {
        const first = positioned[0];
        const last = positioned[positioned.length - 1];
        return {
            position: { start: first.position.start, end: last.position.end },
            sourceDoc: first.sourceDoc,
        };
    }
    // The text lies between the unwrapped siblings around it, as written.
    const from =
        previousSibling === undefined ? -1 : children.indexOf(previousSibling);
    const to =
        nextSibling === undefined
            ? children.length
            : children.indexOf(nextSibling);
    if ((previousSibling !== undefined && from === -1) || to === -1) {
        return {};
    }
    const textIndices = [];
    for (let i = from + 1; i < to; i++) {
        if (typeof children[i] === "string" && children[i].trim() !== "") {
            textIndices.push(i);
        }
    }
    if (textIndices.length === 0) {
        return {};
    }
    const previous = children.slice(0, textIndices[0]).findLast(hasPosition);
    const next = children
        .slice(textIndices[textIndices.length - 1] + 1)
        .find(hasPosition);
    if (
        previous &&
        next &&
        previous.sourceDoc === next.sourceDoc &&
        previous.position.end.offset < next.position.start.offset
    ) {
        return {
            position: {
                start: previous.position.end,
                end: next.position.start,
            },
            sourceDoc: previous.sourceDoc,
        };
    }
    return {};
}

export default class Answer extends InlineComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            submitAnswer: this.submitAnswer.bind(this),
        });
    }
    static componentType = "answer";
    // Its children are a set of like things it holds (its awards and inputs), so a
    // `copy` given children adds them after its source's, as a container's
    // does (COPIES-1.10, `copyChildrenReplaceContent` in `Copy.js`).
    static holdsItems = true;

    static componentDocs = {
        summary:
            "Assigns credit to student responses based on matches or logical rules",
        docsSlug: "answer1",
    };
    // Include children that can be added due to sugar
    static additionalSchemaChildren = [
        "math",
        "mathList",
        "number",
        "numberList",
        "text",
        "textList",
        "boolean",
        "booleanList",
        "choice",
    ];

    static renderChildren = true;

    static variableForImplicitProp = "submittedResponses";

    static includeBlankStringChildren = true;
    static removeBlankStringChildrenPostSugar = true;

    static processWhenJustUpdatedForNewComponent = true;

    static createAttributesObject() {
        let attributes = super.createAttributesObject();
        Object.assign(attributes, returnStandardAnswerAttributes());
        // Literal, as a `<choiceInput>`'s is: whether the answer's input is
        // inline decides at load whether a choice of it may hold an input
        // (`doenet-e0100`). A reference there is `doenet-e0090`.
        attributes.inline = {
            createPrimitiveOfType: "boolean",
            createStateVariable: "inline",
            forRenderer: true,
            defaultValue: false,
            public: true,
            highlighted: true,
            description:
                "Whether to render the answer's input inline rather than as a block.",
        };
        attributes.symbolicEquality = {
            createComponentOfType: "boolean",
            createStateVariable: "symbolicEquality",
            defaultValue: false,
            public: true,
            highlighted: true,
            description:
                "Whether comparison uses symbolic equality (rather than numeric evaluation).",
        };
        attributes.forceFullCheckWorkButton = {
            createComponentOfType: "boolean",
            createStateVariable: "forceFullCheckWorkButton",
            forRenderer: true,
            defaultValue: false,
            public: true,
            description:
                "Whether to always render a full-size check-work button.",
        };
        attributes.forceSmallCheckWorkButton = {
            createComponentOfType: "boolean",
            createStateVariable: "forceSmallCheckWorkButton",
            forRenderer: true,
            defaultValue: false,
            public: true,
            description: "Whether to always render a small check-work button.",
        };
        attributes.simplifyOnCompare = {
            createComponentOfType: "text",
            createStateVariable: "simplifyOnCompare",
            defaultValue: "none",
            toLowerCase: true,
            valueForTrue: "full",
            valueForFalse: "none",
            validValues: [
                {
                    value: "none",
                    description:
                        "No simplification is applied before comparing.",
                },
                {
                    value: "full",
                    description:
                        "Fully simplify both expressions before comparing.",
                },
                {
                    value: "numbers",
                    description:
                        "Simplify arithmetic on numbers, such as `1+2`, leaving symbolic structure and functions such as `sin(pi/6)` and `sqrt(4)` unevaluated.",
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
            public: true,
            description:
                "Level of simplification applied to math expressions before comparing them.",
        };
        attributes.expandOnCompare = {
            createComponentOfType: "boolean",
            createStateVariable: "expandOnCompare",
            defaultValue: false,
            public: true,
            description:
                "Whether to expand math expressions before comparing them.",
        };
        attributes.unorderedCompare = {
            createComponentOfType: "boolean",
            createStateVariable: "unorderedCompare",
            defaultValue: false,
            public: true,
            description:
                "Whether order is ignored when comparing list-like responses.",
        };
        attributes.matchByExactPositions = {
            createComponentOfType: "boolean",
            createStateVariable: "matchByExactPositions",
            defaultValue: false,
            public: true,
            description:
                "Whether to match list responses by exact position rather than by content.",
        };
        attributes.numAwardsCredited = {
            createComponentOfType: "integer",
            createStateVariable: "numAwardsCredited",
            defaultValue: 1,
            public: true,
            description:
                "Maximum number of matching awards whose credits are summed.",
        };
        attributes.colorInputsSeparately = {
            createComponentOfType: "boolean",
            createStateVariable: "colorInputsSeparately",
            defaultValue: false,
            public: true,
            description:
                "Attempt to color each input separately based on the awards that reference it, rather than all inputs sharing the same overall credit color.",
        };
        attributes.allowedErrorInNumbers = {
            createComponentOfType: "number",
            createStateVariable: "allowedErrorInNumbers",
            defaultValue: 0,
            public: true,
            description:
                "Maximum allowed numeric error when comparing numbers (relative or absolute).",
        };
        attributes.includeErrorInNumberExponents = {
            createComponentOfType: "boolean",
            createStateVariable: "includeErrorInNumberExponents",
            defaultValue: false,
            public: true,
            description:
                "Whether the allowed numeric error also applies to numbers in exponents.",
        };
        attributes.allowedErrorIsAbsolute = {
            createComponentOfType: "boolean",
            createStateVariable: "allowedErrorIsAbsolute",
            defaultValue: false,
            public: true,
            description:
                "Whether allowedErrorInNumbers is interpreted as an absolute (rather than relative) tolerance.",
        };
        attributes.numSignErrorsMatched = {
            createComponentOfType: "number",
            createStateVariable: "numSignErrorsMatched",
            defaultValue: 0,
            public: true,
            description:
                "Maximum number of sign errors that still count as a match.",
        };
        attributes.numPeriodicSetMatchesRequired = {
            createComponentOfType: "integer",
            createStateVariable: "numPeriodicSetMatchesRequired",
            defaultValue: 3,
            public: true,
            description:
                "Number of consecutive elements of a periodic set required to count as a match.",
        };
        attributes.caseInsensitiveMatch = {
            createComponentOfType: "boolean",
            createStateVariable: "caseInsensitiveMatch",
            defaultValue: false,
            public: true,
            description: "Whether text comparisons ignore letter case.",
        };
        attributes.matchBlanks = {
            createComponentOfType: "boolean",
            createStateVariable: "matchBlanks",
            defaultValue: false,
            public: true,
            description:
                "Whether unfilled blanks in a math expression count as a match.",
        };
        attributes.type = {
            createPrimitiveOfType: "string",
            createStateVariable: "type",
            defaultValue: null,
            toLowerCase: true,
            validValues: [
                {
                    value: "math",
                    description: "Expect a math expression answer.",
                },
                {
                    value: "text",
                    description: "Expect a text answer.",
                },
                {
                    value: "boolean",
                    description: "Expect a boolean answer.",
                },
                {
                    value: "videoWatched",
                    description:
                        "Mark correct when the associated video has been watched.",
                },
            ],
            description:
                "Type of the answer, needed only when neither an input written inside it nor its awards' typed content decides it.",
        };

        // Set by `answerTypesAtLoad.ts`, not by authors: the answer compares
        // a list of maths (ANSWERS-1.8, Doenet/DoenetML#2710), decided from
        // the DoenetML when it loads (TYPES-2.1), so the input its sugar adds
        // is a `<mathInput list>`, and an award's plain text with a comma
        // outside brackets is a `<mathList>` (`Award.js`).
        attributes._listAnswer = {
            createPrimitiveOfType: "boolean",
            excludeFromSchema: true,
        };

        attributes.selectMultiple = {
            createComponentOfType: "boolean",
            createStateVariable: "selectMultiple",
            defaultValue: false,
            public: true,
            description:
                "For choice answers: whether multiple choices may be selected.",
        };
        attributes.shuffleOrder = {
            createPrimitiveOfType: "boolean",
            createStateVariable: "shuffleOrder",
            defaultValue: false,
            public: true,
            description:
                "For choice answers: whether to display choices in randomized order.",
        };
        attributes.preserveLastChoice = {
            createPrimitiveOfType: "boolean",
            createStateVariable: "preserveLastChoice",
            defaultValue: false,
            public: true,
            description:
                "For choice answers: whether the last-rendered choice keeps its position when shuffling.",
        };

        // If `true`, then incorrect choices are disabled after they have been submitted.
        attributes.disableWrongChoices = {
            createComponentOfType: "boolean",
            createStateVariable: "disableWrongChoices",
            defaultValue: false,
            public: true,
            description:
                "Whether incorrect choices are disabled after being submitted.",
        };

        // A list of factors that will multiply the original credit achieved to adjust it based on the number
        // of incorrect attempts submitted.
        // For example, given `<answer creditByAttempt="1 0.7 0.5" />`,
        // a correct answer on the first attempt would get full credit,
        // obtaining the correct answer after one incorrect response would give 70% credit,
        // while getting the correct response after two or more incorrect responses would yield 50% credit.
        attributes.creditByAttempt = {
            createComponentOfType: "numberList",
            createStateVariable: "creditByAttempt",
            defaultValue: [],
            public: true,
            description:
                'Per-attempt credit multipliers (e.g. "1 0.7 0.5" for full/70%/50% on attempts 1/2/3+).',
        };

        attributes.splitSymbols = {
            createComponentOfType: "boolean",
            createStateVariable: "splitSymbols",
            defaultValue: true,
            public: true,
            description:
                "Whether multi-character symbols should be split into a product of single-character variables when parsing.",
        };

        attributes.parseScientificNotation = {
            createComponentOfType: "boolean",
            createStateVariable: "parseScientificNotation",
            defaultValue: false,
            public: true,
            description:
                "Whether to parse expressions like 1e3 as scientific notation.",
        };

        attributes.expanded = {
            createComponentOfType: "boolean",
            createStateVariable: "expanded",
            defaultValue: false,
            public: true,
            description:
                "Whether the answer's submitted-response panel is expanded by default.",
        };

        // TODO: deprecate this attribute. It is currently unused — the
        // renderer reads an accessible description from a `<description>`
        // child, not from this attribute. Once a deprecation mechanism
        // exists, emit an authoring warning when it is used.
        attributes.description = {
            createComponentOfType: "text",
            createStateVariable: "description",
            defaultValue: "",
            public: true,
            forRenderer: true,
            excludeFromSchema: true,
            description: "Currently unused",
        };

        attributes.showPreview = {
            createComponentOfType: "boolean",
            createStateVariable: "showPreview",
            defaultValue: false,
            public: true,
            description:
                "Whether to display a preview of the response as the student types.",
        };

        // Note: video and videoCreditLabel are not used in the component itself, only in the sugar.
        // They are added here so that they will be in the schema.
        attributes.video = {
            createReferences: true,
            description:
                "Reference to a video; when watched, this answer's videoWatched type marks credit.",
        };
        attributes.videoCreditLabel = {
            createComponentOfType: "text",
            description:
                "Label shown next to the credit indicator for a video-watched answer.",
        };

        Object.assign(attributes, returnLabelAttributes());

        return attributes;
    }

    static returnSugarInstructions() {
        let sugarInstructions = super.returnSugarInstructions();

        let addAwardAndPossiblyInput = function ({
            matchedChildren,
            componentAttributes,
            componentInfoObjects,
            nComponents,
            stateIdInfo,
            childrenFromSource,
        }) {
            // if children are strings and macros
            // wrap with award

            // as written, for where the content it wraps is
            const childrenAsWritten = matchedChildren;

            function checkForResponseDescendant(components) {
                for (let component of components) {
                    if (component?.attributes) {
                        for (const attr in component.attributes) {
                            // Matched exactly (NAMES-1.1), also on a composite such
                            // as a copy, which accepts any attribute: one
                            // written in another case was given its spelling
                            // before the core read it (`attribute-name-case.ts`).
                            if (attr === "isResponse") {
                                const attribute = component.attributes[attr];
                                if (attribute.type === "primitive") {
                                    if (attribute.primitive.value) {
                                        return true;
                                    }
                                } else if (attribute.type === "unresolved") {
                                    const children = attribute.children;
                                    if (
                                        children.length === 0 ||
                                        (children.length === 1 &&
                                            typeof children[0] === "string" &&
                                            children[0].toLowerCase() ===
                                                "true")
                                    ) {
                                        return true;
                                    }
                                }
                            }
                        }
                    }

                    if (
                        component.children &&
                        checkForResponseDescendant(component.children)
                    ) {
                        return true;
                    }
                }
                return false;
            }

            /**
             * The children the award `child` holds: for an `<award copy>`
             * whose source the DoenetML gives, its source's and its own
             * (`copiedAwards.ts`); otherwise those written in it.
             */
            function awardChildrenOf(child) {
                return (
                    child.doenetAttributes?.copiedAward?.children ??
                    child.children ??
                    []
                );
            }

            /**
             * Whether `child` is a composite written out (not a reference or
             * a tag made with `copy` or `extend`, which name their type).
             */
            function isWrittenComposite(child) {
                return (
                    typeof child === "object" &&
                    child.componentType !== "_copy" &&
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: child.componentType,
                        baseComponentType: "_composite",
                    }) &&
                    !child.attributes?._createComponentOfType?.primitive
                );
            }

            /**
             * The awards a composite written in the answer holds: those it
             * expands to, written in it, at any depth through composites and
             * the options and cases of a `<select>` or
             * `<conditionalContent>`. A composite's content is shown as if
             * written in its place (PLACEMENT-1.1, #1874), so these are the
             * answer's awards. A `<setup>` shows nothing, so holds none.
             * (`answerTypesAtLoad.ts` reads the same awards, by tag.)
             */
            function awardsInComposite(child) {
                const found = [];
                function visit(components) {
                    for (const c of components) {
                        if (typeof c !== "object") {
                            continue;
                        }
                        if (componentIsSpecifiedType(c, "award")) {
                            found.push(c);
                        } else if (
                            (isWrittenComposite(c) &&
                                !componentIsSpecifiedType(c, "setup")) ||
                            ["option", "case", "else"].some((type) =>
                                componentIsSpecifiedType(c, type),
                            )
                        ) {
                            visit(c.children ?? []);
                        }
                    }
                }
                if (
                    isWrittenComposite(child) &&
                    !componentIsSpecifiedType(child, "setup")
                ) {
                    visit(child.children ?? []);
                }
                return found;
            }

            /**
             * The awards of the answer: each written in it, and each held by
             * a composite written in it.
             */
            function answerAwards(children) {
                return children.flatMap((child) =>
                    componentIsSpecifiedType(child, "award")
                        ? [child]
                        : awardsInComposite(child),
                );
            }

            function addPotentialResponsesToReferenceDescendants(components) {
                for (let component of components) {
                    if (component.componentType === "_copy") {
                        if (!component.attributes) {
                            component.attributes = {};
                        }
                        component.attributes.isPotentialResponse = {
                            type: "unresolved",
                            name: "isPotentialResponse",
                            children: ["true"],
                        };
                    } else if (component.children) {
                        addPotentialResponsesToReferenceDescendants(
                            component.children,
                        );
                    }
                }
            }

            let componentIsSpecifiedType =
                componentInfoObjects.componentIsSpecifiedType;

            let foundMath = false,
                foundText = false,
                foundBoolean = false;
            // a list of maths or numbers compared: the input added takes a
            // list (`<mathInput list>`, LISTS-1.7, ANSWERS-1.8), as a plain one
            // takes one value. Decided at load for the answer's content and
            // awards as written (`_listAnswer`, `answerTypesAtLoad.ts`, which
            // an `<answer copy>` copies); a `<mathList>` or `<numberList>`
            // the sugar sees is still read here, as before.
            let foundMathList = Boolean(componentAttributes._listAnswer?.value);
            const isMathList = (component) =>
                ["mathList", "numberList"].some((tag) =>
                    componentIsSpecifiedType(component, tag),
                );
            let nChoicesFound = 0;
            let definitelyDoNotAddInput = false,
                mayNeedInput = false;
            let foundResponse = false;
            let foundAward = false;

            const descriptionChildren = matchedChildren.filter(
                (child) =>
                    componentIsSpecifiedType(child, "description") ||
                    componentIsSpecifiedType(child, "shortDescription"),
            );
            const labelChildren = matchedChildren.filter((child) =>
                componentIsSpecifiedType(child, "label"),
            );
            const numLabelChildren = labelChildren.length;
            matchedChildren = matchedChildren.filter(
                (child) =>
                    !(
                        componentIsSpecifiedType(child, "label") ||
                        componentIsSpecifiedType(child, "description") ||
                        componentIsSpecifiedType(child, "shortDescription")
                    ),
            );

            // A `<setup>` shows nothing, so it is neither content to wrap in
            // an award nor an award (#1874), wherever it is written. It is
            // set aside, before what is left unwrapped, so that content
            // written on both sides of it is wrapped as one
            // (`<answer>x <setup>…</setup> + $m</answer>`).
            const setupChildren = matchedChildren.filter((child) =>
                componentIsSpecifiedType(child, "setup"),
            );
            matchedChildren = matchedChildren.filter(
                (child) => !componentIsSpecifiedType(child, "setup"),
            );

            // remove beginning and ending blank strings from matchedChildren
            const firstNonBlankInd = matchedChildren.findIndex(
                (child) => typeof child !== "string" || child.trim() !== "",
            );
            const lastNonBlankInd = matchedChildren.findLastIndex(
                (child) => typeof child !== "string" || child.trim() !== "",
            );
            matchedChildren = matchedChildren.slice(
                firstNonBlankInd,
                lastNonBlankInd + 1,
            );

            /**
             * Read the award `award` (written in the answer, or held by a
             * composite written in it) for whether the answer needs an
             * input, and of which type.
             */
            function examineAward(award) {
                foundAward = true;
                // An `<award copy>` is decided as its source written
                // out (COPIES-1.1), from the children it will hold
                // (`copiedAwards.ts`).
                const copiedAward = award.doenetAttributes?.copiedAward;
                if (
                    award.attributes?.referencesAreResponses ||
                    copiedAward?.referencesAreResponses
                ) {
                    foundResponse = true;
                }
                const awardChildren = awardChildrenOf(award);
                if (awardChildren.length > 0) {
                    for (let grandChild of awardChildren) {
                        const contentType =
                            typeof grandChild === "object"
                                ? answerContentType((tag) =>
                                      componentIsSpecifiedType(grandChild, tag),
                                  )
                                : undefined;
                        if (typeof grandChild !== "object") {
                            if (grandChild.trim()) {
                                mayNeedInput = true;
                            }
                        } else if (contentType === "when") {
                            // a condition, which needs no input
                        } else if (contentType === "math") {
                            foundMath = true;
                            mayNeedInput = true;
                            if (isMathList(grandChild)) {
                                foundMathList = true;
                            }
                        } else if (contentType === "text") {
                            foundText = true;
                            mayNeedInput = true;
                        } else if (contentType === "boolean") {
                            foundBoolean = true;
                            mayNeedInput = true;
                        } else if (contentType === "booleanList") {
                            // TODO: what should we do with a booleanList,
                            // as don't have a booleanList input?
                            foundBoolean = true;
                        } else if (
                            componentInfoObjects.isInheritedComponentType({
                                inheritedComponentType:
                                    grandChild.componentType,
                                baseComponentType: "_composite",
                            }) &&
                            !grandChild.attributes?._createComponentOfType
                                ?.primitive
                        ) {
                            mayNeedInput = true;
                        } else if (
                            componentIsSpecifiedType(
                                grandChild,
                                "orbitalDiagram",
                            )
                        ) {
                            // Note: should add componentTypes as create more comparable types in award
                        } else {
                            // could be a component that could adapt into a math/text/boolean
                            mayNeedInput = true;
                        }
                    }
                } else {
                    // No children, or a copy whose source the DoenetML
                    // does not give, so it is not known what it holds.
                    mayNeedInput = true;
                }
            }

            let childIsWrappable = [];
            for (let child of matchedChildren) {
                const contentType =
                    typeof child === "object"
                        ? answerContentType((tag) =>
                              componentIsSpecifiedType(child, tag),
                          )
                        : undefined;
                if (typeof child !== "object") {
                    childIsWrappable.push(true);
                    if (child.trim()) {
                        mayNeedInput = true;
                    }
                } else if (contentType === "math") {
                    childIsWrappable.push(true);
                    mayNeedInput = true;
                    foundMath = true;
                    if (isMathList(child)) {
                        foundMathList = true;
                    }
                } else if (contentType === "text") {
                    childIsWrappable.push(true);
                    foundText = true;
                    mayNeedInput = true;
                } else if (
                    contentType === "boolean" ||
                    contentType === "when"
                ) {
                    // a `<when>` written in the answer is wrapped in an award
                    // as its condition
                    childIsWrappable.push(true);
                    foundBoolean = true;
                    mayNeedInput = true;
                } else if (contentType === "booleanList") {
                    // TODO: what should we do with a booleanList,
                    // as don't have a booleanList input?
                    childIsWrappable.push(true);
                    foundBoolean = true;
                } else if (componentIsSpecifiedType(child, "choice")) {
                    childIsWrappable.push(true);
                    nChoicesFound++;
                } else if (componentIsSpecifiedType(child, "award")) {
                    childIsWrappable.push(false);
                    examineAward(child);
                } else if (awardsInComposite(child).length > 0) {
                    // A composite holding awards expands to them (PLACEMENT-1.1,
                    // #1874): they are the answer's awards, not content.
                    childIsWrappable.push(false);
                    for (const award of awardsInComposite(child)) {
                        examineAward(award);
                    }
                } else if (componentIsSpecifiedType(child, "mathInput")) {
                    childIsWrappable.push(false);
                    foundMath = true;
                    definitelyDoNotAddInput = true;
                } else if (componentIsSpecifiedType(child, "textInput")) {
                    childIsWrappable.push(false);
                    foundText = true;
                    definitelyDoNotAddInput = true;
                } else if (componentIsSpecifiedType(child, "_input")) {
                    childIsWrappable.push(false);
                    definitelyDoNotAddInput = true;
                } else if (
                    componentIsSpecifiedType(child, "considerAsResponses")
                ) {
                    childIsWrappable.push(false);
                    definitelyDoNotAddInput = true;
                } else if (
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: child.componentType,
                        baseComponentType: "_composite",
                    }) &&
                    !child.attributes?._createComponentOfType?.primitive
                ) {
                    // have a composite without specified componentType
                    childIsWrappable.push(true);
                    mayNeedInput = true;
                } else {
                    // wrap anything else as it isn't matched by a child group?
                    childIsWrappable.push(true);
                    mayNeedInput = true;
                }
            }

            // The children written on an `<answer copy>` are sugared beside
            // those it has from its source (`childrenFromSource`): an input
            // from the source is its input, so none is added (#2657 item 9).
            const inputFromSource = childrenFromSource?.find(
                (child) =>
                    typeof child === "object" &&
                    componentIsSpecifiedType(child, "_input"),
            );
            if (inputFromSource) {
                definitelyDoNotAddInput = true;
            }

            if (definitelyDoNotAddInput) {
                foundResponse = true;
            }

            if (nChoicesFound > 0) {
                // remove blank string children
                matchedChildren = matchedChildren.filter(
                    (x) => typeof x !== "string" || x.trim() !== "",
                );
                if (
                    matchedChildren.length !== nChoicesFound ||
                    setupChildren.length > 0
                ) {
                    return { success: false };
                } else {
                    // wrap all choices in a choiceInput
                    let choiceInput = {
                        type: "serialized",
                        componentType: "choiceInput",
                        componentIdx: nComponents++,
                        stateId: stateIdInfo
                            ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                            : undefined,
                        children: [...descriptionChildren, ...matchedChildren],
                        attributes: {},
                        doenetAttributes: {},
                        state: {},
                    };
                    if (componentAttributes.shuffleOrder?.value) {
                        choiceInput.attributes.shuffleOrder = {
                            type: "primitive",
                            name: "shuffleOrder",
                            primitive: { type: "boolean", value: true },
                        };
                    }
                    if (componentAttributes.preserveLastChoice?.value) {
                        choiceInput.attributes.preserveLastChoice = {
                            type: "primitive",
                            name: "preserveLastChoice",
                            primitive: { type: "boolean", value: true },
                        };
                    }
                    return {
                        success: true,
                        newChildren: [...labelChildren, choiceInput],
                        nComponents,
                    };
                }
            }

            if (componentAttributes.handGraded?.value && !foundAward) {
                mayNeedInput = true;
            }

            if (!mayNeedInput && !foundResponse) {
                // recurse to all descendants of awards to see if have a response
                for (const award of answerAwards(matchedChildren)) {
                    const awardChildren = awardChildrenOf(award);
                    if (awardChildren.length > 0) {
                        if (checkForResponseDescendant(awardChildren)) {
                            foundResponse = true;
                            break;
                        }
                    }
                }

                if (!foundResponse) {
                    // definitely have a case where there is not a response
                    // look inside each award and add isPotentialResponse to any reference
                    for (const child of answerAwards(matchedChildren)) {
                        if (child.doenetAttributes?.copiedAward) {
                            // Its references are made from its source's
                            // when it is made, and marked then (`Award.js`).
                            child.attributes ??= {};
                            child.attributes._referencesArePotentialResponses =
                                {
                                    type: "unresolved",
                                    name: "_referencesArePotentialResponses",
                                    children: ["true"],
                                };
                        } else if (componentIsSpecifiedType(child, "award")) {
                            if (child.children?.length > 0) {
                                addPotentialResponsesToReferenceDescendants(
                                    child.children,
                                );
                            }
                        }
                    }
                }
            }

            let childrenToWrap = [],
                childrenToNotWrapBegin = [...labelChildren, ...setupChildren],
                childrenToNotWrapEnd = [];

            if (childIsWrappable.filter((x) => !x).length === 0) {
                childrenToWrap = matchedChildren;
            } else {
                if (!childIsWrappable[0]) {
                    // started with non-wrappable, find first wrappable child
                    let firstWrappableInd = childIsWrappable.indexOf(true);
                    if (firstWrappableInd !== -1) {
                        childrenToNotWrapBegin.push(
                            ...matchedChildren.slice(0, firstWrappableInd),
                        );
                        matchedChildren =
                            matchedChildren.slice(firstWrappableInd);
                        childIsWrappable =
                            childIsWrappable.slice(firstWrappableInd);
                    }
                }

                // now we don't have non-wrappable at the beginning
                // find first non-wrappable ind
                let firstNonWrappableInd = childIsWrappable.indexOf(false);
                if (firstNonWrappableInd === -1) {
                    childrenToWrap = matchedChildren;
                } else {
                    childrenToWrap = matchedChildren.slice(
                        0,
                        firstNonWrappableInd,
                    );
                    childrenToNotWrapEnd =
                        matchedChildren.slice(firstNonWrappableInd);
                }
            }

            // remove any blank string children from beginning or end of children to wrap
            while (
                typeof childrenToWrap[0] === "string" &&
                childrenToWrap[0].trim() === ""
            ) {
                childrenToWrap = childrenToWrap.slice(1);
            }
            let nWrap = childrenToWrap.length;
            while (
                typeof childrenToWrap[nWrap - 1] === "string" &&
                childrenToWrap[nWrap - 1].trim() === ""
            ) {
                childrenToWrap = childrenToWrap.slice(0, nWrap - 1);
                nWrap = childrenToWrap.length;
            }

            let newChildren;
            let type;
            let diagnostics = [];

            if (componentAttributes.type) {
                type = componentAttributes.type.value;
                if (!["math", "text", "boolean"].includes(type)) {
                    if (type.trim().toLowerCase() === "videowatched") {
                        return { success: false };
                    }
                    // A `type` that names no type is reported at load, at
                    // the attribute (`doenet-w0078`, `answerTypesAtLoad.ts`;
                    // ANSWERS-1.3).
                    type = "math";
                }
            } else if (
                inputFromSource &&
                ["textInput", "booleanInput"].some((inputType) =>
                    componentIsSpecifiedType(inputFromSource, inputType),
                )
            ) {
                // An `<answer copy>`'s type is its source's input's (ANSWERS-1.3).
                type = componentIsSpecifiedType(inputFromSource, "textInput")
                    ? "text"
                    : "boolean";
            } else {
                // Only when the type was not decided at load
                // (`answerTypesAtLoad.ts`), which writes it as `type`.
                if (foundMath) {
                    type = "math";
                } else if (foundText) {
                    type = "text";
                } else if (foundBoolean) {
                    // TODO: if have multiple booleans,
                    // it doesn't make sense to wrap in one big boolean.
                    // What is a better solution?
                    type = "boolean";
                } else {
                    type = "math";
                }
            }

            // The awards written on an `<answer copy>` read their plain text
            // as the answer's type, which the copy's own attributes may not
            // carry (#2657 item 9; `_answerType` in `Award.js`).
            const answerTypeForAwards = childrenFromSource
                ? {
                      _answerType: {
                          type: "primitive",
                          name: "_answerType",
                          primitive: { type: "string", value: type },
                      },
                  }
                : {};
            if (childrenFromSource) {
                for (const award of answerAwards(matchedChildren)) {
                    award.attributes = {
                        ...answerTypeForAwards,
                        ...award.attributes,
                    };
                }
            }

            if (childrenToWrap.length === 0) {
                newChildren = [
                    ...childrenToNotWrapBegin,
                    ...childrenToNotWrapEnd,
                ];
            } else {
                let awardChildren = childrenToWrap;
                newChildren = [
                    ...childrenToNotWrapBegin,
                    {
                        type: "serialized",
                        componentType: "award",
                        componentIdx: nComponents++,
                        stateId: stateIdInfo
                            ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                            : undefined,
                        children: awardChildren,
                        attributes: { ...answerTypeForAwards },
                        doenetAttributes: {},
                        state: {},
                        // where the content it wraps is written, so that
                        // what is reported of it is located there rather
                        // than at the whole answer (DIAGNOSTICS-2.4, #2657 item 13)
                        ...wrappedContentPosition({
                            children: childrenAsWritten,
                            // the unwrapped children before it, after the
                            // labels and setups the sugar puts first
                            previousSibling:
                                childrenToNotWrapBegin.length >
                                numLabelChildren + setupChildren.length
                                    ? childrenToNotWrapBegin[
                                          childrenToNotWrapBegin.length - 1
                                      ]
                                    : undefined,
                            wrapped: childrenToWrap,
                            nextSibling: childrenToNotWrapEnd[0],
                        }),
                    },
                    ...childrenToNotWrapEnd,
                ];
            }

            if (mayNeedInput && !definitelyDoNotAddInput) {
                let inputType =
                    type === "math" && foundMathList
                        ? "_mathListInput"
                        : type + "Input";

                newChildren = [
                    {
                        type: "serialized",
                        componentType: inputType,
                        componentIdx: nComponents++,
                        stateId: stateIdInfo
                            ? `${stateIdInfo.prefix}${stateIdInfo.num++}`
                            : undefined,
                        children: descriptionChildren,
                        attributes: {},
                        doenetAttributes: {},
                        state: {},
                    },
                    ...newChildren,
                ];
            } else {
                newChildren = [...descriptionChildren, ...newChildren];
            }

            return {
                success: true,
                newChildren: newChildren,
                diagnostics,
                nComponents,
            };
        };

        sugarInstructions.push({
            replacementFunction: addAwardAndPossiblyInput,
        });

        return sugarInstructions;
    }

    static returnChildGroups() {
        return [
            {
                group: "awards",
                componentTypes: ["award"],
            },
            {
                group: "inputs",
                componentTypes: ["_input"],
            },
            {
                group: "responses",
                componentTypes: ["considerAsResponses"],
            },
            {
                group: "labels",
                componentTypes: ["label"],
            },
            {
                group: "descriptions",
                componentTypes: ["description"],
            },
            {
                group: "shortDescriptions",
                componentTypes: ["shortDescription"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        let stateVariableDefinitions = super.returnStateVariableDefinitions();

        // rename disabled to disabledOriginal
        renameStateVariable({
            stateVariableDefinitions,
            oldName: "disabled",
            newName: "disabledOriginal",
        });

        Object.assign(
            stateVariableDefinitions,
            returnStandardAnswerStateVariableDefinition(),
        );

        Object.assign(
            stateVariableDefinitions,
            returnSimplifyExpandOnCompareWarning(),
        );

        /**
         * <answer> participates in list-item alignment only when its first input child
         * is a non-inline <choiceInput>. In that case, <answer> forwards alignment so
         * the choiceInput can suppress top margin and section numbering top-aligns.
         *
         * For other input configurations (for example inline choiceInput or mathInput),
         * <answer> returns "none" and the section keeps baseline alignment.
         */
        stateVariableDefinitions.renderInlineForListItem = {
            forRenderer: true,
            additionalStateVariablesDefined: [
                { variableName: "listItemInlineAlignment", forRenderer: true },
                { variableName: "childrenToRenderInlineForListItem" },
            ],
            returnDependencies: () => ({
                parentChildrenToRenderInlineForListItem: {
                    dependencyType: "parentStateVariable",
                    variableName: "childrenToRenderInlineForListItem",
                },
                inputChildren: {
                    dependencyType: "child",
                    childGroups: ["inputs"],
                    ...listItemChildVisibilityDependency("inline"),
                },
            }),
            definition({
                dependencyValues,
                componentIdx,
                componentInfoObjects,
            }) {
                const isInParentList = Boolean(
                    dependencyValues.parentChildrenToRenderInlineForListItem
                        ?.map((c) => c.componentIdx)
                        .includes(componentIdx),
                );

                if (!isInParentList) {
                    return {
                        setValue: {
                            renderInlineForListItem: false,
                            listItemInlineAlignment: "none",
                            childrenToRenderInlineForListItem: [],
                        },
                    };
                }

                // Propagate only to the first non-inline choiceInput input child
                // that is on the screen. <answer> itself has no top margin to
                // suppress, so its only job here is to name the child the list
                // item's number lines up with — a hidden `<choiceInput>` is not
                // that child, and claiming it is would align the number against
                // nothing (`childRendersSomething()`, the same test the `<li>`,
                // section, and wrapper links of this chain apply).
                const firstBlockChoiceInput =
                    dependencyValues.inputChildren?.find(
                        (child) =>
                            child.componentType === "choiceInput" &&
                            child.stateValues.inline === false &&
                            childRendersSomething(child, componentInfoObjects),
                    );

                return {
                    setValue: {
                        renderInlineForListItem: false,
                        listItemInlineAlignment: firstBlockChoiceInput
                            ? "flex-start"
                            : "none",
                        childrenToRenderInlineForListItem: firstBlockChoiceInput
                            ? [firstBlockChoiceInput]
                            : [],
                    },
                };
            },
        };

        const labelDefinitions = returnLabelStateVariableDefinitions();
        Object.assign(stateVariableDefinitions, labelDefinitions);
        Object.assign(
            stateVariableDefinitions,
            returnLabelChildIndDefinition(),
        );

        stateVariableDefinitions.haveAwardThatRequiresInput = {
            returnDependencies: () => ({
                awardChildren: {
                    dependencyType: "child",
                    childGroups: ["awards"],
                    variableNames: ["requireInputInAnswer"],
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        haveAwardThatRequiresInput:
                            dependencyValues.awardChildren.some(
                                (x) => x.stateValues.requireInputInAnswer,
                            ),
                    },
                };
            },
        };

        stateVariableDefinitions.allInputChildrenIncludingSugared = {
            returnDependencies: () => ({
                allInputChildrenIncludingSugared: {
                    dependencyType: "child",
                    childGroups: ["inputs"],
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        allInputChildrenIncludingSugared:
                            dependencyValues.allInputChildrenIncludingSugared,
                    },
                };
            },
        };

        stateVariableDefinitions.inputChildren = {
            stateVariablesDeterminingDependencies: [
                "allInputChildrenIncludingSugared",
            ],
            additionalStateVariablesDefined: [
                "inputChildRelativeIndices",
                "skippedFirstInput",
            ],
            forRenderer: true,
            returnDependencies({ stateValues }) {
                let dependencies = {
                    allInputChildrenIncludingSugared: {
                        dependencyType: "stateVariable",
                        variableName: "allInputChildrenIncludingSugared",
                    },
                    haveAwardThatRequiresInput: {
                        dependencyType: "stateVariable",
                        variableName: "haveAwardThatRequiresInput",
                    },
                    handGraded: {
                        dependencyType: "stateVariable",
                        variableName: "handGraded",
                    },
                };

                if (stateValues.allInputChildrenIncludingSugared.length > 0) {
                    dependencies.firstInputFromSugar = {
                        dependencyType: "doenetAttribute",
                        componentIdx:
                            stateValues.allInputChildrenIncludingSugared[0]
                                .componentIdx,
                        attributeName: "createdFromSugar",
                    };
                }

                return dependencies;
            },
            definition({ dependencyValues }) {
                // if have award the requires input,
                // use the input child from sugar if none other exists
                // but if first input is choiceInput, use that anyway

                let inputChildren = [
                    ...dependencyValues.allInputChildrenIncludingSugared,
                ];
                let inputChildRelativeIndices = [
                    ...dependencyValues.allInputChildrenIncludingSugared.keys(),
                ];
                let skippedFirstInput = false;

                let skipFirstSugaredInput =
                    inputChildren[0]?.componentType !== "choiceInput" &&
                    (!(
                        dependencyValues.haveAwardThatRequiresInput ||
                        dependencyValues.handGraded
                    ) ||
                        dependencyValues.allInputChildrenIncludingSugared
                            .length > 1);

                if (
                    skipFirstSugaredInput &&
                    dependencyValues.firstInputFromSugar
                ) {
                    skippedFirstInput = true;
                    inputChildren = inputChildren.slice(1);
                    inputChildRelativeIndices =
                        inputChildRelativeIndices.slice(1);
                }

                return {
                    setValue: {
                        inputChildren,
                        inputChildRelativeIndices,
                        skippedFirstInput,
                    },
                };
            },
        };

        stateVariableDefinitions.haveBlockInputChild = {
            forRenderer: true,
            returnDependencies: () => ({
                allInputChildrenIncludingSugared: {
                    dependencyType: "child",
                    childGroups: ["inputs"],
                    variableNames: ["inline"],
                    variablesOptional: true,
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        haveBlockInputChild:
                            dependencyValues.allInputChildrenIncludingSugared.some(
                                (child) => child.stateValues.inline === false,
                            ),
                    },
                };
            },
        };

        stateVariableDefinitions.descriptionChildInd = {
            forRenderer: true,
            returnDependencies: () => ({
                allChildren: {
                    dependencyType: "child",
                    includeAllChildren: true,
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        descriptionChildInd:
                            dependencyValues.allChildren.findLastIndex(
                                (child) =>
                                    child.componentType === "description",
                            ),
                    },
                };
            },
        };

        stateVariableDefinitions.inputChildIndices = {
            forRenderer: true,
            returnDependencies: () => ({
                allChildren: {
                    dependencyType: "child",
                    includeAllChildren: true,
                },
                skippedFirstInput: {
                    dependencyType: "stateVariable",
                    variableName: "skippedFirstInput",
                },
            }),
            definition({ dependencyValues, componentInfoObjects }) {
                let inputChildIndices = dependencyValues.allChildren
                    .map((child, ind) =>
                        componentInfoObjects.isInheritedComponentType({
                            inheritedComponentType: child.componentType,
                            baseComponentType: "_input",
                        })
                            ? ind
                            : -1,
                    )
                    .filter((ind) => ind !== -1);

                if (dependencyValues.skippedFirstInput) {
                    inputChildIndices = inputChildIndices.slice(1);
                }
                return { setValue: { inputChildIndices } };
            },
        };

        stateVariableDefinitions.childIndicesToRender = {
            returnDependencies: () => ({
                inputChildIndices: {
                    dependencyType: "stateVariable",
                    variableName: "inputChildIndices",
                },
                descriptionChildInd: {
                    dependencyType: "stateVariable",
                    variableName: "descriptionChildInd",
                },
                labelChildInd: {
                    dependencyType: "stateVariable",
                    variableName: "labelChildInd",
                },
            }),
            definition: function ({ dependencyValues }) {
                const childIndicesToRender = [
                    ...dependencyValues.inputChildIndices,
                ];

                if (dependencyValues.descriptionChildInd !== -1) {
                    childIndicesToRender.push(
                        dependencyValues.descriptionChildInd,
                    );
                }
                if (dependencyValues.labelChildInd !== -1) {
                    childIndicesToRender.push(dependencyValues.labelChildInd);
                }

                return {
                    setValue: {
                        childIndicesToRender,
                    },
                };
            },
            markStale: () => ({ updateRenderedChildren: true }),
        };

        stateVariableDefinitions.inputChildrenWithValues = {
            stateVariablesDeterminingDependencies: [
                "inputChildRelativeIndices",
            ],
            forRenderer: true,
            returnDependencies: ({ stateValues }) => ({
                inputChildren: {
                    dependencyType: "child",
                    childGroups: ["inputs"],
                    variableNames: [
                        "valueToRecordOnSubmit",
                        "valueRecordedAtSubmit",
                        "value",
                    ],
                    childIndices: stateValues.inputChildRelativeIndices,
                    variablesOptional: true,
                },
            }),
            definition: function ({ dependencyValues }) {
                return {
                    setValue: {
                        inputChildrenWithValues: dependencyValues.inputChildren,
                    },
                };
            },
        };

        // for award children to find the one input child
        stateVariableDefinitions.inputChildWithValues = {
            returnDependencies: () => ({
                inputChildrenWithValues: {
                    dependencyType: "stateVariable",
                    variableName: "inputChildrenWithValues",
                },
            }),
            definition({ dependencyValues }) {
                let inputChildWithValues = null;
                if (dependencyValues.inputChildrenWithValues.length === 1) {
                    inputChildWithValues =
                        dependencyValues.inputChildrenWithValues[0];
                }
                return { setValue: { inputChildWithValues } };
            },
        };

        // Lightweight structural version of the answer's input list: just
        // component indices, no live values.  Used by Award.referencedInputStateVars
        // so that per-input coloring doesn't become stale every time a user types.
        stateVariableDefinitions.allInputComponentIdxs = {
            stateVariablesDeterminingDependencies: [
                "inputChildRelativeIndices",
            ],
            returnDependencies: ({ stateValues }) => ({
                inputChildren: {
                    dependencyType: "child",
                    childGroups: ["inputs"],
                    childIndices: stateValues.inputChildRelativeIndices,
                },
                inputsForAnswer: {
                    dependencyType: "stateVariable",
                    variableName: "inputsForAnswer",
                },
            }),
            definition({ dependencyValues }) {
                const allInputComponentIdxs = new Set([
                    ...dependencyValues.inputChildren.map(
                        (c) => c.componentIdx,
                    ),
                    ...dependencyValues.inputsForAnswer.map(
                        (c) => c.componentIdx,
                    ),
                ]);
                return {
                    setValue: { allInputComponentIdxs },
                };
            },
        };

        stateVariableDefinitions.inputComponentIdxForLabel = {
            stateVariablesDeterminingDependencies: ["inputChildrenWithValues"],
            additionalStateVariablesDefined: [
                {
                    variableName: "hasAuthoredInputChildrenForLabel",
                },
            ],
            returnDependencies({ stateValues }) {
                const dependencies = {
                    inputChildrenWithValues: {
                        dependencyType: "stateVariable",
                        variableName: "inputChildrenWithValues",
                    },
                };

                for (const [ind, input] of (
                    stateValues.inputChildrenWithValues ?? []
                ).entries()) {
                    dependencies[`inputChildCreatedFromSugar${ind}`] = {
                        dependencyType: "doenetAttribute",
                        componentIdx: input.componentIdx,
                        attributeName: "createdFromSugar",
                    };
                }

                return dependencies;
            },
            definition({ dependencyValues }) {
                const inputChildrenWithValues =
                    dependencyValues.inputChildrenWithValues ?? [];

                let inputComponentIdxForLabel = null;
                let hasAuthoredInputChildrenForLabel = false;

                const inputChildrenCreatedFromSugar =
                    inputChildrenWithValues.map(
                        (_input, ind) =>
                            dependencyValues[
                                `inputChildCreatedFromSugar${ind}`
                            ],
                    );

                hasAuthoredInputChildrenForLabel =
                    inputChildrenCreatedFromSugar.some(
                        (createdFromSugar) => !createdFromSugar,
                    );

                if (
                    inputChildrenWithValues.length === 1 &&
                    inputChildrenCreatedFromSugar[0]
                ) {
                    inputComponentIdxForLabel =
                        inputChildrenWithValues[0].componentIdx;
                }

                return {
                    setValue: {
                        inputComponentIdxForLabel,
                        hasAuthoredInputChildrenForLabel,
                    },
                };
            },
        };

        stateVariableDefinitions.awardInputResponseChildren = {
            returnDependencies: () => ({
                awardInputResponseChildren: {
                    dependencyType: "child",
                    childGroups: ["awards", "inputs", "responses"],
                },
                skippedFirstInput: {
                    dependencyType: "stateVariable",
                    variableName: "skippedFirstInput",
                },
            }),
            definition({ dependencyValues }) {
                let awardInputResponseChildren = [
                    ...dependencyValues.awardInputResponseChildren,
                ];
                if (dependencyValues.skippedFirstInput) {
                    awardInputResponseChildren =
                        awardInputResponseChildren.slice(1);
                }
                return {
                    setValue: { awardInputResponseChildren },
                };
            },
        };

        stateVariableDefinitions.inputsForAnswer = {
            returnDependencies: () => ({
                inputsReferencing: {
                    dependencyType: "componentsReferencingAttribute",
                    attributeName: "forAnswer",
                },
                inputChildren: {
                    dependencyType: "stateVariable",
                    variableName: "inputChildrenWithValues",
                },
            }),
            definition({ dependencyValues }) {
                const inputsForAnswer = [];

                if (dependencyValues.inputsReferencing) {
                    // add any inputs that reference this answer
                    // but aren't an input child
                    inputsForAnswer.push(
                        ...dependencyValues.inputsReferencing.filter(
                            (comp) =>
                                !dependencyValues.inputChildren
                                    .map((child) => child.componentIdx)
                                    .includes(comp.componentIdx),
                        ),
                    );
                }

                return { setValue: { inputsForAnswer } };
            },
        };

        stateVariableDefinitions.labelsForAnswer = {
            returnDependencies: () => ({
                labelsReferencing: {
                    dependencyType: "componentsReferencingAttribute",
                    attributeName: "for",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        labelsForAnswer:
                            dependencyValues.labelsReferencing ?? [],
                    },
                };
            },
        };

        stateVariableDefinitions.focused = {
            description:
                "Whether any input within this answer currently has keyboard focus.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "boolean",
            },
            stateVariablesDeterminingDependencies: [
                "inputsForAnswer",
                "inputChildrenWithValues",
            ],
            returnDependencies({ stateValues }) {
                let dependencies = {
                    numInputs: {
                        dependencyType: "value",
                        value: stateValues.inputsForAnswer.length,
                    },
                    numInputChildren: {
                        dependencyType: "value",
                        value: stateValues.inputChildrenWithValues.length,
                    },
                };
                for (const [
                    i,
                    input,
                ] of stateValues.inputsForAnswer.entries()) {
                    dependencies["inputForAnswer" + i] = {
                        dependencyType: "stateVariable",
                        componentIdx: input.componentIdx,
                        variableName: "focused",
                    };
                }

                for (const [
                    i,
                    input,
                ] of stateValues.inputChildrenWithValues.entries()) {
                    dependencies["inputChild" + i] = {
                        dependencyType: "stateVariable",
                        componentIdx: input.componentIdx,
                        variableName: "focused",
                    };
                }
                return dependencies;
            },
            definition({ dependencyValues }) {
                let focused = false;
                for (let i = 0; i < dependencyValues.numInputs; i++) {
                    if (dependencyValues["inputForAnswer" + i]) {
                        focused = true;
                        break;
                    }
                }
                for (let i = 0; i < dependencyValues.numInputChildren; i++) {
                    if (dependencyValues["inputChild" + i]) {
                        focused = true;
                        break;
                    }
                }
                return { setValue: { focused } };
            },
        };

        // The responses, in order, each with the component it comes from
        // (its source, ANSWERS-1.2), as the answer reads them from its inputs, its
        // awards and its `<considerAsResponses>`. A component with several
        // values (a `<choiceInput selectMultiple>`, a `<mathInput list>`, a
        // list) is one response holding a list of them, not several
        // responses (ANSWERS-1.2).
        stateVariableDefinitions.responsesWithSources = {
            additionalStateVariablesDefined: ["usePotentialResponses"],
            stateVariablesDeterminingDependencies: [
                "awardInputResponseChildren",
                "inputsForAnswer",
            ],
            returnDependencies({ stateValues, componentInfoObjects }) {
                const inputVariables = [
                    "value",
                    "values",
                    // a `<mathInput list>`'s entries
                    "items",
                    // a `<choiceInput>` selecting several
                    "selectMultiple",
                    "componentType",
                    // a missing input (VALUES-1.2)
                    "valueMissing",
                ];
                let dependencies = {
                    childTypes: {
                        dependencyType: "value",
                        value: stateValues.awardInputResponseChildren.map(
                            (x) => x.componentType,
                        ),
                    },
                    numInputsForAnswer: {
                        dependencyType: "value",
                        value: stateValues.inputsForAnswer.length,
                    },
                    // the types decided when the document loaded (TYPES-2.2)
                    propertyTypes: {
                        dependencyType: "doenetAttribute",
                        attributeName: "propertyTypes",
                    },
                };

                for (let [
                    ind,
                    inputComp,
                ] of stateValues.inputsForAnswer.entries()) {
                    dependencies["inputForAnswer" + ind] = {
                        dependencyType: "multipleStateVariables",
                        componentIdx: inputComp.componentIdx,
                        variableNames: inputVariables,
                        variablesOptional: true,
                    };
                }

                for (let [
                    ind,
                    child,
                ] of stateValues.awardInputResponseChildren.entries()) {
                    if (
                        componentInfoObjects.isInheritedComponentType({
                            inheritedComponentType: child.componentType,
                            baseComponentType: "award",
                        })
                    ) {
                        dependencies["child" + ind] = {
                            dependencyType: "descendant",
                            ancestorIdx: child.componentIdx,
                            componentTypes: ["_base"],
                            variableNames: [
                                "isResponse",
                                "isPotentialResponse",
                                "value",
                                "values",
                                "items",
                                "selectMultiple",
                                "formula",
                                "componentType",
                                // only a value reference (`_ref`) has these
                                "valueAsResponse",
                                "componentTypeAsResponse",
                                "referentInfo",
                                "responseMadeBy",
                                // a missing component (VALUES-1.2)
                                "valueMissing",
                                // a subset of the reals, whose value is this
                                "subsetValue",
                            ],
                            variablesOptional: true,
                            recurseToMatchedChildren: true,
                            includeAttributeChildren: true,
                            includeNonActiveChildren: true,
                            skipOverAdapters: true,
                        };
                    } else if (
                        componentInfoObjects.isInheritedComponentType({
                            inheritedComponentType: child.componentType,
                            baseComponentType: "_input",
                        })
                    ) {
                        dependencies["child" + ind] = {
                            dependencyType: "multipleStateVariables",
                            componentIdx: child.componentIdx,
                            variableNames: inputVariables,
                            variablesOptional: true,
                        };
                    } else {
                        // considerAsResponses
                        dependencies["child" + ind] = {
                            dependencyType: "stateVariable",
                            componentIdx: child.componentIdx,
                            variableName: "childrenAsResponses",
                        };
                    }
                }

                return dependencies;
            },
            definition({ dependencyValues, componentInfoObjects }) {
                const responseComponents = [];
                const potentialComponents = [];

                for (
                    let ind = 0;
                    ind < dependencyValues.numInputsForAnswer;
                    ind++
                ) {
                    const input = dependencyValues["inputForAnswer" + ind];
                    responseComponents.push(input);
                }

                for (let [
                    ind,
                    childType,
                ] of dependencyValues.childTypes.entries()) {
                    if (
                        componentInfoObjects.isInheritedComponentType({
                            inheritedComponentType: childType,
                            baseComponentType: "award",
                        })
                    ) {
                        for (let descendant of dependencyValues[
                            "child" + ind
                        ]) {
                            if (
                                componentInfoObjects.isInheritedComponentType({
                                    inheritedComponentType:
                                        descendant.componentType,
                                    baseComponentType: "_composite",
                                })
                            ) {
                                continue;
                            }
                            if (descendant.stateValues.isResponse) {
                                responseComponents.push(descendant);
                            } else if (
                                descendant.stateValues.isPotentialResponse
                            ) {
                                potentialComponents.push(descendant);
                            }
                        }
                    } else if (
                        componentInfoObjects.isInheritedComponentType({
                            inheritedComponentType: childType,
                            baseComponentType: "_input",
                        })
                    ) {
                        const child = dependencyValues["child" + ind];
                        responseComponents.push(child);
                    } else {
                        // considerAsResponses
                        responseComponents.push(
                            ...dependencyValues["child" + ind],
                        );
                    }
                }

                const usePotentialResponses =
                    responseComponents.length === 0 &&
                    potentialComponents.length > 0;

                const { values, sources } = responsesOfComponents(
                    usePotentialResponses
                        ? potentialComponents
                        : responseComponents,
                    {
                        componentInfoObjects,
                        typesAtLoad:
                            dependencyValues.propertyTypes?.currentResponses,
                    },
                );

                return {
                    setValue: {
                        responsesWithSources: { values, sources },
                        usePotentialResponses,
                    },
                };
            },
        };

        stateVariableDefinitions.numResponses = {
            description:
                "The number of current (unsubmitted) responses from this answer's inputs.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                responsesWithSources: {
                    dependencyType: "stateVariable",
                    variableName: "responsesWithSources",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        numResponses:
                            dependencyValues.responsesWithSources.values.length,
                    },
                };
            },
        };

        // Whether nothing is entered: the answer has responses and every one
        // is wholly blank (`responseIsBlank`). An award with credit then
        // earns none, unless blanks are matched (`Award`, ANSWERS-1.9).
        stateVariableDefinitions.nothingEntered = {
            // Read by an award's credit, so `creditAchievedDependencies`
            // reaches it; it is hashed as the boolean it is, and the
            // responses it is computed from are not followed: changing a
            // response un-submits the answer only when the credit reads that
            // response, or when it changes whether anything is entered.
            recursiveDependencyBoundary: true,
            returnDependencies: () => ({
                responsesWithSources: {
                    dependencyType: "stateVariable",
                    variableName: "responsesWithSources",
                },
            }),
            definition({ dependencyValues }) {
                const responses = dependencyValues.responsesWithSources.values;
                return {
                    setValue: {
                        nothingEntered:
                            responses.length > 0 &&
                            responses.every(responseIsBlank),
                    },
                };
            },
        };

        stateVariableDefinitions.currentResponses = {
            description:
                "The current (unsubmitted) responses from this answer's inputs: a record, whose fields are reached by the path, from the answer, to each response's source (`$a.currentResponses.mi`, `$a.currentResponses.sec1.m`).",
            public: true,
            // the types decided when the document loads (TYPES-2.2, TYPES-2.4,
            // `propertyTypesAtLoad.ts`)
            shadowingInstructions: {
                addAttributeComponentsShadowingStateVariables: {
                    displayDigits: {
                        stateVariableToShadow: "displayDigitsForResponses",
                    },
                },
            },
            isArray: true,
            entryPrefixes: ["currentResponse"],
            returnArraySizeDependencies: () => ({
                numResponses: {
                    dependencyType: "stateVariable",
                    variableName: "numResponses",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numResponses];
            },
            returnArrayDependenciesByKey() {
                return {
                    globalDependencies: {
                        responsesWithSources: {
                            dependencyType: "stateVariable",
                            variableName: "responsesWithSources",
                        },
                    },
                };
            },
            arrayDefinitionByKey({ globalDependencyValues }) {
                return {
                    setValue: {
                        currentResponses: [
                            ...globalDependencyValues.responsesWithSources
                                .values,
                        ],
                    },
                };
            },
        };

        // The one response itself, not an alias of the record's first entry:
        // an index after it selects the entries of its value (NAMES-1.3), as after
        // `submittedResponse`, not a response by position (ANSWERS-1.2).
        stateVariableDefinitions.currentResponse = {
            description:
                "The current (unsubmitted) response, of an answer that has one response.",
            public: true,
            shadowingInstructions: {
                addAttributeComponentsShadowingStateVariables: {
                    displayDigits: {
                        stateVariableToShadow: "displayDigitsForResponses",
                    },
                },
            },
            returnDependencies: () => ({
                currentResponses: {
                    dependencyType: "stateVariable",
                    variableName: "currentResponses",
                },
                propertyTypes: {
                    dependencyType: "doenetAttribute",
                    attributeName: "propertyTypes",
                },
            }),
            definition({ dependencyValues, componentInfoObjects }) {
                if (dependencyValues.currentResponses.length > 0) {
                    return {
                        setValue: {
                            currentResponse:
                                dependencyValues.currentResponses[0],
                        },
                    };
                }
                const atLoad = dependencyValues.propertyTypes?.currentResponse;
                return {
                    setValue: {
                        currentResponse:
                            typeof atLoad === "string"
                                ? missingValueOfType(
                                      atLoad,
                                      componentInfoObjects,
                                  )
                                : "\uFF3F",
                    },
                };
            },
        };

        stateVariableDefinitions.numSubmittedResponses = {
            description:
                "The number of responses from the most recent submission.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            hasEssential: true,
            defaultValue: 0,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    numSubmittedResponses: true,
                },
            }),
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "numSubmittedResponses",
                            value: desiredStateVariableValues.numSubmittedResponses,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.submittedResponses = {
            description:
                "The responses from the most recent submission: a record, whose fields are reached as those of `currentResponses` (`$a.submittedResponses.mi`).",
            public: true,
            // the types decided when the document loads (TYPES-2.2, TYPES-2.4,
            // `propertyTypesAtLoad.ts`)
            shadowingInstructions: {
                addAttributeComponentsShadowingStateVariables: {
                    displayDigits: {
                        stateVariableToShadow: "displayDigitsForResponses",
                    },
                },
            },
            isArray: true,
            allowExtraArrayKeysInInverse: true,
            entryPrefixes: ["submittedResponse"],
            defaultValueByArrayKey(arrayKey) {
                return noSubmittedResponse(
                    this,
                    arrayKey,
                    "submittedResponses",
                );
            },
            hasEssential: true,
            set: submittedResponseOfItsType,
            inverseShadowToSetEntireArray: true,
            doNotCombineInverseArrayInstructions: true,
            returnArraySizeDependencies: () => ({
                numSubmittedResponses: {
                    dependencyType: "stateVariable",
                    variableName: "numSubmittedResponses",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numSubmittedResponses];
            },
            returnArrayDependenciesByKey() {
                let globalDependencies = {
                    numSubmittedResponses: {
                        dependencyType: "stateVariable",
                        variableName: "numSubmittedResponses",
                    },
                };
                return { globalDependencies };
            },
            arrayDefinitionByKey({ globalDependencyValues }) {
                let essentialSubmittedResponses = {};

                for (
                    let ind = 0;
                    ind < globalDependencyValues.numSubmittedResponses;
                    ind++
                ) {
                    // this function doesn't change the values once they set for the first time
                    // (The values will just be changed using the inverse function)
                    essentialSubmittedResponses[ind] = true;
                }

                return {
                    useEssentialOrDefaultValue: {
                        submittedResponses: essentialSubmittedResponses,
                    },
                };
            },
            inverseArrayDefinitionByKey: function ({
                desiredStateVariableValues,
                initialChange,
            }) {
                if (!initialChange) {
                    return { success: false };
                }

                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "numSubmittedResponses",
                            desiredValue:
                                desiredStateVariableValues.submittedResponses
                                    .length,
                        },
                        {
                            setEssentialValue: "submittedResponses",
                            value: [
                                ...desiredStateVariableValues.submittedResponses,
                            ],
                        },
                    ],
                };
            },
        };

        // Not an alias of the entry `submittedResponse1`, which isn't there
        // before the first submission: the response, and before it the
        // blank of its type, as `$a` and the fields of
        // `$a.submittedResponses` are (ANSWERS-1.2). Its type is the response's,
        // decided when the document loads (`propertyTypesAtLoad.ts`).
        stateVariableDefinitions.submittedResponse = {
            description:
                "The response from the most recent submission, of an answer that has one response; blank before the first submission.",
            public: true,
            shadowingInstructions: {
                addAttributeComponentsShadowingStateVariables: {
                    displayDigits: {
                        stateVariableToShadow: "displayDigitsForResponses",
                    },
                },
            },
            returnDependencies: () => ({
                submittedResponses: {
                    dependencyType: "stateVariable",
                    variableName: "submittedResponses",
                },
                propertyTypes: {
                    dependencyType: "doenetAttribute",
                    attributeName: "propertyTypes",
                },
            }),
            definition({ dependencyValues, componentInfoObjects }) {
                if (dependencyValues.submittedResponses.length > 0) {
                    return {
                        setValue: {
                            submittedResponse:
                                dependencyValues.submittedResponses[0],
                        },
                    };
                }
                const atLoad =
                    dependencyValues.propertyTypes?.submittedResponse;
                return {
                    setValue: {
                        submittedResponse:
                            typeof atLoad === "string"
                                ? missingValueOfType(
                                      atLoad,
                                      componentInfoObjects,
                                  )
                                : "\uFF3F",
                    },
                };
            },
        };

        // The paths of the fields of the record of responses the document
        // reads (`$a.submittedResponses.mi`, ANSWERS-1.2), one slot each, decided
        // when the document loaded (`responseRecordAtLoad.ts`): each the
        // path, from the answer, that reaches a response's source.
        stateVariableDefinitions.responseFieldPaths = {
            // and, for a field that is an entry of a response holding a
            // list (`ci[2]`), that entry
            additionalStateVariablesDefined: ["responseFieldEntries"],
            returnDependencies: () => ({
                responseFields: {
                    dependencyType: "doenetAttribute",
                    attributeName: "responseFields",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        responseFieldPaths: (
                            dependencyValues.responseFields ?? []
                        ).map((field) => field.path),
                        responseFieldEntries: (
                            dependencyValues.responseFields ?? []
                        ).map((field) => field.entry ?? null),
                    },
                };
            },
        };

        // The source each field slot's path reaches from the answer now,
        // resolved as a reference written in the answer would be (NAME):
        // its index, or `null` when it names nothing now (an iteration a
        // `<repeat>` doesn't make, a case not shown).
        stateVariableDefinitions.responseFieldSources = {
            stateVariablesDeterminingDependencies: ["responseFieldPaths"],
            returnDependencies({ stateValues }) {
                const dependencies = {};
                for (const [
                    ind,
                    path,
                ] of stateValues.responseFieldPaths.entries()) {
                    dependencies["field" + ind] = {
                        dependencyType: "componentAtPath",
                        path,
                    };
                }
                return dependencies;
            },
            definition({ dependencyValues }) {
                const responseFieldSources = [];
                for (let ind = 0; `field${ind}` in dependencyValues; ind++) {
                    responseFieldSources.push(
                        dependencyValues["field" + ind]?.componentIdx ?? null,
                    );
                }
                return { setValue: { responseFieldSources } };
            },
        };

        // `$a.currentResponses.mi`: the current response whose source is
        // what a field slot's path reaches (ANSWERS-1.2), as the document loaded
        // made the reference read (`responseRecordAtLoad.ts`); a missing
        // value of the field's type when that is none of the responses'
        // sources now. Not for authors, who write the field's path.
        stateVariableDefinitions._currentResponseFields = {
            public: true,
            excludeFromSchema: true,
            shadowingInstructions: {
                addAttributeComponentsShadowingStateVariables: {
                    displayDigits: {
                        stateVariableToShadow: "displayDigitsForResponses",
                    },
                },
            },
            isArray: true,
            entryPrefixes: ["_currentResponseField"],
            returnArraySizeDependencies: () => ({
                responseFieldPaths: {
                    dependencyType: "stateVariable",
                    variableName: "responseFieldPaths",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.responseFieldPaths.length];
            },
            returnArrayDependenciesByKey() {
                return {
                    globalDependencies: {
                        responsesWithSources: {
                            dependencyType: "stateVariable",
                            variableName: "responsesWithSources",
                        },
                        responseFieldSources: {
                            dependencyType: "stateVariable",
                            variableName: "responseFieldSources",
                        },
                        responseFieldEntries: {
                            dependencyType: "stateVariable",
                            variableName: "responseFieldEntries",
                        },
                        propertyTypes: {
                            dependencyType: "doenetAttribute",
                            attributeName: "propertyTypes",
                        },
                    },
                };
            },
            arrayDefinitionByKey({
                globalDependencyValues,
                componentInfoObjects,
            }) {
                const { values, sources } =
                    globalDependencyValues.responsesWithSources;
                const types =
                    globalDependencyValues.propertyTypes
                        ?._currentResponseFields ?? [];
                const _currentResponseFields =
                    globalDependencyValues.responseFieldSources.map(
                        (source, ind) => {
                            const place =
                                source === null ? -1 : sources.indexOf(source);
                            const entry =
                                globalDependencyValues.responseFieldEntries[
                                    ind
                                ];
                            const value =
                                place === -1
                                    ? undefined
                                    : entry === null
                                      ? values[place]
                                      : Array.isArray(values[place])
                                        ? values[place][entry - 1]
                                        : undefined;
                            return value === undefined
                                ? missingValueOfType(
                                      types[ind],
                                      componentInfoObjects,
                                  )
                                : value;
                        },
                    );
                return { setValue: { _currentResponseFields } };
            },
        };

        // `$a.submittedResponses.mi`: each field slot's current response as
        // it was at the most recent submission (ANSWERS-1.2), saved by slot.
        stateVariableDefinitions._submittedResponseFields = {
            public: true,
            excludeFromSchema: true,
            shadowingInstructions: {
                addAttributeComponentsShadowingStateVariables: {
                    displayDigits: {
                        stateVariableToShadow: "displayDigitsForResponses",
                    },
                },
            },
            isArray: true,
            allowExtraArrayKeysInInverse: true,
            entryPrefixes: ["_submittedResponseField"],
            defaultValueByArrayKey(arrayKey) {
                return noSubmittedResponse(
                    this,
                    arrayKey,
                    "_submittedResponseFields",
                );
            },
            hasEssential: true,
            set: submittedFieldOfItsType,
            inverseShadowToSetEntireArray: true,
            doNotCombineInverseArrayInstructions: true,
            returnArraySizeDependencies: () => ({
                responseFieldPaths: {
                    dependencyType: "stateVariable",
                    variableName: "responseFieldPaths",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.responseFieldPaths.length];
            },
            returnArrayDependenciesByKey() {
                return {
                    globalDependencies: {
                        responseFieldPaths: {
                            dependencyType: "stateVariable",
                            variableName: "responseFieldPaths",
                        },
                    },
                };
            },
            arrayDefinitionByKey({ globalDependencyValues }) {
                const essential = {};
                for (
                    let ind = 0;
                    ind < globalDependencyValues.responseFieldPaths.length;
                    ind++
                ) {
                    essential[ind] = true;
                }
                return {
                    useEssentialOrDefaultValue: {
                        _submittedResponseFields: essential,
                    },
                };
            },
            inverseArrayDefinitionByKey({
                desiredStateVariableValues,
                initialChange,
            }) {
                if (!initialChange) {
                    return { success: false };
                }
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "_submittedResponseFields",
                            value: [
                                ...desiredStateVariableValues._submittedResponseFields,
                            ],
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.delegateCheckWork = {
            additionalStateVariablesDefined: [
                "delegateCheckWorkToInput",
                "delegateCheckWorkToAncestor",
            ],
            returnDependencies: () => ({
                inputChildren: {
                    dependencyType: "stateVariable",
                    variableName: "inputChildren",
                },
                ancestorSuppressingAnswerSubmitButtons: {
                    dependencyType: "ancestor",
                    variableNames: ["suppressAnswerSubmitButtons"],
                },
            }),
            definition: function ({ dependencyValues }) {
                let delegateCheckWorkToAncestor = false;
                let delegateCheckWorkToInput = false;
                let delegateCheckWork = false;

                if (
                    dependencyValues.ancestorSuppressingAnswerSubmitButtons
                        ?.stateValues.suppressAnswerSubmitButtons
                ) {
                    delegateCheckWorkToAncestor = delegateCheckWork = true;
                } else if (dependencyValues.inputChildren.length === 1) {
                    delegateCheckWorkToInput = delegateCheckWork = true;
                }
                return {
                    setValue: {
                        delegateCheckWork,
                        delegateCheckWorkToAncestor,
                        delegateCheckWorkToInput,
                    },
                };
            },
        };

        stateVariableDefinitions.showCheckWork = {
            forRenderer: true,
            returnDependencies: () => ({
                delegateCheckWork: {
                    dependencyType: "stateVariable",
                    variableName: "delegateCheckWork",
                },
                suppressCheckWork: {
                    dependencyType: "stateVariable",
                    variableName: "suppressCheckWork",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        showCheckWork:
                            !dependencyValues.delegateCheckWork &&
                            !dependencyValues.suppressCheckWork,
                    },
                };
            },
        };

        stateVariableDefinitions.creditIsReducedByAttempt = {
            forRenderer: true,
            returnDependencies: () => ({
                creditByAttempt: {
                    dependencyType: "stateVariable",
                    variableName: "creditByAttempt",
                },
            }),
            definition({ dependencyValues }) {
                let creditIsReducedByAttempt = false;

                if (dependencyValues.creditByAttempt.length > 0) {
                    creditIsReducedByAttempt =
                        dependencyValues.creditByAttempt.some(
                            (reduction) => reduction < 1,
                        );
                }

                return { setValue: { creditIsReducedByAttempt } };
            },
        };

        stateVariableDefinitions.creditAchievedIfSubmit = {
            additionalStateVariablesDefined: [
                "awardsUsedIfSubmit",
                "awardChildren",
                "inputUsedIfSubmit",
            ],
            stateVariablesDeterminingDependencies: [
                "inputChildRelativeIndices",
            ],
            returnDependencies: ({ stateValues }) => ({
                awardChildren: {
                    dependencyType: "child",
                    childGroups: ["awards"],
                    variableNames: [
                        "credit",
                        "creditAchievedIfSubmit",
                        "fractionSatisfiedIfSubmit",
                    ],
                },
                inputChildren: {
                    dependencyType: "child",
                    childGroups: ["inputs"],
                    variableNames: ["creditAchievedIfSubmit", "value"], // include value so inputs always make dependency values change
                    childIndices: stateValues.inputChildRelativeIndices,
                    variablesOptional: true,
                },
                numAwardsCredited: {
                    dependencyType: "stateVariable",
                    variableName: "numAwardsCredited",
                },
            }),
            definition: function ({ dependencyValues }) {
                let creditAchieved = 0;

                let n = dependencyValues.numAwardsCredited;
                let awardsUsed = Array(n).fill(null);
                let inputUsed = null;

                if (dependencyValues.awardChildren.length === 0) {
                    if (dependencyValues.inputChildren.length === 1) {
                        let inputCredit =
                            dependencyValues.inputChildren[0].stateValues
                                .creditAchievedIfSubmit;
                        // if input has a state variable creditAchievedIfSubmit
                        // that is a non-negative number, use that value
                        if (inputCredit >= 0) {
                            creditAchieved = inputCredit;
                            inputUsed =
                                dependencyValues.inputChildren[0].componentIdx;
                        }
                    }
                } else {
                    // awardsUsed will be component names of first awards
                    // (up to numAwardsCredited)
                    // that give the maximum credit (which will be creditAchieved)
                    // Always process awards if haven't matched an award in case want to
                    // use an award with credit=0 to trigger feedback
                    let awardCredits = Array(n).fill(null);
                    let minimumFromAwardCredits = 0;
                    for (let child of dependencyValues.awardChildren) {
                        let creditFromChild =
                            child.stateValues.creditAchievedIfSubmit;
                        if (
                            creditFromChild > minimumFromAwardCredits ||
                            awardsUsed[n - 1] === null
                        ) {
                            if (
                                child.stateValues.fractionSatisfiedIfSubmit > 0
                            ) {
                                if (awardsUsed[0] === null) {
                                    awardsUsed[0] = child.componentIdx;
                                    awardCredits[0] = creditFromChild;
                                    minimumFromAwardCredits = Math.min(
                                        ...awardCredits,
                                    );
                                } else {
                                    for (let [
                                        ind,
                                        credit,
                                    ] of awardCredits.entries()) {
                                        if (
                                            creditFromChild > credit ||
                                            credit === null
                                        ) {
                                            awardsUsed.splice(
                                                ind,
                                                0,
                                                child.componentIdx,
                                            );
                                            awardsUsed = awardsUsed.slice(0, n);
                                            awardCredits.splice(
                                                ind,
                                                0,
                                                creditFromChild,
                                            );
                                            awardCredits = awardCredits.slice(
                                                0,
                                                n,
                                            );
                                            minimumFromAwardCredits = Math.min(
                                                ...awardCredits,
                                            );
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }

                    const creditSum = awardCredits.reduce((a, c) => a + c, 0);

                    // Credits that should add up to exactly 1, such as six
                    // awards of credit="1/6", can fall short of it by
                    // floating-point round-off. Count a total that close to 1
                    // as full credit.
                    creditAchieved =
                        creditSum > 1 - CREDIT_ROUNDOFF_TOLERANCE
                            ? 1
                            : creditSum;
                }

                // remove any trailing null's in awardsUsed
                let lastNull = awardsUsed.indexOf(null);
                if (lastNull !== -1) {
                    awardsUsed = awardsUsed.slice(0, lastNull);
                }

                return {
                    setValue: {
                        creditAchievedIfSubmit: creditAchieved,
                        awardsUsedIfSubmit: awardsUsed,
                        awardChildren: dependencyValues.awardChildren,
                        inputUsedIfSubmit: inputUsed,
                    },
                };
            },
        };

        // Reactive per-input coloring state: maps "componentIdx/propVariable"
        // keys to a correctness ratio (0–1). It depends primarily on
        // essential award state updated in submitAnswer(), plus each
        // award's referenced-input structure.
        stateVariableDefinitions.creditAchievedPerInput = {
            returnDependencies: () => ({
                awardChildren: {
                    dependencyType: "child",
                    childGroups: ["awards"],
                    variableNames: [
                        "awarded",
                        "creditAchieved",
                        "credit",
                        "referencedInputStateVars",
                    ],
                },
            }),
            definition({ dependencyValues }) {
                const maxCreditByKey = {};
                const actualCreditByKey = {};

                for (const award of dependencyValues.awardChildren) {
                    const referencedInputStateVars =
                        award.stateValues.referencedInputStateVars;
                    const credit = award.stateValues.credit;
                    const awarded = award.stateValues.awarded;
                    const creditAchieved = award.stateValues.creditAchieved;

                    for (const {
                        componentIdx,
                        propVariable,
                    } of referencedInputStateVars) {
                        const key = `${componentIdx}/${propVariable}`;
                        if (
                            maxCreditByKey[key] === undefined ||
                            credit > maxCreditByKey[key]
                        ) {
                            maxCreditByKey[key] = credit;
                        }
                        if (
                            awarded &&
                            (actualCreditByKey[key] === undefined ||
                                creditAchieved > actualCreditByKey[key])
                        ) {
                            actualCreditByKey[key] = creditAchieved;
                        }
                    }
                }

                const creditAchievedPerInput = {};
                for (const key of Object.keys(maxCreditByKey)) {
                    const maxCredit = maxCreditByKey[key];
                    if (maxCredit > 0) {
                        creditAchievedPerInput[key] =
                            (actualCreditByKey[key] ?? 0) / maxCredit;
                    }
                }

                return { setValue: { creditAchievedPerInput } };
            },
        };

        stateVariableDefinitions.numPreviousIncorrectSubmissions = {
            defaultValue: 0,
            hasEssential: true,
            forRenderer: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    numPreviousIncorrectSubmissions: true,
                },
            }),
            inverseDefinition: ({ desiredStateVariableValues }) => ({
                success: true,
                instructions: [
                    {
                        setEssentialValue: "numPreviousIncorrectSubmissions",
                        value: desiredStateVariableValues.numPreviousIncorrectSubmissions,
                    },
                ],
            }),
        };

        stateVariableDefinitions.nextCreditFactor = {
            forRenderer: true,
            returnDependencies: () => ({
                creditByAttempt: {
                    dependencyType: "stateVariable",
                    variableName: "creditByAttempt",
                },
                numIncorrectSubmissions: {
                    dependencyType: "stateVariable",
                    variableName: "numIncorrectSubmissions",
                },
            }),
            definition({ dependencyValues }) {
                let nextCreditFactor = 1;

                if (dependencyValues.creditByAttempt.length > 0) {
                    const factorByAttempt = dependencyValues.creditByAttempt;
                    const effectiveAttempt = Math.min(
                        dependencyValues.numIncorrectSubmissions,
                        factorByAttempt.length - 1,
                    );
                    nextCreditFactor = Math.min(
                        1,
                        Math.max(0, factorByAttempt[effectiveAttempt]),
                    );
                }

                return { setValue: { nextCreditFactor } };
            },
        };

        stateVariableDefinitions.creditFactorUsed = {
            forRenderer: true,
            hasEssential: true,
            defaultValue: 1,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: { creditFactorUsed: true },
            }),
            inverseDefinition: function ({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "creditFactorUsed",
                            value: desiredStateVariableValues.creditFactorUsed,
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.allFeedbacks = {
            returnDependencies: () => ({
                awardChildren: {
                    dependencyType: "child",
                    childGroups: ["awards"],
                    variableNames: ["feedbacks"],
                },
                feedbackComponents: {
                    dependencyType: "descendant",
                    componentTypes: ["_input"],
                    variableNames: ["feedbacks"],
                    variablesOptional: true,
                },
            }),
            definition: function ({ dependencyValues }) {
                let feedbacks = [];

                for (let award of dependencyValues.awardChildren) {
                    feedbacks.push(...award.stateValues.feedbacks);
                }
                for (let feedbackComponent of dependencyValues.feedbackComponents) {
                    if (
                        Array.isArray(feedbackComponent.stateValues.feedbacks)
                    ) {
                        feedbacks.push(
                            ...feedbackComponent.stateValues.feedbacks,
                        );
                    }
                }
                return {
                    setValue: {
                        allFeedbacks: feedbacks,
                    },
                };
            },
        };

        stateVariableDefinitions.numFeedbacks = {
            description:
                "The number of feedback messages produced by matched awards or applicable feedback definitions.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "number",
            },
            returnDependencies: () => ({
                allFeedbacks: {
                    dependencyType: "stateVariable",
                    variableName: "allFeedbacks",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        numFeedbacks: dependencyValues.allFeedbacks.length,
                    },
                    checkForActualChange: { numFeedbacks: true },
                };
            },
        };

        stateVariableDefinitions.feedbacks = {
            description:
                "The feedback messages produced by matched awards or applicable feedback definitions.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "feedback",
            },
            isArray: true,
            entryPrefixes: ["feedback"],
            returnArraySizeDependencies: () => ({
                numFeedbacks: {
                    dependencyType: "stateVariable",
                    variableName: "numFeedbacks",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.numFeedbacks];
            },
            returnArrayDependenciesByKey() {
                let globalDependencies = {
                    allFeedbacks: {
                        dependencyType: "stateVariable",
                        variableName: "allFeedbacks",
                    },
                };

                return { globalDependencies };
            },
            arrayDefinitionByKey({ globalDependencyValues }) {
                // console.log(`array definition by key of function feedbacks`)
                // console.log(globalDependencyValues)

                let feedbacks = {};

                for (
                    let arrayKey = 0;
                    arrayKey < globalDependencyValues.__array_size;
                    arrayKey++
                ) {
                    feedbacks[arrayKey] =
                        globalDependencyValues.allFeedbacks[arrayKey];
                }

                return { setValue: { feedbacks } };
            },
        };

        stateVariableDefinitions.triggerSimplifyExpandOnCompareWarning = {
            // set for renderer so that state variable is always evaluated and the warning will be issued
            forRenderer: true,
            returnDependencies: () => ({
                simplifyExpandOnCompareWarning: {
                    dependencyType: "stateVariable",
                    variableName: "simplifyExpandOnCompareWarning",
                },
                awardChildren: {
                    dependencyType: "child",
                    childGroups: ["awards"],
                    variableNames: ["simplifyExpandOnCompareWarning"],
                },
            }),
            definition: () => ({
                setValue: { triggerSimplifyExpandOnCompareWarning: null },
            }),
        };

        return stateVariableDefinitions;
    }

    async submitAnswer({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
        // Set by `submitAllAnswers` when the container submitting this answer
        // counts the submission against the section-wide attempts.
        usesContainerAttempt = false,
    }) {
        const numAttemptsLeft = await this.stateValues.numAttemptsLeft;
        if (numAttemptsLeft < 1) {
            return;
        }

        const disabled = await this.stateValues.disabled;
        if (disabled) {
            return;
        }

        const unadjustedCreditAchieved =
            await this.stateValues.creditAchievedIfSubmit;
        const creditFactor = await this.stateValues.nextCreditFactor;

        const creditAchieved = (await this.stateValues.handGraded)
            ? 0
            : unadjustedCreditAchieved * creditFactor;

        const awardsUsed = await this.stateValues.awardsUsedIfSubmit;
        const inputUsed = await this.stateValues.inputUsedIfSubmit;

        // request to update credit
        const instructions = [
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "creditAchieved",
                value: creditAchieved,
            },
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "responseHasBeenSubmitted",
                value: true,
            },
        ];

        const inputChildrenWithValues =
            await this.stateValues.inputChildrenWithValues;

        if (inputChildrenWithValues.length === 1) {
            // if have a single input descendant,
            // then will record the current value

            const inputChild = inputChildrenWithValues[0];

            if (
                inputUsed === inputChild.componentIdx &&
                "valueToRecordOnSubmit" in inputChild.stateValues &&
                "valueRecordedAtSubmit" in inputChild.stateValues
            ) {
                instructions.push({
                    updateType: "updateValue",
                    componentIdx: inputChild.componentIdx,
                    stateVariable: "valueRecordedAtSubmit",
                    value: inputChild.stateValues.valueToRecordOnSubmit,
                });
            }
        }

        // add submitted responses to instruction for answer
        const currentResponses = await this.stateValues.currentResponses;

        instructions.push({
            updateType: "updateValue",
            componentIdx: this.componentIdx,
            stateVariable: "submittedResponses",
            value: currentResponses,
        });

        // and the fields of the record the document reads (ANSWERS-1.2)
        const currentFields = await this.stateValues._currentResponseFields;
        if (currentFields.length > 0) {
            instructions.push({
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "_submittedResponseFields",
                value: currentFields,
            });
        }

        // The path of each response's source, from the answer (ANSWERS-1.2):
        // what an author writes after `submittedResponses.` to reach it.
        const { sources } = await this.stateValues.responsesWithSources;
        const responseSources = sources.map((source) =>
            source === null
                ? null
                : this.coreFunctions.fieldPathOfResponseSource({
                      answerIdx: this.componentIdx,
                      sourceIdx: source,
                  }),
        );

        instructions.push({
            updateType: "updateValue",
            componentIdx: this.componentIdx,
            stateVariable: "justSubmitted",
            value: true,
        });

        instructions.push({
            updateType: "updateValue",
            componentIdx: this.componentIdx,
            stateVariable: "creditAchievedDependenciesAtSubmit",
            value: await this.stateValues.creditAchievedDependencies,
        });

        const numSubmissions = (await this.stateValues.numSubmissions) + 1;
        instructions.push({
            updateType: "updateValue",
            componentIdx: this.componentIdx,
            stateVariable: "numSubmissions",
            value: numSubmissions,
        });

        if (unadjustedCreditAchieved < 1) {
            instructions.push({
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "numIncorrectSubmissions",
                value: (await this.stateValues.numIncorrectSubmissions) + 1,
            });
        }

        instructions.push({
            updateType: "updateValue",
            componentIdx: this.componentIdx,
            stateVariable: "numPreviousIncorrectSubmissions",
            value: await this.stateValues.numIncorrectSubmissions,
        });

        instructions.push({
            updateType: "updateValue",
            componentIdx: this.componentIdx,
            stateVariable: "creditFactorUsed",
            value: creditFactor,
        });

        for (const child of await this.stateValues.awardChildren) {
            const awarded = awardsUsed.includes(child.componentIdx);
            instructions.push({
                updateType: "updateValue",
                componentIdx: child.componentIdx,
                stateVariable: "awarded",
                value: awarded,
            });
            instructions.push({
                updateType: "updateValue",
                componentIdx: child.componentIdx,
                stateVariable: "creditAchieved",
                value: child.stateValues.creditAchievedIfSubmit,
            });
            instructions.push({
                updateType: "updateValue",
                componentIdx: child.componentIdx,
                stateVariable: "fractionSatisfied",
                value: child.stateValues.fractionSatisfiedIfSubmit,
            });
        }

        const responseText = [];
        for (const response of currentResponses) {
            if (Array.isArray(response)) {
                // a list response (ANSWERS-1.2)
                responseText.push(
                    response
                        .map((entry) => {
                            try {
                                return entry?.toString?.() ?? String(entry);
                            } catch (e) {
                                return "\uff3f";
                            }
                        })
                        .join(", "),
                );
            } else if (response.toString) {
                try {
                    responseText.push(response.toString());
                } catch (e) {
                    responseText.push("\uff3f");
                }
            } else {
                responseText.push(response);
            }
        }

        instructions.push({
            updateType: "recordItemSubmission",
            componentNumber: await this.stateValues.inComponentNumber,
            submittedComponent: this.componentIdx,
            response: currentResponses,
            responseText,
            creditAchieved,
        });

        // console.log(`submit instructions`);
        // console.log(instructions);

        await this.coreFunctions.performUpdate({
            updateInstructions: instructions,
            actionId,
            sourceInformation,
            skipRendererUpdate: true,
            event: {
                verb: "submitted",
                object: {
                    componentIdx: this.componentIdx,
                    componentType: this.componentType,
                    answerNumber: this.answerNumber,
                    rootName: this.rootName,
                },
                result: {
                    response: currentResponses,
                    responseText,
                    responseSources,
                    componentTypes: responseTypesForEvent(
                        this.doenetAttributes?.propertyTypes?.currentResponses,
                        currentResponses,
                    ),
                    creditAchieved,
                    ...attemptCountsForEvent({
                        numSubmissions,
                        maxNumAttempts: await this.stateValues.maxNumAttempts,
                        numAttemptsLeftBefore: numAttemptsLeft,
                        // Inside a section-wide check work, `numAttemptsLeft`
                        // is the container's, used up only when the container
                        // submits this answer.
                        usesAttempt:
                            !(await this.stateValues
                                .delegateCheckWorkToAncestor) ||
                            usesContainerAttempt,
                    }),
                },
            },
        });

        return await this.coreFunctions.triggerChainedActions({
            componentIdx: this.componentIdx,
            actionId,
            sourceInformation,
            skipRendererUpdate,
        });
    }
}
