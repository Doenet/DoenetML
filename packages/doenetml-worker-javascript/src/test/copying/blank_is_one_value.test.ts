import { describe, expect, it, vi } from "vitest";
import { createTestCore as createTestCoreBase } from "../utils/test-core";
import { principle } from "../principles/principle";
import {
    submitAnswer,
    updateMathInputValue,
    updateTextInputValue,
} from "../utils/actions";

/**
 * Lists to read past the end of, by an index from a value: a reference that
 * names nothing now, and might as the document runs, so it is a blank with no
 * error (D75 item 2). (`$nothing`, which names nothing whatever the document
 * does, is the error in its place, D75 item 1.)
 */
const lists = `<number name="two" hide>2</number><mathList name="noMath" hide>1</mathList><numberList name="noNumber" hide>1</numberList><booleanList name="noBool" hide>true</booleanList><textList name="noText" hide>a</textList><pointList name="noPoint" hide>(1,2)</pointList>`;

/** `createTestCore`, with `lists` before a DoenetML that reads them. */
const createTestCore: typeof createTestCoreBase = (args) =>
    createTestCoreBase({
        ...args,
        doenetML: /\$no(Math|Number|Bool|Text|Point)\[/.test(args.doenetML)
            ? lists + args.doenetML
            : args.doenetML,
    });

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * D88: `＿` is one value, "no usable value", whatever produced it (an input
 * left empty, a response not yet given, a reference that names nothing, a
 * math that doesn't parse, and what is computed from one), and logic over it
 * is two-valued (D70 reversed):
 *
 * - a blank equals nothing, so a comparison with a blank operand is `false`,
 *   and a negated relation (`≠`, `∉`, `⊄`, `⊅`), the negation of its
 *   relation, `true` (D88 item 9);
 * - an answer with nothing entered (every response wholly blank) earns no
 *   credit unless `matchBlanks`; otherwise an award credits exactly when its
 *   condition is true (D88 item 2);
 * - an empty text is the empty string, which equals itself, not a blank
 *   (D88 item 10), though `<isBlank>` and `valueOnBlank` treat it as blank;
 * - a blank operand of a boolean operator is not true (`not ＿` is `true`,
 *   `＿ and true` `false`, `＿ or true` `true`);
 * - a boolean is never blank; a number or math computed from a blank still
 *   shows `＿`.
 *
 * `<isBlank>`/`isblank()` ask whether a value is wholly `＿`, `valueOnBlank`
 * gives a value instead of one, and an answer's response is blank in every
 * form before the first submission.
 */

type Core = Awaited<ReturnType<typeof createTestCore>>;

/** The state values of each of `names`, by name. */
async function stateValuesOf({ core, resolvePathToNodeIdx }: Core) {
    const stateVariables = await core.returnAllStateVariables(false, true);
    return async (name: string) =>
        stateVariables[await resolvePathToNodeIdx(name)].stateValues;
}

/** The value of `name` as shown: its text, or `＿` while it is missing. */
async function shown(core: Core, name: string) {
    const stateValues = await (await stateValuesOf(core))(name);
    return stateValues.valueMissing ? "＿" : stateValues.text;
}

/** The value of each of `names`, by name. */
async function valuesOf(core: Core, names: string[]) {
    const sv = await stateValuesOf(core);
    const result: Record<string, any> = {};
    for (const name of names) {
        const value = (await sv(name)).value;
        result[name] = value?.tree !== undefined ? value.tree : value;
    }
    return result;
}

/** The renderer type the core draws the component `name` with. */
async function rendererTypeOf(core: Core, name: string) {
    const componentIdx = await core.resolvePathToNodeIdx(name);
    return (core.core as any).core._components[componentIdx].rendererType;
}

describe("A blank is one value, and logic over it is two-valued (D88) @group2", () => {
    it(
        "a comparison with a blank operand is false, and ≠, which is not =, is true (VALUES-1.2, D88)",
        { tags: [...principle("VALUES-1.2"), "changed", "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <mathInput name="mi"><label>mi</label></mathInput>
    <math name="bad">@</math>
    <answer name="a"><mathInput name="ami"><label>a</label></mathInput>1</answer>
    <boolean name="eq1">$mi = 1</boolean>
    <boolean name="ne1">$mi != 1</boolean>
    <boolean name="lt1">$mi < 2</boolean>
    <boolean name="sum1">$mi + 1 != 2</boolean>
    <boolean name="eq2">$noMath[$two] = 1</boolean>
    <boolean name="ne2">$noMath[$two] != 1</boolean>
    <boolean name="ne3">$bad != 1</boolean>
    <boolean name="ne4">$a != 1</boolean>
    <boolean name="ne5">$a.submittedResponse != 1</boolean>
    <boolean name="eqb">$noMath[$two] = $mi</boolean>
    <boolean name="not1">not ($mi = 1)</boolean>
    <boolean name="not2">not ($noMath[$two] != 1)</boolean>
    <boolean name="ge1">$mi >= 2</boolean>
    <boolean name="nes">$mi != $mi</boolean>
    <boolean name="mb" matchBlanks>$mi = ＿</boolean>
    <boolean name="mbne" matchBlanks>$mi != ＿</boolean>
    `,
                errorsAfterLoad: "allow",
            });
            expect(
                await valuesOf(core, [
                    "eq1",
                    "ne1",
                    "lt1",
                    "sum1",
                    "eq2",
                    "ne2",
                    "ne3",
                    "ne4",
                    "ne5",
                    "eqb",
                    "not1",
                    "not2",
                    "ge1",
                    "nes",
                    "mb",
                    "mbne",
                ]),
            ).eqls({
                eq1: false,
                // a blank equals nothing, so it is unequal to everything:
                // `≠` is `not =` (D88 item 9)
                ne1: true,
                // `<`, `>`, `≤`, `≥` with a blank are false
                lt1: false,
                sum1: true,
                eq2: false,
                ne2: true,
                ne3: true,
                ne4: true,
                ne5: true,
                // a blank equals nothing, another blank included
                eqb: false,
                not1: true,
                not2: false,
                ge1: false,
                nes: true,
                // unless blanks are matched, when a blank equals a blank
                mb: true,
                mbne: false,
            });

            // a value in the input: the comparisons compare it
            await updateMathInputValue({
                latex: "3",
                componentIdx: await core.resolvePathToNodeIdx("mi"),
                core: core.core,
            });
            expect(await valuesOf(core, ["eq1", "ne1", "lt1", "not1"])).eqls({
                eq1: false,
                ne1: true,
                lt1: false,
                not1: true,
            });
        },
    );

    it(
        "a blank operand of a boolean operator is not true (VALUES-1.2, D88)",
        { tags: [...principle("VALUES-1.2"), "changed", "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <mathInput name="mi"><label>mi</label></mathInput>
    <booleanList name="bl">true false</booleanList>
    <boolean name="n1">not $noMath[$two]</boolean>
    <boolean name="a1">$noMath[$two] and true</boolean>
    <boolean name="o1">$noMath[$two] or true</boolean>
    <boolean name="o2">$noMath[$two] or false</boolean>
    <boolean name="n2">not $bl[5]</boolean>
    <not name="n3">$noMath[$two]</not>
    <and name="a2">$noMath[$two] true</and>
    <or name="o3">$noMath[$two] true</or>
    <text name="t1" hide="not $noMath[$two]">t1</text>
    <text name="t2" hide="$noMath[$two] != 1">t2</text>
    <text name="t3" hide="not ($mi = 1)">t3</text>
    <conditionalContent>
      <case condition="not ($noMath[$two] = 1)"><text name="ca">A</text></case>
      <else><text name="cb">B</text></else>
    </conditionalContent>
    <answer name="ans"><award><when>not ($mi = 1)</when></award></answer>
    <answer name="ans2"><award credit="not ($mi = 1)"><when>true</when></award></answer>
    `,
            });
            expect(
                await valuesOf(core, [
                    "n1",
                    "a1",
                    "o1",
                    "o2",
                    "n2",
                    "n3",
                    "a2",
                    "o3",
                ]),
            ).eqls({
                n1: true,
                a1: false,
                o1: true,
                o2: false,
                n2: true,
                n3: true,
                a2: false,
                o3: true,
            });
            const sv = await stateValuesOf(core);
            expect((await sv("t1")).hidden).eq(true);
            expect((await sv("t2")).hidden).eq(true);
            expect((await sv("t3")).hidden).eq(true);
            expect((await sv("ca")).value).eq("A");

            for (const name of ["ans", "ans2"]) {
                await submitAnswer({
                    componentIdx: await core.resolvePathToNodeIdx(name),
                    core: core.core,
                });
            }
            const sv2 = await stateValuesOf(core);
            // a condition reading a blank gives no credit, whatever its
            // logic (D88 items 2 and 9)
            expect((await sv2("ans")).creditAchieved).eq(0);
            expect((await sv2("ans2")).creditAchieved).eq(1);
        },
    );

    it(
        "a boolean is never blank (VALUES-1.2, D88)",
        { tags: [...principle("VALUES-1.2"), "changed", "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <mathInput name="mi"><label>mi</label></mathInput>
    <mathInput name="i" prefill="5"><label>i</label></mathInput>
    <booleanList name="bl">true false</booleanList>
    <boolean name="b1">$noMath[$two]</boolean>
    <boolean name="b2">$noMath[$two] = 1</boolean>
    <boolean name="b3" extend="$bl[$i]"/>
    <isNumber name="i1">$mi</isNumber>
    <isInteger name="i2">$noMath[$two]</isInteger>
    <isBetween name="i3" limits="0 2">$noMath[$two]</isBetween>
    <matchesPattern name="m1" pattern="()^2">$mi</matchesPattern>
    <hasSameFactoring name="h1">$noMath[$two] (x+1)</hasSameFactoring>
    <p name="p">$b1 $b2 $b3 $i1 $i2 $i3 $m1 $h1</p>
    `,
            });
            const names = ["b1", "b2", "b3", "i1", "i2", "i3", "m1", "h1"];
            const sv = await stateValuesOf(core);
            for (const name of names) {
                const stateValues = await sv(name);
                expect(stateValues.value, name).eq(false);
                expect(stateValues.valueMissing, name).not.eq(true);
                expect(await rendererTypeOf(core, name), name).eq("boolean");
            }
            expect((await sv("p")).text).eq(
                "false false false false false false false false",
            );

            // `$bl[2]` is `false`, and `$bl[1]` `true`
            await updateMathInputValue({
                latex: "1",
                componentIdx: await core.resolvePathToNodeIdx("i"),
                core: core.core,
            });
            expect((await valuesOf(core, ["b3"])).b3).eq(true);
            await updateMathInputValue({
                latex: "7",
                componentIdx: await core.resolvePathToNodeIdx("i"),
                core: core.core,
            });
            expect((await valuesOf(core, ["b3"])).b3).eq(false);
            expect(await rendererTypeOf(core, "b3")).eq("boolean");
        },
    );

    it(
        "a number or math computed from a blank still shows a blank (VALUES-1.2, D88)",
        { tags: [...principle("VALUES-1.2"), "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <mathInput name="mi"><label>mi</label></mathInput>
    <number name="n1">$mi</number>
    <number name="n2">$mi + 1</number>
    <math name="m1">$mi + 1</math>
    <number name="n3" convertBoolean>$noMath[$two] + 1</number>
    `,
            });
            expect(await shown(core, "n1")).eq("＿");
            expect(await shown(core, "n2")).eq("＿");
            expect(await shown(core, "m1")).eq("＿ + 1");
            expect(await shown(core, "n3")).eq("＿");
        },
    );

    it(
        "logic holding a type mix has a blank in its place, and is two-valued (VALUES-1.2, D88)",
        { tags: [...principle("VALUES-1.2"), "changed", "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <boolean name="b">true</boolean>
    <number name="n">2</number>
    <boolean name="c1">$b = 1</boolean>
    <boolean name="c2">not ($b = 1)</boolean>
    <boolean name="c3">$n</boolean>
    <boolean name="c4">not $n</boolean>
    <answer name="ans"><booleanInput name="bi"><label>bi</label></booleanInput><award><when>$bi = $c1</when></award></answer>
    `,
            });
            expect(await valuesOf(core, ["c1", "c2", "c3", "c4"])).eqls({
                c1: false,
                c2: true,
                c3: false,
                c4: true,
            });
            // `c1` is `false`, which the response "false" equals (D88: what it
            // gives back)
            await submitAnswer({
                componentIdx: await core.resolvePathToNodeIdx("ans"),
                core: core.core,
            });
            const sv = await stateValuesOf(core);
            expect((await sv("ans")).creditAchieved).eq(1);
        },
    );

    it(
        "every negated relation is the negation of its relation, so true with a blank operand (VALUES-1.2, D88)",
        { tags: [...principle("VALUES-1.2"), "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <mathInput name="mx"><label>mx</label></mathInput>
    <mathInput name="ms"><label>ms</label></mathInput>
    <boolean name="ne">$mx != 1</boolean>
    <boolean name="in">$mx ∈ {1,2}</boolean>
    <boolean name="notin">$mx ∉ {1,2}</boolean>
    <boolean name="subset">$ms ⊂ {1,2}</boolean>
    <boolean name="notsubset">$ms ⊄ {1,2}</boolean>
    <boolean name="notsubsetWord">$ms notsubset {1,2}</boolean>
    <boolean name="superset">{1,2} ⊃ $ms</boolean>
    <boolean name="notsuperset">{1,2} ⊅ $ms</boolean>
    <boolean name="notsupersetWord">{1,2} notsuperset $ms</boolean>
    <boolean name="notinMb" matchBlanks>$mx ∉ {1,2}</boolean>
    `,
            });
            const names = [
                "ne",
                "in",
                "notin",
                "subset",
                "notsubset",
                "notsubsetWord",
                "superset",
                "notsuperset",
                "notsupersetWord",
            ];
            // empty: each relation is false, and its negation true
            expect(await valuesOf(core, [...names, "notinMb"])).eqls({
                ne: true,
                in: false,
                notin: true,
                subset: false,
                notsubset: true,
                notsubsetWord: true,
                superset: false,
                notsuperset: true,
                notsupersetWord: true,
                // compared by value under matchBlanks: `＿` is not in the set
                notinMb: true,
            });

            const set = async (name: string, latex: string) =>
                updateMathInputValue({
                    latex,
                    componentIdx: await core.resolvePathToNodeIdx(name),
                    core: core.core,
                });
            await set("mx", "1");
            await set("ms", "\\{1\\}");
            expect(await valuesOf(core, names)).eqls({
                ne: false,
                in: true,
                notin: false,
                subset: true,
                notsubset: false,
                notsubsetWord: false,
                superset: true,
                notsuperset: false,
                notsupersetWord: false,
            });
            await set("mx", "3");
            await set("ms", "\\{3\\}");
            expect(await valuesOf(core, names)).eqls({
                ne: true,
                in: false,
                notin: true,
                subset: false,
                notsubset: true,
                notsubsetWord: true,
                superset: false,
                notsuperset: true,
                notsupersetWord: true,
            });
        },
    );

    it(
        "a type mix in an attribute is a blank in its place, as in a tag (VALUES-1.2, REFERENCES-2.2, D88)",
        { tags: [...principle("VALUES-1.2", "REFERENCES-2.2"), "changed"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <boolean name="b">true</boolean>
    <number name="n">2</number>
    <boolean name="c2">not ($b = 1)</boolean>
    <text name="t1" hide="not ($b = 1)">t1</text>
    <text name="t2" hide="$b = 1">t2</text>
    <text name="t3" hide="not $n">t3</text>
    <text name="t4" hide="$n">t4</text>
    <conditionalContent>
      <case condition="not ($b = 1)"><text name="ca">A</text></case>
      <else><text name="cb">B</text></else>
    </conditionalContent>
    `,
            });
            // the same logic as in `c2`, which is `true`
            expect(await valuesOf(core, ["c2"])).eqls({ c2: true });
            const sv = await stateValuesOf(core);
            expect((await sv("t1")).hidden).eq(true);
            expect((await sv("t2")).hidden).eq(false);
            expect((await sv("t3")).hidden).eq(true);
            expect((await sv("t4")).hidden).eq(false);
            expect((await sv("ca")).value).eq("A");
        },
    );

    it(
        "a literal number where logic is wanted is a blank in its place (VALUES-1.2, REFERENCES-2.2, D47, D88)",
        {
            tags: [
                ...principle("VALUES-1.2", "REFERENCES-2.2"),
                "changed",
                "internal",
            ],
        },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <boolean name="b1">not 1</boolean>
    <boolean name="b2">not 0</boolean>
    <boolean name="b3">1 or true</boolean>
    <boolean name="b4">1 and true</boolean>
    <boolean name="b5">2</boolean>
    <text name="t1" hide="not 1">t1</text>
    <text name="t2" hide="1">t2</text>
    <answer name="a"><award><when>not 1</when></award></answer>
    `,
            });
            // `not ＿`, `＿ or true` are true; `＿ and true`, `＿` are not
            expect(await valuesOf(core, ["b1", "b2", "b3", "b4", "b5"])).eqls({
                b1: true,
                b2: true,
                b3: true,
                b4: false,
                b5: false,
            });
            const sv = await stateValuesOf(core);
            expect((await sv("t1")).hidden).eq(true);
            expect((await sv("t2")).hidden).eq(false);
            await submitAnswer({
                componentIdx: await core.resolvePathToNodeIdx("a"),
                core: core.core,
            });
            expect((await (await stateValuesOf(core))("a")).creditAchieved).eq(
                1,
            );
        },
    );

    it(
        "a number counting booleans decides its logic two-valued (VALUES-1.2, D88)",
        { tags: [...principle("VALUES-1.2"), "changed", "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <boolean name="b">true</boolean>
    <number name="n1" convertBoolean>not $noMath[$two]</number>
    <number name="n2" convertBoolean>($noMath[$two] = 1) + 1</number>
    <number name="n3" convertBoolean>($noMath[$two] != 1) + $b</number>
    <number name="n4" convertBoolean>$noMath[$two] + $b</number>
    `,
            });
            expect(await shown(core, "n1")).eq("1");
            expect(await shown(core, "n2")).eq("1");
            // `≠` with a blank is true (D88 item 9)
            expect(await shown(core, "n3")).eq("2");
            expect(await shown(core, "n4")).eq("＿");
        },
    );
});

describe("<isBlank> and isblank() (D88 items 5 and 8) @group2", () => {
    it(
        "is true for a blank, false otherwise, and never blank (VALUES-1.2, D88)",
        { tags: [...principle("VALUES-1.2"), "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <mathInput name="mi"><label>mi</label></mathInput>
    <textInput name="ti"><label>ti</label></textInput>
    <math name="bad">@</math>
    <number name="n">$mi + 1</number>
    <number name="nan">0/0</number>
    <boolean name="b">$mi = 1</boolean>
    <answer name="a"><mathInput name="ami"><label>a</label></mathInput>1</answer>
    <isBlank name="i1">$mi</isBlank>
    <isBlank name="i2">$ti</isBlank>
    <isBlank name="i3">$noMath[$two]</isBlank>
    <isBlank name="i4">$bad</isBlank>
    <isBlank name="i5">$n</isBlank>
    <isBlank name="i6">$a</isBlank>
    <isBlank name="i7">$a.submittedResponse</isBlank>
    <isBlank name="i8">$nan</isBlank>
    <isBlank name="i9">$b</isBlank>
    <isBlank name="i10">＿</isBlank>
    <isBlank name="i11">$mi + 1</isBlank>
    <boolean name="f1">isblank($mi)</boolean>
    <boolean name="f2">isblank($ti) and isblank($noMath[$two])</boolean>
    <boolean name="f3">not isblank($mi)</boolean>
    <boolean name="f4">isblank($nan) or isblank($b)</boolean>
    <isBlank name="ii">$i1</isBlank>
    <text name="t" hide="not isblank($mi)">Enter something</text>
    <p name="p">$i1 $f1</p>
    `,
                errorsAfterLoad: "allow",
            });
            const names = [
                "i1",
                "i2",
                "i3",
                "i4",
                "i5",
                "i6",
                "i7",
                "i8",
                "i9",
                "i10",
                "i11",
                "f1",
                "f2",
                "f3",
                "f4",
                "ii",
            ];
            expect(await valuesOf(core, names)).eqls({
                i1: true,
                i2: true,
                i3: true,
                i4: true,
                i5: true,
                i6: true,
                i7: true,
                i8: false,
                i9: false,
                i10: true,
                i11: false,
                f1: true,
                f2: true,
                f3: false,
                f4: false,
                ii: false,
            });
            let sv = await stateValuesOf(core);
            expect((await sv("t")).hidden).eq(false);
            expect((await sv("p")).text).eq("true true");

            await updateMathInputValue({
                latex: "x",
                componentIdx: await core.resolvePathToNodeIdx("mi"),
                core: core.core,
            });
            await updateTextInputValue({
                text: "hello",
                componentIdx: await core.resolvePathToNodeIdx("ti"),
                core: core.core,
            });
            expect(
                await valuesOf(core, ["i1", "i2", "i5", "f1", "f2", "f3"]),
            ).eqls({
                i1: false,
                i2: false,
                // `x + 1` has no numerical value, but is not computed from a blank
                i5: false,
                f1: false,
                f2: false,
                f3: true,
            });
            sv = await stateValuesOf(core);
            expect((await sv("t")).hidden).eq(true);
        },
    );

    // D88 item 8: `<isBlank>` is true, and `valueOnBlank` applies, only for
    // a value that is wholly `＿`. Each row of the issue's table.
    it(
        "a math of an empty input or a response not yet given is blank, and takes valueOnBlank (VALUES-1.2, ANSWERS-1.2, D88)",
        { tags: principle("VALUES-1.2", "ANSWERS-1.2") },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <mathInput name="mi"><label>mi</label></mathInput>
    <answer name="a"><mathInput name="ami"><label>a</label></mathInput>1</answer>
    <math name="m1">$mi</math>
    <math name="m2">$a</math>
    <math name="v1" valueOnBlank="0">$mi</math>
    <math name="v2" valueOnBlank="0">$a</math>
    <isBlank name="i1">$m1</isBlank>
    <isBlank name="i2">$m2</isBlank>
    `,
            });
            expect(await valuesOf(core, ["i1", "i2", "v1", "v2"])).eqls({
                i1: true,
                i2: true,
                v1: 0,
                v2: 0,
            });
        },
    );

    it(
        "a math holding a blank part is not blank, and keeps it (VALUES-1.2, D88)",
        { tags: [...principle("VALUES-1.2"), "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <mathInput name="mi"><label>mi</label></mathInput>
    <math name="m">$mi</math>
    <math name="v" valueOnBlank="0">$mi</math>
    <isBlank name="i">$m</isBlank>
    <boolean name="ne">$m != 1</boolean>
    <boolean name="eq">$m = x + ＿</boolean>
    <boolean name="self">$m = $m</boolean>
    <boolean name="matched" matchBlanks>$m = x + ＿</boolean>
    `,
            });
            // a student typed `x +`, leaving the box after it empty
            await updateMathInputValue({
                latex: "x+{}",
                componentIdx: await core.resolvePathToNodeIdx("mi"),
                core: core.core,
            });
            expect(await valuesOf(core, ["i", "m", "v"])).eqls({
                i: false,
                m: ["+", "x", "＿"],
                v: ["+", "x", "＿"],
            });
            expect(await shown(core, "v")).eq("x + ＿");
            // not a blank operand: compared by its value, in which the blank
            // equals nothing (D88 item 1)
            expect(await valuesOf(core, ["ne", "eq", "self", "matched"])).eqls({
                ne: true,
                eq: false,
                self: false,
                matched: true,
            });
        },
    );

    it(
        "a list, tuple, set, vector, interval or matrix with a blank entry is compared entry by entry, for partial credit (VALUES-1.2, D88)",
        { tags: [...principle("VALUES-1.2"), "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <mathInput name="p1"><label>p1</label></mathInput>
    <mathInput name="p2"><label>p2</label></mathInput>
    <mathInput name="q"><label>q</label></mathInput>
    <answer name="lists"><award matchPartial><when><mathList>$p1 $p2</mathList> = <mathList>1 2</mathList></when></award></answer>
    <answer name="tuple"><award matchPartial><when>$q = (1, 2)</when></award></answer>
    <answer name="built"><award matchPartial><when>($p1, $p2) = (1, 2)</when></award></answer>
    <answer name="builtSet"><award matchPartial><when>{$p1, $p2} = {1, 2}</when></award></answer>
    <answer name="builtVector"><award matchPartial><when>⟨$p1, $p2⟩ = ⟨1, 2⟩</when></award></answer>
    <boolean name="builtEq">($p1, $p2) = (1, 2)</boolean>
    <boolean name="builtNe">($p1, $p2) != (1, 2)</boolean>
    <boolean name="builtSelf">($p1, $p2) = ($p1, $p2)</boolean>
    <math name="iv" createIntervals>($p1, $p2]</math>
    <matrix name="mx"><row><math>$p1</math><math>$p2</math></row></matrix>
    <matrix name="mx12"><row><math>1</math><math>2</math></row></matrix>
    <answer name="interval"><award matchPartial><when>$iv = (1, 2]</when></award></answer>
    <answer name="matrix"><award matchPartial><when>$mx = $mx12</when></award></answer>
    <boolean name="ivSelf">$iv = $iv</boolean>
    <boolean name="ivSelfNe">$iv != $iv</boolean>
    <boolean name="ivSelfMatched" matchBlanks>$iv = $iv</boolean>
    <boolean name="mxSelf">$mx = $mx</boolean>
    <boolean name="mxSelfNe">$mx != $mx</boolean>
    <boolean name="mxNe">$mx != $mx12</boolean>
    <boolean name="mxSelfMatched" matchBlanks>$mx = $mx</boolean>
    `,
            });
            await updateMathInputValue({
                latex: "1",
                componentIdx: await core.resolvePathToNodeIdx("p1"),
                core: core.core,
            });
            await updateMathInputValue({
                latex: "(1,{})",
                componentIdx: await core.resolvePathToNodeIdx("q"),
                core: core.core,
            });
            for (const name of [
                "lists",
                "tuple",
                "built",
                "builtSet",
                "builtVector",
                "interval",
                "matrix",
            ]) {
                await submitAnswer({
                    componentIdx: await core.resolvePathToNodeIdx(name),
                    core: core.core,
                });
            }
            const sv = await stateValuesOf(core);
            // the blank entry equals nothing, the other one matches
            expect((await sv("lists")).creditAchieved).eq(0.5);
            expect((await sv("tuple")).creditAchieved).eq(0.5);
            // as does a tuple, set or vector built from the inputs in the
            // logic: it is a math holding a blank part, not a blank operand
            expect((await sv("built")).creditAchieved).eq(0.5);
            expect((await sv("builtSet")).creditAchieved).eq(0.5);
            expect((await sv("builtVector")).creditAchieved).eq(0.5);
            // compared by value, so it equals nothing, not even itself
            expect((await sv("builtEq")).value).eq(false);
            expect((await sv("builtNe")).value).eq(true);
            expect((await sv("builtSelf")).value).eq(false);

            // an interval or matrix with a blank entry too
            expect((await sv("interval")).creditAchieved).eq(0.5);
            expect((await sv("matrix")).creditAchieved).eq(0.5);
            expect(
                await valuesOf(core, [
                    "ivSelf",
                    "ivSelfNe",
                    "ivSelfMatched",
                    "mxSelf",
                    "mxSelfNe",
                    "mxNe",
                    "mxSelfMatched",
                ]),
            ).eqls({
                ivSelf: false,
                ivSelfNe: true,
                ivSelfMatched: true,
                mxSelf: false,
                mxSelfNe: true,
                mxNe: true,
                mxSelfMatched: true,
            });
        },
    );

    it(
        "a text holding a blank part is not blank, and keeps it (VALUES-1.2, D88)",
        { tags: principle("VALUES-1.2") },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <text name="t">x $noMath[$two] y</text>
    <text name="v" valueOnBlank="none">x $noMath[$two] y</text>
    <isBlank name="i">$t</isBlank>
    <boolean name="ne">$t != hello</boolean>
    <boolean name="eq">$t = hello</boolean>
    <boolean name="self">$t = $t</boolean>
    <boolean name="selfNe">$t != $t</boolean>
    <boolean name="matched" matchBlanks>$t = $t</boolean>
    `,
            });
            expect(await valuesOf(core, ["i", "t", "v"])).eqls({
                i: false,
                t: "x ＿ y",
                v: "x ＿ y",
            });
            // compared by its value, in which the blank equals nothing, as a
            // math holding a blank part is
            expect(
                await valuesOf(core, ["ne", "eq", "self", "selfNe", "matched"]),
            ).eqls({
                ne: true,
                eq: false,
                self: false,
                selfNe: true,
                matched: true,
            });
        },
    );

    it(
        "a text of a reference that names nothing is blank, and takes valueOnBlank (VALUES-1.2, D88)",
        { tags: principle("VALUES-1.2") },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <text name="t">$noMath[$two]</text>
    <text name="v" valueOnBlank="none">$noMath[$two]</text>
    <isBlank name="i">$t</isBlank>
    <isBlank name="iv">$v</isBlank>
    `,
            });
            expect(await valuesOf(core, ["i", "iv", "t", "v"])).eqls({
                i: true,
                iv: false,
                t: "＿",
                v: "none",
            });
        },
    );

    it(
        "a number of a math holding a blank part is blank, and takes valueOnBlank (VALUES-1.2, D88)",
        { tags: [...principle("VALUES-1.2"), "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <number name="n">x + ＿</number>
    <number name="v" valueOnBlank="0">x + ＿</number>
    <isBlank name="i">$n</isBlank>
    <isBlank name="iv">$v</isBlank>
    `,
            });
            expect(await shown(core, "n")).eq("＿");
            expect(await valuesOf(core, ["i", "iv", "v"])).eqls({
                i: true,
                iv: false,
                v: 0,
            });
        },
    );
});

