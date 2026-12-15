import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { typedListTagDeprecations } from "../utils/diagnostics";
import { principle } from "../principles/principle";
import { submitAnswer, updateMathInputValue } from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/** One cause, one diagnostic: a `<collect>` with no `componentType`. */
const DIAG4 = { tags: principle("DIAGNOSTICS-2.4") };

/**
 * An award holding a list (ANSWERS-1.8, #2710). Whether an answer compares a
 * list is decided at load from what is written (TYPES-2.1), whatever the
 * list's count: a `<list>` or typed list, a `<sequence>`, a `<collect>`, a
 * chooser of several, a reference to one (`$l`, `$P.xs`), or text with a
 * comma outside brackets (`<answer>1, 2</answer>`, `<award>2, -5</award>`,
 * which the award's sugar makes a `<mathList>`). The input the answer adds
 * is then a `<mathInput list>` (its type follows the input, ANSWERS-1.3), and the
 * list typed in it is compared with the award's entry by entry: in order,
 * or as multisets with `unordered`, with partial credit per entry with
 * `matchPartial`. A count that differs gives partial credit by
 * `matchPartial`, otherwise none; never an error.
 *
 * Every credit here is the one `main` gave the same answer before LISTS-1.7, when
 * the award was a math holding a list and the input a plain `<mathInput>`
 * (checked against `main`'s worker for each row, but the `<mathInput list>`
 * written, which `main` doesn't have: it gives what the added one gives).
 */
