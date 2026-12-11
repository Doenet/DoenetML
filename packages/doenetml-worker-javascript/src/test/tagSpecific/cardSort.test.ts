import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import {
    clearMatches,
    submitAnswer,
    updateBooleanInputValue,
} from "../utils/actions";
import { getDiagnosticsByType } from "../utils/diagnostics";
import CardSort, { restorePileOfCard } from "../../components/CardSort";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Two piles and a loose card. Cards in the order written: a1, a2 (pile 1 of
 * the key), b1, b2, b3 (pile 2), c (alone).
 */
function equal(attributes = "") {
    return `
    <cardSort name="s"${attributes ? " " + attributes : ""}>
        <label>Put together the cards that are equal</label>
        <pile><card>a1</card><card>a2</card></pile>
        <pile><card>b1</card><card>b2</card><card>b3</card></pile>
        <card>c</card>
    </cardSort>
    <p>Credit: <number extend="$s.creditAchieved" name="ca" /></p>
    `;
}

/** The correct sorting of `equal()`, by authored card index. */
const KEY: [number, number | "new"][] = [
    [1, "new"],
    [2, 1],
    [3, "new"],
    [4, 2],
    [5, 2],
    [6, "new"],
];

async function stateValuesOf(core: any, componentIdx: number) {
    return (await core.returnAllStateVariables(false, true))[componentIdx]
        .stateValues;
}

/**
 * The display slot of the card written `card`th (counting from 1). The
 * actions take display slots only; tests name cards in the order written
 * and translate here.
 */
async function slotOf(core: any, componentIdx: number, card: number) {
    const { premiseOrder } = await stateValuesOf(core, componentIdx);
    return premiseOrder.indexOf(card) + 1;
}

async function setPile({
    core,
    componentIdx,
    card,
    premiseSlot,
    pile,
    matched = true,
}: {
    core: any;
    componentIdx: number;
    card?: number;
    premiseSlot?: any;
    pile?: number | string;
    matched?: boolean;
}) {
    if (card !== undefined) {
        premiseSlot = await slotOf(core, componentIdx, card);
    }
    await core.requestAction({
        componentIdx,
        actionName: "setMatch",
        args: { premiseSlot, pile, matched },
    });
}

async function setMatchWith({
    core,
    componentIdx,
    card,
    ontoCard,
    premiseSlot,
    ontoPremiseSlot,
}: {
    core: any;
    componentIdx: number;
    card?: number;
    ontoCard?: number;
    premiseSlot?: any;
    ontoPremiseSlot?: any;
}) {
    if (card !== undefined) {
        premiseSlot = await slotOf(core, componentIdx, card);
    }
    if (ontoCard !== undefined) {
        ontoPremiseSlot = await slotOf(core, componentIdx, ontoCard);
    }
    await core.requestAction({
        componentIdx,
        actionName: "setMatchWith",
        args: { premiseSlot, ontoPremiseSlot },
    });
}

async function sortCorrectly(core: any, componentIdx: number) {
    for (const [card, pile] of KEY) {
        await setPile({ core, componentIdx, card, pile });
    }
}

function warningCodes(core: any) {
    return getDiagnosticsByType(core).warnings.map((w: any) => w.code);
}

describe("CardSort renderer", { tags: ["internal"] }, () => {
    it("is drawn by <matching>'s renderer", () => {
        // There is no cardSort renderer; the matching renderer has the open
        // mode.
        expect(CardSort.rendererType).toBe("matching");
    });
});

describe("restorePileOfCard", { tags: ["internal"] }, () => {
    it("keeps one positive whole pile number per card, else the pool", () => {
        expect(restorePileOfCard([[1], [], [2], [1]], 4)).eqls([1, 0, 2, 1]);
        // more than one value, a non-integer, below 1, not a list
        expect(restorePileOfCard([[1, 2], [1.5], [0], [-3], 4, ["2"]], 6)).eqls(
            [0, 0, 0, 0, 0, 0],
        );
        // a saved state of another length puts every card in the pool
        expect(restorePileOfCard([[1], [1], [2]], 4)).eqls([0, 0, 0, 0]);
        expect(restorePileOfCard([[1], [1], [2], [2], [3]], 4)).eqls([
            0, 0, 0, 0,
        ]);
        expect(restorePileOfCard([], 3)).eqls([0, 0, 0]);
        // no valid state holds a pile number above the number of cards
        expect(restorePileOfCard([[5], [4], [1], [2]], 4)).eqls([0, 4, 1, 2]);
        expect(restorePileOfCard(undefined, 2)).eqls([0, 0]);
    });
});

