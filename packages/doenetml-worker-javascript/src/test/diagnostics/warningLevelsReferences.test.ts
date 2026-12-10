import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A reference is decided by what it names (D35, DIAGNOSTICS-2.2): a reference to a
 * component that cannot change is decided by the DoenetML, so a condition
 * it causes is a warning; one to a component that can change (an input, a
 * random choice, the active case, or something a reader can write to) makes
 * it an info.
 *
 * A reader writes to what an input's `bindValueTo` names or its value
 * child references, to the target of an `<updateValue>` or `<callAction>`,
 * to what is in a graph and not fixed, as they drag it, and to what a
 * spreadsheet's cell references, as they edit it, including content not
 * shown yet. A fixed component stops a write, so what is inside it isn't
 * written to through it.
 */

/** The levels of the diagnostics with `code` once `doenetML` loads. */
async function levels(doenetML: string, code: string) {
    const { core } = await createTestCore({ doenetML });
    await core.returnAllStateVariables(false, true);
    return (core as any).core.diagnostics
        .filter((d: any) => d.code === code)
        .map((d: any) => d.type);
}

type Case = [name: string, code: string, level: string, doenetML: string];

function check(cases: Case[]) {
    for (const [name, code, level, doenetML] of cases) {
        it(`${name}: ${level}`, async () => {
            expect(await levels(doenetML, code)).eqls([level]);
        });
    }
}

describe("A reference to a component, by whether it can change", () => {
    check([
        [
            "a function written as a literal",
            "doenet-w0056",
            "warning",
            `<function name="f">(x, x^2)</function>
<functionIterates function="$f" initialValue="1" numIterates="2"/>`,
        ],
        [
            "a function from an input",
            "doenet-w0056",
            "info",
            `<mathInput name="mi" prefill="(x,x^2)"/><function name="f">$mi</function>
<functionIterates function="$f" initialValue="1" numIterates="2"/>`,
        ],
        [
            "a function through a chain of literals",
            "doenet-w0056",
            "warning",
            `<math name="a">(x,x^2)</math><function name="f">$a</function>
<functionIterates function="$f" initialValue="1" numIterates="2"/>`,
        ],
        [
            "cut points written as literals",
            "doenet-w0141",
            "warning",
            `<numberList name="edges">0 5 2</numberList>
<binCounts bins="$edges">1</binCounts>`,
        ],
        [
            "cut points through a reference to a literal number",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "values from a list of literals",
            "doenet-w0140",
            "warning",
            `<textList name="w">apple fig</textList>
<binCounts bins="0 1 2">$w</binCounts>`,
        ],
        [
            "values from an input",
            "doenet-w0140",
            "info",
            `<textInput name="t" prefill="apple"/>
<binCounts bins="0 1 2">$t 1</binCounts>`,
        ],
        [
            "a sort of literals",
            "doenet-w0164",
            "warning",
            `<numberList name="scores">30 87 75 147</numberList>
<sort name="sorted">$scores</sort>
<searchSorted target="80">$sorted 1</searchSorted>`,
        ],
        [
            "an answer's credit",
            "doenet-w0141",
            "info",
            `<answer name="a">x</answer>
<binCounts bins="1 $a.creditAchieved">1</binCounts>`,
        ],
        [
            "the cells of a spreadsheet",
            "doenet-w0141",
            "info",
            `<spreadsheet name="s"><cell>0</cell><cell>5</cell><cell>2</cell></spreadsheet>
<binCounts bins="$s.cellA1 $s.cellB1 $s.cellC1">1</binCounts>`,
        ],
        [
            "a graph's grid through a reference to a literal",
            "doenet-w0119",
            "warning",
            // `fixed`, since a reference in a graph that isn't fixed is
            // what a drag can write to
            `<number name="g">-2</number><graph fixed grid="1 $g"/>`,
        ],
        [
            "a graph's grid from an input",
            "doenet-w0119",
            "info",
            `<mathInput name="g" prefill="-2"/><graph fixed grid="1 $g"/>`,
        ],
    ]);
});

