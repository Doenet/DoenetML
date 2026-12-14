import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { submitAnswer, updateBooleanInputValue } from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A component's own `hide` carries to every reference to it, whatever kind
 * of component it is (INHERITANCE-2.4, #246). Hiding that comes from an
 * ancestor or a `<setup>` does not carry, and a reference that writes `hide`
 * itself is hidden or shown as it says. A reference to part of a hidden
 * component (`$r[1]`, `$s.t`) or to a property of it is not hidden by the
 * component's `hide` (LISTS-1.5 rule 4, PROPERTIES-1.1).
 */
describe("A reference to a hidden component @group3", async () => {
    async function textsOf(
        core: any,
        resolvePathToNodeIdx: any,
        names: string[],
    ) {
        const stateVariables = await core.returnAllStateVariables(false, true);
        const texts: Record<string, string> = {};
        for (const name of names) {
            texts[name] =
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.text;
        }
        return texts;
    }

    it(
        "a reference to a component with its own hide is hidden, whatever its kind",
        { tags: principle("INHERITANCE-2.4") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<p name="originals">
  <math name="m" hide>x</math> <text name="t" hide>hi</text>
  <group name="grp" hide><text>g1</text> <text>g2</text></group>
  <select name="sel" hide><option><text>s1</text></option></select>
  <repeatForSequence name="rep" length="2" valueName="v" hide><text>r$v</text></repeatForSequence>
  <conditionalContent name="cc" condition="true" hide><text>c1</text></conditionalContent>
  <selectFromSequence name="sfs" from="7" to="7" hide />
  <sequence name="seq" to="2" hide />
  <numberList name="nl" hide>1 2</numberList>
  <pointList name="pl" hide>(1,2) (3,4)</pointList>
  <cumulativeSum name="cs" hide>1 2</cumulativeSum>
  <sort name="srt" hide>2 1</sort> <shuffle name="shf" hide>9</shuffle>
  <intersection name="int" hide><line>y=x</line><line>y=1-x</line></intersection>
  <substitute name="sub" match="x" replacement="y" hide>x^2</substitute>
  <samplePrimeNumbers name="spn" hide />
</p>
<section name="sec"><number>11</number><number>12</number></section>
<p>collect: <collect name="col" componentType="number" from="$sec" hide /></p>

<p name="p1">[$m] [$t]</p>
<p name="p2">[$grp] [$sel] [$rep] [$cc] [$sfs] [$seq]</p>
<p name="p3">[$nl] [$pl] [$cs] [$srt] [$shf] [$col]</p>
<p name="p4">[$int] [$sub] [$spn]</p>
<p name="p5">[<group extend="$grp" />] [<group copy="$grp" />] [<numberList extend="$nl" />] [<sort extend="$srt" />]</p>
<p name="p6">[<text extend="$sel" />] [<text copy="$sel" />]</p>
`,
            });

            expect(
                await textsOf(core, resolvePathToNodeIdx, [
                    "originals",
                    "p1",
                    "p2",
                    "p3",
                    "p4",
                    "p5",
                    "p6",
                ]),
            ).toEqual({
                originals: expect.stringMatching(/^\s*$/),
                p1: "[] []",
                p2: "[] [] [] [] [] []",
                p3: "[] [] [] [] [] []",
                p4: "[] [] []",
                p5: "[] [] [] []",
                p6: "[] []",
            });
        },
    );

    it(
        "hiding from an ancestor does not carry, and a reference's own hide wins",
        { tags: principle("INHERITANCE-2.4") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<p hide>
  <math name="mp">y</math>
  <group name="gp"><text>gp1</text></group>
  <numberList name="nlp">3 4</numberList>
  <select name="sp"><option><text>sp1</text></option></select>
</p>
<setup>
  <group name="gs"><text>gs1</text></group>
</setup>
<group name="grp" hide><text>g1</text></group>
<numberList name="nl" hide>1 2</numberList>
<select name="sel" hide><option><text>s1</text></option></select>
<group name="inner"><group hide><text>a</text></group><text>b</text></group>
<group name="holdsRef">$grp</group>
<group name="ext" extend="$grp" />

<p name="p1">[$mp] [$gp] [$nlp] [$sp] [$gs]</p>
<p name="p2">[<group extend="$grp" hide="false" />] [<numberList extend="$nl" hide="false" />] [<text extend="$sel" hide="false" />] [<text copy="$sel" hide="false" />]</p>
<p name="p3">[$inner] [$holdsRef] [$ext]</p>
`,
            });

            expect(
                await textsOf(core, resolvePathToNodeIdx, ["p1", "p2", "p3"]),
            ).eqls({
                p1: "[y] [gp1] [3, 4] [sp1] [gs1]",
                p2: "[g1] [1, 2] [s1] [s1]",
                p3: "[b] [] []",
            });
        },
    );

    it(
        "a reference to part or a property of a hidden component is shown",
        { tags: principle("PROPERTIES-1.1", "INHERITANCE-2.4") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<select name="sel" hide>
  <option><text name="t1">a</text><text name="t2">b</text></option>
</select>
<repeatForSequence name="rep" length="2" valueName="v" hide><text>r$v</text></repeatForSequence>
<numberList name="nl" hide>1 2</numberList>
<sort name="srt" hide>2 1</sort>
<group name="grp" hide><point name="P">(1,2)</point></group>

<p name="p1">[$sel.t1] [$sel.t2] [$rep[1]] [$rep[2].v] [$nl[1]] [$srt[1]]</p>
<p name="p2">[$grp.P] [$P.x] [$nl.numItems]</p>
`,
            });

            expect(
                await textsOf(core, resolvePathToNodeIdx, ["p1", "p2"]),
            ).eqls({
                p1: "[a] [b] [r1] [2] [1] [1]",
                p2: "[(1, 2)] [1] [2]",
            });
        },
    );

    // A name can resolve to what a reference made rather than to the
    // reference itself: `x2` of `<group name="x2" extend="$selh"/>` is the
    // group made of the hidden select, inside the composites made for the
    // name. A reference by the name is hidden by those composites, up to
    // the one the reference made, but not by an authored container (INHERITANCE-2.4,
    // #2750 item 5).
    it(
        "a reference to a named reference is hidden as that reference is",
        { tags: principle("INHERITANCE-2.4") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<booleanInput name="h" prefill="true" />
<select name="selh" hide="$h"><option><text name="tin">s1</text></option></select>
<select name="sel"><option><text>s2</text></option></select>
<group name="x2" extend="$selh" />
<text name="e9" extend="$selh" />
<text name="e2" extend="$sel" hide />
<text name="e10" extend="$e9" />
<text name="e3" extend="$selh" hide="false" />
<group name="G" hide><text name="u">u</text></group>
<group name="E" extend="$G"><text name="w">w</text></group>
<group name="gh" hide><text name="t">t</text></group>

<p name="p1">[$x2] [$e9] [$e2] [$e10] [<text extend="$e9" />]</p>
<p name="p2">[$e3] [$w] [$t] [$x2.tin]</p>
`,
            });

            expect(
                await textsOf(core, resolvePathToNodeIdx, ["p1", "p2"]),
            ).eqls({
                p1: "[] [] [] [] []",
                p2: "[s1] [w] [t] [s1]",
            });

            await updateBooleanInputValue({
                boolean: false,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            expect(
                await textsOf(core, resolvePathToNodeIdx, ["p1", "p2"]),
            ).eqls({
                p1: "[s1] [s1] [] [s1] [s1]",
                p2: "[s1] [w] [t] [s1]",
            });
        },
    );

    // A bare reference to an input or an answer is its value (REFERENCES-1.3), a
    // property, and is shown (PROPERTIES-1.1, LISTS-1.5 rule 4); an `extend` of the input
    // is the input again, and is hidden with it (INHERITANCE-2.4, #2750 item 8).
    it(
        "a bare reference to a hidden input or answer is shown, and an extend of the input is hidden",
        {
            tags: principle(
                "REFERENCES-1.3",
                "PROPERTIES-1.1",
                "INHERITANCE-2.4",
            ),
        },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<mathInput name="mi" hide prefill="x+1" />
<answer name="a" hide><mathInput name="ai" prefill="y" /><award>y</award></answer>
<p name="p">[$mi] [$a] [<mathInput extend="$mi" name="mi2" />]</p>
`,
            });

            const stateValues = async (name: string) =>
                (await core.returnAllStateVariables(false, true))[
                    await resolvePathToNodeIdx(name)
                ].stateValues;

            // blank until a response is submitted
            expect((await stateValues("p")).text).eq("[x + 1] [＿] []");
            expect((await stateValues("mi2")).hidden).eq(true);

            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("a"),
                core,
            });
            expect((await stateValues("p")).text).eq("[x + 1] [y] []");
        },
    );

    it(
        "a reference follows its source's hide as it changes",
        { tags: principle("INHERITANCE-2.4") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<booleanInput name="h" prefill="true" />
<group name="grp" hide="$h"><text>g1</text></group>
<select name="sel" hide="$h"><option><text>s1</text></option></select>
<numberList name="nl" hide="$h">1 2</numberList>
<p name="p">[$grp] [$sel] [$nl]</p>
`,
            });

            expect((await textsOf(core, resolvePathToNodeIdx, ["p"])).p).eq(
                "[] [] []",
            );

            await updateBooleanInputValue({
                boolean: false,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            expect((await textsOf(core, resolvePathToNodeIdx, ["p"])).p).eq(
                "[g1] [s1] [1, 2]",
            );

            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            expect((await textsOf(core, resolvePathToNodeIdx, ["p"])).p).eq(
                "[] [] []",
            );
        },
    );

    it(
        "inside a repeat's template, in a choice's text, and leading a list item",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<booleanInput name="h" prefill="true" />
<group name="outer" hide><text>o</text></group>
<p name="p1"><repeat for="1 2" valueName="v" name="r"><group name="g" hide><text>a$v</text></group>[$g][$outer]</repeat></p>
<p name="p2">[$r[1].g] [$r[1]]</p>
<text name="t" hide="$h">hi</text>
<choiceInput name="ci"><choice name="c">a $t b</choice></choiceInput>
<ol><li name="li">$t more</li></ol>
`,
            });

            async function check(hidden: boolean) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const sv = async (name: string) =>
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                expect((await sv("p1")).text).eq("[][], [][]");
                expect((await sv("p2")).text).eq("[] [[][]]");
                // A reference is left out of a choice's text when it is not
                // drawn in the choice, as in a paragraph.
                expect((await sv("c")).text).eq(hidden ? "a  b" : "a hi b");
                // and it does not lead a list item while it is not drawn
                expect(
                    (await sv("li")).childrenToRenderInlineForListItem.map(
                        (child: any) => child.componentType,
                    ),
                ).eqls(hidden ? [] : ["text"]);
            }

            await check(true);
            await updateBooleanInputValue({
                boolean: false,
                componentIdx: await resolvePathToNodeIdx("h"),
                core,
            });
            await check(false);
        },
    );
});
