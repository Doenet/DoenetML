import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { besideTypedListTagDeprecations } from "../utils/diagnostics";
import {
    movePoint,
    submitAnswer,
    updateBooleanInputValue,
    updateSelectedIndices,
    updateMathInputValue,
} from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * An index after a property selects the entries of the property's value
 * (NAMES-1.3, decided November 2026; Doenet/DoenetML#2702), by NAMES-1.3's rule for that
 * value: entry i of a tuple or vector, row i of a matrix with `[i][j]` its
 * entry. `$P.coords[1]` of `<point name="P">(3,4)</point>` is `3`, as `$P[1]`
 * and `$P.xs[1]` are. A property whose value has no entries still names
 * nothing with `doenet-w0100`, and an index past the entries names nothing,
 * silently. A write through the index changes that entry of the property.
 */
describe("An index after a property @group4", async () => {
    async function load(doenetML: string, initialState?: string) {
        const { core, resolvePathToNodeIdx, scoreState } = await createTestCore(
            { doenetML, initialState },
        );
        async function text(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)].stateValues
                .text;
        }
        /** Every diagnostic but accessibility ones, as level and code */
        function diagnostics() {
            return besideTypedListTagDeprecations(
                core.core!.diagnostics as any[],
                doenetML,
            )
                .filter((d: any) => d.type !== "accessibility")
                .map((d: any) => `${d.type} ${d.code} ${d.args?.reference}`);
        }
        return { core, resolvePathToNodeIdx, scoreState, text, diagnostics };
    }

    const SHAPES = `
    <setup>
      <point name="P">(3,4)</point>
      <point name="Q" extend="$P"/>
      <vector name="v" tail="(1,1)" head="(4,3)"/>
      <pointList name="pl">(1,2) (5,6)</pointList>
      <line name="l" through="(7,8) (9,10)"/>
      <math name="m">(8,9)</math>
      <number name="n">5</number>
      <mathInput name="xm" format="latex" prefill="\\begin{bmatrix}1 & 2\\\\3 & 4\\end{bmatrix}"/>
    </setup>
    `;

    /** Each reference in a `<p>` of its own: what it shows, and the diagnostics */
    async function check(cells: [string, string][], initialState?: string) {
        const doenetML =
            SHAPES +
            cells.map(([ref], i) => `<p name="p${i}">${ref}</p>`).join("");
        const loaded = await load(doenetML, initialState);
        for (const [i, [ref, shows]] of cells.entries()) {
            expect(await loaded.text(`p${i}`), ref).eq(shows);
        }
        return { ...loaded, doenetML };
    }

    // The issue's table, each row live and after a reload
    const TABLE: [string, string][] = [
        ["$P.coords[1]", "3"],
        ["$P.coords[2]", "4"],
        // through a list entry (LISTS-2.3) and through an extend of the point
        ["$pl[2].coords[1]", "5"],
        ["$l.points[1].coords[2]", "8"],
        ["$Q.coords[1]", "3"],
        // a vector's head and tail, and its displacement
        ["$v.head[2]", "3"],
        ["$v.tail[1]", "1"],
        ["$v.displacement[1]", "3"],
        // a math's vector
        ["$m.vector[1]", "8"],
        // a matrix-valued property: a row, and an entry
        ["$xm.immediateValue[2]", "[[3, 4]]"],
        ["$xm.immediateValue[2][1]", "3"],
        // were already entries
        ["$P[1]", "3"],
        ["$P.xs[1]", "3"],
    ];

    it(
        "selects an entry of the property's value, as of a math holding it (NAMES-1.3, REFERENCES-1.2)",
        { tags: [...principle("NAMES-1.3"), "changed"] },
        async () => {
            const { core, scoreState, diagnostics, doenetML } =
                await check(TABLE);
            expect(diagnostics()).eqls([]);

            // and after a reload
            await core.saveImmediately();
            const reloaded = await load(doenetML, scoreState.state);
            for (const [i, [ref, shows]] of TABLE.entries()) {
                expect(await reloaded.text(`p${i}`), ref).eq(shows);
            }
            expect(reloaded.diagnostics()).eqls([]);
        },
    );

    it(
        "names nothing past the entries, silently, and in a value with no entries, with a warning (NAMES-1.3, DIAGNOSTICS-2.1)",
        { tags: principle("NAMES-1.3", "DIAGNOSTICS-2.1") },
        async () => {
            const { diagnostics } = await check([
                ["$P.coords[3]", "＿"],
                ["$pl[3].coords[1]", "＿"],
                ["$xm.immediateValue[3]", "＿"],
                ["$n.value[1]", "＿"],
                ["$P.coords[1][1]", "＿"],
                ["$pl[2].coords[1][1]", "＿"],
                ["$P.coords[0]", "＿"],
            ]);
            expect(diagnostics()).eqls([
                "warning doenet-w0100 $n.value[1]",
                "warning doenet-w0100 $P.coords[1][1]",
                "warning doenet-w0100 $pl[2].coords[1][1]",
                "warning doenet-w0104 $P.coords[0]",
            ]);
        },
    );

    it(
        "a property whose value is a list, but whose type has no entries, names nothing (NAMES-1.3, DIAGNOSTICS-2.1)",
        { tags: principle("NAMES-1.3", "DIAGNOSTICS-2.1") },
        async () => {
            // A choice's `feedbacks` holds a list, but is typed as one
            // feedback: the index is reported, by the type, as `$n.value[1]`
            // is, and no chain is made from the value (it stopped the load).
            const { text, diagnostics } = await load(`
    <choiceInput><choice name="ch">a</choice></choiceInput>
    <p name="f">$ch.feedbacks[1]</p>
    `);
            expect(await text("f")).eq("＿");
            expect(diagnostics()).eqls([
                "warning doenet-w0100 $ch.feedbacks[1]",
            ]);
        },
    );

    it(
        "a property whose value is a subset reports the index, as a subset does (NAMES-1.3, DIAGNOSTICS-2.1)",
        { tags: principle("NAMES-1.3", "DIAGNOSTICS-2.1") },
        async () => {
            // A subset of the reals is a math type, but a subset has no
            // entries: `$s[1]` of a `<subsetOfReals>` is `w0100`, and so is
            // an index after an input's subset (an info, as the reader can
            // change it). The index was dropped silently.
            const { text, diagnostics } = await load(`
    <subsetOfRealsInput name="sri" prefill="(0,1)"/>
    <subsetOfReals name="s">(0,1)</subsetOfReals>
    <p name="p1">$sri.subsetValue[1]</p>
    <p name="p2">$s[1]</p>
    `);
            expect(await text("p1")).eq("＿");
            expect(await text("p2")).eq("＿");
            expect(diagnostics()).eqls([
                "info doenet-w0100 $sri.subsetValue[1]",
                "warning doenet-w0100 $s[1]",
            ]);
        },
    );

    it(
        "a line has no coords, and a math no tuple, which name nothing, an error at load (NAMES-1.3, DIAGNOSTICS-2.1)",
        {
            tags: [
                ...principle("NAMES-1.3", "DIAGNOSTICS-2.1", "DIAGNOSTICS-2.7"),
                "changed",
            ],
        },
        async () => {
            const { diagnostics } = await check([
                ["$l.coords[1]", ""],
                ["$m.tuple[1]", ""],
            ]);
            expect(diagnostics()).eqls([
                "error doenet-e0106 $l.coords[1]",
                "error doenet-e0106 $m.tuple[1]",
            ]);
        },
    );

    it(
        "selects the entry in an award, a case and a repeat (NAMES-1.3)",
        { tags: [...principle("NAMES-1.3"), "changed"] },
        async () => {
            const { core, resolvePathToNodeIdx, text, diagnostics } =
                await load(`
    <point name="P">(3,4)</point>
    <pointList name="pl">(1,2) (5,6)</pointList>
    <answer name="a"><mathInput name="mi"/><award><when>$mi = $P.coords[1]</when></award></answer>
    <answer name="b"><mathInput name="mi2"/><award>$pl[2].coords[1]</award></answer>
    <booleanInput name="bi"/>
    <p name="pc"><conditionalContent condition="$bi">$P.coords[1] $pl[2].coords[2]</conditionalContent></p>
    <p name="r1"><repeat for="$pl" valueName="q">$q.coords[2] </repeat></p>
    <p name="r2"><repeat for="1 2 3" valueName="i">$P.coords[$i] </repeat></p>
    `);
            for (const [input, answer, latex] of [
                ["mi", "a", "3"],
                ["mi2", "b", "5"],
            ]) {
                await updateMathInputValue({
                    latex,
                    componentIdx: await resolvePathToNodeIdx(input),
                    core,
                });
                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx(answer),
                    core,
                });
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx(answer)]
                        .stateValues.creditAchieved,
                    answer,
                ).eq(1);
            }
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("bi"),
                core,
            });
            expect(await text("pc")).eq("3 6");
            expect(await text("r1")).eq("2, 6");
            expect(await text("r2")).eq("3, 4, ＿");
            expect(diagnostics()).eqls([]);
        },
    );

    it(
        "selects the entry of a property whose type is decided at load, and warns for one with no entries (NAMES-1.3, TYPES-2.1)",
        { tags: [...principle("NAMES-1.3", "TYPES-2.1"), "changed"] },
        async () => {
            const { core, resolvePathToNodeIdx, text, diagnostics } =
                await load(`
    <answer name="a"><mathInput name="mi"/><award>(1,2)</award></answer>
    <answer name="t"><textInput name="ti"/><award><text>ab</text></award></answer>
    <p name="pa">$a.submittedResponse[2]</p>
    <p name="pt">$t.submittedResponse[1]</p>
    `);
            expect(await text("pa")).eq("＿");
            await updateMathInputValue({
                latex: "(1,2)",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("a"),
                core,
            });
            expect(await text("pa")).eq("2");
            expect(await text("pt")).eq("＿");
            // a math response's index is no warning; a text has no entries
            expect(diagnostics()).eqls([
                "warning doenet-w0100 $t.submittedResponse[1]",
            ]);
        },
    );

    it(
        "selects the entry of an answer's current response, as of its submitted one, not a response by position (NAMES-1.3)",
        { tags: [...principle("NAMES-1.3"), "changed"] },
        async () => {
            // `currentResponse` names the one response (ANSWERS-1.2), so an index
            // after it selects the entries of its value (NAMES-1.3), as after
            // `submittedResponse`. It used to select a response by position:
            // `[1]` the whole response and `[2]` a blank.
            const { core, resolvePathToNodeIdx, text, diagnostics } =
                await load(`
    <answer name="a"><mathInput name="mi"/><award>(1,2)</award></answer>
    <answer name="t"><textInput name="ti"/><award><text>ab</text></award></answer>
    <p name="c1">$a.currentResponse[1]</p>
    <p name="c2">$a.currentResponse[2]</p>
    <p name="c3">$a.currentResponse[3]</p>
    <p name="s1">$a.submittedResponse[1]</p>
    <p name="c">$a.currentResponse</p>
    <p name="ct">$t.currentResponse[1]</p>
    `);
            await updateMathInputValue({
                latex: "(1,2)",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect(await text("c1")).eq("1");
            expect(await text("c2")).eq("2");
            // past the end, silently
            expect(await text("c3")).eq("＿");
            expect(await text("c")).eq("(1, 2)");
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("a"),
                core,
            });
            expect(await text("s1")).eq(await text("c1"));
            expect(await text("ct")).eq("＿");
            // a text has no entries
            expect(diagnostics()).eqls([
                "warning doenet-w0100 $t.currentResponse[1]",
            ]);
        },
    );

    it(
        "selects the entry of a property whose value is a list, live and after a reload (NAMES-1.3, TYPES-2.1)",
        { tags: [...principle("NAMES-1.3", "TYPES-2.1"), "changed"] },
        async () => {
            // NAMES-1.3: "the entries of a list". A response holding a list
            // (typed at load, TYPES-2.1), a list-typed property
            // (`matrixSize`), and one of a list's entry
            // (`$ml[1].functionSymbols`). They were `w0100`.
            const doenetML = `
    <answer name="a"><choiceInput name="ci" selectMultiple><choice credit="1">x</choice><choice>y</choice><choice>z</choice></choiceInput></answer>
    <math name="m">x</math>
    <mathList name="ml">x y</mathList>
    <p name="s2">$a.submittedResponse[2]</p>
    <p name="c2">$a.currentResponse[2]</p>
    <p name="s3">$a.submittedResponse[3]</p>
    <p name="s21">$a.submittedResponse[2][1]</p>
    <p name="f2">$a.submittedResponses.ci[2]</p>
    <p name="ms">$m.matrixSize[2]</p>
    <p name="fs">$ml[1].functionSymbols[1]</p>
    <p name="t"><text extend="$a.submittedResponse[2]" name="tz"/></p>
    `;
            const {
                core,
                resolvePathToNodeIdx,
                scoreState,
                text,
                diagnostics,
            } = await load(doenetML);
            // nothing submitted: an empty list, so past its end, silently
            expect(await text("s2")).eq("＿");
            await updateSelectedIndices({
                componentIdx: await resolvePathToNodeIdx("ci"),
                selectedIndices: [1, 3],
                core,
            });
            expect(await text("c2")).eq("z");
            expect(await text("s2")).eq("＿");
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("a"),
                core,
            });
            const expected: [string, string][] = [
                ["s2", "z"],
                ["c2", "z"],
                ["s3", "＿"],
                ["s21", "＿"],
                ["f2", "z"],
                ["ms", "1"],
                ["fs", "f"],
                ["t", "z"],
            ];
            for (const [name, shows] of expected) {
                expect(await text(name), name).eq(shows);
            }
            // past the end is silent; a text entry has no entries
            const warnings = [
                "warning doenet-w0100 $a.submittedResponse[2][1]",
            ];
            expect(diagnostics()).eqls(warnings);

            await core.saveImmediately();
            const reloaded = await load(doenetML, scoreState.state);
            for (const [name, shows] of expected) {
                expect(await reloaded.text(name), name).eq(shows);
            }
            expect(reloaded.diagnostics()).eqls(warnings);
        },
    );

    it(
        "follows an index from a value, and the point as it moves (NAMES-1.3, PROPERTIES-1.1)",
        { tags: principle("NAMES-1.3", "PROPERTIES-1.1") },
        async () => {
            const { core, resolvePathToNodeIdx, text, diagnostics } =
                await load(`
    <graph><point name="P">(3,4)</point></graph>
    <mathInput name="i" prefill="1"/>
    <p name="p">$P.coords[$i]</p>
    <p name="q"><math extend="$P.coords[2]" name="y"/></p>
    `);
            expect(await text("p")).eq("3");
            expect(await text("q")).eq("4");
            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await text("p")).eq("4");
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("P"),
                x: -1,
                y: -2,
                core,
            });
            expect(await text("p")).eq("-2");
            expect(await text("q")).eq("-2");
            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await text("p")).eq("＿");
            expect(diagnostics()).eqls([]);
        },
    );

    it(
        "a write through the index changes that entry of the property, also through a list entry and an extend (INTERACTION-1.2)",
        { tags: [...principle("INTERACTION-1.2"), "changed"] },
        async () => {
            const doenetML = `
    <point name="P">(3,4)</point>
    <point name="Q" extend="$P"/>
    <pointList name="pl">(1,2) (5,6)</pointList>
    <mathInput name="wP" bindValueTo="$P.coords[1]"/>
    <mathInput name="wQ" bindValueTo="$Q.coords[2]"/>
    <mathInput name="wpl" bindValueTo="$pl[2].coords[2]"/>
    <p name="pP">$P</p>
    <p name="ppl">$pl</p>
    `;
            const {
                core,
                resolvePathToNodeIdx,
                scoreState,
                text,
                diagnostics,
            } = await load(doenetML);
            expect(await text("pP")).eq("(3, 4)");
            for (const [input, latex] of [
                ["wP", "7"],
                ["wQ", "8"],
                ["wpl", "9"],
            ]) {
                await updateMathInputValue({
                    latex,
                    componentIdx: await resolvePathToNodeIdx(input),
                    core,
                });
            }
            expect(await text("pP")).eq("(7, 8)");
            expect(await text("ppl")).eq("(1, 2), (5, 9)");
            expect(diagnostics()).eqls([]);

            // and after a reload
            await core.saveImmediately();
            const reloaded = await load(doenetML, scoreState.state);
            expect(await reloaded.text("pP")).eq("(7, 8)");
            expect(await reloaded.text("ppl")).eq("(1, 2), (5, 9)");
            expect(reloaded.diagnostics()).eqls([]);
        },
    );

    it(
        "an index after an alias of an array's entry selects the entries of that entry's value (NAMES-1.3, DIAGNOSTICS-2.1, DIAGNOSTICS-2.2)",
        {
            tags: [
                ...principle("NAMES-1.3", "DIAGNOSTICS-2.1", "DIAGNOSTICS-2.2"),
                "changed",
            ],
        },
        async () => {
            // `x` stands for `x1`, a choice input's `selectedValue` for
            // `selectedValue1`. An index after either reads that entry's
            // value by NAMES-1.3, never the array's other entries, by the
            // maintainer's decision on #2844 (NAMES-1.3 supersedes #2518's record
            // that `$P.x[2]` is `x2`). A scalar has no entries: `w0100`, an
            // info where the reader can change the value (DIAGNOSTICS-2.2).
            const doenetML = `
    <point name="P">(3,4)</point>
    <graph><point name="G">(3,4)</point></graph>
    <pointList name="pl">(1,2) (5,6)</pointList>
    <choiceInput name="ci" preselectChoice="1">
      <choice><math>(7,8)</math></choice>
      <choice><math>9</math></choice>
    </choiceInput>
    <choiceInput name="ct" preselectChoice="1"><choice>a</choice><choice>b</choice></choiceInput>
    <mathInput name="i" prefill="2"/>
    <p name="Px1">$P.x[1]</p>
    <p name="Px2">$P.x[2]</p>
    <p name="Px12">$P.x1[2]</p>
    <p name="Py1">$P.y[1]</p>
    <p name="Px11">$P.x[1][1]</p>
    <p name="Pxi">$P.x[$i]</p>
    <p name="Gx2">$G.x[2]</p>
    <p name="plx2">$pl[2].x[2]</p>
    <p name="ci1">$ci.selectedValue[1]</p>
    <p name="ci2">$ci.selectedValue[2]</p>
    <p name="ci3">$ci.selectedValue[3]</p>
    <p name="ci12">$ci.selectedValue[1][2]</p>
    <p name="ci2m"><math extend="$ci.selectedValue[2]"/></p>
    <p name="ct1">$ct.selectedValue[1]</p>
    `;
            const {
                core,
                resolvePathToNodeIdx,
                scoreState,
                text,
                diagnostics,
            } = await load(doenetML);
            const shown: [string, string][] = [
                ["Px1", "＿"],
                ["Px2", "＿"],
                ["Px12", "＿"],
                ["Py1", "＿"],
                ["Px11", "＿"],
                ["Pxi", "＿"],
                ["Gx2", "＿"],
                ["plx2", "＿"],
                ["ci1", "7"],
                ["ci2", "8"],
                ["ci3", "＿"],
                ["ci12", "＿"],
                ["ci2m", "8"],
                ["ct1", "＿"],
            ];
            for (const [name, shows] of shown) {
                expect(await text(name), name).eq(shows);
            }
            const reported = [
                "warning doenet-w0100 $P.x[1]",
                "warning doenet-w0100 $P.x[2]",
                "warning doenet-w0100 $P.x1[2]",
                "warning doenet-w0100 $P.y[1]",
                "warning doenet-w0100 $P.x[1][1]",
                // the index comes from an input, so it can change (DIAGNOSTICS-2.2)
                "info doenet-w0100 $P.x[$i]",
                "info doenet-w0100 $G.x[2]",
                "warning doenet-w0100 $pl[2].x[2]",
                "info doenet-w0100 $ci.selectedValue[1][2]",
                "warning doenet-w0100 $ct.selectedValue[1]",
            ];
            expect(diagnostics().sort()).eqls([...reported].sort());

            // the second choice holds a scalar: its index names nothing
            await updateSelectedIndices({
                componentIdx: await resolvePathToNodeIdx("ci"),
                selectedIndices: [2],
                core,
            });
            expect(await text("ci1")).eq("＿");
            expect(await text("ci2")).eq("＿");
            expect(diagnostics()).toContain(
                "info doenet-w0100 $ci.selectedValue[2]",
            );

            // and after a reload
            await core.saveImmediately();
            const reloaded = await load(doenetML, scoreState.state);
            expect(await reloaded.text("ci1")).eq("＿");
            await updateSelectedIndices({
                componentIdx: await reloaded.resolvePathToNodeIdx("ci"),
                selectedIndices: [1],
                core: reloaded.core,
            });
            expect(await reloaded.text("ci1")).eq("7");
            expect(await reloaded.text("ci2")).eq("8");

            // A write through the alias's index names nothing, so the point
            // keeps its coordinates. The input bound to the point makes its
            // value one the reader changes, so the index is an info (DIAGNOSTICS-2.2).
            const written = await load(`
    <point name="P">(3,4)</point>
    <mathInput name="w" bindValueTo="$P.x[1]"/>
    <p name="pP">$P</p>
    `);
            await updateMathInputValue({
                latex: "9",
                componentIdx: await written.resolvePathToNodeIdx("w"),
                core: written.core,
            });
            expect(await written.text("pP")).eq("(3, 4)");
            expect(await written.text("w")).eq("9");
            expect(written.diagnostics()).eqls(["info doenet-w0100 $P.x[1]"]);
        },
    );
});