describe("What a reader writes to can change", () => {
    check([
        [
            "fixed, though an input is bound to it",
            "doenet-w0056",
            "warning",
            `<function name="f" fixed>(x, x^2)</function>
<mathInput bindValueTo="$f"/>
<functionIterates function="$f" initialValue="1" numIterates="2"/>`,
        ],
        [
            "a literal an input is bound to, reached through a chain",
            "doenet-w0056",
            "info",
            `<math name="a">(x,x^2)</math><function name="f">$a</function>
<mathInput bindValueTo="$a"/>
<functionIterates function="$f" initialValue="1" numIterates="2"/>`,
        ],
        [
            "a component an input writes to, and the literal it references",
            "doenet-w0056",
            "info",
            `<math name="a">(x,x^2)</math><function name="f">$a</function>
<mathInput bindValueTo="$f"/>
<functionIterates function="$f" initialValue="1" numIterates="2"/>`,
        ],
        [
            "the target of an updateValue",
            "doenet-w0141",
            "info",
            `<numberList name="edges">0 5 2</numberList>
<updateValue target="$edges" newValue="0 1 2"/>
<binCounts bins="$edges">1</binCounts>`,
        ],
        [
            "an index in what an input is bound to, which it only reads",
            "doenet-w0141",
            "warning",
            `<number name="n">5</number><numberList name="l">1 2</numberList>
<mathInput bindValueTo="$l[$n]"/>
<binCounts bins="0 $n 2">1</binCounts>`,
        ],
        [
            "an index in the target of an updateValue, which it only reads",
            "doenet-w0141",
            "warning",
            `<number name="n">5</number><numberList name="l">1 2</numberList>
<updateValue target="$l[$n]" newValue="1"/>
<binCounts bins="0 $n 2">1</binCounts>`,
        ],
        [
            "bound by an input in a case not shown yet",
            "doenet-w0141",
            "info",
            `<numberList name="edges">0 5 2</numberList>
<booleanInput name="b"/>
<conditionalContent><case condition="$b"><mathInput bindValueTo="$edges[3]"/></case></conditionalContent>
<binCounts bins="$edges">1</binCounts>`,
        ],
        [
            "the target of a callAction",
            "doenet-w0144",
            "info",
            `<point name="P">(x,2)</point>
<callAction target="$P" actionName="movePoint"/>
<chart type="bar">4 $P.x</chart>`,
        ],
        [
            "the target of an animateFromSequence",
            "doenet-w0100",
            "info",
            `<math name="m">5</math>
<animateFromSequence target="$m" from="1" to="3"/>
<p>$m[2]</p>`,
        ],
        [
            "a point a reader drags in a graph",
            "doenet-w0144",
            "info",
            `<graph><point name="P">(x,2)</point></graph>
<chart type="bar">4 $P.x</chart>`,
        ],
        [
            "a point whose copy a reader drags in a graph",
            "doenet-w0144",
            "info",
            `<point name="P">(x,2)</point>
<graph>$P</graph>
<chart type="bar">4 $P.x</chart>`,
        ],
        [
            "a point in a group a reader drags in a graph",
            "doenet-w0141",
            "info",
            `<group name="g"><point name="P">(2,1)</point></group>
<graph>$g</graph>
<binCounts bins="$P.x 0">1</binCounts>`,
        ],
        [
            "a point that a circle in a graph goes through",
            "doenet-w0027",
            "info",
            `<point name="A">(x,1)</point>
<graph><circle through="$A (2,3) (4,1)"/></graph>`,
        ],
        [
            "a math a reader drags in a graph only to place it",
            "doenet-w0031",
            "warning",
            `<graph><math name="m">(5,0)</math></graph>
<graph fixed><circle radius="1" through="(0,0) $m"/></graph>`,
        ],
        [
            "the anchor of a math a reader drags in a graph",
            "doenet-w0031",
            "info",
            `<graph><math name="m" anchor="(5,0)">x</math></graph>
<graph fixed><circle radius="1" through="(0,0) $m.anchor"/></graph>`,
        ],
        [
            "the anchor of a number a reader drags in a graph, by an extend",
            "doenet-w0031",
            "info",
            `<graph><number name="n" anchor="(5,0)">1</number></graph>
<graph fixed><point name="q" extend="$n.anchor"/><circle radius="1" through="(0,0) $q"/></graph>`,
        ],
        [
            "the anchor of a number a number in a graph extends through another extend",
            "doenet-w0031",
            "info",
            `<number name="n0" anchor="(5,0)">3</number><number name="n4" extend="$n0"/>
<graph><number extend="$n4"/></graph>
<graph fixed><circle radius="1" through="(0,0) $n0.anchor"/></graph>`,
        ],
        [
            "the anchor of a math a reader drags in a graph, in an iteration of a repeat",
            "doenet-w0031",
            "info",
            `<repeat name="r" for="1 2"><graph><math name="m" anchor="(5,0)">(5,0)</math></graph></repeat>
<graph fixed><circle radius="1" through="(0,0) $r[1].m.anchor"/></graph>`,
        ],
        [
            "the anchor of a math a reader drags in a graph, read in the same iteration of a repeat",
            "doenet-w0031",
            "info",
            `<repeat for="1"><graph><math name="m" anchor="(5,0)">(5,0)</math></graph>
<graph fixed><circle radius="1" through="(0,0) $m.anchor"/></graph></repeat>`,
        ],
        [
            "a math a reader drags in a graph only to place it, read in the same iteration of a repeat",
            "doenet-w0031",
            "warning",
            `<repeat for="1"><graph><math name="m" anchor="(5,0)">(5,0)</math></graph>
<graph fixed><circle radius="1" through="(0,0) $m"/></graph></repeat>`,
        ],
        [
            "a number a reader drags in a graph only to place it, reading the value of an iteration of a repeat",
            "doenet-w0031",
            "warning",
            `<repeat name="r" for="1 2" valueName="v"><graph><number name="n" anchor="(5,0)">$v</number></graph></repeat>
<graph fixed><circle radius="1" through="(0,0) ($r[2].n,1)"/></graph>`,
        ],
        [
            "a math the anchor of what a number in a graph extends reads",
            "doenet-w0031",
            "info",
            `<math name="q">(5,0)</math><number name="n0" anchor="$q">1</number>
<graph><number extend="$n0"/></graph>
<graph fixed><circle radius="1" through="(0,0) $q"/></graph>`,
        ],
        [
            "a math the anchor of what a number in a graph copies reads",
            "doenet-w0031",
            "info",
            `<math name="q">(5,0)</math><number name="n0" anchor="$q">1</number>
<graph><number copy="$n0"/></graph>
<graph fixed><circle radius="1" through="(0,0) $q"/></graph>`,
        ],
        [
            "the anchor of a math an entry of a list in a graph references",
            "doenet-w0031",
            "info",
            `<math name="a" anchor="(5,0)">x</math><graph><mathList>$a y</mathList></graph>
<graph fixed><circle radius="1" through="(0,0) $a.anchor"/></graph>`,
        ],
        [
            "the anchor of an entry of a list in a graph",
            "doenet-w0031",
            "info",
            `<graph><mathList name="ml"><math anchor="(5,0)">x</math> y</mathList></graph>
<graph fixed><circle radius="1" through="(0,0) $ml[1].anchor"/></graph>`,
        ],
        [
            "the anchor of an entry of an extend of a list in a graph",
            "doenet-w0031",
            "info",
            `<graph><mathList name="ml"><math anchor="(5,0)">x</math> y</mathList></graph>
<mathList name="ml2" extend="$ml"/>
<graph fixed><circle radius="1" through="(0,0) $ml2[1].anchor"/></graph>`,
        ],
        [
            "the anchor of an entry of a list that references a math in a graph",
            "doenet-w0031",
            "info",
            `<graph><math name="a" anchor="(5,0)">x</math></graph><mathList name="ml">$a y</mathList>
<graph fixed><circle radius="1" through="(0,0) $ml[1].anchor"/></graph>`,
        ],
        [
            "the anchor of a number in a repeat that a number in a graph extends",
            "doenet-w0031",
            "info",
            `<repeat name="r" for="1"><number name="n" anchor="(5,0)">3</number></repeat>
<graph><number extend="$r[1].n"/></graph>
<graph fixed><circle radius="1" through="(0,0) $r[1].n.anchor"/></graph>`,
        ],
        [
            "the anchor of what a math in a graph extends a property of",
            "doenet-w0031",
            "warning",
            `<math name="a" anchor="(5,0)">x</math><graph><math extend="$a.value"/></graph>
<graph fixed><circle radius="1" through="(0,0) $a.anchor"/></graph>`,
        ],
        [
            "a point an m a reader drags in a graph only to place it holds",
            "doenet-w0031",
            "warning",
            `<point name="P">(5,0)</point><graph><m>$P</m></graph>
<graph fixed><circle radius="1" through="(0,0) $P"/></graph>`,
        ],
        [
            "a math a reader drags in a graph only to place it, as a vector's displacement",
            "doenet-w0008",
            "warning",
            `<graph><math name="m">(1,2,3)</math></graph>
<graph fixed><vector tail="(1,2)" displacement="$m"/></graph>`,
        ],
        [
            "a math in a point in a fixed graph",
            "doenet-w0100",
            "warning",
            `<math name="m">5</math><p>$m[2]</p>
<graph fixed><point>($m, 1)</point></graph>`,
        ],
        [
            "a math in a point that is not fixed, in a fixed graph",
            "doenet-w0100",
            "info",
            `<math name="m">5</math>
<graph fixed><point fixed="false">($m, 1)</point></graph>
<p>$m[2]</p>`,
        ],
        [
            "bound by an input in the same iteration of a repeat",
            "doenet-w0141",
            "info",
            `<repeat for="1" valueName="v"><numberList name="e">0 5 2</numberList><mathInput bindValueTo="$e[3]"/><binCounts bins="$e">1</binCounts></repeat>`,
        ],
        [
            "bound by an input in an iteration of a repeat, read from outside",
            "doenet-w0141",
            "info",
            `<repeat name="r" for="1" valueName="v"><numberList name="e">0 5 2</numberList><mathInput bindValueTo="$e[3]"/></repeat>
<binCounts bins="$r[1].e">1</binCounts>`,
        ],
        [
            "bound by an input in an iteration of a repeat in a repeat",
            "doenet-w0141",
            "info",
            `<repeat for="1" valueName="u"><repeat for="1" valueName="v"><numberList name="e">0 5 2</numberList><mathInput bindValueTo="$e[3]"/><binCounts bins="$e">1</binCounts></repeat></repeat>`,
        ],
        [
            "dragged in a graph in an iteration of a repeat",
            "doenet-w0100",
            "info",
            `<repeat for="1" valueName="v"><math name="m">5</math><graph><point>($m,1)</point></graph><p>$m[2]</p></repeat>`,
        ],
        [
            "in an iteration of a repeat that nothing writes to",
            "doenet-w0141",
            "warning",
            `<repeat for="1" valueName="u"><repeat for="1" valueName="v"><numberList name="e">0 5 2</numberList><binCounts bins="$e">1</binCounts></repeat></repeat>`,
        ],
        [
            "a point with a fixed location, though an input is bound to it",
            "doenet-w0144",
            "warning",
            `<point name="P" fixLocation>(x,2)</point>
<mathInput bindValueTo="$P.x"/>
<chart type="bar">4 $P.x</chart>`,
        ],
        [
            "a point with a fixed location, though an updateValue targets it",
            "doenet-w0144",
            "warning",
            `<point name="P" fixLocation>(x,2)</point>
<updateValue target="$P" newValue="(y,3)" type="point"/>
<chart type="bar">4 $P.x</chart>`,
        ],
        [
            "a list with fixLocation an input is bound to (it has no location)",
            "doenet-w0141",
            "info",
            `<numberList name="edges" fixLocation>0 5 2</numberList>
<mathInput bindValueTo="$edges[3]"/>
<binCounts bins="$edges">1</binCounts>`,
        ],
        [
            "a math in a point with a fixed location, that an input is bound to",
            "doenet-w0100",
            "info",
            `<point fixLocation>(<math name="m">5</math>, 1)</point>
<mathInput bindValueTo="$m"/>
<p>$m[2]</p>`,
        ],
        [
            "a math with fixLocation in a point a reader drags in a graph",
            "doenet-w0100",
            "info",
            `<math name="m" fixLocation>5</math>
<graph><point>($m, 1)</point></graph>
<p>$m[2]</p>`,
        ],
        [
            "a math in a point in a graph with a fixed location",
            "doenet-w0100",
            "warning",
            `<math name="m">5</math>
<graph fixLocation><point>($m, 1)</point></graph>
<p>$m[2]</p>`,
        ],
        [
            "a point that a fixed circle in a graph goes through",
            "doenet-w0027",
            "warning",
            `<point name="A">(x,1)</point>
<graph><circle fixed through="$A (2,3) (4,1)"/></graph>`,
        ],
        [
            "a number a spreadsheet's cell references (an edit to the cell writes to it)",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<spreadsheet><cell>$a</cell></spreadsheet>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a fixed spreadsheet's cell references",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<spreadsheet fixed><cell>$a</cell></spreadsheet>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a fixed cell of a spreadsheet references",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<spreadsheet><cell fixed>$a</cell></spreadsheet>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a cell in a fixed row of a spreadsheet references",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<spreadsheet><row fixed><cell>Count</cell><cell>$a</cell></row></spreadsheet>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a cell that is not fixed, in a fixed row, references",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<spreadsheet><row fixed><cell>Count</cell><cell fixed="false">$a</cell></row></spreadsheet>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a cell that is not fixed, in a fixed spreadsheet, references",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<spreadsheet fixed><cell fixed="false">$a</cell></spreadsheet>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a cell in a row that is not fixed, in a fixed spreadsheet, references",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<spreadsheet fixed><row fixed="false"><cell>$a</cell></row></spreadsheet>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a cell that is not fixed references, in a spreadsheet in a fixed group",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<group fixed><spreadsheet><cell fixed="false">$a</cell></spreadsheet></group>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a point a reader drags in a graph, whose fixLocation is a reference",
            "doenet-w0141",
            "info",
            `<boolean name="b">false</boolean><number name="a">5</number>
<graph><point fixLocation="$b">($a,1)</point></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a button's anchor references, in a graph, whose fixLocation is a reference",
            "doenet-w0141",
            "info",
            `<boolean name="b">false</boolean><number name="a">5</number><number name="n">1</number>
<graph><updateValue anchor="($a,1)" fixLocation="$b" target="$n" newValue="2"/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a cell in a fixed group of a spreadsheet references",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<spreadsheet><row><group fixed><cell>$a</cell></group></row></spreadsheet>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a cell that is not fixed, in a fixed group of a spreadsheet, references",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<spreadsheet><group fixed><cell fixed="false">$a</cell></group></spreadsheet>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a cell that is not fixed, from a repeat in a fixed row, references",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<spreadsheet><row fixed><repeat for="1" valueName="v"><cell fixed="false">$a</cell></repeat></row></spreadsheet>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a point in a fixed group, in a group dragged in a graph",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<graph><group><group fixed><point>($a,1)</point></group></group></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a point in a fixed group, an unlinked copy of which is dragged in a graph",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<group fixed><point name="Q">($a,1)</point></group>
<graph><point copy="$Q"/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a point in a fixed graph, an unlinked copy of which is dragged in a graph",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<graph fixed><point name="Q">($a,1)</point></graph>
<graph><point copy="$Q"/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a fixed point, an unlinked copy of which that is not fixed is dragged",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<graph><point fixed name="Q">($a,1)</point><point copy="$Q" fixed="false"/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a fixed point, an unlinked copy of which is in a graph",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<graph><point fixed name="Q">($a,1)</point><point copy="$Q"/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a point in a fixed graph, a linked copy of which is in a graph",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<graph fixed><point name="Q">($a,1)</point></graph>
<graph><point extend="$Q"/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a math references, an unlinked copy of which an input is bound to",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<math name="m">$a+1</math><math name="D" copy="$m"/>
<mathInput bindValueTo="$D"/>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a math references, a copy of a copy of which an input is bound to",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<math name="m" fixed>$a+1</math><math name="E" copy="$m"/><math name="D" copy="$E" fixed="false"/>
<mathInput bindValueTo="$D"/>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a math references, an extend of which an action targets",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<math name="m">$a+1</math><math name="E" extend="$m"/>
<updateValue target="$E" newValue="7"/>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a point references, a fixed copy of which an input is bound to",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<point name="Q">($a,1)</point><point name="D" copy="$Q" fixed/>
<mathInput bindValueTo="$D.x"/>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a point references, a copy of a property of which an input is bound to",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<point name="Q">($a,1)</point><math name="D" copy="$Q.x"/>
<mathInput bindValueTo="$D"/>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a point, a fixed copy of which is in a graph",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<point name="Q">($a,1)</point><graph><point copy="$Q" fixed/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a point, an extend of which with fixLocation is in a graph",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<point name="Q">($a,1)</point><graph><point extend="$Q" fixLocation/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "the point an unlinked copy of a point in a fixed graph makes, dragged in a graph",
            "doenet-w0141",
            "info",
            `<graph fixed><point name="Q">(5,1)</point></graph>
<graph><point name="D" copy="$Q"/></graph>
<binCounts bins="0 $D.x 2">1</binCounts>`,
        ],
        [
            "a point an unlinked copy of which is dragged in a graph",
            "doenet-w0141",
            "warning",
            `<point name="Q">(5,1)</point>
<graph><point copy="$Q"/></graph>
<binCounts bins="0 $Q.x 2">1</binCounts>`,
        ],
        [
            "a number in a point in a fixed graph, copied in a group an unlinked copy of which is dragged",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<graph fixed><point name="Q">($a,1)</point></graph>
<group name="g" hide><point copy="$Q"/></group>
<graph><group copy="$g"/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a point in a fixed graph, an unlinked copy of an extend of which is dragged",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<graph fixed><point name="Q">($a,1)</point></graph>
<point name="E" extend="$Q" hide/>
<graph><point copy="$E"/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a fixed math references, a copy of an extend of which an input is bound to",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<math name="m" fixed>$a+1</math><math name="E" extend="$m"/><math name="D" copy="$E" fixed="false"/>
<mathInput bindValueTo="$D"/>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a point an extend of which is copied unlinked and dragged",
            "doenet-w0141",
            "warning",
            `<point name="Q">(5,1)</point><point name="E" extend="$Q"/>
<graph><point copy="$E"/></graph>
<binCounts bins="0 $Q.x 2">1</binCounts>`,
        ],
        [
            "a number in a fixed point, an unlinked copy of an extend of which is dragged",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<point name="Q" fixed>($a,1)</point><point name="E" extend="$Q"/>
<graph><point copy="$E"/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a point in an iteration of a repeat, an unlinked copy of which is dragged",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<repeat name="r" for="1" valueName="v"><point name="P">($a,1)</point></repeat>
<graph><point name="C" copy="$r[1].P"/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a point in an iteration of a repeat, an unlinked copy of the iteration of which is dragged",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<repeat name="r" for="1" valueName="v"><point name="P">($a,1)</point></repeat>
<graph><group name="C" copy="$r[1]"/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a point in an option of a select, an unlinked copy of which is dragged",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<select name="s"><option><point name="P">($a,1)</point></option></select>
<graph><point name="C" copy="$s.P"/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a math in an iteration of a repeat references, an unlinked copy of which an input is bound to",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<repeat name="r" for="1" valueName="v"><math name="m">$a+1</math></repeat>
<math name="D" copy="$r[1].m"/>
<mathInput bindValueTo="$D"/>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a point in an iteration of a repeat, a fixed unlinked copy of which is in a graph",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<repeat name="r" for="1" valueName="v"><point name="P">($a,1)</point></repeat>
<graph><point name="C" copy="$r[1].P" fixed/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a point in an iteration of a repeat, a copy of a property of which an input is bound to",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<repeat name="r" for="1" valueName="v"><point name="P">($a,1)</point></repeat>
<math name="D" copy="$r[1].P.x"/>
<mathInput bindValueTo="$D"/>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a list of points, a copy of an entry of which is dragged",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<pointList name="pl">($a,1)</pointList>
<graph><point copy="$pl[1]"/></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a point a reader drags in a graph",
            "doenet-w0141",
            "info",
            `<number name="a">5</number>
<graph><group><point>($a,1)</point></group></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number in a fixed point in a group in a graph",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number>
<graph><group><point fixed>($a,1)</point></group></graph>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
    ]);
});

describe("An input written with a child writes to what the child references", () => {
    check([
        [
            "a number a mathInput holds as its child",
            "doenet-w0141",
            "info",
            `<number name="a">5</number><mathInput>$a</mathInput>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a mathInput's math child references",
            "doenet-w0141",
            "info",
            `<number name="a">5</number><mathInput><math>$a</math></mathInput>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a fractionInput holds as its child",
            "doenet-w0141",
            "info",
            `<number name="a">5</number><fractionInput>$a</fractionInput>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a fixed mathInput holds as its child",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number><mathInput fixed>$a</mathInput>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a mathInput in a fixed group holds as its child",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number><group fixed><mathInput>$a</mathInput></group>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number a fixed mathInput is bound to",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number><mathInput fixed bindValueTo="$a"/>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number only a mathInput's prefill references",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number><mathInput prefill="$a"/>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a number only a mathInput's label references",
            "doenet-w0141",
            "warning",
            `<number name="a">5</number><mathInput><label>Enter $a</label></mathInput>
<binCounts bins="0 $a 2">1</binCounts>`,
        ],
        [
            "a text a textInput's text child references",
            "doenet-w0140",
            "info",
            `<text name="t">apple</text><textInput><text>$t</text></textInput>
<binCounts bins="0 1 2">$t 1</binCounts>`,
        ],
        [
            "a text a fixed textInput's text child references",
            "doenet-w0140",
            "warning",
            `<text name="t">apple</text><textInput fixed><text>$t</text></textInput>
<binCounts bins="0 1 2">$t 1</binCounts>`,
        ],
        [
            "a boolean a booleanInput's boolean child references",
            "doenet-w0072",
            "info",
            `<boolean name="b">false</boolean><booleanInput><boolean>$b</boolean></booleanInput>
<conditionalContent name="cc"><case condition="$b"><section name="S"><math>x</math></section></case></conditionalContent>
<p><collect componentType="math" from="$cc.S"/></p>`,
        ],
        [
            "a boolean a booleanInput holds as its child",
            "doenet-w0072",
            "info",
            `<boolean name="b">false</boolean><booleanInput>$b</booleanInput>
<conditionalContent name="cc"><case condition="$b"><section name="S"><math>x</math></section></case></conditionalContent>
<p><collect componentType="math" from="$cc.S"/></p>`,
        ],
        [
            "a boolean nothing writes to",
            "doenet-w0072",
            "warning",
            `<boolean name="b">false</boolean>
<conditionalContent name="cc"><case condition="$b"><section name="S"><math>x</math></section></case></conditionalContent>
<p><collect componentType="math" from="$cc.S"/></p>`,
        ],
    ]);
});