describe("CardSort tag tests @group1", async () => {
    it(
        "structure: <pile> and <card> unwrap through <match> and <premise>; the key",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: equal(`shuffleOrder="false"`),
            });
            const sIdx = await resolvePathToNodeIdx("s");
            const sv = await stateValuesOf(core, sIdx);

            expect(sv.numPremises).eq(6);
            expect(sv.premiseTexts).eqls(["a1", "a2", "b1", "b2", "b3", "c"]);
            // each pile a key pile, the loose card a pile of its own
            expect(sv.correctMatches).eqls([[1], [1], [2], [2], [2], [3]]);
            expect(sv.numKeyPiles).eq(3);
            expect(sv.matchPartial).eq(false);
            expect(sv.showNumPiles).eq(false);
            expect(sv.poolLabel).eq("Cards");
            expect(sv.pilesLabel).eq("Piles");
            expect(sv.premisesLabel).eq("Cards");
            expect(sv.responsesLabel).eq("Piles");
            expect(sv.allowMultipleMatches).eq(false);
            expect(sv.openSort).eq(true);
            expect(sv.numPilesMade).eq(0);
            expect(sv.currentResponses).eqls([0, 0, 0, 0, 0, 0]);
            // nothing placed: nothing is right
            expect(sv.creditAchievedIfSubmit).eq(0);

            // the cards are the card sort's children; no pile is
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const childTypes = (stateVariables[sIdx] as any).activeChildren.map(
                (child: any) => child.componentType,
            );
            expect(childTypes.filter((t: string) => t === "card").length).eq(6);
            expect(childTypes).not.toContain("pile");

            expect(warningCodes(core)).eqls([]);
            expect(getDiagnosticsByType(core).accessibility.length).eq(0);
            expect(getDiagnosticsByType(core).errors.length).eq(0);

            // the renderer is told nothing of the key
            const rendererState = (core as any).core.rendererInstructionBuilder
                .rendererState;
            const rendered = rendererState[sIdx].stateValues;
            for (const leaky of [
                "correctMatches",
                "numKeyPiles",
                "matchState",
                "pileOfCard",
                "matchedResponses",
                "premiseOrder",
                "premiseChildIndices",
                "premiseTexts",
                "activePremiseIndices",
                "currentResponses",
            ]) {
                expect(rendered[leaky], leaky).eq(undefined);
            }
            expect(rendered.openSort).eq(true);
            expect(rendered.piles).eqls([]);
            expect(rendered.numPilesHint).eq(null);
            for (const child of rendererState[sIdx].childrenInstructions) {
                const cardState = rendererState[child.componentIdx].stateValues;
                expect(cardState.matchGroup).eq(undefined);
            }
        },
    );

    it(
        "cards a composite makes inside a <pile> belong to that pile",
        { tags: ["internal"] },
        async () => {
            const b = `<pile><card>b1</card><card>b2</card></pile>`;
            for (const [label, pileA] of [
                [
                    "repeat",
                    `<pile><repeat for="1 2" valueName="v"><card>a$v</card></repeat></pile>`,
                ],
                [
                    "group",
                    `<pile><group><card>a1</card><card>a2</card></group></pile>`,
                ],
                [
                    "conditionalContent",
                    `<pile><conditionalContent condition="true"><card>a1</card></conditionalContent><card>a2</card></pile>`,
                ],
                ["reference", `<pile>$c0<card>a2</card></pile>`],
                [
                    "repeat beside a card",
                    `<pile><card>a1</card><repeat for="2" valueName="v"><card>a$v</card></repeat></pile>`,
                ],
            ]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
    <setup><card name="c0">a1</card></setup>
    <cardSort name="s" shuffleOrder="false" matchPartial>
        <label>Sort</label>
        ${pileA}
        ${b}
        <card>c</card>
    </cardSort>`,
                });
                const componentIdx = await resolvePathToNodeIdx("s");
                const sv = await stateValuesOf(core, componentIdx);
                expect(sv.premiseTexts, label).eqls([
                    "a1",
                    "a2",
                    "b1",
                    "b2",
                    "c",
                ]);
                expect(sv.correctMatches, label).eqls([
                    [1],
                    [1],
                    [2],
                    [2],
                    [3],
                ]);
                // no warning that the pile is empty or holds something else
                expect(warningCodes(core), label).eqls([]);

                for (const [card, pile] of [
                    [1, "new"],
                    [2, 1],
                    [3, "new"],
                    [4, 2],
                    [5, "new"],
                ] as [number, number | string][]) {
                    await setPile({ core, componentIdx, card, pile });
                }
                expect(
                    (await stateValuesOf(core, componentIdx))
                        .creditAchievedIfSubmit,
                    label,
                ).eq(1);
            }

            // a pile inside a pile still keeps its own cards together
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <cardSort name="s" shuffleOrder="false">
        <label>Sort</label>
        <pile><card>a</card><pile><card>b1</card><card>b2</card></pile></pile>
    </cardSort>`,
            });
            const sv = await stateValuesOf(
                core,
                await resolvePathToNodeIdx("s"),
            );
            expect(sv.correctMatches).eqls([[1], [2], [2]]);
            expect(warningCodes(core)).toContain("doenet-w0247");
        },
    );

    it(
        "a card copied out of a <pile> is a pile of its own",
        { tags: ["internal"] },
        async () => {
            // written outside the pile, extending a card inside it: where it is
            // written decides, as for a premise copied out of a <match>
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <cardSort name="s" shuffleOrder="false">
        <label>Sort</label>
        <pile><card name="c">a</card><card>b</card></pile>
        <card extend="$c" />
    </cardSort>`,
            });
            const sv = await stateValuesOf(
                core,
                await resolvePathToNodeIdx("s"),
            );
            expect(sv.premiseTexts).eqls(["a", "b", "a"]);
            expect(sv.correctMatches).eqls([[1], [1], [2]]);
            expect(sv.numKeyPiles).eq(2);
        },
    );

    it(
        "setMatch in open mode: new piles take the smallest free number, nothing renumbers",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: equal(`shuffleOrder="false"`),
            });
            const sIdx = await resolvePathToNodeIdx("s");
            const componentIdx = sIdx;

            await setPile({ core, componentIdx, card: 1, pile: "new" });
            await setPile({ core, componentIdx, card: 3, pile: "new" });
            await setPile({ core, componentIdx, card: 4, pile: 2 });
            let sv = await stateValuesOf(core, sIdx);
            expect(sv.currentResponses).eqls([1, 0, 2, 2, 0, 0]);
            expect(sv.matchState).eqls([[1], [], [2], [2], [], []]);
            expect(sv.piles).eqls([
                { pile: 1, cardSlots: [1] },
                { pile: 2, cardSlots: [3, 4] },
            ]);
            expect(sv.numPilesMade).eq(2);

            // a pile no card is in, the pool's 0, a non-integer: ignored
            for (const pile of [7, 0, -1, 1.5, "2", undefined]) {
                await setPile({
                    core,
                    componentIdx,
                    card: 2,
                    pile: pile as any,
                });
            }
            // cards are named by display slot only: an authored index, or a
            // matching-style response slot, is ignored
            for (const args of [
                { premise: 2, pile: 1 },
                { premise: 2, pile: "new" },
                { premiseSlot: 2, responseSlot: 1 },
            ]) {
                await core.requestAction({
                    componentIdx,
                    actionName: "setMatch",
                    args,
                });
            }
            await core.requestAction({
                componentIdx,
                actionName: "setMatchWith",
                args: { premise: 2, ontoPremise: 1 },
            });
            // a card alone in its pile cannot join itself
            await setPile({ core, componentIdx, card: 1, pile: 1 });
            // a card alone in its pile moved to "new" stays where it is
            await setPile({ core, componentIdx, card: 1, pile: "new" });
            sv = await stateValuesOf(core, sIdx);
            expect(sv.currentResponses).eqls([1, 0, 2, 2, 0, 0]);

            // back to the pool: pile 1 is empty and simply gone; pile 2 keeps
            // its number
            await setPile({ core, componentIdx, card: 1, matched: false });
            sv = await stateValuesOf(core, sIdx);
            expect(sv.currentResponses).eqls([0, 0, 2, 2, 0, 0]);
            expect(sv.piles).eqls([{ pile: 2, cardSlots: [3, 4] }]);
            expect(sv.numPilesMade).eq(1);
            // returning a card in the pool to the pool changes nothing
            await setPile({ core, componentIdx, card: 1, matched: false });

            // the next new pile takes 1, the smallest free; then 3
            await setPile({ core, componentIdx, card: 6, pile: "new" });
            await setPile({ core, componentIdx, card: 5, pile: "new" });
            sv = await stateValuesOf(core, sIdx);
            expect(sv.currentResponses).eqls([0, 0, 2, 2, 3, 1]);
            expect(sv.piles.map((p: any) => p.pile)).eqls([1, 2, 3]);

            // moving a card out of a pile of several to "new"
            await setPile({ core, componentIdx, card: 4, pile: "new" });
            sv = await stateValuesOf(core, sIdx);
            expect(sv.currentResponses).eqls([0, 0, 2, 4, 3, 1]);

            // emptying pile 2 leaves 1, 3, 4 as they are
            await setPile({ core, componentIdx, card: 3, pile: 4 });
            sv = await stateValuesOf(core, sIdx);
            expect(sv.currentResponses).eqls([0, 0, 4, 4, 3, 1]);
            expect(sv.piles.map((p: any) => p.pile)).eqls([1, 3, 4]);

            // slots out of range or not whole numbers are ignored
            for (const premiseSlot of [0, 7, 1.5, "1"]) {
                await setPile({
                    core,
                    componentIdx,
                    premiseSlot: premiseSlot as any,
                    pile: "new",
                });
            }
            expect((await stateValuesOf(core, sIdx)).currentResponses).eqls([
                0, 0, 4, 4, 3, 1,
            ]);
        },
    );

    it(`"new" on a card already alone in its pile changes nothing`, async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: equal(`shuffleOrder="false"`),
        });
        const componentIdx = await resolvePathToNodeIdx("s");
        // piles 1 and 2, then 1 emptied: card 3 alone in pile 2, card 4 in 3
        await setPile({ core, componentIdx, card: 1, pile: "new" });
        await setPile({ core, componentIdx, card: 3, pile: "new" });
        await setPile({ core, componentIdx, card: 4, pile: "new" });
        await setPile({ core, componentIdx, card: 1, matched: false });
        let sv = await stateValuesOf(core, componentIdx);
        expect(sv.currentResponses).eqls([0, 0, 2, 3, 0, 0]);
        // pile 1 is free, but card 3 is not moved to it
        await setPile({ core, componentIdx, card: 3, pile: "new" });
        sv = await stateValuesOf(core, componentIdx);
        expect(sv.currentResponses).eqls([0, 0, 2, 3, 0, 0]);
        // a card that shares its pile does get a new one, the smallest free
        await setPile({ core, componentIdx, card: 5, pile: 3 });
        await setPile({ core, componentIdx, card: 5, pile: "new" });
        sv = await stateValuesOf(core, componentIdx);
        expect(sv.currentResponses).eqls([0, 0, 2, 3, 1, 0]);
    });

    it("setMatchWith: join the card's pile, or make a new pile of both", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: equal(`shuffleOrder="false"`),
        });
        const componentIdx = await resolvePathToNodeIdx("s");

        // both in the pool: a new pile of the two, at once
        await setMatchWith({ core, componentIdx, card: 2, ontoCard: 1 });
        let sv = await stateValuesOf(core, componentIdx);
        expect(sv.currentResponses).eqls([1, 1, 0, 0, 0, 0]);

        // onto a card in a pile: join it
        await setMatchWith({ core, componentIdx, card: 3, ontoCard: 2 });
        sv = await stateValuesOf(core, componentIdx);
        expect(sv.currentResponses).eqls([1, 1, 1, 0, 0, 0]);

        // a card from a pile onto a pool card: a new pile, the smallest free
        await setMatchWith({ core, componentIdx, card: 3, ontoCard: 4 });
        sv = await stateValuesOf(core, componentIdx);
        expect(sv.currentResponses).eqls([1, 1, 2, 2, 0, 0]);

        // a card alone in its pile onto a pool card keeps its number
        await setPile({ core, componentIdx, card: 6, pile: "new" });
        sv = await stateValuesOf(core, componentIdx);
        expect(sv.currentResponses).eqls([1, 1, 2, 2, 0, 3]);
        await setMatchWith({ core, componentIdx, card: 6, ontoCard: 5 });
        sv = await stateValuesOf(core, componentIdx);
        expect(sv.currentResponses).eqls([1, 1, 2, 2, 3, 3]);

        // the same pile, the card itself, a slot out of range: ignored
        await setMatchWith({ core, componentIdx, card: 1, ontoCard: 2 });
        await setMatchWith({ core, componentIdx, card: 1, ontoCard: 1 });
        await setMatchWith({
            core,
            componentIdx,
            premiseSlot: 1,
            ontoPremiseSlot: 9,
        });
        expect((await stateValuesOf(core, componentIdx)).currentResponses).eqls(
            [1, 1, 2, 2, 3, 3],
        );

        // by display slot
        await setMatchWith({
            core,
            componentIdx,
            premiseSlot: 5,
            ontoPremiseSlot: 1,
        });
        expect((await stateValuesOf(core, componentIdx)).currentResponses).eqls(
            [1, 1, 2, 2, 1, 3],
        );
    });

    it(
        "Reset puts every card in the pool",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: equal(),
            });
            const componentIdx = await resolvePathToNodeIdx("s");
            await sortCorrectly(core, componentIdx);
            expect((await stateValuesOf(core, componentIdx)).numPilesMade).eq(
                3,
            );
            await clearMatches({ componentIdx, core });
            const sv = await stateValuesOf(core, componentIdx);
            expect(sv.currentResponses).eqls([0, 0, 0, 0, 0, 0]);
            expect(sv.piles).eqls([]);
            // and the numbers start again from 1
            await setPile({ core, componentIdx, card: 5, pile: "new" });
            expect(
                (await stateValuesOf(core, componentIdx)).currentResponses,
            ).eqls([0, 0, 0, 0, 1, 0]);
        },
    );

    it("disabled and fixed: no action changes the piles", async () => {
        for (const attribute of ["disabled", "fixed"]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <booleanInput name="lock" />
    <cardSort name="s" shuffleOrder="false" ${attribute}="$lock">
        <label>Sort</label>
        <pile><card>a1</card><card>a2</card></pile>
        <card>c</card>
    </cardSort>`,
            });
            const componentIdx = await resolvePathToNodeIdx("s");
            await setPile({ core, componentIdx, card: 1, pile: "new" });
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("lock"),
                core,
            });

            await setPile({ core, componentIdx, card: 2, pile: 1 });
            await setPile({ core, componentIdx, card: 3, pile: "new" });
            await setPile({ core, componentIdx, card: 1, matched: false });
            await setMatchWith({
                core,
                componentIdx,
                card: 3,
                ontoCard: 1,
            });
            await clearMatches({ componentIdx, core });
            expect(
                (await stateValuesOf(core, componentIdx)).currentResponses,
                attribute,
            ).eqls([1, 0, 0]);
        }
    });

    it("submit records each card's pile number; all-or-nothing by default", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: equal(),
        });
        const componentIdx = await resolvePathToNodeIdx("s");

        // all right but the loose card, left in the pool
        for (const [card, pile] of KEY.slice(0, 5)) {
            await setPile({ core, componentIdx, card, pile });
        }
        let sv = await stateValuesOf(core, componentIdx);
        expect(sv.creditAchievedIfSubmit).eq(0);
        await submitAnswer({ componentIdx, core });
        sv = await stateValuesOf(core, componentIdx);
        expect(sv.creditAchieved).eq(0);
        expect(sv.submittedResponses).eqls([1, 1, 2, 2, 2, 0]);
        expect(sv.numSubmissions).eq(1);

        // the loose card in a pile of its own
        await setPile({ core, componentIdx, card: 6, pile: "new" });
        await submitAnswer({ componentIdx, core });
        sv = await stateValuesOf(core, componentIdx);
        expect(sv.creditAchieved).eq(1);
        expect(sv.submittedResponses).eqls([1, 1, 2, 2, 2, 3]);
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("ca")].stateValues.value,
        ).eq(1);

        // which pile is which does not matter
        await clearMatches({ componentIdx, core });
        for (const [card, pile] of [
            [6, "new"],
            [3, "new"],
            [1, "new"],
            [4, 2],
            [5, 2],
            [2, 3],
        ] as [number, number | string][]) {
            await setPile({ core, componentIdx, card, pile });
        }
        sv = await stateValuesOf(core, componentIdx);
        expect(sv.currentResponses).eqls([3, 3, 2, 2, 2, 1]);
        expect(sv.creditAchievedIfSubmit).eq(1);
    });

    it(
        "the record pairs each pile number with the card's text",
        { tags: ["internal"] },
        async () => {
            const events: any[] = [];
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: equal(),
                sendEvent: (payload: any) => events.push(payload),
            });
            const componentIdx = await resolvePathToNodeIdx("s");
            for (const [card, pile] of KEY.slice(0, 5)) {
                await setPile({ core, componentIdx, card, pile });
            }
            await submitAnswer({ componentIdx, core });
            await core.core!.processQueue.runExclusive(async () => {});
            const submitted = events
                .filter((e) => e.verb === "submitted")
                .map((e) => JSON.parse(e.result));
            expect(submitted.length).eq(1);
            expect(submitted[0].response).eqls([1, 1, 2, 2, 2, 0]);
            expect(submitted[0].responseText).eqls([
                "pile 1: a1",
                "pile 1: a2",
                "pile 2: b1",
                "pile 2: b2",
                "pile 2: b3",
                "no pile: c",
            ]);
        },
    );

    it("poolLabel and pilesLabel set the two column headings", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: equal(`poolLabel="Deck" pilesLabel="Groups"`),
        });
        const sv = await stateValuesOf(core, await resolvePathToNodeIdx("s"));
        expect(sv.poolLabel).eq("Deck");
        expect(sv.pilesLabel).eq("Groups");
        // what the renderer shows as the headings
        expect(sv.premisesLabel).eq("Deck");
        expect(sv.responsesLabel).eq("Groups");
    });

    it("matchPartial: the share of cards that would not have to move", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: equal(`matchPartial`),
        });
        const componentIdx = await resolvePathToNodeIdx("s");
        let sv = await stateValuesOf(core, componentIdx);
        expect(sv.matchPartial).eq(true);
        expect(sv.creditAchievedIfSubmit).eq(0);

        for (const [card, pile] of KEY.slice(0, 5)) {
            await setPile({ core, componentIdx, card, pile });
        }
        // the loose card in the pool
        sv = await stateValuesOf(core, componentIdx);
        expect(sv.creditAchievedIfSubmit).closeTo(5 / 6, 1e-12);
        // the loose card in the pile of three
        await setPile({ core, componentIdx, card: 6, pile: 2 });
        sv = await stateValuesOf(core, componentIdx);
        expect(sv.creditAchievedIfSubmit).closeTo(5 / 6, 1e-12);
        // alone, as the key says
        await setPile({ core, componentIdx, card: 6, pile: "new" });
        sv = await stateValuesOf(core, componentIdx);
        expect(sv.creditAchievedIfSubmit).eq(1);
        // a1 and a2 each alone earn nothing: the key puts them together
        await setPile({ core, componentIdx, card: 1, pile: "new" });
        sv = await stateValuesOf(core, componentIdx);
        expect(sv.currentResponses).eqls([4, 1, 2, 2, 2, 3]);
        expect(sv.creditAchievedIfSubmit).closeTo(4 / 6, 1e-12);

        await submitAnswer({ componentIdx, core });
        sv = await stateValuesOf(core, componentIdx);
        expect(sv.creditAchieved).closeTo(4 / 6, 1e-12);
    });

    it(
        "showNumPiles tells the renderer the number of piles in the key",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: equal(`showNumPiles`),
            });
            const sIdx = await resolvePathToNodeIdx("s");
            const rendererState = (core as any).core.rendererInstructionBuilder
                .rendererState;
            expect(rendererState[sIdx].stateValues.numPilesHint).eq(3);
        },
    );

    it(
        "hidden cards take no part; a pile with only hidden cards keeps its number",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <booleanInput name="h" />
    <cardSort name="s" shuffleOrder="false" matchPartial>
        <label>Sort</label>
        <pile><card>a1</card><card>a2</card></pile>
        <pile><card>b1</card><card hide="$h">b2</card></pile>
    </cardSort>`,
            });
            const componentIdx = await resolvePathToNodeIdx("s");
            const hIdx = await resolvePathToNodeIdx("h");

            // b2 alone in pile 1, a1 and a2 in pile 2
            await setPile({ core, componentIdx, card: 4, pile: "new" });
            await setPile({ core, componentIdx, card: 1, pile: "new" });
            await setPile({ core, componentIdx, card: 2, pile: 2 });
            let sv = await stateValuesOf(core, componentIdx);
            expect(sv.currentResponses).eqls([2, 2, 0, 1]);

            // hide b2: pile 1 is not shown, and is not offered or taken
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: hIdx,
                core,
            });
            sv = await stateValuesOf(core, componentIdx);
            expect(sv.activePremiseIndices).eqls([1, 2, 3]);
            expect(sv.currentResponses).eqls([2, 2, 0, 0]);
            expect(sv.piles.map((p: any) => p.pile)).eqls([2]);
            expect(sv.numPilesMade).eq(1);
            expect(sv.correctMatches).eqls([[1], [1], [2], []]);
            // b1 alone, as the key says once b2 is hidden: full credit. Pile 1,
            // b2's, cannot be joined while it is not shown.
            await setPile({ core, componentIdx, card: 3, pile: 1 });
            sv = await stateValuesOf(core, componentIdx);
            expect(sv.currentResponses).eqls([2, 2, 0, 0]);
            await setPile({ core, componentIdx, card: 3, pile: "new" });
            sv = await stateValuesOf(core, componentIdx);
            // 1 is still b2's
            expect(sv.currentResponses).eqls([2, 2, 3, 0]);
            expect(sv.creditAchievedIfSubmit).eq(1);
            // a hidden card cannot be moved
            await setPile({ core, componentIdx, card: 4, pile: 3 });
            await setMatchWith({ core, componentIdx, card: 3, ontoCard: 4 });
            expect((await stateValuesOf(core, componentIdx)).matchState).eqls([
                [2],
                [2],
                [3],
                [1],
            ]);

            // show b2 again: it is back in pile 1
            await updateBooleanInputValue({
                boolean: false,
                componentIdx: hIdx,
                core,
            });
            sv = await stateValuesOf(core, componentIdx);
            expect(sv.currentResponses).eqls([2, 2, 3, 1]);
            expect(sv.piles.map((p: any) => p.pile)).eqls([1, 2, 3]);
            // b1 and b2 each alone, where the key puts them together: only a1
            // and a2 would not have to move
            expect(sv.creditAchievedIfSubmit).eq(0.5);
        },
    );

    it("diagnostics", { tags: ["internal"] }, async () => {
        async function codesFor(doenetML: string) {
            const { core } = await createTestCore({ doenetML });
            return warningCodes(core);
        }

        // no cards: a warning, and credit 0
        {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<cardSort name="s"><label>x</label></cardSort>`,
            });
            expect(warningCodes(core)).toContain("doenet-w0243");
            const sv = await stateValuesOf(
                core,
                await resolvePathToNodeIdx("s"),
            );
            expect(sv.creditAchievedIfSubmit).eq(0);
        }

        // no pile with two cards: every card belongs alone
        expect(
            await codesFor(
                `<cardSort><label>x</label><card>a</card><pile><card>b</card></pile></cardSort>`,
            ),
        ).toContain("doenet-w0244");
        // the same when a pile's second card is hidden: only shown cards
        // count
        {
            const { core } = await createTestCore({
                doenetML: `<cardSort><label>x</label><pile><card>a</card><card hide>b</card></pile><card>c</card></cardSort>`,
            });
            const warning = getDiagnosticsByType(core).warnings.find(
                (w: any) => w.code === "doenet-w0244",
            );
            expect(warning?.message).toContain("more than one shown");
        }

        const pile2 = `<pile><card>p</card><card>q</card></pile>`;

        expect(
            await codesFor(
                `<cardSort><label>x</label>${pile2}<pile></pile></cardSort>`,
            ),
        ).toContain("doenet-w0245");

        expect(
            await codesFor(
                `<cardSort><label>x</label><pile><card>a</card><p>b</p></pile></cardSort>`,
            ),
        ).toContain("doenet-w0246");
        expect(
            await codesFor(
                `<cardSort><label>x</label><pile><card>a</card>loose text</pile></cardSort>`,
            ),
        ).toContain("doenet-w0246");

        expect(
            await codesFor(
                `<cardSort><label>x</label><pile><card>a</card>${pile2}</pile></cardSort>`,
            ),
        ).toContain("doenet-w0247");

        expect(
            await codesFor(
                `<cardSort><label>x</label><pile><card>a</card><card>b</card></pile><pile><card>a</card><card>c</card></pile></cardSort>`,
            ),
        ).toContain("doenet-w0248");
        // texts that differ only in white space look the same to a reader
        expect(
            await codesFor(
                `<cardSort><label>x</label><pile><card>a  b</card><card>c</card></pile><pile><card>a
                b</card><card>d</card></pile></cardSort>`,
            ),
        ).toContain("doenet-w0248");
        // the same text within one pile is fine, and so are empty texts
        expect(
            await codesFor(
                `<cardSort><label>x</label><pile><card>a</card><card>a</card></pile><card><image source="x.png" decorative /></card><card><image source="y.png" decorative /></card></cardSort>`,
            ),
        ).not.toContain("doenet-w0248");

        // many key piles: no warning, and graded exactly
        {
            const manyLoose = [...Array(20).keys()]
                .map((i) => `<card>${i}</card>`)
                .join("");
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<cardSort name="s" matchPartial><label>x</label>${pile2}${manyLoose}</cardSort>`,
            });
            expect(warningCodes(core)).eqls([]);
            const sv = await stateValuesOf(
                core,
                await resolvePathToNodeIdx("s"),
            );
            expect(sv.numKeyPiles).eq(21);
        }

        expect(
            await codesFor(
                `<cardSort><label>x</label><pile><card>a</card><card>b</card><response>r</response></pile></cardSort>`,
            ),
        ).toContain("doenet-w0250");

        // every card hidden: `<matching>`'s warning, naming the card sort's
        // tags
        {
            const { core } = await createTestCore({
                doenetML: `<cardSort><label>x</label><pile><card hide>a</card><card hide>b</card></pile></cardSort>`,
            });
            const warning = getDiagnosticsByType(core).warnings.find(
                (w: any) => w.code === "doenet-w0241",
            );
            expect(warning?.message).toContain("`<card>`");
            expect(warning?.message).toContain("`<cardSort>`");
            expect(warning?.message).not.toContain("premise");
            expect(warning?.message).not.toContain("`<matching>`");
        }

        // a label or short description is needed
        {
            const { core } = await createTestCore({
                doenetML: `<cardSort>${pile2}</cardSort>`,
            });
            const accessibility = getDiagnosticsByType(core).accessibility;
            expect(accessibility.length).eq(1);
            expect(accessibility[0].message).toContain("cardSort");
        }

        // none for a well-formed card sort
        expect(await codesFor(equal())).eqls([]);
    });

    it(
        "variants: the cards are shuffled per variant, and the saved piles survive another shuffle",
        { tags: ["internal"] },
        async () => {
            const seen = new Set<string>();
            for (const requestedVariantIndex of [1, 2, 3, 4, 5]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: equal(),
                    requestedVariantIndex,
                });
                const sv = await stateValuesOf(
                    core,
                    await resolvePathToNodeIdx("s"),
                );
                expect([...sv.premiseOrder].sort()).eqls([1, 2, 3, 4, 5, 6]);
                expect(sv.generatedVariantInfo.indices).eqls(sv.premiseOrder);
                seen.add(sv.premiseOrder.join(","));
            }
            expect(seen.size).eq(5);

            const first = await createTestCore({
                doenetML: equal(),
                requestedVariantIndex: 1,
            });
            const sIdx = await first.resolvePathToNodeIdx("s");
            await sortCorrectly(first.core, sIdx);
            await setPile({
                core: first.core,
                componentIdx: sIdx,
                card: 2,
                matched: false,
            });
            await first.core.saveImmediately();
            const saved = first.scoreState.state;

            for (const requestedVariantIndex of [1, 2]) {
                const reloaded = await createTestCore({
                    doenetML: equal(),
                    requestedVariantIndex,
                    initialState: saved,
                });
                const sv = await stateValuesOf(
                    reloaded.core,
                    await reloaded.resolvePathToNodeIdx("s"),
                );
                // the piles are kept by card, whatever the display order
                expect(sv.currentResponses).eqls([1, 0, 2, 2, 2, 3]);
                const slotOf = (p: number) => sv.premiseOrder.indexOf(p) + 1;
                expect(sv.piles).eqls([
                    { pile: 1, cardSlots: [slotOf(1)] },
                    {
                        pile: 2,
                        cardSlots: [slotOf(3), slotOf(4), slotOf(5)].sort(
                            (a, b) => a - b,
                        ),
                    },
                    { pile: 3, cardSlots: [slotOf(6)] },
                ]);
                // and a new pile still takes the smallest free number
                await setPile({
                    core: reloaded.core,
                    componentIdx: await reloaded.resolvePathToNodeIdx("s"),
                    card: 2,
                    pile: "new",
                });
                expect(
                    (
                        await stateValuesOf(
                            reloaded.core,
                            await reloaded.resolvePathToNodeIdx("s"),
                        )
                    ).currentResponses,
                ).eqls([1, 4, 2, 2, 2, 3]);
            }
        },
    );

    it("restore rules: bad entries go to the pool; another number of cards puts all in the pool", async () => {
        const first = await createTestCore({ doenetML: equal() });
        const sIdx = await first.resolvePathToNodeIdx("s");
        await sortCorrectly(first.core, sIdx);
        await first.core.saveImmediately();
        const saved: string = first.scoreState.state;
        const good = JSON.stringify([[1], [1], [2], [2], [2], [3]]);
        expect(saved).toContain(good);

        async function reload(matchState: any, doenetML = equal()) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                initialState: saved.replace(good, JSON.stringify(matchState)),
            });
            return (await stateValuesOf(core, await resolvePathToNodeIdx("s")))
                .currentResponses;
        }

        expect(await reload([[1], [1, 2], [2.5], [0], [-1], [3]])).eqls([
            1, 0, 0, 0, 0, 3,
        ]);
        // a pile number above the number of cards cannot be valid
        expect(
            await reload([[1], [6], [7], [9007199254740991], [1e300], [3]]),
        ).eqls([1, 6, 0, 0, 0, 3]);
        expect(await reload([[1], [1], [2], [2], [2]])).eqls([
            0, 0, 0, 0, 0, 0,
        ]);
        expect(await reload([[1], [1], [2], [2], [2], [3], [3]])).eqls([
            0, 0, 0, 0, 0, 0,
        ]);
    });

    /**
     * Check what reaches the markup: each display slot draws the card the
     * worker has in that slot, and no id of a card, or of anything in one,
     * counts up in the order written. Returns the renderer-facing values
     * that speak only in slots (not the child positions, which follow the
     * order written but never reach the markup).
     */
    async function checkMarkupFacing(core: any, sIdx: number) {
        const rendererState = (core as any).core.rendererInstructionBuilder
            .rendererState;
        const stateVariables = await core.returnAllStateVariables(false, true);
        const { stateValues, childrenInstructions } = rendererState[sIdx];
        const slotTexts = stateValues.premiseSlotTexts as string[];
        slotTexts.forEach((text, ind) => {
            const child =
                childrenInstructions[stateValues.premiseSlotChildIndices[ind]];
            expect(child?.componentType, `slot ${ind + 1}`).eq("card");
            expect(
                stateVariables[child.componentIdx].stateValues.text,
                `slot ${ind + 1}`,
            ).eq(text);
        });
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
            childrenInstructions.filter(
                (child: any) => child?.componentType === "card",
            ),
        );
        // the cards, and whatever is inside them
        expect(ids.length).toBeGreaterThanOrEqual(slotTexts.length);
        for (const id of ids) {
            expect(id).toMatch(/^_oid_[0-9a-f]{12}$/);
        }
        const {
            premiseSlotChildIndices,
            descriptionChildInd,
            _compositeReplacementActiveRange,
            ...slotOnly
        } = JSON.parse(JSON.stringify(stateValues));
        return slotOnly;
    }

    it(
        "the markup and the slot values do not depend on the order the cards were written in",
        { tags: ["internal"] },
        async () => {
            // The same key written in two orders. For each display order, the
            // slot-facing values and what each slot draws must be the same.
            const writtenA = `
    <cardSort name="s">
        <label>Sort</label>
        <pile><card><p>x <m>1</m></p></card><card><p>y</p></card></pile>
        <card><p>z</p></card>
    </cardSort>`;
            const writtenB = `
    <cardSort name="s">
        <label>Sort</label>
        <card><p>z</p></card>
        <pile><card><p>y</p></card><card><p>x <m>1</m></p></card></pile>
    </cardSort>`;

            async function views(doenetML: string) {
                const result = new Map<string, any>();
                for (
                    let requestedVariantIndex = 1;
                    requestedVariantIndex <= 6;
                    requestedVariantIndex++
                ) {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML,
                            requestedVariantIndex,
                        },
                    );
                    const sIdx = await resolvePathToNodeIdx("s");
                    // The same piles by slot: the second shown in a new pile,
                    // then the third dropped onto it.
                    await core.requestAction({
                        componentIdx: sIdx,
                        actionName: "setMatch",
                        args: { premiseSlot: 2, pile: "new" },
                    });
                    await core.requestAction({
                        componentIdx: sIdx,
                        actionName: "setMatchWith",
                        args: { premiseSlot: 3, ontoPremiseSlot: 2 },
                    });
                    const slotOnly = await checkMarkupFacing(core, sIdx);
                    result.set(slotOnly.premiseSlotTexts.join("|"), slotOnly);
                }
                return result;
            }

            const viewsA = await views(writtenA);
            const viewsB = await views(writtenB);
            // 3! display orders, each reached in both
            expect(viewsA.size).eq(6);
            expect([...viewsB.keys()].sort()).eqls([...viewsA.keys()].sort());
            for (const [order, view] of viewsA) {
                expect(viewsB.get(order), order).eqls(view);
                expect(view.piles).eqls([{ pile: 1, cardSlots: [2, 3] }]);
            }
        },
    );

    it(
        "a stray list child does not move the cards out of their slots",
        { tags: ["internal"] },
        async () => {
            for (const stray of [
                `<numberList>1 2</numberList>`,
                `$nl`,
                `<textList>a b c</textList>`,
            ]) {
                for (const requestedVariantIndex of [1, 2]) {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML: `
    <numberList name="nl">7 8 9</numberList>
    <cardSort name="s">
        <label>Sort</label>
        ${stray}
        <pile><card>a1</card><card>a2</card></pile>
        <pile><card>b1</card><card>b2</card></pile>
        <card>c</card>
        <description><p>About</p></description>
    </cardSort>`,
                            requestedVariantIndex,
                        },
                    );
                    const sIdx = await resolvePathToNodeIdx("s");
                    await checkMarkupFacing(core, sIdx);
                    const rendererState = (core as any).core
                        .rendererInstructionBuilder.rendererState;
                    const { stateValues, childrenInstructions } =
                        rendererState[sIdx];
                    expect(
                        childrenInstructions[stateValues.descriptionChildInd]
                            ?.componentType,
                        stray,
                    ).eq("description");
                    // a move by slot moves the card shown in that slot
                    await core.requestAction({
                        componentIdx: sIdx,
                        actionName: "setMatch",
                        args: { premiseSlot: 1, pile: "new" },
                    });
                    const sv = await stateValuesOf(core, sIdx);
                    expect(sv.currentResponses[sv.premiseOrder[0] - 1]).eq(1);
                    expect(sv.numPilesMade).eq(1);
                }
            }
        },
    );

    it(
        "extend and copy keep the key, and it works inside select and repeat",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    ${equal()}
    <cardSort name="s2" extend="$s" />
    <cardSort name="s5" copy="$s" />
    <select name="sel">
        <option>${equal()
            .replace(`name="s"`, `name="s3"`)
            .replace(/<p>.*<\/p>/s, "")}</option>
    </select>
    <repeat name="r" for="1 2" valueName="v">
        ${equal()
            .replace(`name="s"`, `name="s4"`)
            .replace(/<p>.*<\/p>/s, "")}
    </repeat>
    `,
            });
            expect(getDiagnosticsByType(core).errors).eqls([]);
            const untouched = [0, 0, 0, 0, 0, 0];
            const sorted = [1, 1, 2, 2, 2, 3];

            for (const path of ["s2", "s5", "sel.s3", "r[1].s4", "r[2].s4"]) {
                const componentIdx = await resolvePathToNodeIdx(path);
                let sv = await stateValuesOf(core, componentIdx);
                expect(sv.correctMatches, path).eqls([
                    [1],
                    [1],
                    [2],
                    [2],
                    [2],
                    [3],
                ]);
                await sortCorrectly(core, componentIdx);
                sv = await stateValuesOf(core, componentIdx);
                expect(sv.currentResponses, path).eqls(sorted);
                expect(sv.creditAchievedIfSubmit, path).eq(1);
                if (path === "s2") {
                    // an extend shows the same card sort: one set of piles
                    expect(
                        (
                            await stateValuesOf(
                                core,
                                await resolvePathToNodeIdx("s"),
                            )
                        ).currentResponses,
                    ).eqls(sorted);
                }
                if (path === "r[1].s4") {
                    // each iteration has its own piles
                    expect(
                        (
                            await stateValuesOf(
                                core,
                                await resolvePathToNodeIdx("r[2].s4"),
                            )
                        ).currentResponses,
                    ).eqls(untouched);
                }
            }
        },
    );
});

