import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { moveParsonsBlock, submitAnswer } from "../utils/actions";
import { getDiagnosticsByType } from "../utils/diagnostics";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Four blocks: three correct steps in document order and one distractor.
 */
function basicParsons({
    attributes = "",
    label = "<label>Order the steps</label>",
    blocks = "",
}: { attributes?: string; label?: string; blocks?: string } = {}) {
    return `
    <parsons name="p"${attributes ? " " + attributes : ""}>
        ${label}
        <statement name="st"><p>Start here</p></statement>
        <block name="b1"><p>first</p></block>
        <block name="b2"><p>second</p></block>
        <block name="b3"><p>third</p></block>
        <block name="b4" isDistractor><p>wrong</p></block>
        ${blocks}
    </parsons>
    <p>Credit: <number extend="$p.creditAchieved" name="ca" /></p>
    <p>Document credit: <number extend="$_document1.creditAchieved" name="dca" /></p>
    <p>Second response: <number extend="$p.currentResponse2" name="cr2" /></p>
    `;
}

/** The state values of one component. */
async function stateValuesOf(core: any, componentIdx: number) {
    return (await core.returnAllStateVariables(false, true))[componentIdx]
        .stateValues;
}

/**
 * Put the given blocks into the solution area, in order, one move each.
 */
async function arrange({
    core,
    parsonsIdx,
    solution,
}: {
    core: any;
    parsonsIdx: number;
    solution: number[];
}) {
    for (const blockIndex of solution) {
        await moveParsonsBlock({
            componentIdx: parsonsIdx,
            blockIndex,
            toArea: "solution",
            core,
        });
    }
}