describe("The active case, and a random choice, can change", () => {
    check([
        [
            "in a case whose condition is a literal",
            "doenet-w0141",
            "warning",
            `<conditionalContent><case condition="true"><numberList name="e">0 5 2</numberList></case></conditionalContent>
<binCounts bins="$e">1</binCounts>`,
        ],
        [
            "in a case whose condition is an input",
            "doenet-w0141",
            "info",
            `<booleanInput name="b" prefill="true"/>
<conditionalContent><case condition="$b"><numberList name="e">0 5 2</numberList></case></conditionalContent>
<binCounts bins="$e">1</binCounts>`,
        ],
        [
            "in a case whose condition is whether a hint is open",
            "doenet-w0141",
            "info",
            `<hint name="h"><p>x</p></hint>
<conditionalContent><case condition="$h.open"><p>open</p></case><else><numberList name="e">0 5 2</numberList><binCounts bins="$e">1</binCounts></else></conditionalContent>`,
        ],
        [
            "in a repeat over literals",
            "doenet-w0141",
            "warning",
            `<repeat name="r" for="1" valueName="v"><numberList name="e">0 5 2</numberList></repeat>
<binCounts bins="$r[1].e">1</binCounts>`,
        ],
        [
            "in an option of a select",
            "doenet-w0141",
            "info",
            `<select name="s"><option><numberList name="edges">0 5 2</numberList></option></select>
<binCounts bins="$s.edges">1</binCounts>`,
        ],
        [
            "a random number",
            "doenet-w0141",
            "info",
            `<selectRandomNumbers name="r" from="0" to="1"/>
<binCounts bins="5 $r">1</binCounts>`,
        ],
    ]);
});

