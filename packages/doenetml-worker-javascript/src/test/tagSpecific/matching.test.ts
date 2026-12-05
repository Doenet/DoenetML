import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { clearMatches, setMatch, submitAnswer } from "../utils/actions";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { calculateMatchingCredit } from "../../components/Matching";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * The Runestone "dates" cardsort plus a distractor response and a
 * distractor premise. Premises (authored order): Louisiana Purchase,
 * Gettysburg, Moon landing (distractor). Responses: 1803, 1863, 1776
 * (distractor).
 */
function dates(attributes = "") {
    return `
    <matching name="m"${attributes ? " " + attributes : ""}>
        <label>Match each event with its year</label>
        <match><premise>Louisiana Purchase</premise><response>1803</response></match>
        <match><premise>Battle of Gettysburg</premise><response>1863</response></match>
        <match><response>1776</response></match>
        <premise>The Moon landing</premise>
    </matching>
    <p>Credit: <number extend="$m.creditAchieved" name="ca" /></p>
    `;
}

async function stateValuesOf(core: any, componentIdx: number) {
    return (await core.returnAllStateVariables(false, true))[componentIdx]
        .stateValues;
}

describe("calculateMatchingCredit", () => {
    it("scores each premise by set overlap", () => {
        const correct = [[1], [2], []];
        expect(
            calculateMatchingCredit({
                matched: [[1], [2], []],
                correct,
                matchPartial: true,
            }),
        ).eq(1);
        expect(
            calculateMatchingCredit({
                matched: [[1], [3], []],
                correct,
                matchPartial: true,
            }),
        ).closeTo(2 / 3, 1e-12);
        expect(
            calculateMatchingCredit({
                matched: [[1], [3], []],
                correct,
                matchPartial: false,
            }),
        ).eq(0);
        // a distractor premise that was matched loses its share
        expect(
            calculateMatchingCredit({
                matched: [[1], [2], [3]],
                correct,
                matchPartial: true,
            }),
        ).closeTo(2 / 3, 1e-12);
    });

    it("many-to-many uses intersection over union", () => {
        expect(
            calculateMatchingCredit({
                matched: [[1, 3]],
                correct: [[1, 2]],
                matchPartial: true,
            }),
        ).closeTo(1 / 3, 1e-12);
        expect(
            calculateMatchingCredit({
                matched: [],
                correct: [],
                matchPartial: true,
            }),
        ).eq(0);
    });
});

