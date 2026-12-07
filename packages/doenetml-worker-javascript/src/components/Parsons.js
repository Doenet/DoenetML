import BlockScoredComponent from "./abstract/BlockScoredComponent";
import { combinationAtIndex, permutationAtIndex } from "@doenet/utils";
import { setUpVariantSeedAndRng } from "../utils/variants";
import { codedDiagnostic } from "../utils/diagnostics";
import {
    returnLabelAttributes,
    returnLabelStateVariableDefinitions,
} from "../utils/label";
import { returnLocalizedDefaultStateVariableDefinition } from "../utils/contentLocale";
import {
    returnSubmittedResponsesStateVariableDefinitions,
    submitScoredComponentResponses,
} from "../utils/answer";

/**
 * Compute the credit for an arrangement of blocks: 1 or 0, as grading is
 * all-or-nothing.
 *
 * `solutionIndices` are the 1-based authored indices of the blocks the reader
 * placed in the solution area, top to bottom, and `indents` their levels,
 * aligned with them (a missing entry is level 0): the shape the submission
 * record keeps, so a record is graded again as it stands. `key` is the
 * answer key that
 * {@link buildParsonsKey} makes:
 * - `correctOrder`: the authored indices of the correct blocks, in an order
 *   that earns credit;
 * - `textClasses`, when given, maps each authored index (at `index - 1`) to
 *   its content class: blocks that read the same share a class and are
 *   interchangeable, so two `}` blocks swapped still make the right program.
 *   Without it every block is its own class;
 * - `predecessors`: `null` when `correctOrder` is the only order that earns
 *   credit; otherwise, for each correct block, every block that must come
 *   somewhere before it (the closure of the `dependsOn` relation);
 * - `correctIndents`: `null` when indentation is not graded; otherwise the
 *   level of each correct block, by authored index;
 * - `unsolvable`: true when no arrangement can earn credit (`dependsOn`
 *   lists that form a cycle).
 *
 * Full credit requires a way to match the placed blocks one to one with the
 * correct blocks so that each placed block reads like its match and sits at
 * its match's level, and the matched blocks come in a valid order: in
 * `correctOrder` when there are no `predecessors`, otherwise with no block
 * before one of its predecessors. Every distractor must therefore be left
 * unused (a distractor is in a class of its own unless it reads exactly like
 * a correct block).
 */
export function calculateParsonsCredit({ solutionIndices, indents, key }) {
    const { correctOrder, textClasses, predecessors, correctIndents } = key;
    const numCorrect = correctOrder.length;
    if (key.unsolvable || solutionIndices.length !== numCorrect) {
        return 0;
    }

    // What the reader sees of a block: what it reads and the level it sits at.
    const classOf = (ind) => textClasses?.[ind - 1] ?? ind;
    const placedToken = (ind, position) =>
        `${classOf(ind)}|${correctIndents ? (indents?.[position] ?? 0) : 0}`;
    const correctToken = (ind) =>
        `${classOf(ind)}|${correctIndents ? (correctIndents[ind] ?? 0) : 0}`;

    if (!predecessors) {
        return solutionIndices.every(
            (ind, i) => placedToken(ind, i) === correctToken(correctOrder[i]),
        )
            ? 1
            : 0;
    }

    // Dependency mode: try every way of matching the placed blocks to the
    // correct blocks that read the same, top to bottom, keeping only the
    // matches whose predecessors are already placed. A key with more ways
    // than this search should try is graded by identity instead
    // (`buildParsonsKey`), so the search is small.
    const correctByToken = new Map();
    for (const ind of correctOrder) {
        const token = correctToken(ind);
        if (!correctByToken.has(token)) {
            correctByToken.set(token, []);
        }
        correctByToken.get(token).push(ind);
    }
    const placedTokens = solutionIndices.map((ind, i) => placedToken(ind, i));
    const matched = new Set();

    function matchFrom(position) {
        if (position === numCorrect) {
            return true;
        }
        for (const candidate of correctByToken.get(placedTokens[position]) ??
            []) {
            if (
                matched.has(candidate) ||
                !(predecessors[candidate] ?? []).every((ind) =>
                    matched.has(ind),
                )
            ) {
                continue;
            }
            matched.add(candidate);
            if (matchFrom(position + 1)) {
                return true;
            }
            matched.delete(candidate);
        }
        return false;
    }

    return matchFrom(0) ? 1 : 0;
}

/** The most ways of matching identical lines the grader will search. */
const MAX_IDENTICAL_LINE_MATCHINGS = 5040;

/**
 * A level written as `indent`, read as the grader uses it: a whole number at
 * least 0, or `null` when it is not one.
 */
function validLevel(indent) {
    return Number.isInteger(indent) && indent >= 0 ? indent : null;
}

/**
 * The answer key of a `<parsons>`, for {@link calculateParsonsCredit}, from
 * its blocks (in authored order, each with the `<block>` state variables
 * `componentIdx`, `isDistractor`, `hidden`, `contentKey`, `dependsOnSpecified`,
 * `dependsOnTargets`, `shadowSourceIndices` and `indent`, plus `sourceRange`,
 * `position` and `sourceDoc`) and whether it grades `indentation`.
 *
 * Returns the `key`, whether its `correctOrder` is the only order of the
 * correct blocks that earns credit (`correctOrderIsUnique`), and the
 * `diagnostics` the key gives the author, each `{ code, args, position,
 * sourceDoc }`.
 *
 * With no `dependsOn` on a correct block, the order the correct blocks are
 * written in is the only correct order. With one, only what `dependsOn` says
 * constrains the order. A key that is broken fails strict, never loose: with
 * a reference to anything but a correct block of this `<parsons>` (or text
 * that is not a reference), the one order accepted is the stable
 * topological order of the references that did resolve; with a cycle, no
 * order is accepted (`unsolvable`).
 */
