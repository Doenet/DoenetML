import { afterEach, describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { setRepeatListsEnabled } from "../../utils/dast/repeatLists";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * When one drag writes one value twice, the first write wins, during the
 * drag and on release alike (D65 decision 2, #2257, #1510). For a point,
 * that is its first coordinate's.
 */
describe("A drag that writes one value twice @group3", async () => {
    afterEach(() => setRepeatListsEnabled(true));

    /** The index of the first point drawn in the graph `g`. */
    async function firstPointDrawn(core: any, resolvePathToNodeIdx: any) {
        const rendererState =
            core.core.rendererInstructionBuilder.rendererState;
        function visit(instructions: any[]): number | undefined {
            for (const child of instructions) {
                if (typeof child !== "object" || !child) {
                    continue;
                }
                if (child.componentType === "point") {
                    return child.componentIdx;
                }
                const state = rendererState[child.componentIdx];
                if (state?.childrenInstructions) {
                    const found = visit(state.childrenInstructions);
                    if (found !== undefined) {
                        return found;
                    }
                }
            }
        }
        return visit(
            rendererState[await resolvePathToNodeIdx("g")].childrenInstructions,
        )!;
    }

    const documents = [
        // a point that is not in a list
        `<number name="a">1</number><graph name="g"><point>($a, $a)</point></graph>`,
        `<math name="a">1</math><graph name="g"><point>($a, $a)</point></graph>`,
        // a list entry
        `<numberList name="a">1 2</numberList><graph name="g"><point>($a[1], $a[1])</point></graph>`,
        // repeats, made a list with repeat lists and left a composite without
        `<numberList name="a">1 2</numberList><graph name="g"><repeatForSequence length="2" indexName="i"><point>($a[$i], $a[$i])</point></repeatForSequence></graph>`,
        `<numberList name="a">1 2</numberList><graph name="g"><repeat for="$a" valueName="x"><point>($x, $x)</point></repeat></graph>`,
        `<numberList name="a">1 2</numberList><graph name="g"><repeat for="$a" valueName="x"><point>($x, 2$x)</point></repeat></graph>`,
    ];

    for (const doenetML of documents) {
        it(`the first coordinate's write wins: ${doenetML}`, async () => {
            for (const asList of [true, false]) {
                for (const transient of [true, false]) {
                    setRepeatListsEnabled(asList);
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        { doenetML },
                    );
                    setRepeatListsEnabled(true);
                    await core.requestAction({
                        componentIdx: await firstPointDrawn(
                            core,
                            resolvePathToNodeIdx,
                        ),
                        actionName: "movePoint",
                        args: { x: 3, y: 4, transient },
                    });
                    const stateValues = (
                        await core.returnAllStateVariables(false, true)
                    )[await resolvePathToNodeIdx("a")].stateValues;
                    const value =
                        stateValues.numbers?.[0] ??
                        stateValues.value?.tree ??
                        stateValues.value;
                    expect(
                        value,
                        `repeat lists ${asList}, transient ${transient}`,
                    ).eq(3);
                }
            }
        });
    }

    it("a square's size follows its first coordinate while a corner is dragged and on release (#1510)", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <number name="l">3</number>
    <graph><rectangle name="r" width="$l" height="$l" /></graph>
    `,
        });
        const rIdx = await resolvePathToNodeIdx("r");
        const lIdx = await resolvePathToNodeIdx("l");
        const sizes: number[] = [];
        // the upper-right corner, dragged roughly across, then released
        for (const [x, y, transient] of [
            [6, 4, true],
            [8, 4, true],
            [5, 4, true],
            [5, 4, false],
        ] as const) {
            await core.requestAction({
                componentIdx: rIdx,
                actionName: "movePolygon",
                args: { pointCoords: { 2: [x, y] }, transient },
            });
            sizes.push(
                (await core.returnAllStateVariables(false, true))[lIdx]
                    .stateValues.value,
            );
        }
        // not 4, 8, 4 during the drag and 5 on release
        expect(sizes).eqls([6, 8, 5, 5]);

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[rIdx].stateValues.width).eq(5);
        expect(stateVariables[rIdx].stateValues.height).eq(5);
    });

    it("a square's size follows its first coordinate when only the height changed", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <number name="l">5</number>
    <graph><rectangle name="r" width="$l" height="$l" /></graph>
    `,
        });
        // the corner starts at (5,5); a drag straight up changes only the
        // height, but the width's write, of 5, still wins
        await core.requestAction({
            componentIdx: await resolvePathToNodeIdx("r"),
            actionName: "movePolygon",
            args: { pointCoords: { 2: [5, 7] } },
        });
        expect(
            (await core.returnAllStateVariables(false, true))[
                await resolvePathToNodeIdx("l")
            ].stateValues.value,
        ).eq(5);
    });
});