describe("valueOnBlank (D88 item 7) @group2", () => {
    it(
        "each of the four tags takes valueOnBlank for every kind of blank (VALUES-1.2, D88)",
        { tags: [...principle("VALUES-1.2"), "internal"] },
        async () => {
            const doenetML = `
    <mathInput name="mi"><label>mi</label></mathInput>
    <textInput name="ti"><label>ti</label></textInput>
    <answer name="a"><mathInput name="ami"><label>a</label></mathInput>1</answer>
    <answer name="at"><textInput name="ati"><label>at</label></textInput>hello</answer>
    <text name="word">hello</text>

    <math name="m1" valueOnBlank="z">$mi</math>
    <math name="m2" valueOnBlank="z">$a.submittedResponse</math>
    <math name="m3" valueOnBlank="z">$noMath[$two]</math>
    <math name="m4" valueOnBlank="z">@</math>
    <math name="m5" valueOnBlank="z"><math>$mi</math></math>

    <number name="n1" valueOnBlank="7">$mi</number>
    <number name="n2" valueOnBlank="7">$a.submittedResponse</number>
    <number name="n3" valueOnBlank="7">$noMath[$two]</number>
    <number name="n4" valueOnBlank="7">$word</number>
    <number name="n5" valueOnBlank="7">$mi + 1</number>

    <integer name="g1" valueOnBlank="2.4">$mi</integer>
    <integer name="g2" valueOnBlank="2.4">$a.submittedResponse</integer>
    <integer name="g3" valueOnBlank="2.4">$noMath[$two]</integer>
    <integer name="g4" valueOnBlank="2.4">$word</integer>
    <integer name="g5" valueOnBlank="2.4">$mi + 1</integer>

    <text name="t1" valueOnBlank="none">$ti</text>
    <text name="t2" valueOnBlank="none">$at.submittedResponse</text>
    <text name="t3" valueOnBlank="none">$noMath[$two]</text>
    <text name="t4" valueOnBlank="none"><math>@</math></text>
    <text name="t5" valueOnBlank="none"><text>$noMath[$two]</text></text>
    `;
            const core = await createTestCore({
                doenetML,
                errorsAfterLoad: "allow",
            });
            const names = [
                "m1",
                "m2",
                "m3",
                "m4",
                "m5",
                "n1",
                "n2",
                "n3",
                "n4",
                "n5",
                "g1",
                "g2",
                "g3",
                "g4",
                "g5",
                "t1",
                "t2",
                "t3",
                "t4",
                "t5",
            ];
            const expected = {
                m1: "z",
                m2: "z",
                m3: "z",
                m4: "z",
                m5: "z",
                n1: 7,
                n2: 7,
                n3: 7,
                n4: 7,
                n5: 7,
                g1: 2,
                g2: 2,
                g3: 2,
                g4: 2,
                g5: 2,
                t1: "none",
                t2: "none",
                t3: "none",
                t4: "none",
                t5: "none",
            };
            expect(await valuesOf(core, names)).eqls(expected);
            // an ordinary value: not missing, shown as itself
            const sv = await stateValuesOf(core);
            for (const name of names) {
                expect((await sv(name)).valueMissing, name).not.eq(true);
            }
            expect(await shown(core, "n1")).eq("7");

            // a value given: it is the tag's value
            await updateMathInputValue({
                latex: "3",
                componentIdx: await core.resolvePathToNodeIdx("mi"),
                core: core.core,
            });
            await updateTextInputValue({
                text: "hi",
                componentIdx: await core.resolvePathToNodeIdx("ti"),
                core: core.core,
            });
            expect(
                await valuesOf(core, [
                    "m1",
                    "m5",
                    "n1",
                    "n5",
                    "g1",
                    "g5",
                    "t1",
                ]),
            ).eqls({
                m1: 3,
                m5: 3,
                n1: 3,
                n5: 4,
                g1: 3,
                g5: 4,
                t1: "hi",
            });
        },
    );

    it(
        "valueOnBlank and valueOnNaN on a number, given a blank and given 0/0 (VALUES-1.2, D88)",
        { tags: [...principle("VALUES-1.2"), "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <mathInput name="mi"><label>mi</label></mathInput>
    <number name="nanBlank" valueOnNaN="5">$mi</number>
    <number name="nanZero" valueOnNaN="5">0/0</number>
    <number name="blankBlank" valueOnBlank="7">$mi</number>
    <number name="blankZero" valueOnBlank="7">0/0</number>
    <number name="bothBlank" valueOnBlank="7" valueOnNaN="5">$mi</number>
    <number name="bothZero" valueOnBlank="7" valueOnNaN="5">0/0</number>
    <number name="bothInput" valueOnBlank="7" valueOnNaN="5">$mi/$mi</number>
    `,
            });
            expect(
                await valuesOf(core, [
                    "nanBlank",
                    "nanZero",
                    "blankBlank",
                    "blankZero",
                    "bothBlank",
                    "bothZero",
                    "bothInput",
                ]),
            ).eqls({
                // `valueOnNaN` covers any `NaN`, a blank included
                nanBlank: 5,
                nanZero: 5,
                // `valueOnBlank` covers only a blank
                blankBlank: 7,
                blankZero: NaN,
                // with both, a blank takes `valueOnBlank`, a `NaN` from a
                // computation `valueOnNaN`
                bothBlank: 7,
                bothZero: 5,
                bothInput: 7,
            });

            await updateMathInputValue({
                latex: "0",
                componentIdx: await core.resolvePathToNodeIdx("mi"),
                core: core.core,
            });
            expect((await valuesOf(core, ["bothInput"])).bothInput).eq(5);
        },
    );

    it(
        "a tag showing its valueOnBlank is not blank (VALUES-1.2, D88)",
        { tags: principle("VALUES-1.2") },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <mathInput name="mi"><label>mi</label></mathInput>
    <math name="m" valueOnBlank="0">$mi</math>
    <number name="n" valueOnBlank="0">$mi</number>
    <integer name="g" valueOnBlank="0">$mi</integer>
    <text name="t" valueOnBlank="none">$noMath[$two]</text>
    <isBlank name="im">$m</isBlank>
    <isBlank name="in">$n</isBlank>
    <isBlank name="ig">$g</isBlank>
    <isBlank name="it">$t</isBlank>
    <boolean name="b1">$m = 0</boolean>
    <boolean name="b2">$n = 0</boolean>
    <boolean name="b3">isblank($n)</boolean>
    `,
            });
            expect(
                await valuesOf(core, [
                    "im",
                    "in",
                    "ig",
                    "it",
                    "b1",
                    "b2",
                    "b3",
                ]),
            ).eqls({
                im: false,
                in: false,
                ig: false,
                it: false,
                b1: true,
                b2: true,
                b3: false,
            });
        },
    );

    it(
        "an input bound to a tag showing its valueOnBlank writes through (INTERACTION-1.1, VALUES-1.2, D88)",
        { tags: [...principle("INTERACTION-1.1", "VALUES-1.2"), "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <mathInput name="mi"><label>mi</label></mathInput>
    <math name="m" valueOnBlank="0">$mi</math>
    <mathInput name="bound" bindValueTo="$m"><label>bound</label></mathInput>
    <number name="n" valueOnBlank="0">$mi</number>
    <mathInput name="boundN" bindValueTo="$n"><label>boundN</label></mathInput>
    `,
            });
            const sv = await stateValuesOf(core);
            expect((await sv("bound")).value.tree).eq(0);
            expect((await sv("boundN")).value.tree).eq(0);

            await updateMathInputValue({
                latex: "5",
                componentIdx: await core.resolvePathToNodeIdx("bound"),
                core: core.core,
            });
            expect(await valuesOf(core, ["mi", "m", "n"])).eqls({
                mi: 5,
                m: 5,
                n: 5,
            });

            await updateMathInputValue({
                latex: "8",
                componentIdx: await core.resolvePathToNodeIdx("boundN"),
                core: core.core,
            });
            expect(await valuesOf(core, ["mi", "m", "n"])).eqls({
                mi: 8,
                m: 8,
                n: 8,
            });

            // cleared at its source, it is `valueOnBlank` again
            await updateMathInputValue({
                latex: "",
                componentIdx: await core.resolvePathToNodeIdx("mi"),
                core: core.core,
            });
            expect(await valuesOf(core, ["m", "n"])).eqls({ m: 0, n: 0 });
        },
    );

    it(
        "an empty text shows its valueOnBlank, and a bound input writes through and reloads (INTERACTION-1.1, VALUES-1.2, SAVING-2.1, D88)",
        {
            tags: [
                ...principle("INTERACTION-1.1", "VALUES-1.2", "SAVING-2.1"),
                "internal",
            ],
        },
        async () => {
            // a text with no children is blank (empty), so it is
            // `valueOnBlank`, as `<math valueOnBlank="0"/>` is `0`; what an
            // input bound to it writes is kept, and shown while not blank
            const doenetML = `
    <text name="t" valueOnBlank="none"/>
    <text name="t2" valueOnBlank="none"></text>
    <text name="c" extend="$t"/>
    <textInput name="ti" bindValueTo="$t"><label>ti</label></textInput>
    <isBlank name="i">$t</isBlank>
    <isBlank name="i2">$t2</isBlank>
    <boolean name="b">$t = none</boolean>
    `;
            const names = ["t", "t2", "c", "ti", "i", "i2", "b"];
            let core = await createTestCore({ doenetML });
            expect(await valuesOf(core, names)).eqls({
                t: "none",
                t2: "none",
                c: "none",
                ti: "none",
                i: false,
                i2: false,
                b: true,
            });

            await updateTextInputValue({
                text: "hi",
                componentIdx: await core.resolvePathToNodeIdx("ti"),
                core: core.core,
            });
            const written = {
                t: "hi",
                t2: "none",
                c: "hi",
                ti: "hi",
                i: false,
                i2: false,
                b: false,
            };
            expect(await valuesOf(core, names)).eqls(written);

            await core.core.saveImmediately();
            core = await createTestCore({
                doenetML,
                initialState: core.scoreState.state,
            });
            expect(await valuesOf(core, names)).eqls(written);

            // cleared, it is blank, so `valueOnBlank` again, after a reload too
            await updateTextInputValue({
                text: "",
                componentIdx: await core.resolvePathToNodeIdx("ti"),
                core: core.core,
            });
            const cleared = {
                ...written,
                t: "none",
                c: "none",
                ti: "none",
                b: true,
            };
            expect(await valuesOf(core, names)).eqls(cleared);

            await core.core.saveImmediately();
            core = await createTestCore({
                doenetML,
                initialState: core.scoreState.state,
            });
            expect(await valuesOf(core, names)).eqls(cleared);
        },
    );

    it(
        "valueOnBlank holds after a reload (VALUES-1.2, SAVING-2.1, D88)",
        { tags: [...principle("VALUES-1.2", "SAVING-2.1"), "internal"] },
        async () => {
            const doenetML = `
    <answer name="a"><mathInput name="ami"><label>a</label></mathInput>1</answer>
    <number name="n" valueOnBlank="0">$a</number>
    <math name="m" valueOnBlank="0">$a.submittedResponse</math>
    `;
            let core = await createTestCore({ doenetML });
            expect(await valuesOf(core, ["n", "m"])).eqls({ n: 0, m: 0 });

            await core.core.saveImmediately();
            core = await createTestCore({
                doenetML,
                initialState: core.scoreState.state,
            });
            expect(await valuesOf(core, ["n", "m"])).eqls({ n: 0, m: 0 });

            await updateMathInputValue({
                latex: "2",
                componentIdx: await core.resolvePathToNodeIdx("ami"),
                core: core.core,
            });
            await submitAnswer({
                componentIdx: await core.resolvePathToNodeIdx("a"),
                core: core.core,
            });
            expect(await valuesOf(core, ["n", "m"])).eqls({ n: 2, m: 2 });

            await core.core.saveImmediately();
            core = await createTestCore({
                doenetML,
                initialState: core.scoreState.state,
            });
            expect(await valuesOf(core, ["n", "m"])).eqls({ n: 2, m: 2 });
        },
    );
    it(
        "valueOnBlank applies to an extend of an input and of its value, and reloads (VALUES-1.2, SAVING-2.1, D88)",
        { tags: principle("VALUES-1.2", "SAVING-2.1") },
        async () => {
            // a text, math, number or integer that extends an input (or
            // the input's value) is the input's value, so it is
            // `valueOnBlank` while the input is empty
            const doenetML = `
    <textInput name="ti"><label>ti</label></textInput>
    <mathInput name="mi"><label>mi</label></mathInput>
    <text name="t" extend="$ti" valueOnBlank="none"/>
    <text name="tv" extend="$ti.value" valueOnBlank="none"/>
    <text name="tn" extend="$ti"/>
    <math name="m" extend="$mi" valueOnBlank="0"/>
    <math name="mv" extend="$mi.value" valueOnBlank="0"/>
    <number name="n" extend="$mi" valueOnBlank="3"/>
    <number name="nv" extend="$mi.value" valueOnBlank="3"/>
    <integer name="i" extend="$mi" valueOnBlank="4"/>
    <integer name="iv" extend="$mi.value" valueOnBlank="4"/>
    <isBlank name="bt">$t</isBlank>
    <isBlank name="bm">$m</isBlank>
    `;
            const names = [
                "t",
                "tv",
                "tn",
                "m",
                "mv",
                "n",
                "nv",
                "i",
                "iv",
                "bt",
                "bm",
            ];
            async function reload() {
                await core.core.saveImmediately();
                core = await createTestCore({
                    doenetML,
                    initialState: core.scoreState.state,
                });
            }
            async function enter(text: string, latex: string) {
                await updateTextInputValue({
                    text,
                    componentIdx: await core.resolvePathToNodeIdx("ti"),
                    core: core.core,
                });
                await updateMathInputValue({
                    latex,
                    componentIdx: await core.resolvePathToNodeIdx("mi"),
                    core: core.core,
                });
            }

            const empty = {
                t: "none",
                tv: "none",
                tn: "",
                m: 0,
                mv: 0,
                n: 3,
                nv: 3,
                i: 4,
                iv: 4,
                bt: false,
                bm: false,
            };
            let core = await createTestCore({ doenetML });
            expect(await valuesOf(core, names)).eqls(empty);
            await reload();
            expect(await valuesOf(core, names)).eqls(empty);

            await enter("hi", "7");
            const filled = {
                t: "hi",
                tv: "hi",
                tn: "hi",
                m: 7,
                mv: 7,
                n: 7,
                nv: 7,
                i: 7,
                iv: 7,
                bt: false,
                bm: false,
            };
            expect(await valuesOf(core, names)).eqls(filled);
            await reload();
            expect(await valuesOf(core, names)).eqls(filled);

            await enter("", "");
            expect(await valuesOf(core, names)).eqls(empty);
            await reload();
            expect(await valuesOf(core, names)).eqls(empty);
        },
    );
});

describe("An answer's response is blank before the first submission (D88 item 6) @group2", () => {
    it(
        "submittedResponse, currentResponse and the record's fields are blank before a submission (ANSWERS-1.2, VALUES-1.2, D88)",
        {
            tags: [
                ...principle("ANSWERS-1.2", "VALUES-1.2"),
                "changed",
                "internal",
            ],
        },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <answer name="a"><mathInput name="mi"><label>a</label></mathInput>1</answer>
    <math name="s1">$a</math>
    <math name="s2" extend="$a.submittedResponse"/>
    <math name="s3">$a.submittedResponses.mi</math>
    <math name="c1">$a.currentResponse</math>
    <boolean name="b1">$a = 1</boolean>
    <boolean name="b2">$a.submittedResponse = 1</boolean>
    <boolean name="b3">$a.submittedResponses.mi = 1</boolean>
    <isBlank name="i1">$a.submittedResponse</isBlank>
    <isBlank name="i2">$a.submittedResponses.mi</isBlank>
    <isBlank name="i3">$a.currentResponse</isBlank>
    `,
            });
            expect(await valuesOf(core, ["s1", "s2", "s3", "c1"])).eqls({
                s1: "＿",
                s2: "＿",
                s3: "＿",
                c1: "＿",
            });
            // a blank, not a reference that names nothing: drawn as a math
            expect(await rendererTypeOf(core, "s2")).eq("math");
            expect(
                await valuesOf(core, ["b1", "b2", "b3", "i1", "i2", "i3"]),
            ).eqls({
                b1: false,
                b2: false,
                b3: false,
                i1: true,
                i2: true,
                i3: true,
            });

            await updateMathInputValue({
                latex: "1",
                componentIdx: await core.resolvePathToNodeIdx("mi"),
                core: core.core,
            });
            await submitAnswer({
                componentIdx: await core.resolvePathToNodeIdx("a"),
                core: core.core,
            });
            expect(
                await valuesOf(core, [
                    "s1",
                    "s2",
                    "s3",
                    "b1",
                    "b2",
                    "b3",
                    "i1",
                ]),
            ).eqls({
                s1: 1,
                s2: 1,
                s3: 1,
                b1: true,
                b2: true,
                b3: true,
                i1: false,
            });

            // a blank submission is blank again
            await updateMathInputValue({
                latex: "",
                componentIdx: await core.resolvePathToNodeIdx("mi"),
                core: core.core,
            });
            await submitAnswer({
                componentIdx: await core.resolvePathToNodeIdx("a"),
                core: core.core,
            });
            expect(
                await valuesOf(core, ["s1", "s2", "b1", "b2", "i1", "i2"]),
            ).eqls({
                s1: "＿",
                s2: "＿",
                b1: false,
                b2: false,
                i1: true,
                i2: true,
            });
        },
    );

    // The author's activity behind D88: a response passed into a `<number>`
    // module attribute and compared. Each door shows `Selected: false` and
    // `Not selected: true` until a door is chosen, also after a blank
    // submission, and `hide="not $selected"` hides.
    it(
        "a door compared with a response not yet given is not selected (ANSWERS-1.2, VALUES-1.2, D88)",
        {
            tags: [
                ...principle("ANSWERS-1.2", "VALUES-1.2"),
                "changed",
                "internal",
            ],
        },
        async () => {
            const doenetML = `
    <setup>
      <module name="door">
        <moduleAttributes>
          <number name="doorNum">1</number>
          <number name="doorSelected" />
        </moduleAttributes>
        <boolean name="selected">$doorNum=$doorSelected</boolean>
        <p name="ps">Selected: $selected</p>
        <p name="pn">Not selected: <boolean>not $selected</boolean></p>
        <p name="mark" hide="not $selected">This door is selected.</p>
      </module>
    </setup>
    <answer name="selectDoorNum"><label>Door</label>1</answer>
    <module name="d1" copy="$door" doorNum="1" doorSelected="$selectDoorNum" />
    <module name="d2" copy="$door" doorNum="2" doorSelected="$selectDoorNum" />
    `;
            let core = await createTestCore({ doenetML });

            async function doors() {
                const sv = await stateValuesOf(core);
                const result: Record<string, any> = {};
                for (const door of ["d1", "d2"]) {
                    result[door] = [
                        (await sv(`${door}.ps`)).text,
                        (await sv(`${door}.pn`)).text,
                        (await sv(`${door}.mark`)).hidden,
                    ];
                }
                return result;
            }
            async function answer(latex: string) {
                const sv = await stateValuesOf(core);
                const input = (await sv("selectDoorNum")).inputChildren[0];
                await updateMathInputValue({
                    latex,
                    componentIdx: input.componentIdx,
                    core: core.core,
                });
                await submitAnswer({
                    componentIdx:
                        await core.resolvePathToNodeIdx("selectDoorNum"),
                    core: core.core,
                });
            }
            async function reload() {
                await core.core.saveImmediately();
                core = await createTestCore({
                    doenetML,
                    initialState: core.scoreState.state,
                });
            }
            const noneSelected = {
                d1: ["Selected: false", "Not selected: true", true],
                d2: ["Selected: false", "Not selected: true", true],
            };

            // before the first submission
            expect(await doors()).eqls(noneSelected);

            // after a blank submission
            await answer("");
            expect(await doors()).eqls(noneSelected);

            // after answering
            await answer("2");
            const secondSelected = {
                d1: ["Selected: false", "Not selected: true", true],
                d2: ["Selected: true", "Not selected: false", false],
            };
            expect(await doors()).eqls(secondSelected);

            // after a reload
            await reload();
            expect(await doors()).eqls(secondSelected);

            // a blank submission again, then a reload
            await answer("");
            expect(await doors()).eqls(noneSelected);
            await reload();
            expect(await doors()).eqls(noneSelected);
        },
    );
});