export function buildParsonsKey({ blocks, indentation }) {
    const diagnostics = [];
    // A block is found by its own index, or, in a copy of a `<parsons>`
    // whose `dependsOn` still names the original's blocks, by the index of a
    // block it copies.
    const authoredIndexOf = new Map(
        blocks.map((block, ind) => [block.componentIdx, ind + 1]),
    );
    blocks.forEach((block, ind) => {
        for (const sourceIdx of block.shadowSourceIndices ?? []) {
            if (!authoredIndexOf.has(sourceIdx)) {
                authoredIndexOf.set(sourceIdx, ind + 1);
            }
        }
    });
    const correct = blocks.flatMap((block, ind) =>
        block.isDistractor || block.hidden ? [] : [ind + 1],
    );

    const { blockClasses, distractorsLikeCorrect } =
        computeBlockClasses(blocks);
    // One warning per such distractor, placed on it.
    for (const ind of distractorsLikeCorrect) {
        diagnostics.push({
            code: "doenet-w0232",
            position: blocks[ind - 1].position,
            sourceDoc: blocks[ind - 1].sourceDoc,
        });
    }

    // A level that is not a whole number at least 0 matches no level a
    // reader can set: a broken key fails strict (the author is warned,
    // `maxIndent`).
    const correctIndents = indentation
        ? Object.fromEntries(
              correct.map((ind) => [
                  ind,
                  validLevel(blocks[ind - 1].indent) ?? -1,
              ]),
          )
        : null;

    // `dependsOn` on a distractor says nothing about the solution, which a
    // distractor is not in, so it is ignored, but reported; a hidden block's
    // is ignored with the block.
    blocks.forEach((block, ind) => {
        if (block.isDistractor && !block.hidden && block.dependsOnSpecified) {
            diagnostics.push({
                code: "doenet-w0235",
                args: { reason: "onDistractor", index: ind + 1 },
                position: block.dependsOnTargets[0]?.position,
                sourceDoc: block.dependsOnTargets[0]?.sourceDoc,
            });
        }
    });

    const dependencyMode = correct.some(
        (ind) => blocks[ind - 1].dependsOnSpecified,
    );

    if (!dependencyMode) {
        return {
            key: {
                correctOrder: correct,
                textClasses: blockClasses,
                predecessors: null,
                correctIndents,
            },
            correctOrderIsUnique: true,
            diagnostics,
        };
    }

    let badReference = false;
    const directPredecessors = new Map(correct.map((ind) => [ind, new Set()]));
    for (const ind of correct) {
        for (const target of blocks[ind - 1].dependsOnTargets) {
            const targetIndex =
                target.componentIdx == null
                    ? undefined
                    : authoredIndexOf.get(target.componentIdx);
            const reason =
                targetIndex === undefined
                    ? "other"
                    : blocks[targetIndex - 1].isDistractor
                      ? "distractor"
                      : blocks[targetIndex - 1].hidden
                        ? "hidden"
                        : null;
            if (reason) {
                badReference = true;
                diagnostics.push({
                    code: "doenet-w0235",
                    args: { reason, index: ind },
                    position: target.position,
                    sourceDoc: target.sourceDoc,
                });
            } else {
                directPredecessors.get(ind).add(targetIndex);
            }
        }
    }

    // A stable topological order: of the blocks whose predecessors are all
    // placed, the one written first goes next. It is the order written when
    // every `dependsOn` points back, and a valid order when one points
    // forward. A block that never becomes ready is on a cycle.
    const correctOrder = [];
    const placed = new Set();
    let correctOrderIsUnique = true;
    while (correctOrder.length < correct.length) {
        const ready = correct.filter(
            (ind) =>
                !placed.has(ind) &&
                [...directPredecessors.get(ind)].every((p) => placed.has(p)),
        );
        if (ready.length === 0) {
            break;
        }
        if (ready.length > 1) {
            correctOrderIsUnique = false;
        }
        correctOrder.push(ready[0]);
        placed.add(ready[0]);
    }

    // A cycle: no order keeps every dependency, so none earns credit, as
    // with a level no reader can reach.
    if (correctOrder.length < correct.length) {
        diagnostics.push({ code: "doenet-w0236" });
        return {
            key: {
                correctOrder: [],
                textClasses: blockClasses,
                predecessors: null,
                correctIndents,
                unsolvable: true,
            },
            correctOrderIsUnique: false,
            diagnostics,
        };
    }

    // A bad reference fails strict, never loose: the one order accepted is
    // the stable topological order of the dependencies that did resolve,
    // which keeps every one of them (and is the order written when they
    // all point back).
    if (badReference) {
        return {
            key: {
                correctOrder,
                textClasses: blockClasses,
                predecessors: null,
                correctIndents,
            },
            correctOrderIsUnique: true,
            diagnostics,
        };
    }

    // Every block that must come before each one, in the topological order
    // so a block's predecessors are complete before it is reached.
    const predecessors = {};
    for (const ind of correctOrder) {
        const all = new Set();
        for (const p of directPredecessors.get(ind)) {
            all.add(p);
            for (const q of predecessors[p]) {
                all.add(q);
            }
        }
        predecessors[ind] = [...all].sort((a, b) => a - b);
    }

    // A correct block that nothing constrains may go anywhere, which an
    // author who added one `dependsOn` to a problem may not have meant.
    // `dependsOn=""` says it is meant.
    if (correct.length > 1) {
        const haveDependents = new Set(
            correct.flatMap((ind) => [...directPredecessors.get(ind)]),
        );
        for (const ind of correct) {
            if (
                !blocks[ind - 1].dependsOnSpecified &&
                !haveDependents.has(ind)
            ) {
                diagnostics.push({
                    code: "doenet-w0234",
                    args: { index: ind },
                });
            }
        }
    }

    // Identical lines are matched by trying every assignment, which is
    // bounded here. Past the bound, each block is graded as itself.
    let textClasses = blockClasses;
    const classSizes = new Map();
    for (const ind of correct) {
        const token = `${blockClasses[ind - 1]}|${correctIndents?.[ind] ?? 0}`;
        classSizes.set(token, (classSizes.get(token) ?? 0) + 1);
    }
    let numMatchings = 1;
    for (const size of classSizes.values()) {
        for (let i = 2; i <= size; i++) {
            numMatchings *= i;
        }
    }
    if (numMatchings > MAX_IDENTICAL_LINE_MATCHINGS) {
        textClasses = blocks.map((_, ind) => ind + 1);
        diagnostics.push({
            code: "doenet-w0237",
            args: { max: MAX_IDENTICAL_LINE_MATCHINGS },
        });
    }

    return {
        key: { correctOrder, textClasses, predecessors, correctIndents },
        correctOrderIsUnique,
        diagnostics,
    };
}

/**
 * The content class of every block, by authored index (at `index - 1`), from
 * the blocks' `isDistractor`, `hidden` and `contentKey`, and `sourceRange`,
 * where the block was written. A correct block's class is the smallest
 * authored index among the correct blocks with the same key. A distractor
 * with the same key as a correct block joins that block's class: the reader
 * cannot tell the two apart, so either may be used (and the author is
 * warned, `distractorsLikeCorrect`). Every other block, including a block
 * with no key, is a class of its own.
 *
 * Blocks written once and stamped several times (by a `<repeat>`, say)
 * share their DoenetML and can differ only in values that leave no text,
 * such as the point of a graph, an image's source, or a `<pre>`'s line. So
 * a block whose `sourceRange` it shares with another block takes no key: it
 * is a class of its own, even if the stamped blocks happen to read the same.
 */
export function computeBlockClasses(blocks) {
    const blockClasses = blocks.map((_, ind) => ind + 1);
    const rangeCounts = new Map();
    for (const { sourceRange } of blocks) {
        if (sourceRange != null) {
            rangeCounts.set(
                sourceRange,
                (rangeCounts.get(sourceRange) ?? 0) + 1,
            );
        }
    }
    const keyOf = ({ contentKey, sourceRange }) =>
        sourceRange != null && rangeCounts.get(sourceRange) > 1
            ? null
            : contentKey;
    const classByKey = new Map();
    blocks.forEach((block, ind) => {
        const { isDistractor, hidden } = block;
        const contentKey = keyOf(block);
        if (isDistractor || hidden || contentKey == null) {
            return;
        }
        if (classByKey.has(contentKey)) {
            blockClasses[ind] = classByKey.get(contentKey);
        } else {
            classByKey.set(contentKey, ind + 1);
        }
    });
    const distractorsLikeCorrect = [];
    blocks.forEach((block, ind) => {
        const { isDistractor, hidden } = block;
        const contentKey = keyOf(block);
        if (!isDistractor || hidden || contentKey == null) {
            return;
        }
        if (classByKey.has(contentKey)) {
            blockClasses[ind] = classByKey.get(contentKey);
            distractorsLikeCorrect.push(ind + 1);
        }
    });
    return { blockClasses, distractorsLikeCorrect };
}