describe("An index into a value, by whether the value can change", () => {
    check([
        [
            "a literal math",
            "doenet-w0100",
            "warning",
            `<math name="m">5</math>
<p>$m[2]</p>`,
        ],
        [
            "a math an input is bound to",
            "doenet-w0100",
            "info",
            `<math name="m">5</math>
<mathInput bindValueTo="$m"/>
<p>$m[2]</p>`,
        ],
        [
            "a math in a point a reader drags",
            "doenet-w0100",
            "info",
            `<math name="m">5</math>
<graph><point>($m, 1)</point></graph>
<p>$m[2]</p>`,
        ],
        [
            "a math in a fixed point",
            "doenet-w0100",
            "warning",
            `<math name="m">5</math>
<graph><point fixed>($m, 1)</point></graph>
<p>$m[2]</p>`,
        ],
        [
            "an index from a literal number",
            "doenet-w0144",
            "warning",
            `<mathList name="l">x y</mathList><number name="i">1</number>
<chart type="bar">4 $l[$i]</chart>`,
        ],
        [
            "an index from an input",
            "doenet-w0144",
            "info",
            `<mathList name="l">x y</mathList><mathInput name="i" prefill="1"/>
<chart type="bar">4 $l[$i]</chart>`,
        ],
    ]);
});

