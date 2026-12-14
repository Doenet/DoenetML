import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { submitAnswer, updateMathInputValue } from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A set answer (ANSWERS-1.6, #2792). A lone value never matches a set, even a set of
 * one, in any comparison: an award, a `<when>`, `=`, `≠`. Round, square and
 * angle brackets around one value group it (LISTS-2.9), so `(x)`, `[x]` and `⟨x⟩`
 * are `x` and match `x`. Sets compare as sets: order and repeated elements
 * don't matter, except under `symbolicEquality`, where order still doesn't
 * matter but each element counts as often as it is written, in the award as
 * in the response.
 *
 * These check ANSWERS-1.6 and are `changed`, except membership and
 * containment, which still read a lone value as a set of one (#2830); the
 * blank case checks VALUES-1.2 (a blank equals nothing).
 */
describe("Set answers @group2", async () => {
    async function load(doenetML: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        /** Type `latex` in `mi`, submit answer `a`, return its credit. */
        async function enter(latex: string, answerName = "a", input = "mi") {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(input),
                core,
            });
            const answerIdx = await resolvePathToNodeIdx(answerName);
            await submitAnswer({ componentIdx: answerIdx, core });
            const sv = await core.returnAllStateVariables(false, true);
            return sv[answerIdx].stateValues.creditAchieved;
        }
        async function stateValues(name: string) {
            const sv = await core.returnAllStateVariables(false, true);
            return sv[await resolvePathToNodeIdx(name)].stateValues;
        }
        return { core, resolvePathToNodeIdx, enter, stateValues };
    }

    for (const symbolic of [false, true]) {
        const attr = symbolic ? " symbolicEquality" : "";
        const suffix = symbolic ? ", with symbolicEquality" : "";

        it(
            `a lone value doesn't match a set of one, and the award for it is the one given${suffix}`,
            { tags: [...principle("ANSWERS-1.6"), "changed"] },
            async () => {
                // the issue's first example
                const { enter, stateValues } = await load(`
<answer name="a"${attr}>
  <mathInput name="mi" />
  <award name="braces">{HT}</award>
  <award credit="0" name="noBraces">HT</award>
</answer>
`);
                expect(await enter("HT")).eq(0);
                expect((await stateValues("braces")).awarded).eq(false);
                expect((await stateValues("noBraces")).awarded).eq(true);

                expect(await enter("\\{HT\\}")).eq(1);
                expect((await stateValues("braces")).awarded).eq(true);
                expect((await stateValues("noBraces")).awarded).eq(false);
            },
        );

        it(
            `a lone value matches a value and a set matches a set, never one the other${suffix}`,
            { tags: [...principle("ANSWERS-1.6"), "changed"] },
            async () => {
                // the decision's table: rows are responses, columns the
                // awards `x` and `{x}`
                const { enter } = await load(`
<answer name="a"${attr}><mathInput name="mi" />x</answer>
<answer name="b"${attr}><mathInput name="mib" />{x}</answer>
`);
                const rows: [string, number, number][] = [
                    ["x", 1, 0],
                    ["(x)", 1, 0],
                    ["[x]", 1, 0],
                    ["\\langle x\\rangle", 1, 0],
                    ["\\{x\\}", 0, 1],
                ];
                for (const [latex, creditX, creditSet] of rows) {
                    expect(await enter(latex, "a", "mi"), latex).eq(creditX);
                    expect(await enter(latex, "b", "mib"), latex).eq(creditSet);
                }
            },
        );

        it(
            `a lone value gets no partial credit against a set${suffix}`,
            { tags: [...principle("ANSWERS-1.6"), "changed"] },
            async () => {
                const { enter } = await load(`
<answer name="a" matchPartial${attr}><mathInput name="mi" />{x, y}</answer>
`);
                expect(await enter("x")).eq(0);
                expect(await enter("\\{x\\}")).eq(0.5);
                expect(await enter("\\{y,x\\}")).eq(1);
            },
        );

        it(
            `a set in a when doesn't match a lone value${suffix}`,
            { tags: [...principle("ANSWERS-1.6"), "changed"] },
            async () => {
                const { enter } = await load(`
<answer name="a"${attr}>
  <mathInput name="mi" />
  <award><when>$mi = {HT}</when></award>
</answer>
`);
                expect(await enter("HT")).eq(0);
                expect(await enter("\\{HT\\}")).eq(1);
            },
        );
    }

    it(
        "repeated elements of a set don't count by default",
        { tags: [...principle("ANSWERS-1.6"), "changed"] },
        async () => {
            // the issue's second example, and duplicates in the award
            const { enter } = await load(`
<answer name="a"><mathInput name="mi" />{HT, TH}</answer>
<answer name="b"><mathInput name="mib" />{1, 2, 2}</answer>
`);
            expect(await enter("\\{HT,TH\\}")).eq(1);
            expect(await enter("\\{TH,HT\\}")).eq(1);
            expect(await enter("\\{HT,TH,TH\\}")).eq(1);
            // `HT` and `TH` are equal products, so the set is `{HT}`
            expect(await enter("\\{HT\\}")).eq(1);
            expect(await enter("HT")).eq(0);

            expect(await enter("\\{1,2\\}", "b", "mib")).eq(1);
            expect(await enter("\\{2,1,2\\}", "b", "mib")).eq(1);
            expect(await enter("\\{2,1,1,2\\}", "b", "mib")).eq(1);
            expect(await enter("\\{1\\}", "b", "mib")).eq(0);
        },
    );

    it(
        "under symbolicEquality each element of a set counts as often as written, in the award and the response",
        { tags: [...principle("ANSWERS-1.6"), "changed"] },
        async () => {
            // the issue's second example, and duplicates in the award
            const { enter } = await load(`
<answer name="a" symbolicEquality><mathInput name="mi" />{HT, TH}</answer>
<answer name="b" symbolicEquality><mathInput name="mib" />{1, 2, 2}</answer>
`);
            expect(await enter("\\{HT,TH\\}")).eq(1);
            expect(await enter("\\{TH,HT\\}")).eq(1);
            expect(await enter("\\{HT,TH,TH\\}")).eq(0);
            expect(await enter("\\{HT\\}")).eq(0);
            expect(await enter("\\{HT,HT\\}")).eq(0);

            expect(await enter("\\{2,1,2\\}", "b", "mib")).eq(1);
            expect(await enter("\\{2,2,1\\}", "b", "mib")).eq(1);
            expect(await enter("\\{1,2\\}", "b", "mib")).eq(0);
            expect(await enter("\\{1,1,2\\}", "b", "mib")).eq(0);
            expect(await enter("\\{1,2,2,2\\}", "b", "mib")).eq(0);
        },
    );

    it(
        "a set's repeated elements count as written in a symbolicEquality comparison, not otherwise",
        { tags: [...principle("ANSWERS-1.6"), "changed"] },
        async () => {
            const { stateValues } = await load(`
<boolean name="numeric">{1, 2, 2} = {2, 1}</boolean>
<boolean name="symbolic" symbolicEquality>{1, 2, 2} = {2, 1}</boolean>
<boolean name="symbolicSame" symbolicEquality>{1, 2, 2} = {2, 1, 2}</boolean>
<boolean name="numericNe">{1, 2, 2} != {2, 1}</boolean>
<boolean name="symbolicNe" symbolicEquality>{1, 2, 2} != {2, 1}</boolean>
`);
            expect((await stateValues("numeric")).value).eq(true);
            expect((await stateValues("symbolic")).value).eq(false);
            expect((await stateValues("symbolicSame")).value).eq(true);
            expect((await stateValues("numericNe")).value).eq(false);
            expect((await stateValues("symbolicNe")).value).eq(true);
        },
    );

    it(
        "under symbolicEquality repeated elements count in partial credit, after simplification, and among matched blanks",
        { tags: [...principle("ANSWERS-1.6"), "changed"] },
        async () => {
            const { enter, stateValues } = await load(`
<answer name="a" matchPartial symbolicEquality><mathInput name="mi" />{1, 2, 2}</answer>
<answer name="b" matchBlanks symbolicEquality><mathInput name="mib" />{x, ＿}</answer>
<boolean name="simplified" symbolicEquality simplifyOnCompare="full">{2, 1+1} = {2}</boolean>
<boolean name="simplifiedSame" symbolicEquality simplifyOnCompare="full">{2, 1+1} = {2, 2}</boolean>
`);
            // each element is paired with at most one element of the other set
            expect(await enter("\\{2,1,2\\}")).eq(1);
            expect(await enter("\\{1,2\\}")).closeTo(2 / 3, 1e-12);
            expect(await enter("\\{1,1,2,2\\}")).eq(0.75);
            expect(await enter("\\{2,2,2,2\\}")).eq(0.5);

            // a matched blank counts as often as written, too
            expect(await enter("\\{x,\\}", "b", "mib")).eq(1);
            expect(await enter("\\{x,,\\}", "b", "mib")).eq(0);

            // elements are counted after simplifying: `1+1` is a second `2`
            expect((await stateValues("simplified")).value).eq(false);
            expect((await stateValues("simplifiedSame")).value).eq(true);
        },
    );

    it(
        "a lone value never equals a set in a boolean comparison",
        { tags: [...principle("ANSWERS-1.6"), "changed"] },
        async () => {
            const { stateValues } = await load(`
<boolean name="setSet">{x} = {x}</boolean>
<boolean name="valueSet">x = {x}</boolean>
<boolean name="setValue">{x} = x</boolean>
<boolean name="valueSetNe">x != {x}</boolean>
<boolean name="tupleSet">(x) = {x}</boolean>
<boolean name="tupleValue">(x) = x</boolean>
<boolean name="symbolic" symbolicEquality>x = {x}</boolean>
<boolean name="nested">{{x}} = {x}</boolean>
<boolean name="nestedSame">{{x}, {x}} = {{x}}</boolean>
<boolean name="inTuple">({1, 2}, 3) = ({2, 1}, 3)</boolean>
<boolean name="inTupleLone">(1, 3) = ({1}, 3)</boolean>
<boolean name="doubleBrackets">{1} = [[1]]</boolean>
`);
            expect((await stateValues("setSet")).value).eq(true);
            expect((await stateValues("valueSet")).value).eq(false);
            expect((await stateValues("setValue")).value).eq(false);
            expect((await stateValues("valueSetNe")).value).eq(true);
            expect((await stateValues("tupleSet")).value).eq(false);
            expect((await stateValues("tupleValue")).value).eq(true);
            expect((await stateValues("symbolic")).value).eq(false);
            // also inside a set or a tuple
            expect((await stateValues("nested")).value).eq(false);
            expect((await stateValues("nestedSame")).value).eq(true);
            expect((await stateValues("inTuple")).value).eq(true);
            expect((await stateValues("inTupleLone")).value).eq(false);
            // `[[1]]` is `1` (LISTS-2.9), so it doesn't match `{1}` either
            expect((await stateValues("doubleBrackets")).value).eq(false);
        },
    );

    it(
        "membership and containment compare elements the same way, though they still read a lone value as a set of one",
        { tags: ["changed"] },
        async () => {
            const { stateValues } = await load(`
<boolean name="inNested">x elementof {{x}, y}</boolean>
<boolean name="notInNested">x notelementof {{x}, y}</boolean>
<boolean name="inNestedSymbolic" symbolicEquality>x elementof {{x}, y}</boolean>
<boolean name="subsetNested">{x} subset {{x}, y}</boolean>
<boolean name="nestedSubset">{{x}} subset {x, y}</boolean>
<boolean name="inSet">{x} elementof {{x}, y}</boolean>
<boolean name="inLone">x elementof x</boolean>
<boolean name="loneSubset">x subset {x, y}</boolean>
`);
            // an element compared with an element that is a set
            expect((await stateValues("inNested")).value).eq(false);
            expect((await stateValues("notInNested")).value).eq(true);
            expect((await stateValues("inNestedSymbolic")).value).eq(false);
            expect((await stateValues("subsetNested")).value).eq(false);
            expect((await stateValues("nestedSubset")).value).eq(false);
            expect((await stateValues("inSet")).value).eq(true);
            // unchanged: the operand itself may be a lone value
            expect((await stateValues("inLone")).value).eq(true);
            expect((await stateValues("loneSubset")).value).eq(true);
        },
    );

    it(
        "a set with a blank element is compared by value, its blank equal to nothing (VALUES-1.2)",
        { tags: principle("VALUES-1.2") },
        async () => {
            // `{x, }` typed is the set `{x, ＿}` (VALUES-1.2: a container with a
            // blank entry is compared by value)
            const { enter } = await load(`
<answer name="a"><mathInput name="mi" />{x}</answer>
<answer name="b" matchPartial><mathInput name="mib" />{x, y}</answer>
<answer name="c" matchBlanks><mathInput name="mic" />{x, ＿}</answer>
<answer name="d" symbolicEquality><mathInput name="mid" />{x, y}</answer>
`);
            expect(await enter("\\{x,\\}")).eq(0);
            expect(await enter("\\{x,x,\\}")).eq(0);
            expect(await enter("\\{x,\\}", "b", "mib")).eq(0.5);
            expect(await enter("\\{,\\}", "b", "mib")).eq(0);
            expect(await enter("\\{x,\\}", "c", "mic")).eq(1);
            expect(await enter("\\{,x\\}", "c", "mic")).eq(1);
            // matched blanks are equal, so repeated ones don't count
            expect(await enter("\\{x,,\\}", "c", "mic")).eq(1);
            expect(await enter("\\{x,\\}", "d", "mid")).eq(0);
        },
    );
});