/**
 * Whether a parsons shuffles its blocks: the `shuffleOrder` primitive, which
 * unlike `<choiceInput>`'s defaults to true when absent.
 */
function shufflesOrder(serializedComponent) {
    const primitive = serializedComponent.attributes?.shuffleOrder?.primitive;
    return primitive === undefined ? true : Boolean(primitive.value);
}

export default class Parsons extends BlockScoredComponent {
    constructor(args) {
        super(args);

        Object.assign(this.actions, {
            recordVisibilityChange: this.recordVisibilityChange.bind(this),
            submitAnswer: this.submitAnswer.bind(this),
            moveBlock: this.moveBlock.bind(this),
            setIndent: this.setIndent.bind(this),
        });
    }

    static componentType = "parsons";

    // Content, one type with all content (COLL-4, D46; `utils/componentKinds.ts`).

    static isContent = true;

    static componentDocs = {
        summary:
            "A Parsons problem: the reader arranges the correct blocks in order into a solution area and leaves the distractors unused",
    };
    static renderChildren = true;

    static createsVariants = true;

    static createAttributesObject() {
        const attributes = super.createAttributesObject();

        Object.assign(attributes, returnLabelAttributes());

        attributes.shuffleOrder = {
            createPrimitiveOfType: "boolean",
            createStateVariable: "shuffleOrder",
            defaultValue: true,
            public: true,
            highlighted: true,
            description:
                "Whether the unused blocks are displayed in an order randomized per variant.",
        };

        attributes.indentation = {
            createComponentOfType: "boolean",
            createStateVariable: "indentation",
            defaultValue: false,
            public: true,
            forRenderer: true,
            highlighted: true,
            description:
                "Whether the reader also indents the blocks in the solution, and each correct block must sit at the level its `indent` gives.",
        };

        attributes.maxIndent = {
            createComponentOfType: "integer",
            createStateVariable: "specifiedMaxIndent",
            defaultValue: null,
            description:
                "The deepest indentation level a block can be moved to, counting from 0. Defaults to one more than the deepest level a correct block is written at.",
        };

        // The two area headings land on `…PreLocalize` state variables and are
        // re-taken below, where an unspecified attribute is replaced by the
        // default in the document's language. The English `defaultValue`s here
        // are what authors see in the schema; they are never read.
        attributes.solutionLabel = {
            createComponentOfType: "text",
            createStateVariable: "solutionLabelPreLocalize",
            defaultValue: "Solution",
            highlighted: true,
            description:
                "Heading of the area where the reader builds the solution.",
        };
        attributes.unusedLabel = {
            createComponentOfType: "text",
            createStateVariable: "unusedLabelPreLocalize",
            defaultValue: "Unused blocks",
            highlighted: true,
            description:
                "Heading of the area holding the blocks not used in the solution.",
        };

        return attributes;
    }

    static returnChildGroups() {
        return [
            {
                group: "labels",
                componentTypes: ["label"],
            },
            {
                group: "shortDescriptions",
                componentTypes: ["shortDescription"],
            },
            {
                group: "descriptions",
                componentTypes: ["description"],
            },
            {
                group: "statements",
                componentTypes: ["statement"],
            },
            {
                group: "blocks",
                componentTypes: ["block"],
            },
        ];
    }