describe("Parsons tag tests @group1", async () => {
    it("structure: blocks, distractors, correct order, rendered children", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: basicParsons(),
        });
        const parsonsIdx = await resolvePathToNodeIdx("p");
        const stateVariables = await core.returnAllStateVariables(false, true);
        const parsons = stateVariables[parsonsIdx];
        const sv = parsons.stateValues;

        expect(sv.numBlocks).eq(4);
        expect(sv.numDistractors).eq(1);
        expect(sv.correctOrder).eqls([1, 2, 3]);
        expect(sv.label).eq("Order the steps");
        expect(sv.solutionLabel).eq("Solution");
        expect(sv.unusedLabel).eq("Unused blocks");
        expect(sv.solutionIndices).eqls([]);
        expect(sv.currentResponses).eqls([]);
        expect(sv.creditAchieved).eq(0);
        expect(sv.showCheckWork).eq(true);
        expect(sv.descriptionChildInd).eq(-1);

        // The block children are rendered, in document order, and the
        // statement precedes them; the label is not rendered as a child.
        const blockIndices = sv.blockChildIndices;
        expect(blockIndices.length).eq(4);
        const statementInd = sv.statementChildInd;
        expect(statementInd).not.eq(-1);
        expect(sv.childIndicesToRender).eqls([statementInd, ...blockIndices]);
        for (const [i, name] of ["b1", "b2", "b3", "b4"].entries()) {
            expect(parsons.activeChildren[blockIndices[i]].componentIdx).eq(
                await resolvePathToNodeIdx(name),
            );
        }
        expect(
            stateVariables[await resolvePathToNodeIdx("b4")].stateValues
                .isDistractor,
        ).eq(true);
        expect(
            stateVariables[await resolvePathToNodeIdx("b1")].stateValues
                .isDistractor,
        ).eq(false);
        expect(
            stateVariables[await resolvePathToNodeIdx("b1")].stateValues.text,
        ).eq("first");
    });

    it("a description child is rendered last", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: basicParsons({
                blocks: "<description>Drag the steps into place.</description>",
            }),
        });
        const sv = await stateValuesOf(core, await resolvePathToNodeIdx("p"));

        expect(sv.descriptionChildInd).not.eq(-1);
        expect(sv.childIndicesToRender).eqls([
            sv.statementChildInd,
            ...sv.blockChildIndices,
            sv.descriptionChildInd,
        ]);
    });

    it("author-supplied area labels", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: basicParsons({
                attributes: `solutionLabel="Correct steps" unusedLabel="Unused steps"`,
            }),
        });
        const sv = await stateValuesOf(core, await resolvePathToNodeIdx("p"));

        expect(sv.solutionLabel).eq("Correct steps");
        expect(sv.unusedLabel).eq("Unused steps");
    });

    it("block order is a variant-seeded permutation", async () => {
        const ordersByVariant: Record<number, number[]> = {};

        for (const requestedVariantIndex of [1, 2, 3, 4, 5]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: basicParsons(),
                requestedVariantIndex,
            });
            const sv = await stateValuesOf(
                core,
                await resolvePathToNodeIdx("p"),
            );
            const blockOrder = sv.blockOrder;
            expect([...blockOrder].sort()).eqls([1, 2, 3, 4]);
            expect(sv.unusedIndices).eqls(blockOrder);
            expect(sv.generatedVariantInfo.indices).eqls(blockOrder);
            ordersByVariant[requestedVariantIndex] = blockOrder;
        }

        // Five variants are five different permutations.
        expect(
            new Set(Object.values(ordersByVariant).map((o) => o.join(",")))
                .size,
        ).eq(5);

        // The same variant reproduces the same order.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: basicParsons(),
            requestedVariantIndex: 3,
        });
        const sv = await stateValuesOf(core, await resolvePathToNodeIdx("p"));
        expect(sv.blockOrder).eqls(ordersByVariant[3]);
    });

    it("shuffleOrder false keeps document order", async () => {
        for (const requestedVariantIndex of [1, 2]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: basicParsons({ attributes: `shuffleOrder="false"` }),
                requestedVariantIndex,
            });
            const sv = await stateValuesOf(
                core,
                await resolvePathToNodeIdx("p"),
            );
            expect(sv.blockOrder).eqls([1, 2, 3, 4]);
            expect(sv.generatedVariantInfo.indices).eq(undefined);
        }
    });

    it("moveBlock: append, insert, reorder, remove, and ignore bad requests", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: basicParsons({ attributes: `shuffleOrder="false"` }),
        });
        const parsonsIdx = await resolvePathToNodeIdx("p");

        // append
        await moveParsonsBlock({
            componentIdx: parsonsIdx,
            blockIndex: 2,
            toArea: "solution",
            core,
        });
        let sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.solutionIndices).eqls([2]);
        expect(sv.unusedIndices).eqls([1, 3, 4]);
        expect(sv.currentResponses).eqls([2]);

        // insert at the top
        await moveParsonsBlock({
            componentIdx: parsonsIdx,
            blockIndex: 3,
            toArea: "solution",
            toPosition: 1,
            core,
        });
        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.solutionIndices).eqls([3, 2]);

        // append via an out-of-range position
        await moveParsonsBlock({
            componentIdx: parsonsIdx,
            blockIndex: 1,
            toArea: "solution",
            toPosition: 10,
            core,
        });
        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.solutionIndices).eqls([3, 2, 1]);
        expect(sv.unusedIndices).eqls([4]);

        // reorder within the solution
        await moveParsonsBlock({
            componentIdx: parsonsIdx,
            blockIndex: 3,
            toArea: "solution",
            toPosition: 3,
            core,
        });
        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.solutionIndices).eqls([2, 1, 3]);

        await moveParsonsBlock({
            componentIdx: parsonsIdx,
            blockIndex: 1,
            toArea: "solution",
            toPosition: 1,
            core,
        });
        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.solutionIndices).eqls([1, 2, 3]);
        expect(sv.currentResponses[1]).eq(2);
        expect(
            (await stateValuesOf(core, await resolvePathToNodeIdx("cr2")))
                .value,
        ).eq(2);

        // remove
        await moveParsonsBlock({
            componentIdx: parsonsIdx,
            blockIndex: 2,
            toArea: "unused",
            core,
        });
        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.solutionIndices).eqls([1, 3]);
        // the pile keeps document order
        expect(sv.unusedIndices).eqls([2, 4]);

        // bad requests change nothing
        for (const args of [
            { blockIndex: 0, toArea: "solution" as const },
            { blockIndex: 5, toArea: "solution" as const },
            { blockIndex: 1.5, toArea: "solution" as const },
            { blockIndex: 2, toArea: "sideways" as any },
            { blockIndex: 2, toArea: "solution" as const, toPosition: 1.5 },
            {
                blockIndex: 2,
                toArea: "solution" as const,
                toPosition: "1" as any,
            },
        ]) {
            await moveParsonsBlock({ componentIdx: parsonsIdx, core, ...args });
            sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.solutionIndices).eqls([1, 3]);
        }

        // a block cannot be named by its authored index: that would build
        // the answer without looking at anything
        await core.requestAction({
            componentIdx: parsonsIdx,
            actionName: "moveBlock",
            args: { blockIndex: 2, toArea: "solution" },
        });
        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.solutionIndices).eqls([1, 3]);
    });

    it("moveBlock is ignored when fixed or disabled", async () => {
        for (const attributes of ["fixed", "disabled"]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: basicParsons({ attributes }),
            });
            const parsonsIdx = await resolvePathToNodeIdx("p");

            await moveParsonsBlock({
                componentIdx: parsonsIdx,
                blockIndex: 1,
                toArea: "solution",
                core,
            });
            const sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.solutionIndices).eqls([]);
        }
    });

    it("a hidden block takes no part", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: basicParsons({
                attributes: `shuffleOrder="false"`,
                blocks: `<block name="b5" hide><p>unseen</p></block>`,
            }),
        });
        const parsonsIdx = await resolvePathToNodeIdx("p");

        let sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.numBlocks).eq(5);
        expect(sv.blockOrder).eqls([1, 2, 3, 4, 5]);
        expect(sv.unusedIndices).eqls([1, 2, 3, 4]);
        expect(sv.correctOrder).eqls([1, 2, 3]);

        await moveParsonsBlock({
            componentIdx: parsonsIdx,
            blockIndex: 5,
            toArea: "solution",
            core,
        });
        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.solutionIndices).eqls([]);

        await arrange({ core, parsonsIdx, solution: [1, 2, 3] });
        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.creditAchievedIfSubmit).eq(1);
    });

    it("grading is all-or-nothing on document order", async () => {
        const cases: { solution: number[]; credit: number }[] = [
            { solution: [1, 2, 3], credit: 1 },
            { solution: [1, 3, 2], credit: 0 },
            { solution: [2, 1, 3], credit: 0 },
            { solution: [1, 2], credit: 0 },
            { solution: [1, 2, 3, 4], credit: 0 },
            { solution: [4, 1, 2, 3], credit: 0 },
            { solution: [], credit: 0 },
            { solution: [4], credit: 0 },
        ];

        for (const { solution, credit } of cases) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: basicParsons(),
            });
            const parsonsIdx = await resolvePathToNodeIdx("p");
            await arrange({ core, parsonsIdx, solution });

            let sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.creditAchievedIfSubmit).eq(credit);
            expect(sv.creditAchieved).eq(0);

            await submitAnswer({ componentIdx: parsonsIdx, core });

            sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.creditAchieved).eq(credit);
            expect(sv.submittedResponses).eqls(solution);
            expect(sv.numSubmittedResponses).eq(solution.length);
            expect(
                (await stateValuesOf(core, await resolvePathToNodeIdx("ca")))
                    .value,
            ).eq(credit);
        }
    });

    it("matchPartial has no effect: a near miss still earns nothing", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: basicParsons({ attributes: `matchPartial` }),
        });
        const parsonsIdx = await resolvePathToNodeIdx("p");
        await arrange({ core, parsonsIdx, solution: [1, 2] });
        await submitAnswer({ componentIdx: parsonsIdx, core });

        const sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.creditAchieved).eq(0);
    });

    it("submit flow: counters, justSubmitted, document credit and weight", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <parsons name="p" weight="3">
        <label>Order the steps</label>
        <block name="b1"><p>first</p></block>
        <block name="b2"><p>second</p></block>
    </parsons>
    <answer name="a" weight="1"><mathInput name="mi"><label>x</label></mathInput><award>1</award></answer>
    <p>Document credit: <number extend="$_document1.creditAchieved" name="dca" /></p>
    `,
        });
        const parsonsIdx = await resolvePathToNodeIdx("p");

        let sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.responseHasBeenSubmitted).eq(false);
        expect(sv.justSubmitted).eq(false);
        expect(sv.numSubmissions).eq(0);

        await arrange({ core, parsonsIdx, solution: [2, 1] });
        await submitAnswer({ componentIdx: parsonsIdx, core });

        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.creditAchieved).eq(0);
        expect(sv.responseHasBeenSubmitted).eq(true);
        expect(sv.justSubmitted).eq(true);
        expect(sv.numSubmissions).eq(1);
        expect(sv.numIncorrectSubmissions).eq(1);
        expect(sv.submittedResponses).eqls([2, 1]);

        // a further move clears justSubmitted but keeps the submitted record
        await moveParsonsBlock({
            componentIdx: parsonsIdx,
            blockIndex: 1,
            toArea: "solution",
            toPosition: 1,
            core,
        });
        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.justSubmitted).eq(false);
        expect(sv.currentResponses).eqls([1, 2]);
        expect(sv.submittedResponses).eqls([2, 1]);

        await submitAnswer({ componentIdx: parsonsIdx, core });
        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.creditAchieved).eq(1);
        expect(sv.justSubmitted).eq(true);
        expect(sv.numSubmissions).eq(2);
        expect(sv.numIncorrectSubmissions).eq(1);
        expect(sv.submittedResponses).eqls([1, 2]);

        // weight 3 against an unanswered answer of weight 1
        expect(
            (await stateValuesOf(core, await resolvePathToNodeIdx("dca")))
                .value,
        ).eq(0.75);
    });

    it("a section-wide check work button replaces the parsons' own", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <problem name="prob" sectionWideCheckWork>
        <parsons name="p">
            <label>Order the steps</label>
            <block name="b1"><p>first</p></block>
            <block name="b2"><p>second</p></block>
        </parsons>
    </problem>
    `,
        });
        const parsonsIdx = await resolvePathToNodeIdx("p");
        const problemIdx = await resolvePathToNodeIdx("prob");

        let sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.showCheckWork).eq(false);

        await arrange({ core, parsonsIdx, solution: [1, 2] });
        await core.requestAction({
            componentIdx: problemIdx,
            actionName: "submitAllAnswers",
            args: {},
        });

        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.creditAchieved).eq(1);
        expect(sv.justSubmitted).eq(true);
        expect((await stateValuesOf(core, problemIdx)).creditAchieved).eq(1);
    });

    it("disableAfterCorrect freezes the arrangement", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: basicParsons({ attributes: `disableAfterCorrect` }),
        });
        const parsonsIdx = await resolvePathToNodeIdx("p");

        await arrange({ core, parsonsIdx, solution: [1, 2, 3] });
        let sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.disabled).eq(false);

        await submitAnswer({ componentIdx: parsonsIdx, core });
        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.creditAchieved).eq(1);
        expect(sv.disabled).eq(true);

        await moveParsonsBlock({
            componentIdx: parsonsIdx,
            blockIndex: 1,
            toArea: "unused",
            core,
        });
        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.solutionIndices).eqls([1, 2, 3]);
        expect(sv.numSubmissions).eq(1);
    });

    it("maxNumAttempts limits submissions", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: basicParsons({ attributes: `maxNumAttempts="1"` }),
        });
        const parsonsIdx = await resolvePathToNodeIdx("p");

        await arrange({ core, parsonsIdx, solution: [1, 3, 2] });
        await submitAnswer({ componentIdx: parsonsIdx, core });
        let sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.creditAchieved).eq(0);
        expect(sv.numAttemptsLeft).eq(0);
        expect(sv.disabled).eq(true);

        // fixing the order and submitting again changes nothing
        await moveParsonsBlock({
            componentIdx: parsonsIdx,
            blockIndex: 2,
            toArea: "solution",
            toPosition: 2,
            core,
        });
        await submitAnswer({ componentIdx: parsonsIdx, core });
        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.solutionIndices).eqls([1, 3, 2]);
        expect(sv.creditAchieved).eq(0);
        expect(sv.numSubmissions).eq(1);
    });

    it("handGraded submissions record no credit", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: basicParsons({ attributes: `handGraded` }),
        });
        const parsonsIdx = await resolvePathToNodeIdx("p");

        await arrange({ core, parsonsIdx, solution: [1, 2, 3] });
        await submitAnswer({ componentIdx: parsonsIdx, core });
        const sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.creditAchieved).eq(0);
        expect(sv.submittedResponses).eqls([1, 2, 3]);
        expect(sv.showCorrectness).eq(false);
    });

    it("all-distractor parsons: leaving everything unused is correct, with a warning", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <parsons name="p">
        <label>Nothing belongs</label>
        <block isDistractor><p>no</p></block>
        <block isDistractor><p>nope</p></block>
    </parsons>
    `,
        });
        const parsonsIdx = await resolvePathToNodeIdx("p");

        const warnings = getDiagnosticsByType(core).warnings;
        expect(warnings.length).eq(1);
        expect(warnings[0].message).toContain("distractor");

        let sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.correctOrder).eqls([]);
        expect(sv.creditAchievedIfSubmit).eq(1);

        await moveParsonsBlock({
            componentIdx: parsonsIdx,
            blockIndex: 1,
            toArea: "solution",
            core,
        });
        sv = await stateValuesOf(core, parsonsIdx);
        expect(sv.creditAchievedIfSubmit).eq(0);
    });

    it("every correct block hidden: grading unchanged, with a warning", async () => {
        // All correct blocks hidden, a distractor shown: an empty solution
        // earns full credit, as before, and the author is warned.
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <parsons name="p">
        <label>Hidden</label>
        <block hide><p>one</p></block>
        <block hide><p>two</p></block>
        <block isDistractor><p>wrong</p></block>
    </parsons>
    `,
        });
        let warnings = getDiagnosticsByType(core).warnings;
        expect(warnings.map((w: any) => w.code)).eqls(["doenet-w0253"]);
        expect(warnings[0].message).toContain("Every correct `<block>`");
        let sv = await stateValuesOf(core, await resolvePathToNodeIdx("p"));
        expect(sv.correctOrder).eqls([]);
        expect(sv.creditAchievedIfSubmit).eq(1);

        // Every block hidden: the same warning.
        ({ core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <parsons name="p">
        <label>Hidden</label>
        <block hide><p>one</p></block>
        <block isDistractor hide><p>wrong</p></block>
    </parsons>
    `,
        }));
        warnings = getDiagnosticsByType(core).warnings;
        expect(warnings.map((w: any) => w.code)).eqls(["doenet-w0253"]);

        // One correct block shown: no warning.
        ({ core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <parsons name="p">
        <label>Hidden</label>
        <block hide><p>one</p></block>
        <block><p>two</p></block>
        <block isDistractor><p>wrong</p></block>
    </parsons>
    `,
        }));
        expect(getDiagnosticsByType(core).warnings.length).eq(0);
        sv = await stateValuesOf(core, await resolvePathToNodeIdx("p"));
        expect(sv.correctOrder).eqls([2]);

        // No correct blocks at all: only the all-distractors warning.
        ({ core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <parsons name="p">
        <label>Nothing belongs</label>
        <block isDistractor hide><p>no</p></block>
        <block isDistractor><p>nope</p></block>
    </parsons>
    `,
        }));
        warnings = getDiagnosticsByType(core).warnings;
        expect(warnings.map((w: any) => w.code)).eqls(["doenet-w0226"]);
    });

    it("a parsons with no blocks warns and earns nothing", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <parsons name="p">
        <label>Empty</label>
    </parsons>
    `,
        });

        const warnings = getDiagnosticsByType(core).warnings;
        expect(warnings.length).eq(1);
        expect(warnings[0].message).toContain("no `<block>` children");

        const parsonsIdx = await resolvePathToNodeIdx("p");
        expect(
            (await stateValuesOf(core, parsonsIdx)).creditAchievedIfSubmit,
        ).eq(0);
        await submitAnswer({ componentIdx: parsonsIdx, core });
        expect((await stateValuesOf(core, parsonsIdx)).creditAchieved).eq(0);
    });

    it("accessibility: a label or short description is required", async () => {
        const accessibilityMsg =
            "For accessibility, `<parsons>` must have a short description or a label.";

        // neither: a violation
        let { core } = await createTestCore({
            doenetML: basicParsons({ label: "" }),
        });
        let accessibility = getDiagnosticsByType(core).accessibility;
        expect(accessibility.length).eq(1);
        expect(accessibility[0].level).eq(1);
        expect(accessibility[0].message).toContain(accessibilityMsg);

        // a hidden label does not count
        ({ core } = await createTestCore({
            doenetML: basicParsons({
                label: "<label hide>Order the steps</label>",
            }),
        }));
        expect(getDiagnosticsByType(core).accessibility.length).eq(1);

        // a label
        ({ core } = await createTestCore({ doenetML: basicParsons() }));
        expect(getDiagnosticsByType(core).accessibility.length).eq(0);

        // a short description
        ({ core } = await createTestCore({
            doenetML: basicParsons({
                label: "<shortDescription>Order the steps</shortDescription>",
            }),
        }));
        expect(getDiagnosticsByType(core).accessibility.length).eq(0);
    });

    it("unique variants enumerate every block order, with a <setup> present", async () => {
        // Three blocks give 3! = 6 unique variants, one per permutation,
        // reached through `determineNumberOfUniqueVariants`/`getUniqueVariant`.
        // The `<setup>` must not defeat that.
        const doenetML = `
    <parsons name="p">
        <label>Order the steps</label>
        <setup><number name="k">2</number></setup>
        <statement><p>Start here</p></statement>
        <block><p>first</p></block>
        <block><p>second: $k</p></block>
        <block><p>third</p></block>
    </parsons>
    `;

        const orders = new Set<string>();
        for (const requestedVariantIndex of [1, 2, 3, 4, 5, 6]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                requestedVariantIndex,
            });
            const sv = await stateValuesOf(
                core,
                await resolvePathToNodeIdx("p"),
            );
            expect([...sv.blockOrder].sort()).eqls([1, 2, 3]);
            orders.add(sv.blockOrder.join(","));
        }
        expect(orders.size).eq(6);
    });

    it("a variant far into millions of unique variants gives the same block order", async () => {
        // Ten blocks, one holding a `<select>` of two: 10! × 2 = 7,257,600
        // unique variants, under the ten million at which variants stop
        // being unique. The orders were recorded when each unique variant
        // was found by enumerating every combination before it; working it
        // out directly must give the same ones.
        let blocks = "";
        for (let i = 1; i <= 9; i++) {
            blocks += `<block><p>step ${i}</p></block>`;
        }
        const doenetML = `
    <parsons name="p">
        <label>Order the steps</label>
        ${blocks}
        <block><select>1 2</select></block>
    </parsons>
    `;
        const expectedOrders = [
            [2, 10, 1, 3, 8, 9, 7, 5, 4, 6],
            [7, 2, 3, 6, 5, 4, 8, 1, 10, 9],
            [3, 7, 4, 10, 5, 1, 9, 6, 8, 2],
            [4, 6, 5, 8, 1, 9, 2, 7, 3, 10],
        ];
        for (const [ind, expected] of expectedOrders.entries()) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                requestedVariantIndex: ind + 1,
            });
            const sv = await stateValuesOf(
                core,
                await resolvePathToNodeIdx("p"),
            );
            expect(sv.blockOrder).eqls(expected);
        }
    });

    /**
     * Two loops, each closed by an identical `}` block.
     */
    const twoLoops = `
    <parsons name="p" shuffleOrder="false">
        <label>Two loops</label>
        <block>for a {</block>
        <block>  x</block>
        <block>}</block>
        <block>for b {</block>
        <block>y</block>
        <block>  }  </block>
    </parsons>
    `;

    it("identical blocks are interchangeable; all-or-nothing on what they read", async () => {
        const cases: { solution: number[]; credit: number }[] = [
            { solution: [1, 2, 3, 4, 5, 6], credit: 1 },
            // the two closing braces swapped: the program reads the same
            { solution: [1, 2, 6, 4, 5, 3], credit: 1 },
            // a brace moved somewhere a different line belongs
            { solution: [1, 2, 3, 6, 5, 4], credit: 0 },
            { solution: [1, 3, 2, 4, 5, 6], credit: 0 },
            { solution: [4, 5, 6, 1, 2, 3], credit: 0 },
            // one brace missing, or one too many
            { solution: [1, 2, 4, 5, 6], credit: 0 },
            { solution: [1, 2, 3, 4, 5], credit: 0 },
        ];

        for (const { solution, credit } of cases) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: twoLoops,
            });
            const parsonsIdx = await resolvePathToNodeIdx("p");
            await arrange({ core, parsonsIdx, solution });

            let sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.creditAchievedIfSubmit, solution.join(",")).eq(credit);

            await submitAnswer({ componentIdx: parsonsIdx, core });
            sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.creditAchieved).eq(credit);
            // the record is still the authored indices placed, as before
            expect(sv.submittedResponses).eqls(solution);
            expect(sv.currentResponses).eqls(solution);

            // identical correct blocks are not an authoring error
            expect(getDiagnosticsByType(core).warnings.length).eq(0);
        }
    });

    it("identical blocks: what counts as reading the same", async () => {
        // Same text and same DoenetML: interchangeable. Same text from
        // different DoenetML (`<m>` and `<math>`, or different spacing), or
        // the same empty text from different graphs: not interchangeable.
        const doenetML = `
    <parsons name="p" shuffleOrder="false">
        <label>Rich blocks</label>
        <block><p>a <m>x^2</m></p></block>
        <block>  <p>a <m>x^2</m></p>  </block>
        <block><p>b <m>x^2</m></p></block>
        <block><p>b   <m>x^2</m></p></block>
        <block><m>y</m></block>
        <block><math>y</math></block>
        <block><graph><point>(1,2)</point></graph></block>
        <block><graph><point>(3,4)</point></graph></block>
    </parsons>
    `;
        const cases: { solution: number[]; credit: number }[] = [
            { solution: [1, 2, 3, 4, 5, 6, 7, 8], credit: 1 },
            { solution: [2, 1, 3, 4, 5, 6, 7, 8], credit: 1 },
            { solution: [1, 2, 4, 3, 5, 6, 7, 8], credit: 0 },
            { solution: [1, 2, 3, 4, 6, 5, 7, 8], credit: 0 },
            { solution: [1, 2, 3, 4, 5, 6, 8, 7], credit: 0 },
        ];
        for (const { solution, credit } of cases) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const parsonsIdx = await resolvePathToNodeIdx("p");
            await arrange({ core, parsonsIdx, solution });
            const sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.creditAchievedIfSubmit, solution.join(",")).eq(credit);
        }
    });

    it("a distractor that reads like a correct block warns, and either one is accepted", async () => {
        const doenetML = `
    <parsons name="p" shuffleOrder="false">
        <label>Order the steps</label>
        <block>start</block>
        <block>}</block>
        <block isDistractor>}</block>
        <block isDistractor>wrong</block>
    </parsons>
    `;
        const cases: { solution: number[]; credit: number }[] = [
            { solution: [1, 2], credit: 1 },
            { solution: [1, 3], credit: 1 },
            { solution: [1, 2, 3], credit: 0 },
            { solution: [1, 4], credit: 0 },
        ];
        for (const { solution, credit } of cases) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const warnings = getDiagnosticsByType(core).warnings;
            expect(warnings.length).eq(1);
            expect(warnings[0].code).eq("doenet-w0232");
            expect(warnings[0].message).toContain("same content");

            const parsonsIdx = await resolvePathToNodeIdx("p");
            await arrange({ core, parsonsIdx, solution });
            const sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.creditAchievedIfSubmit, solution.join(",")).eq(credit);
            expect(sv.correctOrder).eqls([1, 2]);
        }
    });

    /**
     * Five unnamed blocks, so nothing the author named can be read off.
     */
    const unnamedBlocks = `
    <parsons name="p">
        <label>Order the steps</label>
        <block><p>one</p></block>
        <block><p>two</p></block>
        <block><p>three <m>x</m></p></block>
        <block>four</block>
        <block isDistractor><p>five</p></block>
    </parsons>
    `;

    it("the renderer variables and markup name blocks by pile slot only", async () => {
        const allowedRendererVariables = new Set([
            "hidden",
            "disabled",
            "fixed",
            "label",
            "labelHasLatex",
            "shortDescription",
            "statementChildInd",
            "descriptionChildInd",
            "solutionLabel",
            "unusedLabel",
            "solutionSlots",
            "unusedSlots",
            "slotChildIndices",
            "answerKeyChecked",
            "showCheckWork",
            "justSubmitted",
            "creditAchieved",
            "showCorrectness",
            "colorCorrectness",
            "numIncorrectSubmissions",
            "numAttemptsLeft",
        ]);

        let sawNonIdentityOrder = false;
        for (const requestedVariantIndex of [1, 2, 3, 4, 5, 6]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: unnamedBlocks,
                requestedVariantIndex,
            });
            const parsonsIdx = await resolvePathToNodeIdx("p");
            const rendererState = (core as any).core.rendererInstructionBuilder
                .rendererState;
            const { stateValues, childrenInstructions } =
                rendererState[parsonsIdx];

            // Only presentation and slots reach the renderer: no block order,
            // correct order, distractor count or content classes.
            for (const name of Object.keys(stateValues)) {
                expect(
                    allowedRendererVariables.has(name) ||
                        !/(order|indices|distractor|class|correct(?!ness))/i.test(
                            name,
                        ),
                    name,
                ).eq(true);
            }
            for (const leaky of [
                "blockOrder",
                "correctOrder",
                "solutionIndices",
                "unusedIndices",
                "blockChildIndices",
                "numDistractors",
                "blockClasses",
                "currentResponses",
            ]) {
                expect(stateValues[leaky], leaky).eq(undefined);
            }

            // The pile is slots 1..n in display order, whatever the shuffle,
            // so reading it tells nothing more than looking at it.
            expect(stateValues.unusedSlots).eqls([1, 2, 3, 4, 5]);
            expect(stateValues.solutionSlots).eqls([]);

            const sv = await stateValuesOf(core, parsonsIdx);
            if (sv.blockOrder.join(",") !== "1,2,3,4,5") {
                sawNonIdentityOrder = true;
            }

            // Slot s shows the block at blockOrder[s - 1].
            const blockChildren = (
                await core.returnAllStateVariables(false, true)
            )[parsonsIdx].activeChildren;
            for (let slot = 1; slot <= 5; slot++) {
                const child =
                    blockChildren[stateValues.slotChildIndices[slot - 1]];
                const authored = sv.blockChildIndices.indexOf(
                    stateValues.slotChildIndices[slot - 1],
                );
                expect(authored + 1).eq(sv.blockOrder[slot - 1]);
                expect(child.componentType).eq("block");
            }

            // No DOM id of a block, or of anything in one, counts up in the
            // order the blocks were written: unnamed ones are random.
            const idsInBlocks: string[] = [];
            function collectIds(instructions: any) {
                for (const child of instructions ?? []) {
                    if (child && typeof child === "object") {
                        idsInBlocks.push(child.id);
                        collectIds(
                            rendererState[child.componentIdx]
                                ?.childrenInstructions,
                        );
                    }
                }
            }
            const blockInstructions = childrenInstructions.filter(
                (child: any) => child?.componentType === "block",
            );
            expect(blockInstructions.length).eq(5);
            collectIds(blockInstructions);
            expect(idsInBlocks.length).toBeGreaterThan(5);
            for (const id of idsInBlocks) {
                expect(id).toMatch(/^_oid_[0-9a-f]{12}$/);
            }
            expect(new Set(idsInBlocks).size).eq(idsInBlocks.length);

            // Moving by slot moves the block shown in that slot.
            await core.requestAction({
                componentIdx: parsonsIdx,
                actionName: "moveBlock",
                args: { slot: 2, toArea: "solution" },
            });
            const after = await stateValuesOf(core, parsonsIdx);
            expect(after.solutionIndices).eqls([sv.blockOrder[1]]);
            expect(rendererState[parsonsIdx].stateValues.solutionSlots).eqls([
                2,
            ]);
            expect(rendererState[parsonsIdx].stateValues.unusedSlots).eqls([
                1, 3, 4, 5,
            ]);

            // A slot out of range, or not an integer, is ignored.
            for (const slot of [0, 6, 1.5, "1"]) {
                await core.requestAction({
                    componentIdx: parsonsIdx,
                    actionName: "moveBlock",
                    args: { slot, toArea: "solution" },
                });
            }
            expect(
                (await stateValuesOf(core, parsonsIdx)).solutionIndices,
            ).eqls([sv.blockOrder[1]]);
        }
        expect(sawNonIdentityOrder).eq(true);
    });

    it("in the markup, a named block, or a named component inside a block, keeps its name as its id; components elsewhere keep _id_", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <p name="outside">before <m>z</m></p>
    <parsons name="p">
        <label>Order the steps</label>
        <block name="b1">one</block>
        <block>two</block>
        <block><p name="inner">three</p></block>
    </parsons>
    `,
        });
        const rendererState = (core as any).core.rendererInstructionBuilder
            .rendererState;
        const blockChildren = rendererState[
            await resolvePathToNodeIdx("p")
        ].childrenInstructions.filter(
            (child: any) => child?.componentType === "block",
        );
        const blockIds = blockChildren.map((child: any) => child.id);
        expect(blockIds[0]).eq("b1");
        expect(blockIds[1]).toMatch(/^_oid_/);
        expect(blockIds[2]).toMatch(/^_oid_/);

        // The docs tell authors to choose neutral names for this reason.
        const innerIds = rendererState[
            blockChildren[2].componentIdx
        ].childrenInstructions
            .filter((child: any) => child && typeof child === "object")
            .map((child: any) => child.id);
        expect(innerIds).eqls(["inner"]);

        const outsideChildIds = rendererState[
            await resolvePathToNodeIdx("outside")
        ].childrenInstructions
            .filter((child: any) => child && typeof child === "object")
            .map((child: any) => child.id);
        expect(outsideChildIds.length).eq(1);
        expect(outsideChildIds[0]).toMatch(/^_id_\d+$/);
    });

    it("indentation inside <pre> makes lines different", async () => {
        // Four spaces against eight: on screen (and to Python) two different
        // lines, so neither interchangeable nor a w0232 distractor.
        const doenetML = `
    <parsons name="p" shuffleOrder="false">
        <label>Sum a list</label>
        <block><pre>def f(xs):</pre></block>
        <block><pre>    total = 0</pre></block>
        <block><pre>    for x in xs:</pre></block>
        <block><pre>        total += x</pre></block>
        <block><pre>    return total</pre></block>
        <block isDistractor><pre>        return total</pre></block>
    </parsons>
    `;
        const cases: { solution: number[]; credit: number }[] = [
            { solution: [1, 2, 3, 4, 5], credit: 1 },
            // the wrong-indentation distractor in place of the last line
            { solution: [1, 2, 3, 4, 6], credit: 0 },
        ];
        for (const { solution, credit } of cases) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            expect(getDiagnosticsByType(core).warnings.length).eq(0);
            const parsonsIdx = await resolvePathToNodeIdx("p");
            await arrange({ core, parsonsIdx, solution });
            const sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.creditAchievedIfSubmit, solution.join(",")).eq(credit);
            expect(new Set(sv.blockClasses).size).eq(6);
        }

        // two correct lines differing only in depth are not swappable
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <parsons name="p" shuffleOrder="false">
        <label>Nested</label>
        <block><pre>    x = 1</pre></block>
        <block><pre>        x = 1</pre></block>
    </parsons>
    `,
        });
        const parsonsIdx = await resolvePathToNodeIdx("p");
        await arrange({ core, parsonsIdx, solution: [2, 1] });
        expect(
            (await stateValuesOf(core, parsonsIdx)).creditAchievedIfSubmit,
        ).eq(0);
    });

    it("blocks stamped from one template are never interchangeable", async () => {
        // Same DoenetML and the same (empty) text, but different graphs,
        // images or preformatted lines: reversed is wrong.
        for (const template of [
            `<block><graph><point>($v, 1)</point></graph></block>`,
            `<block><image source="$v.png" /></block>`,
            `<block><pre>$v</pre></block>`,
            // even stamped lines that read the same are kept apart
            `<block>}</block>`,
        ]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <parsons name="p" shuffleOrder="false">
        <label>Stamped</label>
        <repeat for="1 2 3" valueName="v">${template}</repeat>
    </parsons>
    `,
            });
            const parsonsIdx = await resolvePathToNodeIdx("p");
            let sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.numBlocks, template).eq(3);
            expect(sv.blockClasses, template).eqls([1, 2, 3]);
            await arrange({ core, parsonsIdx, solution: [3, 2, 1] });
            sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.creditAchievedIfSubmit, template).eq(0);
        }
    });

    it("blocks written alike that draw differently are never interchangeable", async () => {
        // Each pair has the same text (none) and the same DoenetML, yet the
        // two draw different things: swapped is wrong.
        for (const pair of [
            // two composites with the same template, different values
            `<repeat for="1" valueName="v"><block><graph><point>($v, 1)</point></graph></block></repeat>
        <repeat for="2" valueName="v"><block><graph><point>($v, 1)</point></graph></block></repeat>`,
            // the same random content written twice
            `<block><graph><point>(<selectFromSequence from="1" to="1000000"/>, 1)</point></graph></block>
        <block><graph><point>(<selectFromSequence from="1" to="1000000"/>, 1)</point></graph></block>`,
            `<block><pre>x = <selectFromSequence from="1" to="1000000"/></pre></block>
        <block><pre>x = <selectFromSequence from="1" to="1000000"/></pre></block>`,
            // a block that extends another and adds a child of its own
            `<block name="a"><graph><point>(1,2)</point></graph></block>
        <block extend="$a"><graph><point>(5,6)</point></graph></block>`,
        ]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <parsons name="p" shuffleOrder="false">
        <label>Alike</label>
        ${pair}
    </parsons>
    `,
            });
            const parsonsIdx = await resolvePathToNodeIdx("p");
            let sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.numBlocks, pair).eq(2);
            expect(sv.blockClasses, pair).eqls([1, 2]);
            await arrange({ core, parsonsIdx, solution: [2, 1] });
            sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.creditAchievedIfSubmit, pair).eq(0);
        }
    });

    it("a reference to a block, or a plain extend, reads like the original", async () => {
        // The copy shows what the original shows, so the two still swap.
        for (const copy of [`$a`, `<block extend="$a" />`]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <parsons name="p" shuffleOrder="false">
        <label>Copies</label>
        <block>start</block>
        <block name="a">}</block>
        ${copy}
    </parsons>
    `,
            });
            const parsonsIdx = await resolvePathToNodeIdx("p");
            let sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.numBlocks, copy).eq(3);
            expect(sv.blockClasses, copy).eqls([1, 2, 2]);
            await arrange({ core, parsonsIdx, solution: [1, 3, 2] });
            sv = await stateValuesOf(core, parsonsIdx);
            expect(sv.creditAchievedIfSubmit, copy).eq(1);
        }
    });

    it("the w0232 warning is placed on the distractor", async () => {
        const { core } = await createTestCore({
            doenetML: `
    <parsons name="p" shuffleOrder="false">
        <label>Order the steps</label>
        <block>start</block>
        <block>}</block>
        <block isDistractor>}</block>
        <block isDistractor>  }</block>
    </parsons>
    `,
        });
        const warnings = getDiagnosticsByType(core).warnings;
        expect(warnings.map((w: any) => w.code)).eqls([
            "doenet-w0232",
            "doenet-w0232",
        ]);
        // lines 6 and 7 of the document hold the two distractors
        expect(warnings.map((w: any) => w.position?.start.line).sort()).eqls([
            6, 7,
        ]);
    });

    it("in the markup, blocks made by a named <repeat> get random ids, not r:1:1", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <parsons name="p">
        <label>Stamped</label>
        <repeat name="r" for="1 2 3" valueName="v"><block><p>line $v</p></block></repeat>
    </parsons>
    <repeat name="s" for="1 2" valueName="w"><p>outside $w</p></repeat>
    `,
        });
        const rendererState = (core as any).core.rendererInstructionBuilder
            .rendererState;
        const ids: string[] = [];
        function collectIds(instructions: any) {
            for (const child of instructions ?? []) {
                if (child && typeof child === "object") {
                    ids.push(child.id);
                    collectIds(
                        rendererState[child.componentIdx]?.childrenInstructions,
                    );
                }
            }
        }
        collectIds(
            rendererState[await resolvePathToNodeIdx("p")].childrenInstructions,
        );
        expect(ids.length).toBeGreaterThanOrEqual(6);
        for (const id of ids) {
            expect(id).toMatch(/^_oid_[0-9a-f]{12}$/);
        }

        // outside a parsons, indexed root names are kept
        const allIds = Object.values(rendererState)
            .flatMap((state: any) => state.childrenInstructions ?? [])
            .filter((child: any) => child && typeof child === "object")
            .map((child: any) => child.id);
        expect(allIds.some((id: string) => /^s:\d/.test(id))).eq(true);
    });
});