describe("Matching tag tests @group1", async () => {
    it("structure: <match> is unwrapped, correct matches, distractors", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: dates(),
        });
        const sv = await stateValuesOf(core, await resolvePathToNodeIdx("m"));

        expect(sv.numPremises).eq(3);
        expect(sv.numResponses).eq(3);
        expect(sv.correctMatches).eqls([[1], [2], []]);
        expect(sv.premiseTexts).eqls([
            "Louisiana Purchase",
            "Battle of Gettysburg",
            "The Moon landing",
        ]);
        expect(sv.responseTexts).eqls(["1803", "1863", "1776"]);
        expect(sv.premisesLabel).eq("Items");
        expect(sv.responsesLabel).eq("Matches");
        expect(sv.matchPartial).eq(true);
        expect(sv.matchedResponses).eqls([[], [], []]);
        // only the distractor premise is right while nothing is matched
        expect(sv.creditAchievedIfSubmit).closeTo(1 / 3, 1e-12);
        expect(sv.premiseChildIndices.length).eq(3);
        expect(sv.responseChildIndices.length).eq(3);
        expect(getDiagnosticsByType(core).warnings.length).eq(0);
        expect(getDiagnosticsByType(core).accessibility.length).eq(0);
    });

    it("setMatch replaces in single mode; submit records credit and responses", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: dates(),
        });
        const mIdx = await resolvePathToNodeIdx("m");

        await setMatch({ componentIdx: mIdx, premise: 1, response: 2, core });
        await setMatch({ componentIdx: mIdx, premise: 1, response: 1, core });
        await setMatch({ componentIdx: mIdx, premise: 2, response: 2, core });
        let sv = await stateValuesOf(core, mIdx);
        expect(sv.matchedResponses).eqls([[1], [2], []]);
        expect(sv.currentResponses).eqls(["1803", "1863", ""]);
        expect(sv.creditAchievedIfSubmit).eq(1);
        expect(sv.creditAchieved).eq(0);

        await submitAnswer({ componentIdx: mIdx, core });
        sv = await stateValuesOf(core, mIdx);
        expect(sv.creditAchieved).eq(1);
        expect(sv.submittedResponses).eqls(["1803", "1863", ""]);
        expect(sv.numSubmissions).eq(1);

        // matching the distractor premise costs its share
        await setMatch({ componentIdx: mIdx, premise: 3, response: 3, core });
        await submitAnswer({ componentIdx: mIdx, core });
        sv = await stateValuesOf(core, mIdx);
        expect(sv.creditAchieved).closeTo(2 / 3, 1e-12);

        await setMatch({
            componentIdx: mIdx,
            premise: 3,
            response: 3,
            matched: false,
            core,
        });
        sv = await stateValuesOf(core, mIdx);
        expect(sv.matchedResponses).eqls([[1], [2], []]);

        await clearMatches({ componentIdx: mIdx, core });
        sv = await stateValuesOf(core, mIdx);
        expect(sv.matchedResponses).eqls([[], [], []]);
    });

    it("matchPartial false is all-or-nothing", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: dates(`matchPartial="false"`),
        });
        const mIdx = await resolvePathToNodeIdx("m");
        await setMatch({ componentIdx: mIdx, premise: 1, response: 1, core });
        let sv = await stateValuesOf(core, mIdx);
        expect(sv.creditAchievedIfSubmit).eq(0);
        await setMatch({ componentIdx: mIdx, premise: 2, response: 2, core });
        sv = await stateValuesOf(core, mIdx);
        expect(sv.creditAchievedIfSubmit).eq(1);
    });

    it("many-one: several premises share one response", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
            <matching name="m" shuffleOrder="false">
                <shortDescription>Sums</shortDescription>
                <match><premise>2+3</premise><premise>4+1</premise><response>5</response></match>
                <match><premise>12+2</premise><response>14</response></match>
            </matching>`,
        });
        const mIdx = await resolvePathToNodeIdx("m");
        let sv = await stateValuesOf(core, mIdx);
        expect(sv.correctMatches).eqls([[1], [1], [2]]);
        for (const [premise, response] of [
            [1, 1],
            [2, 1],
            [3, 2],
        ]) {
            await setMatch({ componentIdx: mIdx, premise, response, core });
        }
        sv = await stateValuesOf(core, mIdx);
        expect(sv.creditAchievedIfSubmit).eq(1);
    });

    it("many-to-many with matches references", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
            <matching name="m" allowMultipleMatches shuffleOrder="false">
                <label>Cards</label>
                <premise matches="$jack $heart">Jack of Hearts</premise>
                <premise matches="$queen $spade">Queen of Spades</premise>
                <premise>Joker</premise>
                <response name="jack">Jack</response>
                <response name="queen">Queen</response>
                <response name="heart">Heart</response>
                <response name="spade">Spade</response>
                <response name="club">Club</response>
            </matching>`,
        });
        const mIdx = await resolvePathToNodeIdx("m");
        let sv = await stateValuesOf(core, mIdx);
        expect(sv.correctMatches).eqls([[1, 3], [2, 4], []]);

        await setMatch({ componentIdx: mIdx, premise: 1, response: 3, core });
        await setMatch({ componentIdx: mIdx, premise: 1, response: 1, core });
        sv = await stateValuesOf(core, mIdx);
        // multiple mode adds rather than replaces, kept sorted
        expect(sv.matchedResponses[0]).eqls([1, 3]);
        await setMatch({ componentIdx: mIdx, premise: 2, response: 2, core });
        sv = await stateValuesOf(core, mIdx);
        // premise 2 has 1 of 2: 1/2; premise 1: 1; joker: 1
        expect(sv.creditAchievedIfSubmit).closeTo((1 + 0.5 + 1) / 3, 1e-12);
        expect(getDiagnosticsByType(core).warnings.length).eq(0);
    });

    it("warnings: no premises, no responses, bad reference, multiple matches, missing name", async () => {
        let { core } = await createTestCore({
            doenetML: `<matching><label>x</label><response>a</response></matching>`,
        });
        expect(
            getDiagnosticsByType(core).warnings.map((w: any) => w.code),
        ).toContain("doenet-w0166");

        ({ core } = await createTestCore({
            doenetML: `<matching><label>x</label><premise>a</premise></matching>`,
        }));
        expect(
            getDiagnosticsByType(core).warnings.map((w: any) => w.code),
        ).toContain("doenet-w0167");

        ({ core } = await createTestCore({
            doenetML: `<matching><label>x</label><premise matches="$p2">a</premise><premise name="p2">b</premise><response>c</response></matching>`,
        }));
        expect(
            getDiagnosticsByType(core).warnings.map((w: any) => w.code),
        ).toContain("doenet-w0168");

        ({ core } = await createTestCore({
            doenetML: `<matching><label>x</label><premise matches="$r1 $r2">a</premise><response name="r1">1</response><response name="r2">2</response></matching>`,
        }));
        expect(
            getDiagnosticsByType(core).warnings.map((w: any) => w.code),
        ).toContain("doenet-w0169");

        ({ core } = await createTestCore({
            doenetML: `<matching><match><premise>a</premise><response>1</response><response>2</response></match></matching>`,
        }));
        const diagnostics = getDiagnosticsByType(core);
        expect(diagnostics.warnings.map((w: any) => w.code)).toContain(
            "doenet-w0170",
        );
        expect(diagnostics.accessibility.length).eq(1);
    });

    it("orders are variant-seeded permutations, stable per variant", async () => {
        const seen = new Set<string>();
        for (const requestedVariantIndex of [1, 2, 3, 4, 5]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: dates(),
                requestedVariantIndex,
            });
            const sv = await stateValuesOf(
                core,
                await resolvePathToNodeIdx("m"),
            );
            expect([...sv.premiseOrder].sort()).eqls([1, 2, 3]);
            expect([...sv.responseOrder].sort()).eqls([1, 2, 3]);
            expect(sv.generatedVariantInfo.indices).eqls([
                ...sv.premiseOrder,
                ...sv.responseOrder,
            ]);
            seen.add([...sv.premiseOrder, ...sv.responseOrder].join(","));
        }
        // 3! * 3! = 36 unique variants, so five requests are five orders
        expect(seen.size).eq(5);
    });

    it("shuffleOrder false keeps document order", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: dates(`shuffleOrder="false"`),
            requestedVariantIndex: 2,
        });
        const sv = await stateValuesOf(core, await resolvePathToNodeIdx("m"));
        expect(sv.premiseOrder).eqls([1, 2, 3]);
        expect(sv.responseOrder).eqls([1, 2, 3]);
    });

    it("hidden items take no part", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
            <matching name="m" shuffleOrder="false">
                <label>x</label>
                <match><premise>a</premise><response>1</response></match>
                <match><premise hide>b</premise><response>2</response></match>
            </matching>`,
        });
        const mIdx = await resolvePathToNodeIdx("m");
        await setMatch({ componentIdx: mIdx, premise: 2, response: 2, core });
        await setMatch({ componentIdx: mIdx, premise: 1, response: 1, core });
        const sv = await stateValuesOf(core, mIdx);
        expect(sv.activePremiseIndices).eqls([1]);
        expect(sv.matchedResponses).eqls([[1], []]);
        expect(sv.creditAchievedIfSubmit).eq(1);
    });
});