    static returnStateVariableDefinitions() {
        const stateVariableDefinitions = super.returnStateVariableDefinitions();

        Object.assign(
            stateVariableDefinitions,
            returnLabelStateVariableDefinitions(),
        );

        Object.assign(stateVariableDefinitions, {
            solutionLabel: returnLocalizedDefaultStateVariableDefinition({
                name: "solutionLabel",
                translatedDefault: (t) => t("parsons-solution-label"),
                description:
                    "Heading of the area where the reader builds the solution.",
            }),
            unusedLabel: returnLocalizedDefaultStateVariableDefinition({
                name: "unusedLabel",
                translatedDefault: (t) => t("parsons-unused-label"),
                description:
                    "Heading of the area holding the blocks not used in the solution.",
            }),
        });

        Object.assign(
            stateVariableDefinitions,
            returnSubmittedResponsesStateVariableDefinitions({
                responseComponentType: "integer",
                missingValue: null,
                descriptions: {
                    numSubmittedResponses:
                        "The number of blocks in the most recently submitted solution.",
                    submittedResponses:
                        "The indices of the blocks in the most recently submitted solution, counting from 1, from top to bottom.",
                },
            }),
        );

        // The levels of the submitted blocks, aligned with
        // `submittedResponses`, set with them on each submission. A saved
        // state from before indentation has none, which reads as level 0,
        // what was shown.
        stateVariableDefinitions.submittedIndents = {
            description:
                "The indentation levels of the blocks in the most recently submitted solution, from top to bottom, aligned with `submittedResponses`.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            isArray: true,
            allowExtraArrayKeysInInverse: true,
            entryPrefixes: ["submittedIndent"],
            defaultValueByArrayKey: () => 0,
            hasEssential: true,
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
                return {
                    globalDependencies: {
                        numSubmittedResponses: {
                            dependencyType: "stateVariable",
                            variableName: "numSubmittedResponses",
                        },
                    },
                };
            },
            arrayDefinitionByKey({ globalDependencyValues }) {
                const essentialSubmittedIndents = {};
                for (
                    let ind = 0;
                    ind < globalDependencyValues.numSubmittedResponses;
                    ind++
                ) {
                    essentialSubmittedIndents[ind] = true;
                }
                return {
                    useEssentialOrDefaultValue: {
                        submittedIndents: essentialSubmittedIndents,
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
                            setEssentialValue: "submittedIndents",
                            value: [
                                ...desiredStateVariableValues.submittedIndents,
                            ],
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.shortDescription = {
            description:
                "A short accessibility description of this component; it is read by screen readers but not rendered visually.",
            forRenderer: true,
            public: true,
            shadowingInstructions: {
                createComponentOfType: "text",
            },
            returnDependencies: () => ({
                shortDescriptionChild: {
                    dependencyType: "child",
                    childGroups: ["shortDescriptions"],
                    variableNames: ["text"],
                },
                label: {
                    dependencyType: "stateVariable",
                    variableName: "label",
                },
            }),
            definition({ dependencyValues }) {
                let shortDescription = "";
                const diagnostics = [];

                if (dependencyValues.shortDescriptionChild.length > 0) {
                    const shortDescriptionChild =
                        dependencyValues.shortDescriptionChild[
                            dependencyValues.shortDescriptionChild.length - 1
                        ];
                    shortDescription =
                        shortDescriptionChild.stateValues.text.trim();
                }

                // The reader operates real controls here, so unlike an
                // `<answer>` that only checks a condition, a parsons must be
                // named for a screen reader.
                if (shortDescription === "" && !dependencyValues.label) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "accessibility",
                            level: 1,
                            code: "doenet-a0003",
                            args: { component: "parsons" },
                        }),
                    );
                }

                return {
                    setValue: { shortDescription },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        // One pass over the children gives the renderer where to find the
        // statement, the blocks and the description among `children`, and
        // the core which children to render at all (not the labels).
        stateVariableDefinitions.childIndicesToRender = {
            additionalStateVariablesDefined: [
                { variableName: "statementChildInd", forRenderer: true },
                { variableName: "blockChildIndices" },
                { variableName: "descriptionChildInd", forRenderer: true },
            ],
            returnDependencies: () => ({
                allChildren: {
                    dependencyType: "child",
                    includeAllChildren: true,
                },
            }),
            definition({ dependencyValues }) {
                const types = dependencyValues.allChildren.map(
                    (child) => child.componentType,
                );
                const statementChildInd = types.lastIndexOf("statement");
                const descriptionChildInd = types.lastIndexOf("description");
                const blockChildIndices = types.flatMap((type, ind) =>
                    type === "block" ? [ind] : [],
                );

                const childIndicesToRender = [...blockChildIndices];
                if (statementChildInd !== -1) {
                    childIndicesToRender.unshift(statementChildInd);
                }
                if (descriptionChildInd !== -1) {
                    childIndicesToRender.push(descriptionChildInd);
                }

                return {
                    setValue: {
                        childIndicesToRender,
                        statementChildInd,
                        blockChildIndices,
                        descriptionChildInd,
                    },
                };
            },
            markStale: () => ({ updateRenderedChildren: true }),
        };

        stateVariableDefinitions.numBlocks = {
            description: "The number of `<block>` children.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({
                blockChildren: {
                    dependencyType: "child",
                    childGroups: ["blocks"],
                },
            }),
            definition({ dependencyValues }) {
                const numBlocks = dependencyValues.blockChildren.length;

                const diagnostics = [];
                if (numBlocks === 0) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0227",
                        }),
                    );
                }

                return {
                    setValue: { numBlocks },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.numDistractors = {
            description:
                "The number of `<block>` children marked as distractors.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            returnDependencies: () => ({
                blockChildren: {
                    dependencyType: "child",
                    childGroups: ["blocks"],
                    variableNames: ["isDistractor", "hidden"],
                },
            }),
            definition({ dependencyValues }) {
                const numBlocks = dependencyValues.blockChildren.length;
                const numDistractors = dependencyValues.blockChildren.filter(
                    (block) => block.stateValues.isDistractor,
                ).length;
                const numCorrectShown = dependencyValues.blockChildren.filter(
                    (block) =>
                        !block.stateValues.isDistractor &&
                        !block.stateValues.hidden,
                ).length;

                const diagnostics = [];
                if (numBlocks > 0 && numDistractors === numBlocks) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0226",
                        }),
                    );
                } else if (
                    numBlocks > numDistractors &&
                    numCorrectShown === 0
                ) {
                    // A hidden block is not expected in the solution, so with
                    // every correct block hidden an empty solution earns full
                    // credit. Grading is unchanged; the author is told.
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0253",
                        }),
                    );
                }

                return {
                    setValue: { numDistractors },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        // The answer key, which the renderer must never see: which blocks
        // are correct, which read alike, the orders and levels that earn
        // credit (`buildParsonsKey`).
        stateVariableDefinitions.gradingKey = {
            additionalStateVariablesDefined: [
                {
                    variableName: "correctOrder",
                    description:
                        "The indices of the non-distractor blocks, counting from 1, in an order that earns credit: the order they were written in, unless `dependsOn` allows others, in which case the order that, at each step, takes the block written first among those that may come next.",
                    public: true,
                    shadowingInstructions: {
                        createComponentOfType: "numberList",
                    },
                },
                {
                    variableName: "correctOrderIsUnique",
                    description:
                        "Whether `correctOrder` is the only order of the non-distractor blocks, each block counted as itself, that keeps every dependency. Blocks that read the same can still be swapped when it is true.",
                    public: true,
                    shadowingInstructions: {
                        createComponentOfType: "boolean",
                    },
                },
            ],
            returnDependencies: () => ({
                blockChildren: {
                    dependencyType: "child",
                    childGroups: ["blocks"],
                    variableNames: [
                        "isDistractor",
                        "hidden",
                        "contentKey",
                        "dependsOnSpecified",
                        "dependsOnTargets",
                        "shadowSourceIndices",
                        "indent",
                    ],
                },
                indentation: {
                    dependencyType: "stateVariable",
                    variableName: "indentation",
                },
            }),
            definition({ dependencyValues }) {
                const { key, correctOrderIsUnique, diagnostics } =
                    buildParsonsKey({
                        blocks: dependencyValues.blockChildren.map((block) => ({
                            componentIdx: block.componentIdx,
                            ...block.stateValues,
                            // Where the block was written: blocks stamped
                            // from one template share it and never share a
                            // class (`computeBlockClasses`).
                            sourceRange: block.position
                                ? `${block.sourceDoc ?? 0}:${block.position.start.offset}-${block.position.end.offset}`
                                : null,
                            position: block.position,
                            sourceDoc: block.sourceDoc,
                        })),
                        indentation: dependencyValues.indentation,
                    });

                return {
                    setValue: {
                        gradingKey: key,
                        correctOrder: key.correctOrder,
                        correctOrderIsUnique,
                    },
                    sendDiagnostics: diagnostics.map(
                        ({ code, args, position, sourceDoc }) =>
                            codedDiagnostic({
                                type: "warning",
                                code,
                                ...(args ? { args } : {}),
                                ...(position ? { position, sourceDoc } : {}),
                            }),
                    ),
                };
            },
        };

        // The answer-key warnings (no blocks, all distractors, every correct
        // block hidden, a distractor that reads like a correct block, a
        // broken `dependsOn`, an indentation out of range, a `matchPartial`
        // that does nothing) come from variables the renderer has no use for
        // and must not see: how many blocks are distractors, and which read
        // alike, is part of the key. A renderer-facing variable is evaluated
        // as soon as the document loads, so this one flag, which depends on
        // them, makes their warnings reach the author at once rather than on
        // the first submission, and tells the renderer nothing.
        stateVariableDefinitions.answerKeyChecked = {
            forRenderer: true,
            returnDependencies: () => ({
                numBlocks: {
                    dependencyType: "stateVariable",
                    variableName: "numBlocks",
                },
                numDistractors: {
                    dependencyType: "stateVariable",
                    variableName: "numDistractors",
                },
                gradingKey: {
                    dependencyType: "stateVariable",
                    variableName: "gradingKey",
                },
                indentChecked: {
                    dependencyType: "stateVariable",
                    variableName: "indentChecked",
                },
                matchPartial: {
                    dependencyType: "stateVariable",
                    variableName: "matchPartial",
                },
            }),
            definition({ dependencyValues }) {
                const diagnostics = [];
                // Grading is all-or-nothing: a partly right arrangement
                // earns nothing whatever `matchPartial` says.
                if (dependencyValues.matchPartial) {
                    diagnostics.push(
                        codedDiagnostic({
                            type: "warning",
                            code: "doenet-w0233",
                        }),
                    );
                }
                return {
                    setValue: { answerKeyChecked: true },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        // The deepest level a block can be indented to, and the warnings
        // about the levels the author wrote.
        stateVariableDefinitions.maxIndent = {
            description:
                "The deepest indentation level a block can be moved to, counting from 0: as given, or one more than the deepest level a correct block is written at.",
            public: true,
            forRenderer: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            additionalStateVariablesDefined: ["indentChecked"],
            returnDependencies: () => ({
                specifiedMaxIndent: {
                    dependencyType: "stateVariable",
                    variableName: "specifiedMaxIndent",
                },
                indentation: {
                    dependencyType: "stateVariable",
                    variableName: "indentation",
                },
                blockChildren: {
                    dependencyType: "child",
                    childGroups: ["blocks"],
                    variableNames: [
                        "isDistractor",
                        "hidden",
                        "indent",
                        "indentSpecified",
                    ],
                },
            }),
            definition({ dependencyValues }) {
                const diagnostics = [];
                const blocks = dependencyValues.blockChildren.map(
                    (block) => block.stateValues,
                );

                if (!dependencyValues.indentation) {
                    if (blocks.some((block) => block.indentSpecified)) {
                        diagnostics.push(
                            codedDiagnostic({
                                type: "warning",
                                code: "doenet-w0238",
                            }),
                        );
                    }
                }

                const correctLevels = blocks.flatMap((block) =>
                    block.isDistractor || block.hidden
                        ? []
                        : [validLevel(block.indent) ?? 0],
                );
                const specified = validLevel(
                    dependencyValues.specifiedMaxIndent,
                );
                const maxIndent =
                    specified ?? Math.max(0, ...correctLevels) + 1;

                if (dependencyValues.indentation) {
                    blocks.forEach((block, ind) => {
                        if (
                            block.isDistractor ||
                            block.hidden ||
                            !block.indentSpecified
                        ) {
                            return;
                        }
                        const level = validLevel(block.indent);
                        if (level === null || level > maxIndent) {
                            diagnostics.push(
                                codedDiagnostic({
                                    type: "warning",
                                    code: "doenet-w0239",
                                    args: {
                                        index: ind + 1,
                                        indent: String(block.indent),
                                        maxIndent,
                                    },
                                }),
                            );
                        }
                    });
                }

                return {
                    setValue: { maxIndent, indentChecked: true },
                    sendDiagnostics: diagnostics,
                };
            },
            // `<updateValue>` on `maxIndent` changes it as it would the
            // attribute: a number is rounded, and one that is not a whole
            // number at least 0 once rounded is refused.
            inverseDefinition({ desiredStateVariableValues }) {
                const desired = desiredStateVariableValues.maxIndent;
                const level =
                    typeof desired === "number" && Number.isFinite(desired)
                        ? Math.round(desired)
                        : null;
                if (level === null || level < 0) {
                    return { success: false };
                }
                return {
                    success: true,
                    instructions: [
                        {
                            setDependency: "specifiedMaxIndent",
                            desiredValue: level,
                        },
                    ],
                };
            },
        };

        // A hidden block takes no part: it is not shown, cannot be moved, and
        // is not expected in the solution.
        stateVariableDefinitions.activeBlockIndices = {
            additionalStateVariablesDefined: ["blockTexts"],
            returnDependencies: () => ({
                blockChildren: {
                    dependencyType: "child",
                    childGroups: ["blocks"],
                    variableNames: ["hidden", "text"],
                },
            }),
            definition({ dependencyValues }) {
                const blocks = dependencyValues.blockChildren;
                return {
                    setValue: {
                        activeBlockIndices: blocks.flatMap((block, ind) =>
                            block.stateValues.hidden ? [] : [ind + 1],
                        ),
                        blockTexts: blocks.map(
                            (block) => block.stateValues.text,
                        ),
                    },
                };
            },
        };

        stateVariableDefinitions.blockOrder = {
            description:
                "The indices of the blocks, counting from 1, in the order the unused blocks are displayed for this variant.",
            public: true,
            shadowVariable: true,
            shadowingInstructions: {
                createComponentOfType: "numberList",
            },
            returnDependencies: ({ sharedParameters }) => ({
                numBlocks: {
                    dependencyType: "stateVariable",
                    variableName: "numBlocks",
                },
                shuffleOrder: {
                    dependencyType: "stateVariable",
                    variableName: "shuffleOrder",
                },
                variantSeed: {
                    dependencyType: "value",
                    value: sharedParameters.variantSeed,
                },
                rngClass: {
                    dependencyType: "value",
                    value: sharedParameters.rngClass,
                    doNotProxy: true,
                },
                variants: {
                    dependencyType: "variants",
                },
            }),
            definition({ dependencyValues }) {
                const numBlocks = dependencyValues.numBlocks;
                const blockOrder = [...Array(numBlocks).keys()].map(
                    (x) => x + 1,
                );

                if (!dependencyValues.shuffleOrder) {
                    return { setValue: { blockOrder } };
                }

                const diagnostics = [];

                // if desired indices are specified, use those
                const desiredBlockOrder =
                    dependencyValues.variants?.desiredVariant?.indices;
                if (desiredBlockOrder !== undefined) {
                    if (desiredBlockOrder.length !== numBlocks) {
                        diagnostics.push(
                            codedDiagnostic({
                                type: "info",
                                code: "doenet-i0067",
                            }),
                        );
                    } else {
                        const indices = desiredBlockOrder.map(Number);
                        if (
                            !indices.every(
                                (x) =>
                                    Number.isInteger(x) &&
                                    x >= 1 &&
                                    x <= numBlocks,
                            )
                        ) {
                            diagnostics.push(
                                codedDiagnostic({
                                    type: "info",
                                    code: "doenet-i0007",
                                    args: { component: "parsons" },
                                }),
                            );
                        } else if (new Set(indices).size !== numBlocks) {
                            diagnostics.push(
                                codedDiagnostic({
                                    type: "info",
                                    code: "doenet-i0068",
                                }),
                            );
                        } else {
                            return {
                                setValue: { blockOrder: indices },
                                sendDiagnostics: diagnostics,
                            };
                        }
                    }
                }

                const variantRng = dependencyValues.rngClass(
                    dependencyValues.variantSeed + "co",
                );

                // shuffle order every time get new children
                // https://stackoverflow.com/a/12646864
                for (let i = numBlocks - 1; i > 0; i--) {
                    const rand = variantRng();
                    const j = Math.floor(rand * (i + 1));
                    [blockOrder[i], blockOrder[j]] = [
                        blockOrder[j],
                        blockOrder[i],
                    ];
                }

                return {
                    setValue: { blockOrder },
                    sendDiagnostics: diagnostics,
                };
            },
        };

        stateVariableDefinitions.generatedVariantInfo = {
            additionalStateVariablesDefined: ["isVariantComponent"],
            returnDependencies: ({
                componentInfoObjects,
                sharedParameters,
            }) => ({
                variantSeed: {
                    dependencyType: "value",
                    value: sharedParameters.variantSeed,
                },
                blockOrder: {
                    dependencyType: "stateVariable",
                    variableName: "blockOrder",
                },
                shuffleOrder: {
                    dependencyType: "stateVariable",
                    variableName: "shuffleOrder",
                },
                variantDescendants: {
                    dependencyType: "descendant",
                    componentTypes: Object.keys(
                        componentInfoObjects.componentTypesCreatingVariants,
                    ),
                    variableNames: [
                        "isVariantComponent",
                        "generatedVariantInfo",
                    ],
                    useReplacementsForComposites: true,
                    recurseToMatchedChildren: false,
                    variablesOptional: true,
                    includeNonActiveChildren: true,
                    ignoreReplacementsOfEncounteredComposites: true,
                },
            }),
            definition({ dependencyValues, componentIdx }) {
                const generatedVariantInfo = {
                    seed: dependencyValues.variantSeed,
                    meta: { createdBy: componentIdx },
                };

                if (dependencyValues.shuffleOrder) {
                    generatedVariantInfo.indices = dependencyValues.blockOrder;
                }

                const subvariants = (generatedVariantInfo.subvariants = []);

                for (const descendant of dependencyValues.variantDescendants) {
                    if (descendant.stateValues.isVariantComponent) {
                        subvariants.push(
                            descendant.stateValues.generatedVariantInfo,
                        );
                    } else if (descendant.stateValues.generatedVariantInfo) {
                        subvariants.push(
                            ...descendant.stateValues.generatedVariantInfo
                                .subvariants,
                        );
                    }
                }
                return {
                    setValue: {
                        generatedVariantInfo,
                        isVariantComponent: true,
                    },
                };
            },
        };

        // The reader's arrangement, as written: the authored indices of the
        // blocks in the solution area, top to bottom. This is the one piece of
        // state the reader changes, so it is essential; `solutionIndices`
        // below is the same list with any block that no longer takes part
        // (hidden, or gone) left out.
        stateVariableDefinitions.arrangement = {
            hasEssential: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    arrangement: {
                        get defaultValue() {
                            return [];
                        },
                    },
                },
            }),
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "arrangement",
                            value: [...desiredStateVariableValues.arrangement],
                        },
                    ],
                };
            },
        };

        stateVariableDefinitions.solutionIndices = {
            returnDependencies: () => ({
                arrangement: {
                    dependencyType: "stateVariable",
                    variableName: "arrangement",
                },
                activeBlockIndices: {
                    dependencyType: "stateVariable",
                    variableName: "activeBlockIndices",
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        solutionIndices: dependencyValues.arrangement.filter(
                            (ind) =>
                                dependencyValues.activeBlockIndices.includes(
                                    ind,
                                ),
                        ),
                    },
                };
            },
        };

        // The level of each block in the solution, by authored index, when
        // the reader indents. A block not listed is at level 0, so every
        // block is placed at level 0 and the level a block arrives at says
        // nothing about it, and a saved state from before indentation
        // restores as it was shown. A block returned to the pile loses its
        // entry (`moveBlock`).
        stateVariableDefinitions.indents = {
            hasEssential: true,
            returnDependencies: () => ({}),
            definition: () => ({
                useEssentialOrDefaultValue: {
                    indents: {
                        get defaultValue() {
                            return {};
                        },
                    },
                },
            }),
            inverseDefinition({ desiredStateVariableValues }) {
                return {
                    success: true,
                    instructions: [
                        {
                            setEssentialValue: "indents",
                            value: { ...desiredStateVariableValues.indents },
                        },
                    ],
                };
            },
        };

        // The level of each block in the solution, top to bottom: what the
        // reader sees, so the renderer may know it. All 0 without
        // `indentation`.
        stateVariableDefinitions.solutionLevels = {
            forRenderer: true,
            returnDependencies: () => ({
                solutionIndices: {
                    dependencyType: "stateVariable",
                    variableName: "solutionIndices",
                },
                indents: {
                    dependencyType: "stateVariable",
                    variableName: "indents",
                },
                indentation: {
                    dependencyType: "stateVariable",
                    variableName: "indentation",
                },
                maxIndent: {
                    dependencyType: "stateVariable",
                    variableName: "maxIndent",
                },
            }),
            definition({ dependencyValues }) {
                const { solutionIndices, indents, indentation, maxIndent } =
                    dependencyValues;
                return {
                    setValue: {
                        solutionLevels: solutionIndices.map((ind) =>
                            indentation
                                ? Math.min(
                                      validLevel(indents?.[ind]) ?? 0,
                                      maxIndent,
                                  )
                                : 0,
                        ),
                    },
                };
            },
        };

        stateVariableDefinitions.unusedIndices = {
            returnDependencies: () => ({
                blockOrder: {
                    dependencyType: "stateVariable",
                    variableName: "blockOrder",
                },
                activeBlockIndices: {
                    dependencyType: "stateVariable",
                    variableName: "activeBlockIndices",
                },
                solutionIndices: {
                    dependencyType: "stateVariable",
                    variableName: "solutionIndices",
                },
            }),
            definition({ dependencyValues }) {
                // The pile keeps the variant's order, so a block removed from
                // the solution returns to the slot it started in.
                return {
                    setValue: {
                        unusedIndices: dependencyValues.blockOrder.filter(
                            (ind) =>
                                dependencyValues.activeBlockIndices.includes(
                                    ind,
                                ) &&
                                !dependencyValues.solutionIndices.includes(ind),
                        ),
                    },
                };
            },
        };

        // What the renderer is told about the blocks is in pile slots, never
        // authored indices: slot `s` is the block at position `s` of
        // `blockOrder`, the order the unused blocks are shown in. Slots are
        // therefore what the reader already sees, and sorting by them gives
        // the pile's shuffled order, not the answer. The renderer sends slots
        // back in `moveBlock`, which translates them to authored indices.
        stateVariableDefinitions.solutionSlots = {
            forRenderer: true,
            additionalStateVariablesDefined: [
                { variableName: "unusedSlots", forRenderer: true },
                { variableName: "slotChildIndices", forRenderer: true },
            ],
            returnDependencies: () => ({
                blockOrder: {
                    dependencyType: "stateVariable",
                    variableName: "blockOrder",
                },
                solutionIndices: {
                    dependencyType: "stateVariable",
                    variableName: "solutionIndices",
                },
                unusedIndices: {
                    dependencyType: "stateVariable",
                    variableName: "unusedIndices",
                },
                blockChildIndices: {
                    dependencyType: "stateVariable",
                    variableName: "blockChildIndices",
                },
            }),
            definition({ dependencyValues }) {
                const { blockOrder, blockChildIndices } = dependencyValues;
                const slotOf = (ind) => blockOrder.indexOf(ind) + 1;
                return {
                    setValue: {
                        solutionSlots:
                            dependencyValues.solutionIndices.map(slotOf),
                        unusedSlots: dependencyValues.unusedIndices.map(slotOf),
                        // Where among the rendered children the block in each
                        // slot is.
                        slotChildIndices: blockOrder.map(
                            (ind) => blockChildIndices[ind - 1],
                        ),
                    },
                };
            },
        };

        stateVariableDefinitions.currentResponses = {
            description:
                "The indices of the blocks currently in the solution area, counting from 1, from top to bottom.",
            public: true,
            shadowingInstructions: {
                createComponentOfType: "integer",
            },
            isArray: true,
            entryPrefixes: ["currentResponse"],
            returnArraySizeDependencies: () => ({
                solutionIndices: {
                    dependencyType: "stateVariable",
                    variableName: "solutionIndices",
                },
            }),
            returnArraySize({ dependencyValues }) {
                return [dependencyValues.solutionIndices.length];
            },
            returnArrayDependenciesByKey() {
                return {
                    globalDependencies: {
                        solutionIndices: {
                            dependencyType: "stateVariable",
                            variableName: "solutionIndices",
                        },
                    },
                };
            },
            arrayDefinitionByKey({ globalDependencyValues, arrayKeys }) {
                const currentResponses = {};
                for (const arrayKey of arrayKeys) {
                    currentResponses[arrayKey] =
                        globalDependencyValues.solutionIndices[
                            Number(arrayKey)
                        ];
                }
                return { setValue: { currentResponses } };
            },
        };

        stateVariableDefinitions.creditAchievedIfSubmit = {
            returnDependencies: () => ({
                solutionIndices: {
                    dependencyType: "stateVariable",
                    variableName: "solutionIndices",
                },
                solutionLevels: {
                    dependencyType: "stateVariable",
                    variableName: "solutionLevels",
                },
                gradingKey: {
                    dependencyType: "stateVariable",
                    variableName: "gradingKey",
                },
                numBlocks: {
                    dependencyType: "stateVariable",
                    variableName: "numBlocks",
                },
            }),
            definition({ dependencyValues }) {
                const { solutionIndices, solutionLevels } = dependencyValues;
                // With no blocks there is no problem to get right.
                const creditAchievedIfSubmit =
                    dependencyValues.numBlocks === 0
                        ? 0
                        : calculateParsonsCredit({
                              solutionIndices,
                              indents: solutionLevels,
                              key: dependencyValues.gradingKey,
                          });
                return { setValue: { creditAchievedIfSubmit } };
            },
        };

        stateVariableDefinitions.showCheckWork = {
            forRenderer: true,
            returnDependencies: () => ({
                suppressCheckWork: {
                    dependencyType: "stateVariable",
                    variableName: "suppressCheckWork",
                },
                // A section with `sectionWideCheckWork` submits its answers
                // from one button and asks them to hide their own.
                ancestorSuppressingAnswerSubmitButtons: {
                    dependencyType: "ancestor",
                    variableNames: ["suppressAnswerSubmitButtons"],
                },
            }),
            definition({ dependencyValues }) {
                return {
                    setValue: {
                        showCheckWork:
                            !dependencyValues.suppressCheckWork &&
                            !dependencyValues
                                .ancestorSuppressingAnswerSubmitButtons
                                ?.stateValues.suppressAnswerSubmitButtons,
                    },
                };
            },
        };

        return stateVariableDefinitions;
    }

    recordVisibilityChange({ isVisible }) {
        this.coreFunctions.requestRecordEvent({
            verb: "visibilityChanged",
            object: {
                componentIdx: this.componentIdx,
                componentType: this.componentType,
            },
            result: { isVisible },
        });
    }

    /**
     * Move one block: into the solution area at `toPosition` (counting from
     * 1; appended when omitted, clamped when out of range), or back to the
     * unused blocks. One action serves the buttons, the keyboard and pointer
     * drops. A request that would change nothing is ignored.
     *
     * The block is named by `slot`, its position in the pile (`blockOrder`),
     * which is how the renderer knows it. There is deliberately no way to
     * name a block by its authored index: moving blocks 1, 2, 3, … in turn
     * would build the answer without looking at anything.
     */
    async moveBlock({
        slot,
        toArea,
        toPosition,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (
            (await this.stateValues.disabled) ||
            (await this.stateValues.fixed)
        ) {
            return;
        }
        if (toArea !== "solution" && toArea !== "unused") {
            return;
        }
        if (toPosition != null && !Number.isInteger(toPosition)) {
            return;
        }
        const blockIndex = await this.blockIndexOfSlot(slot);
        if (blockIndex === null) {
            return;
        }

        const activeBlockIndices = await this.stateValues.activeBlockIndices;
        if (!activeBlockIndices.includes(blockIndex)) {
            return;
        }

        const solutionIndices = await this.stateValues.solutionIndices;
        const nextSolutionIndices = solutionIndices.filter(
            (ind) => ind !== blockIndex,
        );

        let position = null;
        if (toArea === "solution") {
            const requested =
                toPosition == null
                    ? nextSolutionIndices.length
                    : toPosition - 1;
            const pos = Math.max(
                0,
                Math.min(requested, nextSolutionIndices.length),
            );
            nextSolutionIndices.splice(pos, 0, blockIndex);
            position = pos + 1;
        }

        const unchanged =
            nextSolutionIndices.length === solutionIndices.length &&
            nextSolutionIndices.every((ind, i) => ind === solutionIndices[i]);
        if (unchanged) {
            return;
        }

        const updateInstructions = [
            {
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "arrangement",
                value: nextSolutionIndices,
            },
        ];

        // Only blocks in the new solution keep a level: a block returned to
        // the pile, or dropped from the arrangement while hidden, is placed
        // at level 0 again, like every block. A level is kept as shown,
        // clamped to `maxIndent`.
        const indents = (await this.stateValues.indents) ?? {};
        const maxIndent = await this.stateValues.maxIndent;
        const nextIndents = {};
        for (const ind of nextSolutionIndices) {
            const level = Math.min(validLevel(indents[ind]) ?? 0, maxIndent);
            if (level > 0) {
                nextIndents[ind] = level;
            }
        }
        const indentKeys = Object.keys(indents);
        if (
            indentKeys.length !== Object.keys(nextIndents).length ||
            indentKeys.some((key) => indents[key] !== nextIndents[key])
        ) {
            updateInstructions.push({
                updateType: "updateValue",
                componentIdx: this.componentIdx,
                stateVariable: "indents",
                value: nextIndents,
            });
        }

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
                    blockIndex,
                    toArea,
                    position,
                    response: nextSolutionIndices,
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

    /**
     * The authored index of the block in pile slot `slot` (its position in
     * `blockOrder`, counting from 1), which is how the renderer names a
     * block, or `null` when there is no such slot.
     */
    async blockIndexOfSlot(slot) {
        const blockOrder = await this.stateValues.blockOrder;
        if (!Number.isInteger(slot) || slot < 1 || slot > blockOrder.length) {
            return null;
        }
        return blockOrder[slot - 1];
    }

    /**
     * Set the indentation level of one block in the solution area to
     * `indent`, an absolute level clamped to 0 through `maxIndent`, so a
     * repeated or stale request repeats rather than overshoots. The block is
     * named by `slot`, its position in the pile, as the renderer knows it.
     * Ignored without `indentation`, for a block not in the solution, and
     * when it would change nothing.
     */
    async setIndent({
        slot,
        indent,
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
    }) {
        if (
            (await this.stateValues.disabled) ||
            (await this.stateValues.fixed) ||
            !(await this.stateValues.indentation)
        ) {
            return;
        }
        if (!Number.isInteger(indent)) {
            return;
        }
        const blockIndex = await this.blockIndexOfSlot(slot);
        if (blockIndex === null) {
            return;
        }

        const solutionIndices = await this.stateValues.solutionIndices;
        const position = solutionIndices.indexOf(blockIndex);
        if (position === -1) {
            return;
        }

        const maxIndent = await this.stateValues.maxIndent;
        const level = Math.max(0, Math.min(indent, maxIndent));
        const solutionLevels = await this.stateValues.solutionLevels;
        if (solutionLevels[position] === level) {
            return;
        }

        const nextIndents = { ...((await this.stateValues.indents) ?? {}) };
        if (level === 0) {
            delete nextIndents[blockIndex];
        } else {
            nextIndents[blockIndex] = level;
        }

        await this.coreFunctions.performUpdate({
            updateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "indents",
                    value: nextIndents,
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
                    blockIndex,
                    indent: level,
                    response: solutionIndices,
                    indents: solutionLevels.map((l, i) =>
                        i === position ? level : l,
                    ),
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

    async submitAnswer({
        actionId,
        sourceInformation = {},
        skipRendererUpdate = false,
        // Set by `submitAllAnswers` when the container submitting this
        // `<parsons>` counts the submission against the section-wide attempts.
        usesContainerAttempt = false,
    }) {
        // A grader reading the submission sees the blocks' text, not their
        // authored indices, which mean nothing without the source. With
        // indentation, each line is indented 4 spaces per level, so it reads
        // as the code the reader built.
        const blockTexts = await this.stateValues.blockTexts;
        const solutionLevels = await this.stateValues.solutionLevels;

        return await submitScoredComponentResponses({
            component: this,
            responseComponentType: "integer",
            describeResponse: (blockIndex, i) =>
                "    ".repeat(solutionLevels[i] ?? 0) +
                (blockTexts[blockIndex - 1] || String(blockIndex)),
            // The levels are recorded beside the blocks, so a submission can
            // be graded again from its record.
            extraUpdateInstructions: [
                {
                    updateType: "updateValue",
                    componentIdx: this.componentIdx,
                    stateVariable: "submittedIndents",
                    value: solutionLevels,
                },
            ],
            extraResponseFields: { indents: solutionLevels },
            actionId,
            sourceInformation,
            skipRendererUpdate,
            usesContainerAttempt,
        });
    }

    static setUpVariant({
        serializedComponent,
        sharedParameters,
        descendantVariantComponents,
    }) {
        setUpVariantSeedAndRng({
            serializedComponent,
            sharedParameters,
            descendantVariantComponents,
        });
    }

    static determineNumberOfUniqueVariants({
        serializedComponent,
        componentInfoObjects,
        infoDiagnostics,
    }) {
        const cachedNumVariants = serializedComponent.variants?.numVariants;
        if (cachedNumVariants !== undefined) {
            return { success: true, numVariants: cachedNumVariants };
        }

        if (!shufflesOrder(serializedComponent)) {
            return super.determineNumberOfUniqueVariants({
                serializedComponent,
                componentInfoObjects,
                infoDiagnostics,
            });
        }

        let numBlocks = 0;

        for (const child of serializedComponent.children ?? []) {
            if (typeof child === "string") {
                continue;
            }
            if (child.componentType === "block") {
                numBlocks++;
                continue;
            }

            // A label, statement or description cannot produce a block. A
            // composite can, unless it says it makes something else or is a
            // `<setup>`, which makes nothing (the variant components inside
            // it are counted by the base class).
            const isComposite = componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: child.componentType,
                baseComponentType: "_composite",
            });
            if (!isComposite || child.componentType === "setup") {
                continue;
            }
            if (
                child.attributes?.createComponentOfType?.primitive.value !==
                "block"
            ) {
                return { success: false };
            }
            if (child.attributes.numComponents?.primitive !== undefined) {
                const newBlocks = Number(
                    child.attributes.numComponents.primitive.value,
                );
                if (Number.isInteger(newBlocks) && newBlocks >= 0) {
                    numBlocks += newBlocks;
                } else {
                    return { success: false };
                }
            } else {
                numBlocks++;
            }
        }

        let numberOfPermutations = 1;
        for (let i = 2; i <= numBlocks; i++) {
            numberOfPermutations *= i;
        }

        const result = super.determineNumberOfUniqueVariants({
            serializedComponent,
            componentInfoObjects,
            infoDiagnostics,
        });

        if (!result.success) {
            return { success: false };
        }

        const numVariants = result.numVariants * numberOfPermutations;

        // adjust variants info added by call to super
        serializedComponent.variants.numVariants = numVariants;
        serializedComponent.variants.uniqueVariantData = {
            numVariantsByDescendant:
                serializedComponent.variants.uniqueVariantData
                    .numVariantsByDescendant,
            numberOfPermutations,
            numBlocks,
        };

        return { success: true, numVariants };
    }

    static getUniqueVariant({
        serializedComponent,
        variantIndex,
        componentInfoObjects,
    }) {
        const numVariants = serializedComponent.variants?.numVariants;
        if (numVariants === undefined) {
            return { success: false };
        }

        if (
            !Number.isInteger(variantIndex) ||
            variantIndex < 1 ||
            variantIndex > numVariants
        ) {
            return { success: false };
        }

        if (!shufflesOrder(serializedComponent)) {
            return super.getUniqueVariant({
                serializedComponent,
                variantIndex,
                componentInfoObjects,
            });
        }

        const numVariantsByDescendant =
            serializedComponent.variants.uniqueVariantData
                .numVariantsByDescendant;
        const descendantVariantComponents =
            serializedComponent.variants.descendantVariantComponents;
        const numberOfPermutations =
            serializedComponent.variants.uniqueVariantData.numberOfPermutations;
        const numBlocks =
            serializedComponent.variants.uniqueVariantData.numBlocks;

        // treat permutations as another descendant variant component
        const numbersOfOptions = [...numVariantsByDescendant];
        numbersOfOptions.push(numberOfPermutations);

        // Worked out directly from the index, as `<choiceInput>` does: a
        // document can have millions of unique variants, and enumerating
        // every combination up to this one allocates for each of them.
        const combination = combinationAtIndex({
            numberOfOptionsByIndex: numbersOfOptions,
            index: variantIndex - 1,
        });
        if (combination === undefined) {
            return { success: false };
        }
        const indicesForEachOption = combination.map((x) => x + 1);

        const permutationsIndex = indicesForEachOption.pop();

        const indicesForEachDescendant = indicesForEachOption;

        const permutedIndices = permutationAtIndex({
            values: [...Array(numBlocks).keys()].map((x) => x + 1),
            index: permutationsIndex - 1,
        });
        if (permutedIndices === undefined) {
            return { success: false };
        }

        // for each descendant, get unique variant corresponding
        // to the selected variant number and include that as a subvariant

        let haveNontrivialSubvariants = false;
        const subvariants = [];

        for (
            let descendantNum = 0;
            descendantNum < numVariantsByDescendant.length;
            descendantNum++
        ) {
            if (numVariantsByDescendant[descendantNum] > 1) {
                const descendant = descendantVariantComponents[descendantNum];
                const compClass =
                    componentInfoObjects.allComponentClasses[
                        descendant.componentType
                    ];
                const result = compClass.getUniqueVariant({
                    serializedComponent: descendant,
                    variantIndex: indicesForEachDescendant[descendantNum],
                    componentInfoObjects,
                });
                if (!result.success) {
                    return { success: false };
                }
                subvariants.push(result.desiredVariant);
                haveNontrivialSubvariants = true;
            } else {
                subvariants.push({});
            }
        }

        const desiredVariant = { indices: permutedIndices };
        if (haveNontrivialSubvariants) {
            desiredVariant.subvariants = subvariants;
        }

        return { success: true, desiredVariant };
    }
}