/**
 * A `<parsons>` with the given blocks, kept in written order, after
 * `prelude`; its block classes, and the credit when the blocks are placed
 * in the solution in the order `solution`.
 */
async function classesAndCredit({
    prelude = "",
    blocks,
    solution,
}: {
    prelude?: string;
    blocks: string;
    solution: number[];
}) {
    const { core, resolvePathToNodeIdx } = await createTestCore({
        doenetML: `${prelude}
    <parsons name="p" shuffleOrder="false">
        <label>Alike</label>
        ${blocks}
    </parsons>
    `,
    });
    const parsonsIdx = await resolvePathToNodeIdx("p");
    const classes = (await stateValuesOf(core, parsonsIdx)).blockClasses;
    await arrange({ core, parsonsIdx, solution });
    const credit = (await stateValuesOf(core, parsonsIdx))
        .creditAchievedIfSubmit;
    return { classes, credit };
}

const graphOf = (point: string) => `<graph><point>${point}</point></graph>`;
const random = `<selectFromSequence from="1" to="1000000"/>`;
const twoRepeatItems = `<repeat name="r" for="1 2" valueName="v"><block name="t">${graphOf("($v, 1)")}</block></repeat>`;

describe("Parsons: which blocks are interchangeable @group1", async () => {
    // Each pair draws two different things, so swapped is wrong: every
    // block is a class of its own. Each passed before (cycle-7 review).
    const drawDifferently: {
        why: string;
        prelude?: string;
        blocks: string;
        solution: number[];
        classes: number[];
    }[] = [
        // the key is the source as written, not dedented
        {
            why: "a two-line <pre> indented 4 and 8 spaces after its first line",
            blocks: `<block><pre>else:
    x = 1</pre></block>
        <block><pre>else:
        x = 1</pre></block>`,
            solution: [2, 1],
            classes: [1, 2],
        },
        {
            why: "a three-line <pre> with and without indentation",
            blocks: `<block><pre>if (a) {
        b();
}</pre></block>
        <block><pre>if (a) {
    b();
}</pre></block>`,
            solution: [2, 1],
            classes: [1, 2],
        },
        // a copy of a block with no key has no key
        {
            why: "a reference to a block that extends another and adds a graph",
            blocks: `<block name="a">${graphOf("(1,2)")}</block>
        <block name="b" extend="$a">${graphOf("(5,6)")}</block>
        $b`,
            solution: [3, 2, 1],
            classes: [1, 2, 3],
        },
        {
            why: "a plain extend of a block that extends another and adds a graph",
            blocks: `<block name="a">${graphOf("(1,2)")}</block>
        <block name="b" extend="$a">${graphOf("(5,6)")}</block>
        <block extend="$b" />`,
            solution: [3, 2, 1],
            classes: [1, 2, 3],
        },
        {
            why: "a copy of a block that extends another and adds a graph",
            blocks: `<block name="a">${graphOf("(1,2)")}</block>
        <block name="b" extend="$a">${graphOf("(5,6)")}</block>
        <block copy="$b" />`,
            solution: [3, 2, 1],
            classes: [1, 2, 3],
        },
        {
            why: "references to two items of a <repeat> outside the parsons",
            prelude: twoRepeatItems,
            blocks: `$r[1]
        $r[2]`,
            solution: [2, 1],
            classes: [1, 2],
        },
        {
            why: "references to the blocks of two items of a <repeat> outside",
            prelude: twoRepeatItems,
            blocks: `$r[1].t
        $r[2].t`,
            solution: [2, 1],
            classes: [1, 2],
        },
        {
            why: "plain extends of the blocks of two items of a <repeat> outside",
            prelude: twoRepeatItems,
            blocks: `<block extend="$r[1].t" />
        <block extend="$r[2].t" />`,
            solution: [2, 1],
            classes: [1, 2],
        },
        {
            why: "copies of the blocks of two items of a <repeat> outside",
            prelude: twoRepeatItems,
            blocks: `<block copy="$r[1].t" />
        <block copy="$r[2].t" />`,
            solution: [2, 1],
            classes: [1, 2],
        },
        {
            why: "references to two <group>s outside, each with its own n",
            prelude: `<group name="g1"><number name="n" hide>1</number><block>${graphOf("($n, 1)")}</block></group>
    <group name="g2"><number name="n" hide>2</number><block>${graphOf("($n, 1)")}</block></group>`,
            blocks: `$g1
        $g2`,
            solution: [2, 1],
            classes: [1, 2],
        },
        // an unlinked copy inside a block draws its random values afresh
        {
            why: "<point copy> of a random point",
            prelude: `<graph hide><point name="P">(${random}, 1)</point></graph>`,
            blocks: `<block><graph><point copy="$P" /></graph></block>
        <block><graph><point copy="$P" /></graph></block>`,
            solution: [2, 1],
            classes: [1, 2],
        },
        {
            why: "<graph copy> of a graph with a random point",
            prelude: `<graph name="G" hide><point>(${random}, 1)</point></graph>`,
            blocks: `<block><graph copy="$G" /></block>
        <block><graph copy="$G" /></block>`,
            solution: [2, 1],
            classes: [1, 2],
        },
        {
            why: "<pre copy> of random code",
            prelude: `<pre name="code" hide>x = ${random}</pre>`,
            blocks: `<block><pre copy="$code" /></block>
        <block><pre copy="$code" /></block>`,
            solution: [2, 1],
            classes: [1, 2],
        },
        // the block's own attributes change what it draws
        {
            why: "style numbers 1 and 2 on a graph block",
            blocks: `<block styleNumber="1">${graphOf("(1,2)")}</block>
        <block styleNumber="2">${graphOf("(1,2)")}</block>`,
            solution: [2, 1],
            classes: [1, 2],
        },
        {
            why: "a plain extend with a style number of its own",
            blocks: `<block name="a">${graphOf("(1,2)")}</block>
        <block extend="$a" styleNumber="3" />`,
            solution: [2, 1],
            classes: [1, 2],
        },
        {
            why: "a copy with a style number of its own",
            blocks: `<block name="a">${graphOf("(1,2)")}</block>
        <block copy="$a" styleNumber="2" />`,
            solution: [2, 1],
            classes: [1, 2],
        },
        {
            why: "a disabled input block and an enabled one",
            blocks: `<block disabled><textInput /></block>
        <block><textInput /></block>`,
            solution: [2, 1],
            classes: [1, 2],
        },
        // numbered by its place in the document
        {
            why: "two numbered equations, (1) and (2)",
            blocks: `<block><men>x = 1</men></block>
        <block><men>x = 1</men></block>`,
            solution: [2, 1],
            classes: [1, 2],
        },
    ];

    for (const { why, prelude, blocks, solution, classes } of drawDifferently) {
        it(`never interchangeable: ${why}`, async () => {
            const result = await classesAndCredit({
                prelude,
                blocks,
                solution,
            });
            expect(result.classes).eqls(classes);
            expect(result.credit).eq(0);
        });
    }

    it("a distractor that references another repeat item is not accepted", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `${twoRepeatItems}
    <parsons name="p" shuffleOrder="false">
        <label>Alike</label>
        $r[1]
        <block isDistractor extend="$r[2].t" />
    </parsons>
    `,
        });
        expect(
            getDiagnosticsByType(core).warnings.map((w: any) => w.code),
        ).not.toContain("doenet-w0232");
        const parsonsIdx = await resolvePathToNodeIdx("p");
        await arrange({ core, parsonsIdx, solution: [2] });
        expect(
            (await stateValuesOf(core, parsonsIdx)).creditAchievedIfSubmit,
        ).eq(0);
    });

    // Blocks that draw the same thing still swap.
    const drawTheSame: {
        why: string;
        prelude?: string;
        blocks: string;
        solution: number[];
        classes: number[];
    }[] = [
        {
            why: "a reference to a block",
            blocks: `<block>start</block>
        <block name="a">}</block>
        $a`,
            solution: [1, 3, 2],
            classes: [1, 2, 2],
        },
        {
            why: "a plain extend",
            blocks: `<block>start</block>
        <block name="a">}</block>
        <block extend="$a" />`,
            solution: [1, 3, 2],
            classes: [1, 2, 2],
        },
        {
            why: "an extend and a reference",
            blocks: `<block name="a">}</block>
        <block extend="$a" />
        $a`,
            solution: [3, 1, 2],
            classes: [1, 1, 1],
        },
        {
            why: "a reference to a reference",
            blocks: `<block name="a">}</block>
        <block>mid</block>
        <block name="b" extend="$a" />
        $b`,
            solution: [4, 2, 3, 1],
            classes: [1, 2, 1, 1],
        },
        {
            why: "an extend written with an empty tag pair, and a name",
            blocks: `<block name="a">}</block>
        <block>mid</block>
        <block name="c" extend="$a"></block>`,
            solution: [3, 2, 1],
            classes: [1, 2, 1],
        },
        {
            why: "a copy of a block",
            blocks: `<block name="a">${graphOf("(1,2)")}</block>
        <block>mid</block>
        <block copy="$a" />`,
            solution: [3, 2, 1],
            classes: [1, 2, 1],
        },
        {
            why: "the same text",
            blocks: `<block>}</block>
        <block>mid</block>
        <block>}</block>`,
            solution: [3, 2, 1],
            classes: [1, 2, 1],
        },
        {
            why: "the same math",
            blocks: `<block><p>Let <m>x^2 = 1</m>.</p></block>
        <block>mid</block>
        <block><p>Let <m>x^2 = 1</m>.</p></block>`,
            solution: [3, 2, 1],
            classes: [1, 2, 1],
        },
        {
            why: "the same one-line <pre>",
            blocks: `<block><pre>    }</pre></block>
        <block>mid</block>
        <block><pre>    }</pre></block>`,
            solution: [3, 2, 1],
            classes: [1, 2, 1],
        },
        {
            why: "the same two-line <pre>",
            blocks: `<block><pre>else:
    x = 1</pre></block>
        <block>mid</block>
        <block><pre>else:
    x = 1</pre></block>`,
            solution: [3, 2, 1],
            classes: [1, 2, 1],
        },
        {
            why: "code whose text says copy = or <select",
            blocks: `<block><pre>copy = a &lt;select b</pre></block>
        <block>mid</block>
        <block><pre>copy = a &lt;select b</pre></block>`,
            solution: [3, 2, 1],
            classes: [1, 2, 1],
        },
        {
            why: "the same graph",
            blocks: `<block>${graphOf("(1,2)")}</block>
        <block>mid</block>
        <block>${graphOf("(1,2)")}</block>`,
            solution: [3, 2, 1],
            classes: [1, 2, 1],
        },
        {
            why: "references to one random number written elsewhere",
            prelude: `<selectFromSequence name="r" from="1" to="1000000" />`,
            blocks: `<block>${graphOf("($r, 1)")}</block>
        <block>x = $r</block>
        <block>${graphOf("($r, 1)")}</block>`,
            solution: [3, 2, 1],
            classes: [1, 2, 1],
        },
        {
            why: "a linked extend of a random point written elsewhere",
            prelude: `<graph hide><point name="P">(${random}, 1)</point></graph>`,
            blocks: `<block><graph><point extend="$P" /></graph></block>
        <block>mid</block>
        <block><graph><point extend="$P" /></graph></block>`,
            solution: [3, 2, 1],
            classes: [1, 2, 1],
        },
        {
            why: "a blank math input",
            blocks: `<block><m>x = <mathInput/></m></block>
        <block>mid</block>
        <block><m>x = <mathInput/></m></block>`,
            solution: [3, 2, 1],
            classes: [1, 2, 1],
        },
        {
            why: "a comment that names a tag",
            blocks: `<block>x<!-- not a <select> --></block>
        <block>mid</block>
        <block>x<!-- not a <select> --></block>`,
            solution: [3, 2, 1],
            classes: [1, 2, 1],
        },
        {
            why: "names, isDistractor and hide on the block's own tag",
            blocks: `<block name="x1">}</block>
        <block>mid</block>
        <block name="x2" isDistractor="false" hide="false">}</block>`,
            solution: [3, 2, 1],
            classes: [1, 2, 1],
        },
    ];

    for (const { why, prelude, blocks, solution, classes } of drawTheSame) {
        it(`interchangeable: ${why}`, async () => {
            const result = await classesAndCredit({
                prelude,
                blocks,
                solution,
            });
            expect(result.classes).eqls(classes);
            expect(result.credit).eq(1);
        });
    }
});