describe("The children a check reads (childGroups)", () => {
    check([
        [
            "data through a reference to literals",
            "doenet-w0144",
            "warning",
            `<numberList name="d">4 7</numberList>
<math name="x">x</math>
<chart type="bar">$d $x</chart>`,
        ],
        [
            "data from an input",
            "doenet-w0144",
            "info",
            `<mathInput name="m" prefill="x"/>
<chart type="bar">4 $m</chart>`,
        ],
        [
            "data from a text input, read through an adapter",
            "doenet-w0144",
            "info",
            `<textInput name="t" prefill="a"/>
<chart type="bar">4 $t</chart>`,
        ],
        [
            "data from a text written as a literal, read through an adapter",
            "doenet-w0144",
            "warning",
            `<text name="t">a</text>
<chart type="bar">4 $t</chart>`,
        ],
        [
            "a title from a reference",
            "doenet-w0144",
            "warning",
            `<text name="t">T</text>
<chart type="bar"><title>$t</title>4 x</chart>`,
        ],
        [
            "a series' label from an input",
            "doenet-w0144",
            "warning",
            `<textInput name="t"/>
<chart type="bar"><series><label>$t</label>4 x</series></chart>`,
        ],
        [
            "a series' style from a reference to a literal",
            "doenet-w0144",
            "warning",
            `<number name="n">2</number>
<chart type="bar"><series styleNumber="$n">4 x</series></chart>`,
        ],
        // A style attribute of a value child is not part of the value
        // (#2506)
        [
            "a series' style from an input",
            "doenet-w0144",
            "warning",
            `<mathInput name="n" prefill="2"/>
<chart type="bar"><series styleNumber="$n">4 x</series></chart>`,
        ],
    ]);
});