describe("CardSort item feedback @group1", async () => {
    /**
     * a2 alone, the b cards together with c, a1 left in the pool. Cards
     * that would have to move: a1 (pool), a2 (alone, though its key pile
     * has two) and c (it belongs alone). Only the placed ones are marked.
     */
    async function partialSort(core: any, componentIdx: number) {
        for (const [card, pile] of [
            [2, "new"],
            [3, "new"],
            [4, 2],
            [5, 2],
            [6, 2],
        ] as [number, number | string][]) {
            await setPile({ core, componentIdx, card, pile });
        }
    }

    async function feedback(core: any, componentIdx: number) {
        const rendererState = (core as any).core.rendererInstructionBuilder
            .rendererState;
        const rendered = rendererState[componentIdx].stateValues;
        const sv = await stateValuesOf(core, componentIdx);
        expect(rendered.itemFeedback).eqls(sv.itemFeedback);
        expect(rendered.numItemFeedback).eq(sv.itemFeedback.length);
        // nothing authored-order reaches the renderer
        expect(rendered.submittedItemsToCheck).eq(undefined);
        return sv.itemFeedback;
    }

    it(
        "marks the placed cards that would have to move, by display slot; any move clears them",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: equal(`showItemFeedback shuffleOrder="false"`),
            });
            const componentIdx = await resolvePathToNodeIdx("s");
            expect(await feedback(core, componentIdx)).eqls([]);

            await partialSort(core, componentIdx);
            // nothing before a submission
            expect(await feedback(core, componentIdx)).eqls([]);

            await submitAnswer({ componentIdx, core });
            // a2 and c; not a1, which is in the pool
            expect(await feedback(core, componentIdx)).eqls([2, 6]);
            expect((await stateValuesOf(core, componentIdx)).creditAchieved).eq(
                0,
            );

            // a submission again gives the same marks
            await submitAnswer({ componentIdx, core });
            expect(await feedback(core, componentIdx)).eqls([2, 6]);

            // any move clears every mark, even of a card that was not marked
            await setPile({ core, componentIdx, card: 1, pile: 1 });
            expect(await feedback(core, componentIdx)).eqls([]);

            // correct now except c; the next check marks only c
            await submitAnswer({ componentIdx, core });
            expect(await feedback(core, componentIdx)).eqls([6]);
            await setPile({ core, componentIdx, card: 6, pile: "new" });
            await submitAnswer({ componentIdx, core });
            expect(await feedback(core, componentIdx)).eqls([]);
            expect((await stateValuesOf(core, componentIdx)).creditAchieved).eq(
                1,
            );
        },
    );

    it(
        "marks are in display slots under a shuffle",
        { tags: ["internal"] },
        async () => {
            for (const requestedVariantIndex of [2, 3]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: equal(`showItemFeedback`),
                    requestedVariantIndex,
                });
                const componentIdx = await resolvePathToNodeIdx("s");
                await partialSort(core, componentIdx);
                await submitAnswer({ componentIdx, core });
                const { premiseOrder } = await stateValuesOf(
                    core,
                    componentIdx,
                );
                expect(await feedback(core, componentIdx)).eqls(
                    [2, 6]
                        .map((card) => premiseOrder.indexOf(card) + 1)
                        .sort((a, b) => a - b),
                );
            }
        },
    );

    it(
        "no marks unless showItemFeedback, showCorrectness and not handGraded",
        { tags: ["internal"] },
        async () => {
            for (const attributes of [
                ``,
                `showItemFeedback="false"`,
                `showItemFeedback showCorrectness="false"`,
                `showItemFeedback handGraded`,
            ]) {
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: equal(`${attributes} shuffleOrder="false"`),
                });
                const componentIdx = await resolvePathToNodeIdx("s");
                await partialSort(core, componentIdx);
                await submitAnswer({ componentIdx, core });
                const sv = await stateValuesOf(core, componentIdx);
                expect(sv.numSubmissions, attributes).eq(1);
                expect(await feedback(core, componentIdx), attributes).eqls([]);
            }
        },
    );

    it(
        "comes from the submitted piles, and a card hidden at submission is not marked",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <booleanInput name="h" />
    ${equal(`showItemFeedback shuffleOrder="false"`).replace(
        "<card>c</card>",
        `<card hide="$h">c</card>`,
    )}`,
            });
            const componentIdx = await resolvePathToNodeIdx("s");
            await partialSort(core, componentIdx);
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            await submitAnswer({ componentIdx, core });
            let sv = await stateValuesOf(core, componentIdx);
            // c took no part: its submitted pile is 0, and only a2 is marked
            expect(sv.submittedResponses).eqls([0, 1, 2, 2, 2, 0]);
            expect(await feedback(core, componentIdx)).eqls([2]);
            expect(sv.submittedItemsToCheck).eqls([2]);

            // shown again, c is back in pile 2, which clears the marks; the
            // cards to check still come from what was submitted
            await updateBooleanInputValue({
                boolean: false,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            sv = await stateValuesOf(core, componentIdx);
            expect(sv.currentResponses).eqls([0, 1, 2, 2, 2, 2]);
            expect(sv.submittedItemsToCheck).eqls([2]);
            expect(await feedback(core, componentIdx)).eqls([]);
        },
    );
});