/**
 * Classes and credit for the last `<parsons>` in `doenetML`, found by type
 * (it may sit inside a composite), with the blocks placed in the order
 * `solution`.
 */
async function classesAndCreditOfDocument(
    doenetML: string,
    solution: number[],
) {
    const { core } = await createTestCore({ doenetML });
    let all = await core.returnAllStateVariables(false, true);
    const parsonsIdx = Object.keys(all)
        .map(Number)
        .filter((i) => all[i]?.componentType === "parsons")
        .pop()!;
    const classes = all[parsonsIdx].stateValues.blockClasses;
    await arrange({ core, parsonsIdx, solution });
    all = await core.returnAllStateVariables(false, true);
    return {
        classes,
        credit: all[parsonsIdx].stateValues.creditAchievedIfSubmit,
    };
}

describe("Parsons: interchangeable blocks, cycle 10 @group1", async () => {
    const closingLines = `<parsons shuffleOrder="false"><label>L</label>
<block>if (x) {</block>
<block>}</block>
<block>}</block>
</parsons>`;

    // A whole parsons inside a composite: its blocks are written in it, so
    // the two closing lines still swap.
    for (const [why, doenetML] of [
        ["written plainly", closingLines],
        ["inside a <problem>", `<problem>${closingLines}</problem>`],
        ["inside a <group>", `<group>${closingLines}</group>`],
        [
            "inside a <select> option",
            `<select><option>${closingLines}</option></select>`,
        ],
        [
            "inside a <problem> in a <select> option",
            `<select><option><problem>${closingLines}</problem></option></select>`,
        ],
        [
            "inside a <conditionalContent>",
            `<conditionalContent condition="true">${closingLines}</conditionalContent>`,
        ],
        [
            "inside a <repeat>",
            `<repeat for="1" valueName="v">${closingLines}</repeat>`,
        ],
    ]) {
        it(`a parsons ${why} keeps identical blocks interchangeable`, async () => {
            const result = await classesAndCreditOfDocument(
                doenetML,
                [1, 3, 2],
            );
            expect(result.classes).eqls([1, 2, 2]);
            expect(result.credit).eq(1);
        });
    }

    // Names in a block refer to what is in scope where it was written, so
    // a copy of a block written elsewhere is not interchangeable with a
    // block written alike in the parsons.
    const twoScopes = (inner: string, copy: string, wrapper = "section") =>
        `<${wrapper} name="s1"><number name="n" hide>1</number>
  <block name="a">${inner}</block></${wrapper}>
<${wrapper} name="s2"><number name="n" hide>2</number>
<parsons shuffleOrder="false"><label>L</label>
<block>${inner}</block>
${copy}
</parsons></${wrapper}>`;
    const graphN = `<graph><point>($n,1)</point></graph>`;
    const drawDifferently: [string, string][] = [
        ["a reference to a block in another section", twoScopes(graphN, "$a")],
        [
            "a plain extend of a block in another section",
            twoScopes(graphN, `<block extend="$a"/>`),
        ],
        [
            "a copy of a block in another section",
            twoScopes(graphN, `<block copy="$a"/>`),
        ],
        [
            "a reference to a block in another <div>",
            twoScopes(graphN, "$a", "div"),
        ],
        [
            "references to blocks of two sections",
            `<section name="s1"><number name="n" hide>1</number><block name="a">${graphN}</block></section>
<section name="s2"><number name="n" hide>2</number><block name="a">${graphN}</block></section>
<parsons shuffleOrder="false"><label>L</label>
$s1.a
$s2.a
</parsons>`,
        ],
        [
            "references to blocks of two parsons in two problems",
            `<problem name="q1"><number name="n" hide>1</number><parsons name="p1"><label>L</label><block name="a">${graphN}</block><block>z</block></parsons></problem>
<problem name="q2"><number name="n" hide>2</number><parsons name="p2"><label>L</label><block name="a">${graphN}</block><block>z</block></parsons></problem>
<parsons shuffleOrder="false"><label>L</label>
$q1.a
$q2.a
</parsons>`,
        ],
        [
            "a <pre> that names a text of another section",
            `<section name="s1"><text name="w" hide>x</text><block name="a"><pre>return $w</pre></block></section>
<section name="s2"><text name="w" hide>y</text>
<parsons shuffleOrder="false"><label>L</label>
<block><pre>return $w</pre></block>
$a
</parsons></section>`,
        ],
        // indentation typed as no-break or em spaces is drawn
        [
            "a line indented with no-break spaces",
            `<parsons shuffleOrder="false"><label>L</label>
<block>    return x</block>
<block>return x</block>
</parsons>`,
        ],
        [
            "a line indented with em spaces",
            `<parsons shuffleOrder="false"><label>L</label>
<block>  return x</block>
<block>return x</block>
</parsons>`,
        ],
        // an <answer> makes a shuffled <choiceInput> with no tag written
        [
            "two <answer shuffleOrder> blocks",
            `<parsons shuffleOrder="false"><label>L</label>
<block><answer shuffleOrder><choice credit="1">a</choice><choice>b</choice><choice>c</choice><choice>d</choice><choice>e</choice><choice>f</choice></answer></block>
<block><answer shuffleOrder><choice credit="1">a</choice><choice>b</choice><choice>c</choice><choice>d</choice><choice>e</choice><choice>f</choice></answer></block>
</parsons>`,
        ],
        // comment marks inside attribute values do not hide a tag
        [
            "random content between two values holding comment marks",
            `<parsons shuffleOrder="false"><label>L</label>
<block><textInput prefill="&lt;!--"/>${graphOf(`(${random}, 1)`)}<textInput prefill="--&gt;"/></block>
<block><textInput prefill="&lt;!--"/>${graphOf(`(${random}, 1)`)}<textInput prefill="--&gt;"/></block>
</parsons>`,
        ],
        [
            "random content between two raw comment marks in values",
            `<parsons shuffleOrder="false"><label>L</label>
<block><textInput prefill="<!--"/>${graphOf(`(${random}, 1)`)}<textInput prefill="-->"/></block>
<block><textInput prefill="<!--"/>${graphOf(`(${random}, 1)`)}<textInput prefill="-->"/></block>
</parsons>`,
        ],
    ];
    for (const [why, doenetML] of drawDifferently) {
        it(`never interchangeable: ${why}`, async () => {
            const result = await classesAndCreditOfDocument(doenetML, [2, 1]);
            expect(result.classes).eqls([1, 2]);
            expect(result.credit).eq(0);
        });
    }

    const drawTheSame: [string, string][] = [
        [
            "two references to one block written elsewhere",
            `<section name="s1"><number name="n" hide>1</number><block name="a">${graphN}</block></section>
<parsons shuffleOrder="false"><label>L</label>
$a
<block>mid</block>
$a
</parsons>`,
        ],
        [
            "a reference to a block written in the same parsons",
            `<parsons shuffleOrder="false"><label>L</label>
<block name="a">${graphN}</block>
<block>mid</block>
$a
</parsons><number name="n" hide>1</number>`,
        ],
        [
            "two <answer>s without shuffleOrder",
            `<parsons shuffleOrder="false"><label>L</label>
<block><answer><choice credit="1">a</choice><choice>b</choice></answer></block>
<block>mid</block>
<block><answer><choice credit="1">a</choice><choice>b</choice></answer></block>
</parsons>`,
        ],
        [
            "lines with the same no-break-space indentation",
            `<parsons shuffleOrder="false"><label>L</label>
<block>  return x</block>
<block>mid</block>
<block>  return x</block>
</parsons>`,
        ],
    ];
    for (const [why, doenetML] of drawTheSame) {
        it(`interchangeable: ${why}`, async () => {
            const result = await classesAndCreditOfDocument(
                doenetML,
                [3, 2, 1],
            );
            expect(result.classes).eqls([1, 2, 1]);
            expect(result.credit).eq(1);
        });
    }
});