describe("An empty text is the empty string, and an answer with nothing entered earns no credit (D88 items 2, 9 and 10) @group2", () => {
    it(
        "an empty text equals itself and shows as nothing, while a blank math equals nothing (VALUES-1.2, D88)",
        { tags: [...principle("VALUES-1.2"), "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <textInput name="ti"><label>ti</label></textInput>
    <mathInput name="mi"><label>mi</label></mathInput>
    <text name="t0"/>
    <text name="tn">$noMath[$two]</text>
    <text name="tb">x $noMath[$two] y</text>
    <p name="pt">[$ti]</p>
    <p name="pm">[$mi]</p>
    <text name="cat">a$ti b</text>
    <boolean name="tiEmpty">$ti = <text></text></boolean>
    <boolean name="tiEmpty2">$ti = <text/></boolean>
    <boolean name="emptyEmpty"><text></text> = <text></text></boolean>
    <boolean name="t0Self">$t0 = $t0</boolean>
    <boolean name="tiNeHello">$ti != hello</boolean>
    <boolean name="miNe1">$mi != 1</boolean>
    <boolean name="tnSelf">$tn = $tn</boolean>
    <boolean name="tnNeSelf">$tn != $tn</boolean>
    <boolean name="tbSelf">$tb = $tb</boolean>
    <boolean name="tnEmpty">$tn = <text/></boolean>
    <isBlank name="ibTi">$ti</isBlank>
    <isBlank name="ibT0">$t0</isBlank>
    <boolean name="isblankTi">isblank($ti)</boolean>
    <text name="vob" valueOnBlank="(no answer)">$ti</text>
    `,
            });
            const sv = await stateValuesOf(core);
            // shown as nothing, while a blank math shows `＿`
            expect((await sv("pt")).text).eq("[]");
            expect((await sv("pm")).text).eq("[＿]");
            expect((await sv("cat")).value).eq("a b");
            expect(await shown(core, "tn")).eq("＿");
            const names = [
                "tiEmpty",
                "tiEmpty2",
                "emptyEmpty",
                "t0Self",
                "tiNeHello",
                "miNe1",
                "tnSelf",
                "tnNeSelf",
                "tbSelf",
                "tnEmpty",
                "ibTi",
                "ibT0",
                "isblankTi",
                "vob",
            ];
            expect(await valuesOf(core, names)).eqls({
                // what shows as nothing equals itself
                tiEmpty: true,
                tiEmpty2: true,
                emptyEmpty: true,
                t0Self: true,
                tiNeHello: true,
                miNe1: true,
                // what shows as `＿` equals nothing, also a text holding it
                tnSelf: false,
                tnNeSelf: true,
                tbSelf: false,
                tnEmpty: false,
                // `<isBlank>` and `valueOnBlank` treat an empty text as blank
                ibTi: true,
                ibT0: true,
                isblankTi: true,
                vob: "(no answer)",
            });

            await updateTextInputValue({
                text: "hello",
                componentIdx: await core.resolvePathToNodeIdx("ti"),
                core: core.core,
            });
            expect(
                await valuesOf(core, [
                    "tiEmpty",
                    "tiNeHello",
                    "ibTi",
                    "isblankTi",
                    "vob",
                ]),
            ).eqls({
                tiEmpty: false,
                tiNeHello: false,
                ibTi: false,
                isblankTi: false,
                vob: "hello",
            });
        },
    );

    it(
        "a text answer's response is blank before a submission and the empty string after an empty one (VALUES-1.2, ANSWERS-1.2, D88)",
        {
            tags: [
                ...principle("VALUES-1.2", "ANSWERS-1.2"),
                "changed",
                "internal",
            ],
        },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <answer name="at"><textInput name="ati"><label>at</label></textInput><award>hello</award></answer>
    <answer name="ae"><textInput name="aei"><label>ae</label></textInput><award><text></text></award></answer>
    <answer name="aem" matchBlanks><textInput name="aemi"><label>aem</label></textInput><award><text></text></award></answer>
    <isBlank name="ib">$at.submittedResponse</isBlank>
    <boolean name="eqEmpty">$at.submittedResponse = <text/></boolean>
    `,
            });
            expect(await valuesOf(core, ["ib", "eqEmpty"])).eqls({
                ib: true,
                eqEmpty: false,
            });
            for (const name of ["at", "ae", "aem"]) {
                await submitAnswer({
                    componentIdx: await core.resolvePathToNodeIdx(name),
                    core: core.core,
                });
            }
            const sv = await stateValuesOf(core);
            expect((await sv("at")).submittedResponse).eq("");
            // an empty response is the empty string: `<isBlank>` treats it
            // as blank, and it equals an empty text, as on main
            expect(await valuesOf(core, ["ib", "eqEmpty"])).eqls({
                ib: true,
                eqEmpty: true,
            });
            // but an answer with nothing entered, an empty text included,
            // earns no credit unless matchBlanks (D88 item 2)
            expect((await sv("ae")).creditAchieved).eq(0);
            expect((await sv("aem")).creditAchieved).eq(1);
        },
    );

    it(
        "an answer with nothing entered earns no credit, unless matchBlanks; an award of no credit still triggers (VALUES-1.2, ANSWERS-1.2, D88)",
        {
            tags: [
                ...principle("VALUES-1.2", "ANSWERS-1.2"),
                "changed",
                "internal",
            ],
        },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <boolean name="b">$mi6 != 1</boolean>
    <answer name="ne"><mathInput name="mi1"><label>ne</label></mathInput><award><when>$mi1 != 1</when></award></answer>
    <answer name="nt"><mathInput name="mi2"><label>nt</label></mathInput><award><when>not ($mi2 = 1)</when></award></answer>
    <answer name="mb" matchBlanks><mathInput name="mi3"><label>mb</label></mathInput><award><when>$mi3 != 1</when></award></answer>
    <answer name="fb"><mathInput name="mi4"><label>fb</label></mathInput>
      <award name="right"><when>$mi4 = 2</when></award>
      <award name="empty" credit="0"><when>isblank($mi4)</when></award>
    </answer>
    <answer name="eq"><mathInput name="mi5"><label>eq</label></mathInput><award><when>$mi5 = (1,2)</when></award></answer>
    <answer name="named"><mathInput name="mi6"><label>named</label></mathInput><award><when>$b</when></award></answer>
    <answer name="tx"><textInput name="ti"><label>tx</label></textInput><award><when>$ti != hello</when></award></answer>
    `,
            });
            const answers = ["ne", "nt", "mb", "fb", "eq", "named", "tx"];
            const credits = async () => {
                for (const name of answers) {
                    await submitAnswer({
                        componentIdx: await core.resolvePathToNodeIdx(name),
                        core: core.core,
                    });
                }
                const sv = await stateValuesOf(core);
                const result: Record<string, number> = {};
                for (const name of answers) {
                    result[name] = (await sv(name)).creditAchieved;
                }
                return result;
            };

            // nothing entered: the conditions are true, but the answer earns
            // nothing; an empty text is nothing entered too
            expect(await credits()).eqls({
                ne: 0,
                nt: 0,
                mb: 1,
                fb: 0,
                eq: 0,
                named: 0,
                tx: 0,
            });
            // an award of no credit still triggers, for its feedback
            expect(
                (await (await stateValuesOf(core))("fb")).awardsUsedIfSubmit,
            ).eqls([await core.resolvePathToNodeIdx("empty")]);

            // holding a blank part, `(1, ＿)`, is something entered: it is
            // credited by a condition true of it, and by no `=`
            for (const name of ["mi1", "mi2", "mi5", "mi6"]) {
                await updateMathInputValue({
                    latex: "(1,)",
                    componentIdx: await core.resolvePathToNodeIdx(name),
                    core: core.core,
                });
            }
            expect((await (await stateValuesOf(core))("mi1")).value.tree).eqls([
                "tuple",
                1,
                "＿",
            ]);
            const partly = await credits();
            expect([partly.ne, partly.nt, partly.eq, partly.named]).eqls([
                1, 1, 0, 1,
            ]);

            // a value: credited as the condition says
            for (const name of ["mi1", "mi2", "mi4"]) {
                await updateMathInputValue({
                    latex: "2",
                    componentIdx: await core.resolvePathToNodeIdx(name),
                    core: core.core,
                });
            }
            await updateTextInputValue({
                text: "bye",
                componentIdx: await core.resolvePathToNodeIdx("ti"),
                core: core.core,
            });
            const filled = await credits();
            expect([filled.ne, filled.nt, filled.fb, filled.tx]).eqls([
                1, 1, 1, 1,
            ]);
            expect(
                (await (await stateValuesOf(core))("fb")).awardsUsedIfSubmit,
            ).eqls([await core.resolvePathToNodeIdx("right")]);
        },
    );

    it(
        "one response empty is not nothing entered: an award credits when its condition is true (VALUES-1.2, ANSWERS-1.2, D88)",
        {
            tags: [
                ...principle("VALUES-1.2", "ANSWERS-1.2"),
                "changed",
                "internal",
            ],
        },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <math name="u">@</math>
    <boolean name="bu">$m = 2 or $m = $u</boolean>
    <answer name="either"><mathInput name="a1"><label>a1</label></mathInput><mathInput name="b1"><label>b1</label></mathInput>
      <award><when>$a1 = 1 or $b1 = 1</when></award></answer>
    <answer name="neq"><mathInput name="a2"><label>a2</label></mathInput><mathInput name="b2"><label>b2</label></mathInput>
      <award><when>$a2 != 5</when></award></answer>
    <answer name="part" matchPartial><mathInput name="p1"><label>p1</label></mathInput><mathInput name="p2"><label>p2</label></mathInput>
      <award><when>$p1 = 1 and $p2 = 2</when></award></answer>
    <answer name="broken"><mathInput name="m"><label>m</label></mathInput>
      <award><when>$m = 2 or $m = $u</when></award></answer>
    `,
            });
            const answers = ["either", "neq", "part", "broken"];
            const credits = async () => {
                for (const name of answers) {
                    await submitAnswer({
                        componentIdx: await core.resolvePathToNodeIdx(name),
                        core: core.core,
                    });
                }
                const sv = await stateValuesOf(core);
                const result: Record<string, number> = {};
                for (const name of answers) {
                    result[name] = (await sv(name)).creditAchieved;
                }
                return result;
            };
            const set = async (name: string, latex: string) =>
                updateMathInputValue({
                    latex,
                    componentIdx: await core.resolvePathToNodeIdx(name),
                    core: core.core,
                });

            // nothing entered
            expect(await credits()).eqls({
                either: 0,
                neq: 0,
                part: 0,
                broken: 0,
            });

            // one input of two filled; `u` is blank, but `m` is 2, so the
            // condition is true, as the same `<boolean>` shows
            await set("a1", "1");
            await set("b2", "3");
            await set("p1", "1");
            await set("m", "2");
            expect(await valuesOf(core, ["bu"])).eqls({ bu: true });
            expect(await credits()).eqls({
                either: 1,
                neq: 1,
                part: 0.5,
                broken: 1,
            });
        },
    );

    it(
        "a change to a response un-submits an answer when its credit reads it, or when it changes whether anything is entered (ANSWERS-1.2, D88)",
        { tags: [...principle("ANSWERS-1.2"), "internal"] },
        async () => {
            const core = await createTestCore({
                doenetML: `
    <mathInput name="a"><label>a</label></mathInput>
    <mathInput name="b"><label>b</label></mathInput>
    <answer name="ans"><award><when>$a != 5</when></award>
      <considerAsResponses>$a $b</considerAsResponses></answer>
    `,
            });
            const ans = await core.resolvePathToNodeIdx("ans");
            const submit = () =>
                submitAnswer({ componentIdx: ans, core: core.core });
            const state = async () => {
                const sv = await (await stateValuesOf(core))("ans");
                return {
                    credit: sv.creditAchieved,
                    justSubmitted: sv.justSubmitted,
                };
            };
            const set = async (name: string, latex: string) =>
                updateMathInputValue({
                    latex,
                    componentIdx: await core.resolvePathToNodeIdx(name),
                    core: core.core,
                });

            // nothing entered: no credit
            await submit();
            expect(await state()).eqls({ credit: 0, justSubmitted: true });

            // `b`, which the condition doesn't read, filled: something is
            // now entered, so the answer is no longer submitted
            await set("b", "3");
            expect(await state()).eqls({ credit: 0, justSubmitted: false });
            await submit();
            expect(await state()).eqls({ credit: 1, justSubmitted: true });

            // `b` changed again: nothing the credit reads changed
            await set("b", "4");
            expect(await state()).eqls({ credit: 1, justSubmitted: true });

            // `b` emptied: nothing is entered again
            await set("b", "");
            expect(await state()).eqls({ credit: 1, justSubmitted: false });
            await submit();
            expect(await state()).eqls({ credit: 0, justSubmitted: true });

            // `a`, which the condition reads, changed
            await set("a", "6");
            expect(await state()).eqls({ credit: 0, justSubmitted: false });
        },
    );
});