describe("A copy is decided as its source is", () => {
    const cases: [string, string, string[], string][] = [
        [
            "a copy of a check whose attribute is from an input",
            "doenet-w0141",
            ["info", "info"],
            `<mathInput name="n" prefill="-1"/><binCounts name="b" bins="0 $n 2">1</binCounts>$b`,
        ],
        [
            "an extend of an extend of such a check",
            "doenet-w0141",
            ["info", "info", "info"],
            `<mathInput name="n" prefill="-1"/><binCounts name="b" bins="0 $n 2">1</binCounts>
<binCounts name="b2" extend="$b"/>$b2`,
        ],
        [
            "a copy of a group, read through the copy's own reference",
            "doenet-w0141",
            ["info", "info"],
            `<group name="g"><numberList name="e">0 5 2</numberList><mathInput bindValueTo="$e[3]"/><binCounts bins="$e">1</binCounts></group>$g`,
        ],
        [
            "a copy of a check whose attribute is a literal",
            "doenet-w0141",
            ["warning", "warning"],
            `<binCounts name="b" bins="0 -1 2">1</binCounts>$b`,
        ],
    ];
    for (const [name, code, expected, doenetML] of cases) {
        it(`${name}: ${expected.join(", ")}`, async () => {
            expect(await levels(doenetML, code)).eqls(expected);
        });
    }
});