describe("List awards @group2", async () => {
    async function load(doenetML: string, initialState?: any) {
        const { core, resolvePathToNodeIdx, scoreState } = await createTestCore(
            { doenetML, initialState },
        );
        const stateVariables = await core.returnAllStateVariables(false, true);
        const answers = Object.entries(stateVariables)
            .filter(([, c]: any) => c.componentType === "answer")
            .map(([idx]) => Number(idx))
            .sort((a, b) => a - b);
        const inputOf = (answer: number) =>
            stateVariables[answer].stateValues.inputChildren[0]?.componentIdx;
        const codes = () =>
            core
                .core!.diagnostics.filter(
                    (diagnostic: any) => diagnostic.type !== "accessibility",
                )
                .map((diagnostic: any) => diagnostic.code);
        /** Type `latex` in the first answer's input, submit, give the credit. */
        async function enter(latex: string, answerInd = 0) {
            const answer = answers[answerInd];
            await updateMathInputValue({
                latex,
                componentIdx: inputOf(answer),
                core,
            });
            await submitAnswer({ componentIdx: answer, core });
            const sv = await core.returnAllStateVariables(false, true);
            return sv[answer].stateValues;
        }
        return {
            core,
            resolvePathToNodeIdx,
            scoreState,
            stateVariables,
            answers,
            inputOf,
            codes,
            enter,
        };
    }

    // [name, DoenetML, [typed, credit][]]
    const cases: [string, string, [string, number][]][] = [
        [
            "text",
            "<answer>1, 2</answer>",
            [
                ["1,2", 1],
                ["2,1", 0],
                ["1", 0],
                ["1,2,3", 0],
            ],
        ],
        [
            "text, matchPartial",
            "<answer matchPartial>1, 2</answer>",
            [
                ["1,2", 1],
                ["2,1", 0.5],
                ["1", 0.5],
                ["1,2,3", 2 / 3],
                ["1, 3", 0.5],
            ],
        ],
        [
            "text, unorderedCompare and matchPartial",
            "<answer unorderedCompare matchPartial>1, 2</answer>",
            [
                ["1,2", 1],
                ["2,1", 1],
                ["1", 0.5],
                ["1,2,3", 2 / 3],
            ],
        ],
        [
            "award text",
            "<answer><award>1, 2</award></answer>",
            [
                ["1,2", 1],
                ["2,1", 0],
            ],
        ],
        [
            "list",
            "<answer><list>1 2</list></answer>",
            [
                ["1,2", 1],
                ["2,1", 0],
            ],
        ],
        [
            "unordered list",
            "<answer><list unordered>1 2</list></answer>",
            [
                ["1,2", 1],
                ["2,1", 1],
                ["1", 0],
            ],
        ],
        [
            "mathList, unordered",
            "<answer><mathList unordered>1 2</mathList></answer>",
            [
                ["2,1", 1],
                ["1,2,3", 0],
            ],
        ],
        [
            "numberList, matchPartial",
            "<answer matchPartial><numberList>1 2</numberList></answer>",
            [
                ["1,2", 1],
                ["2,1", 0.5],
                ["1,2,3", 2 / 3],
            ],
        ],
        [
            "reference to a list",
            "<list name='l'>1 2</list><answer>$l</answer>",
            [
                ["1,2", 1],
                ["2,1", 0],
            ],
        ],
        [
            "reference to a list in an award",
            "<list name='l'>1 2</list><answer><award>$l</award></answer>",
            [
                ["1,2", 1],
                ["1", 0],
            ],
        ],
        // a list whose content is one list (ACTIONS-1.4), or an extend of
        // one: the answer's input is not bound to it, so only its value is
        // read
        [
            "a list of a mathList",
            "<mathList name='ml'>1 2</mathList><answer matchPartial><award><list>$ml</list></award></answer>",
            [
                ["1,2", 1],
                ["2,1", 0.5],
                ["1", 0.5],
            ],
        ],
        [
            "an extend of a mathList",
            "<mathList name='ml'>1 2</mathList><answer><list extend='$ml'/></answer>",
            [
                ["1,2", 1],
                ["2,1", 0],
            ],
        ],
        [
            "sequence",
            "<answer><sequence length='2'/></answer>",
            [
                ["1,2", 1],
                ["2,1", 0],
            ],
        ],
        [
            "reference to a sequence",
            "<sequence name='s' length='2'/><answer>$s</answer>",
            [["1,2", 1]],
        ],
        [
            "sequence of one",
            "<answer><sequence length='1'/></answer>",
            [
                ["1", 1],
                ["1,2", 0],
            ],
        ],
        [
            "collect",
            "<group name='g'><math>1</math><math>2</math></group><answer><collect componentType='math' from='$g'/></answer>",
            [
                ["1,2", 1],
                ["2,1", 0],
            ],
        ],
        [
            "a property of several values",
            "<point name='P'>(1,2)</point><answer>$P.xs</answer>",
            [
                ["1,2", 1],
                ["2,1", 0],
            ],
        ],
        [
            "references with a comma",
            "<math name='a'>1</math><math name='b'>2</math><answer>$a, $b</answer>",
            [
                ["1,2", 1],
                ["2,1", 0],
            ],
        ],
        [
            "an expression with a reference, and a comma",
            "<math name='a'>3</math><answer>$a + 1, 2</answer>",
            [
                ["4,2", 1],
                ["2,4", 0],
            ],
        ],
        [
            "a tuple as an entry",
            "<answer>(1,2), 3</answer>",
            [
                ["(1,2),3", 1],
                ["3,(1,2)", 0],
                ["(1,2)", 0],
            ],
        ],
        [
            "an interval as an entry",
            "<answer>[1,2), 3</answer>",
            [["[1,2),3", 1]],
        ],
        [
            "expressions",
            "<answer>x+1, 2x</answer>",
            [
                ["1+x, 2 x", 1],
                ["2x, x+1", 0],
            ],
        ],
        [
            "symbolicEquality",
            "<answer symbolicEquality>x+1, 2x</answer>",
            [
                ["x+1, 2x", 1],
                ["1+x, 2x", 0],
            ],
        ],
        [
            "allowedErrorInNumbers",
            "<answer><award allowedErrorInNumbers='0.01'>1, 2</award></answer>",
            [
                ["1.001,2", 1],
                ["1.1,2", 0],
            ],
        ],
        [
            "an award in a group",
            "<answer><group><award>1, 2</award></group></answer>",
            [
                ["1,2", 1],
                ["2,1", 0],
            ],
        ],
        [
            "two awards, one a single value",
            "<answer><award>1, 2</award><award credit='0.5'>1</award></answer>",
            [
                ["1,2", 1],
                ["1", 0.5],
                ["2,1", 0],
            ],
        ],
        // a `<mathInput list>` written: the award is a list, compared as
        // the sugar's list input compares it
        [
            "a mathInput list written, matchPartial",
            "<answer matchPartial><mathInput list/><award>1, 2</award></answer>",
            [
                ["1,2", 1],
                ["2,1", 0.5],
                ["1", 0.5],
                ["1,2,3", 2 / 3],
            ],
        ],
        // Systems of equations: a list of equations, compared in order
        // unless `unordered`, as before.
        [
            "a system of equations",
            "<answer>x=1, y=2</answer>",
            [
                ["x=1,y=2", 1],
                ["y=2,x=1", 0],
                ["x=1", 0],
            ],
        ],
        [
            "a system of equations, unorderedCompare",
            "<answer unorderedCompare>x=1, y=2</answer>",
            [
                ["x=1,y=2", 1],
                ["y=2,x=1", 1],
            ],
        ],
        [
            "a system of equations, an unordered mathList",
            "<answer><award><mathList unordered>x=1 y=2</mathList></award></answer>",
            [
                ["x=1,y=2", 1],
                ["y=2,x=1", 1],
                ["x=1", 0],
            ],
        ],
        // The docs examples (`guides/mathematical-questions.mdx`,
        // `reference/award2b.mdx`).
        [
            "docs: solve f(x) = 0",
            "<answer unorderedCompare matchPartial><award>2, -5</award></answer>",
            [
                ["2,-5", 1],
                ["-5,2", 1],
                ["2", 0.5],
            ],
        ],
        [
            "docs: matchPartial of 1,2,3,4",
            "<answer><award matchPartial>1,2,3,4</award></answer>",
            [
                ["1,2,3,4", 1],
                ["1,2", 0.5],
                ["2,1,3,4", 0.75],
                ["4,3,2,1", 0.25],
                ["1,2,3,4,5", 0.8],
            ],
        ],
    ];

    for (const [name, doenetML, entered] of cases) {
        it(
            `${name}: a list input, entry by entry`,
            { tags: [...principle("ANSWERS-1.8"), "internal"] },
            async () => {
                const { stateVariables, answers, inputOf, codes, enter } =
                    await load(doenetML);
                expect(stateVariables[inputOf(answers[0])].componentType).eq(
                    "_mathListInput",
                );
                expect(codes()).eqls(typedListTagDeprecations(doenetML));
                for (const [latex, credit] of entered) {
                    const answer = await enter(latex);
                    expect(answer.creditAchieved, latex).closeTo(credit, 1e-12);
                }
                // a count that differs is never an error
                expect(codes()).eqls(typedListTagDeprecations(doenetML));
            },
        );
    }

    it(
        "one value, a tuple, or an index is not a list",
        { tags: ["internal"] },
        async () => {
            for (const doenetML of [
                "<answer>x</answer>",
                "<answer>(1,2)</answer>",
                "<answer>f(1,2)</answer>",
                "<list name='l'>1 2</list><answer>$l[2]</answer>",
                "<math name='m'>(1,2)</math><answer>$m</answer>",
                "<answer><select type='math'>1 2</select></answer>",
                "<answer>[1,2)</answer>",
                "<answer>((1,2),(3,4))</answer>",
                "<answer>{1,2}</answer>",
                "<answer><vector>(1,2)</vector></answer>",
                "<answer><award><math format='latex'>\\{1,2\\}</math></award></answer>",
                "<answer><award><math format='latex'>\\left(1,2\\right)</math></award></answer>",
                // a group holding a collection and something else (main: 0 for
                // `1, 2` and for `1, 2, 3` too)
                "<p name='p'><math>1</math><math>2</math></p><answer><award><group><collect componentType='math' from='$p'/><math>3</math></group></award></answer>",
            ]) {
                const { stateVariables, answers, inputOf } =
                    await load(doenetML);
                expect(
                    stateVariables[inputOf(answers[0])].componentType,
                    doenetML,
                ).eq("mathInput");
            }
        },
    );

    it(
        "a comma outside brackets, also in LaTeX, and in a repeat, is a list",
        { tags: ["internal"] },
        async () => {
            for (const doenetML of [
                // a chooser of several, as a collection
                "<answer><select numToSelect='2' type='math'>1 2 3</select></answer>",
                "<answer><selectFromSequence numToSelect='2' to='5'/></answer>",
                "<answer>f(1,2), 3</answer>",
                "<answer>((1,2),3), 4</answer>",
                "<repeat for='1 2' valueName='v'><answer>$v, 2</answer></repeat>",
            ]) {
                const { stateVariables, answers, inputOf } =
                    await load(doenetML);
                for (const answer of answers) {
                    expect(
                        stateVariables[inputOf(answer)].componentType,
                        doenetML,
                    ).eq("_mathListInput");
                }
            }
            const { enter } = await load(
                "<repeat for='1 2' valueName='v'><answer>$v, 2</answer></repeat>",
            );
            expect((await enter("2,2", 1)).creditAchieved).eq(1);
            expect((await enter("2,2", 0)).creditAchieved).eq(0);
        },
    );

    it(
        "a select of one whose options are lists, or a reference to a composite holding a list, is a list",
        { tags: ["internal"] },
        async () => {
            // checked against main's worker: each gives credit 1 for `1, 2`
            // there too
            for (const doenetML of [
                "<select name='s'><option><mathList>1 2</mathList></option></select><answer>$s</answer>",
                "<select name='s'><option>1, 2</option><option>1, 2</option></select><answer>$s</answer>",
                "<group name='g'><mathList>1 2</mathList></group><answer>$g</answer>",
                "<group name='g'>1, 2</group><answer>$g</answer>",
                "<boolean name='b'>true</boolean><conditionalContent name='c'><case condition='$b'><mathList>1 2</mathList></case></conditionalContent><answer>$c</answer>",
                "<select name='s'><option><mathList>1 2</mathList></option></select><group name='g'>$s</group><answer>$g</answer>",
                // a collection held by a group is read as one
                "<p name='p'><math>1</math><math>2</math></p><group name='g'><collect componentType='math' from='$p'/></group><answer>$g</answer>",
                "<p name='p'><math>1</math><math>2</math></p><answer><award><group><collect componentType='math' from='$p'/></group></award></answer>",
                "<p name='p'><math>1</math><math>2</math></p><answer><award><group><group><collect componentType='math' from='$p'/></group></group></award></answer>",
            ]) {
                const { stateVariables, answers, inputOf, enter } =
                    await load(doenetML);
                expect(
                    stateVariables[inputOf(answers[0])].componentType,
                    doenetML,
                ).eq("_mathListInput");
                expect((await enter("1,2", 0)).creditAchieved, doenetML).eq(1);
            }
            // one option a list and one not: not known at load
            const { stateVariables, answers, inputOf } = await load(
                "<select name='s'><option><mathList>1 2</mathList></option><option><math>3</math></option></select><answer>$s</answer>",
            );
            expect(stateVariables[inputOf(answers[0])].componentType).eq(
                "mathInput",
            );
            // references in a cycle: the cycle's error, and the read ends
            const cycle = await load(
                "<group name='g'>$h</group><group name='h'>$g</group><answer><award>$g</award></answer>",
            );
            expect(cycle.codes()).toContain("doenet-e0005");
        },
    );

    // A `<math>` is one value (ANSWERS-1.3, LISTS-1.7, TYPES-2.1), so a `<math>`
    // written with a comma outside brackets is `doenet-e0098`, a blank in an
    // award (#2709 item 1), not a list: the answer reading it, directly or
    // through a reference, a copy or a chooser, gets a plain `<mathInput>`,
    // and no credit until the author writes the `<list>` the error suggests.
    it(
        "a math with a comma in an award, or one it reads, is doenet-e0098, and the answer gets a plain input",
        { tags: [...principle("TYPES-2.1"), "internal"] },
        async () => {
            for (const doenetML of [
                "<answer><award><math>1,2</math></award></answer>",
                "<answer><award><math unordered>1,2</math></award></answer>",
                "<answer><award><math unordered>x=1, y=2</math></award></answer>",
                "<answer><award><math format='latex'>\\{1,2\\}, 3</math></award></answer>",
                "<answer><award><math format='latex'>\\left(1,2\\right), 3</math></award></answer>",
                "<setup><math name='m'>1, 2</math></setup><answer><award>$m</award></answer>",
                "<setup><math name='m'>1, 2</math></setup><answer><award><math copy='$m'/></award></answer>",
                "<select name='s'><option><math>1, 2</math></option></select><answer><award>$s</award></answer>",
                "<group name='g'><math>1, 2</math></group><group copy='$g' name='c'/><answer>$c</answer>",
            ]) {
                const { stateVariables, answers, inputOf, enter, codes } =
                    await load(doenetML);
                expect(codes(), doenetML).eqls(["doenet-e0098"]);
                expect(
                    stateVariables[inputOf(answers[0])]?.componentType,
                    doenetML,
                ).eq("mathInput");
                expect((await enter("1", 0)).creditAchieved, doenetML).eq(0);
            }
        },
    );

    // A `<math>` written in the document is shown as the error, and a
    // reference to it is missing (DIAGNOSTICS-2.5): no credit. The answer reads a
    // math, so it gets a plain `<mathInput>`, also for a bare reference.
    it(
        "a reference to a math in error is missing: no credit, and a plain input",
        { tags: [...principle("DIAGNOSTICS-2.5"), "internal"] },
        async () => {
            for (const doenetML of [
                "<math name='m'>1,2</math><answer>$m</answer>",
                "<math name='m'>1, 2</math><select name='s'><option>$m</option><option>$m</option></select><answer>$s</answer>",
                "<math name='m'>1, 2</math><group name='p'>$m</group><answer><select><option>$m</option><option>$p</option></select></answer>",
                "<math name='m'>1, 2</math><math copy='$m' name='c'/><answer>$c</answer>",
                "<math name='m'>1, 2</math><answer><award><math copy='$m'/></award></answer>",
                "<math name='m'>1, 2</math><math copy='$m' name='c1'/><math copy='$c1' name='c2'/><answer>$c2</answer>",
            ]) {
                const { stateVariables, answers, inputOf, codes, enter } =
                    await load(doenetML);
                expect(codes(), doenetML).eqls(["doenet-e0098"]);
                expect(
                    stateVariables[inputOf(answers[0])]?.componentType,
                    doenetML,
                ).eq("mathInput");
                expect((await enter("1", 0)).creditAchieved, doenetML).eq(0);
            }
        },
    );

    it(
        "an answer copy of a list answer adds a list input too",
        { tags: ["internal"] },
        async () => {
            const { stateVariables, answers, inputOf, enter } = await load(
                "<answer name='a'>1, 2</answer><answer copy='$a'/>",
            );
            for (const answer of answers) {
                expect(stateVariables[inputOf(answer)].componentType).eq(
                    "_mathListInput",
                );
            }
            expect((await enter("1,2", 1)).creditAchieved).eq(1);
        },
    );

    it("a text answer is not made a list", { tags: ["internal"] }, async () => {
        const { stateVariables, answers, inputOf } = await load(
            "<answer type='text'>a, b</answer>",
        );
        expect(stateVariables[inputOf(answers[0])].componentType).eq(
            "textInput",
        );
    });

    it(
        "the award's text is a mathList; a math written with a comma is kept, as the blank of doenet-e0098",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await load(`
    <answer name="a1"><award name="aw1">1, 2</award></answer>
    <answer name="a2"><award name="aw2"><math>1, 2</math></award></answer>
    <answer name="a3"><award name="aw3">1, 2</award><award name="aw4" credit="0.5">1</award></answer>
    <answer name="a4"><mathInput list/><award name="aw5">1, 2</award></answer>
    `);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const childTypes = async (name: string) =>
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].activeChildren.map(
                    (child: any) =>
                        stateVariables[child.componentIdx]?.componentType,
                );
            expect(await childTypes("aw1")).eqls(["mathList"]);
            expect(await childTypes("aw2")).eqls(["math"]);
            expect(await childTypes("aw3")).eqls(["mathList"]);
            expect(await childTypes("aw4")).eqls(["math"]);
            // a `<mathInput list>` written in the answer: a list in the award too
            expect(await childTypes("aw5")).eqls(["mathList"]);
        },
    );

    it(
        "the response is one response holding the list, kept through a reload",
        { tags: ["internal"] },
        async () => {
            const doenetML = `<answer name="a" matchPartial>1, 2</answer>
    <p name="p">$a.submittedResponse</p>`;
            let loaded = await load(doenetML);
            let answer = await loaded.enter("2, 1");
            expect(answer.creditAchieved).eq(0.5);
            expect(answer.numSubmittedResponses).eq(1);
            // a list of maths, a `<list type="math">` (LISTS-1.7, ANSWERS-1.2)
            expect(
                answer.submittedResponses.map((r: any) =>
                    r.map((entry: any) => entry.tree),
                ),
            ).eqls([[2, 1]]);
            let sv = await loaded.core.returnAllStateVariables(false, true);
            expect(
                sv[await loaded.resolvePathToNodeIdx("p")].stateValues.text,
            ).eq("2, 1");

            loaded = await load(doenetML, loaded.scoreState.state);
            sv = await loaded.core.returnAllStateVariables(false, true);
            const a = sv[loaded.answers[0]].stateValues;
            expect(a.creditAchieved).eq(0.5);
            expect(
                a.submittedResponses.map((r: any) =>
                    r.map((entry: any) => entry.tree),
                ),
            ).eqls([[2, 1]]);
            expect(sv[loaded.inputOf(loaded.answers[0])].stateValues.text).eq(
                "2, 1",
            );
        },
    );

    it(
        "a list compared with a plain mathInput written in the answer is a warning",
        { tags: ["internal"] },
        async () => {
            const { codes, enter, core } = await load(`
    <answer><mathInput/><award>1, 2</award></answer>
    <answer><mathInput list/><award>1, 2</award></answer>
    <answer><mathInput/>1, 2</answer>
    <answer><mathInput/><award><list>1 2</list></award></answer>
    <answer><mathInput/><award>(1, 2)</award></answer>
    `);
            expect(codes()).eqls([
                "doenet-w0221",
                "doenet-w0221",
                "doenet-w0221",
            ]);
            const messages = core
                .core!.diagnostics.filter(
                    (diagnostic: any) => diagnostic.code === "doenet-w0221",
                )
                .map((diagnostic: any) => diagnostic.message);
            expect(messages[0]).contain("`<mathInput list>`");
            // the input written decides (ANSWERS-1.3): a plain one refuses the list
            expect((await enter("1,2", 0)).creditAchieved).eq(0);
            expect((await enter("1,2", 1)).creditAchieved).eq(1);
        },
    );

    it("a list of another type than math gets doenet-w0205, not w0221", async () => {
        const { codes } = await load(`
    <answer><mathInput/><award><textList>a b</textList></award></answer>
    <answer><mathInput/><award><numberList>1 2</numberList></award></answer>
    `);
        // a `<textList>`: w0205 (it can never earn credit); a `<numberList>`:
        // w0221
        // and each typed list tag its deprecation, `w0267`
        expect([...codes()].sort()).eqls([
            "doenet-w0205",
            "doenet-w0221",
            "doenet-w0267",
            "doenet-w0267",
        ]);
    });

    it("no doenet-w0221 for a list written to hold texts or booleans", async () => {
        const { codes } = await load(`
    <group name="g"><text>a</text><text>b</text></group>
    <collect name="c" from="$g" componentType="text"/>
    <select name="s" numToSelect="2"><option><text>p</text></option><option><text>q</text></option></select>
    <repeat name="r" for="a b" valueName="v"><text>$v</text></repeat>
    <answer><mathInput/><award><collect from="$g" componentType="text"/></award></answer>
    <answer><mathInput/><award>$c</award></answer>
    <answer><mathInput/><award>$s</award></answer>
    <answer><mathInput/><award>$r</award></answer>
    <answer><mathInput/><award><sequence type="letters" length="2"/></award></answer>
    <answer><mathInput/><award><select numToSelect="2"><option><boolean>true</boolean></option><option><boolean>false</boolean></option></select></award></answer>
    <group name="gc"><collect from="$g" componentType="text"/></group>
    <group name="gr">$c</group>
    <answer><mathInput/><award>$gc</award></answer>
    <answer><mathInput/><award>$gr</award></answer>
    <answer><mathInput/><award><group><sequence type="letters" length="2"/></group></award></answer>
    <answer><mathInput/><award><group><textList>a b</textList></group></award></answer>
    <answer><mathInput/><award><group><group><collect from="$g" componentType="text"/></group></group></award></answer>
    `);
        // the `<textList>` gets w0205, as one written in place does, and its
        // deprecation, `w0267`
        expect([...codes()].sort()).eqls(["doenet-w0205", "doenet-w0267"]);
    });

    it("no doenet-w0221 for a select of one whose options hold texts, also in a group (CHOICES-1.8)", async () => {
        // a `<select>` of one is a one-shown-thing, read by its options; one
        // whose `numToSelect` is written as anything but `1` is a
        // collection, read by its options too
        const { codes } = await load(`
    <select name="s"><option><textList>a b</textList></option></select>
    <answer><mathInput/><award><select><option><textList>a b</textList></option></select></award></answer>
    <answer><mathInput/><award><group><select><option><textList>a b</textList></option></select></group></award></answer>
    <answer><mathInput/><award>$s</award></answer>
    <answer><mathInput/><award><select numToSelect="01"><option><text>a</text></option><option><text>b</text></option></select></award></answer>
    `);
        // each `<textList>` written in an award gets w0205, as one written
        // in place does; each `<textList>` its deprecation, `w0267`
        expect([...codes()].sort()).eqls([
            "doenet-w0205",
            "doenet-w0205",
            ...Array(3).fill("doenet-w0267"),
        ]);
    });

    it(
        "doenet-w0221 for a list written to hold maths, or whose entries aren't known (DIAGNOSTICS-2.4)",
        { ...DIAG4, tags: DIAG4.tags },
        async () => {
            const { codes } = await load(`
    <group name="g"><math>1</math><math>2</math></group>
    <select name="s" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select>
    <answer><mathInput/><award><collect from="$g" componentType="math"/></award></answer>
    <answer><mathInput/><award><collect from="$g"/></award></answer>
    <answer><mathInput/><award>$s</award></answer>
    <answer><mathInput/><award><sequence length="2"/></award></answer>
    <answer><mathInput/><award><pointList>(1,2) (3,4)</pointList></award></answer>
    <answer><mathInput/><award><group><collect from="$g" componentType="math"/></group></award></answer>
    <answer><mathInput/><award><group><collect from="$g"/></group></award></answer>
    <answer><mathInput/><award><select><option><mathList>1 2</mathList></option></select></award></answer>
    <answer><mathInput/><award><group><select><option><mathList>1 2</mathList></option></select></group></award></answer>
    `);
            // a `<collect>` with no `componentType` collects nothing: its own
            // warning, `w0252`, and no `w0221` beside it (DIAGNOSTICS-2.4)
            // and each typed list tag its deprecation, `w0267`
            expect([...codes()].sort()).eqls([
                ...Array(7).fill("doenet-w0221"),
                "doenet-w0252",
                "doenet-w0252",
                ...Array(3).fill("doenet-w0267"),
            ]);
        },
    );
});
