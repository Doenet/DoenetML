import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { besideTypedListTagDeprecations } from "../utils/diagnostics";
import { movePoint, updateMathInputValue, updateValue } from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Leftovers of #2775 and #2780 (Doenet/DoenetML#2794): a function given the
 * wrong number of arguments says so, with the call that gives the right
 * number (LISTS-1.7, DIAGNOSTICS-2.1, DIAGNOSTICS-2.2); a list where one value is read, or a
 * scalar tag of a property of several values, is a mismatch (LISTS-1.7, LISTS-1.3);
 * a group of one list stands for it (LISTS-2.4); a function made from an
 * `<evaluate>` keeps its outputs; and one
 * cause gives one diagnostic (DIAGNOSTICS-2.4).
 */
describe("Functions, lists and their leftovers @group4", async () => {
    async function load(doenetML: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        async function sv(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)].stateValues;
        }
        async function text(name: string) {
            return (await sv(name)).text;
        }
        /** The diagnostics with `code`, as level and message */
        function diagnostics(code: string) {
            return besideTypedListTagDeprecations(
                core.core!.diagnostics as any[],
                doenetML,
            )
                .filter((d: any) => d.code === code)
                .map((d: any) => `${d.type}: ${d.message}`);
        }
        /** The codes of every diagnostic but accessibility ones */
        function codes() {
            return besideTypedListTagDeprecations(
                core.core!.diagnostics as any[],
                doenetML,
            )
                .filter((d: any) => d.type !== "accessibility")
                .map((d: any) => d.code);
        }
        async function type(name: string, latex: string) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        async function click(name: string) {
            await updateValue({
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        }
        return {
            core,
            sv,
            text,
            diagnostics,
            codes,
            type,
            click,
            resolvePathToNodeIdx,
        };
    }

    const F2 = `<function name="f" variables="x y">x+y</function>`;

    it(
        "a function of two variables given a tuple says a tuple is one argument (DIAGNOSTICS-2.1, DIAGNOSTICS-2.2)",
        { tags: principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.2") },
        async () => {
            const { text, diagnostics } = await load(`
    ${F2}
    <point name="P">(2,3)</point>
    <math name="m">(2,3)</math>
    <math name="a">$$f((2,3))</math>
    <math name="b">$$f($P)</math>
    <math name="c">$$f($m)</math>
    <math name="d">$$f(1,2,3)</math>
    <math name="ok">$$f(1,2)</math>
    `);
            expect(await text("a")).eq("＿");
            expect(await text("b")).eq("＿");
            expect(await text("c")).eq("＿");
            expect(await text("d")).eq("＿");
            expect(await text("ok")).eq("3");
            const messages = diagnostics("doenet-w0249");
            expect(messages).toHaveLength(4);
            expect(messages.every((m) => m.startsWith("warning:"))).toBe(true);
            expect(messages[0]).toContain("`$$f(2,3)`");
            expect(messages[1]).toContain("`$$f($P.x, $P.y)`");
            expect(messages[1]).toContain("`$$f($P.xs)`");
            expect(messages[2]).toContain("`$$f($m.list)`");
            expect(messages[3]).toContain("3 arguments");
            expect(messages[3]).toContain("Give it 2 arguments");
        },
    );

    it(
        "a function called with no arguments, or given one it does not take, says so (DIAGNOSTICS-2.1)",
        { tags: principle("DIAGNOSTICS-2.1") },
        async () => {
            const { text, diagnostics } = await load(`
    ${F2}
    <function name="g" variable="x">2x</function>
    <math name="a">$$f()</math>
    <math name="b">$$g()</math>
    <function name="h" numInputs="0">5</function>
    <math name="c">$$h(3)</math>
    `);
            expect(await text("a")).eq("＿");
            // to a function of one input, the empty argument is its blank
            // argument, as in `$$g(＿)`: not a count it doesn't take
            expect(await text("b")).eq("2 ＿");
            const messages = diagnostics("doenet-w0249");
            expect(messages).toHaveLength(2);
            expect(messages[0]).toContain(
                "`$$f()` gives the function 0 arguments, and it takes 2",
            );
            expect(await text("c")).eq("＿");
            expect(messages[1]).toContain("Give it no arguments.");
        },
    );

    it(
        "an evaluate of a function of two variables: written input is a warning, a mathInput's an info (DIAGNOSTICS-2.2)",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { text, diagnostics, type } = await load(`
    ${F2}
    <evaluate name="e1" function="$f" input="(2,3)"/>
    <mathInput name="mi" prefill="(2,3)"/>
    <evaluate name="e2" function="$f" input="$mi"/>
    <evaluate name="e3" function="$f" input="2 3"/>
    `);
            expect(await text("e1")).eq("＿");
            expect(await text("e2")).eq("＿");
            expect(await text("e3")).eq("5");
            expect(
                diagnostics("doenet-w0249").map((m) => m.split(":")[0]),
            ).toEqual(["warning", "info"]);
            expect(diagnostics("doenet-w0249")[0]).toContain(
                "A tuple is one input",
            );

            await type("mi", "2");
            expect(await text("e2")).eq("＿");
            await type("mi", "(2,3)");
            expect(await text("e2")).eq("＿");
        },
    );

    it(
        "a function whose variables are a reference counts them as given (DIAGNOSTICS-2.2)",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { text, diagnostics } = await load(`
    <text name="v">x</text>
    <function name="f" variables="$v">x+y</function>
    <math name="a">$$f(2, 3)</math>
    <mathInput name="vi" prefill="x"/>
    <function name="g" variables="$vi">2x</function>
    <math name="b">$$g(2, 3)</math>
    `);
            expect(await text("a")).eq("＿");
            expect(await text("b")).eq("＿");
            expect(
                diagnostics("doenet-w0249").map((m) => m.split(":")[0]),
            ).toEqual(["warning", "info"]);
        },
    );

    it(
        "a function whose variables are not variables gives only that warning, not a count (DIAGNOSTICS-2.4)",
        { tags: principle("DIAGNOSTICS-2.4") },
        async () => {
            const { text, codes } = await load(`
    <text name="v">x y</text>
    <function name="f" variables="$v">x+y</function>
    <math name="a">$$f(1, 2)</math>
    <math name="b">$$f(1)</math>
    `);
            expect(await text("a")).eq("＿");
            expect(codes()).toEqual(["doenet-w0017"]);
        },
    );

    it(
        "an argument count in a graph is a warning: a drag changes the values, not how many (DIAGNOSTICS-2.2)",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { diagnostics } = await load(`
    ${F2}
    <graph>
      <point name="Q">($$f(1), 2)</point>
      <point name="P">(1,2)</point>
      <point name="A">(1,2)</point>
      <point name="B">(3,4)</point>
      <function name="g" through="$A $B"/>
      <circle name="ci" center="(1,2)"/>
      <circle name="cm" center="$mc"/>
    </graph>
    <math name="a">$$f($P)</math>
    <math name="b">$$f($P.x)</math>
    <math name="c">$$g(1, 2)</math>
    <mathInput name="n" prefill="2"/>
    <function name="h" numInputs="$n">x+y</function>
    <math name="d">$$h(1)</math>
    <math name="e">$$f($ci.center)</math>
    <mathInput name="mc" prefill="(1,2)"/>
    <math name="k">$$f($cm.center)</math>
    `);
            // a circle's center has two coordinates however it is dragged.
            // One from a mathInput has two as well, but the level asks
            // whether any value attribute comes from a value, so it is
            // still an info (conservative; see the PR's "Found, not fixed")
            expect(
                diagnostics("doenet-w0249").map((m) => m.split(":")[0]),
            ).toEqual([
                "warning",
                "warning",
                "warning",
                "warning",
                "info",
                "warning",
                "info",
            ]);
        },
    );

    it(
        "an updateValue giving a point from a circle's center another dimension is a warning: a drag moves the center, not its dimension (DIAGNOSTICS-2.2)",
        { tags: principle("DIAGNOSTICS-2.2") },
        async () => {
            const { sv, diagnostics, click } = await load(`
    <mathInput name="mc" prefill="(1,2)"/>
    <graph>
      <circle name="ci" center="(1,2)"/>
      <circle name="cm" center="$mc"/>
    </graph>
    <point name="Q" coords="$ci.center"/>
    <point name="R" coords="$cm.center"/>
    <updateValue name="uQ" target="$Q" newValue="(4,5,6)"/>
    <updateValue name="uR" target="$R" newValue="(4,5,6)"/>
    `);
            await click("uQ");
            await click("uR");
            expect((await sv("Q")).numDimensions).eq(2);
            expect(
                diagnostics("doenet-w0223").map((m) => m.split(":")[0]),
            ).toEqual(["warning", "info"]);
        },
    );

    it(
        "a function of no inputs given no arguments is its value, as its message suggests (DIAGNOSTICS-2.1)",
        { tags: principle("DIAGNOSTICS-2.1") },
        async () => {
            const { text, diagnostics } = await load(`
    <function name="h" numInputs="0">5</function>
    <function name="hn" numInputs="0" symbolic="false">5</function>
    <math name="a">$$h()</math>
    <math name="b">$$hn()</math>
    <math name="c">$$h(1)</math>
    `);
            expect(await text("a")).eq("5");
            expect(await text("b")).eq("5");
            expect(await text("c")).eq("＿");
            expect(diagnostics("doenet-w0249")).toHaveLength(1);
            expect(diagnostics("doenet-w0249")[0]).toContain(
                "Give it no arguments.",
            );
        },
    );

    it(
        "a vector given as one argument suggests its entries and the list of them, `$v.xs`, as for a point (DIAGNOSTICS-2.1, PROPERTIES-1.1)",
        { tags: principle("DIAGNOSTICS-2.1", "PROPERTIES-1.1") },
        async () => {
            const { diagnostics } = await load(`
    ${F2}
    <function name="f4" variables="a b c d">a+b+c+d</function>
    <vector name="v">(1,2)</vector>
    <vector name="v4">(1,2,3,4)</vector>
    <math name="a">$$f($v)</math>
    <math name="b">$$f4($v4)</math>
    `);
            expect(diagnostics("doenet-w0249")).toEqual([
                "warning: `$$f($v)` gives the function 1 argument, and it takes 2, so it is a blank. A tuple is one argument. To give its entries as the arguments, write them separately, as in `$$f($v.x, $v.y)`, or give a list of them, as in `$$f($v.xs)`.",
                "warning: `$$f4($v4)` gives the function 1 argument, and it takes 4, so it is a blank. A tuple is one argument. To give its entries as the arguments, write them separately, as in `$$f4($v4[1], $v4[2], $v4[3], $v4[4])`, or give a list of them, as in `$$f4($v4.xs)`.",
            ]);
        },
    );

    it(
        "a property holding a tuple given as one argument is told how many to give, not names after it (DIAGNOSTICS-2.1)",
        { tags: principle("DIAGNOSTICS-2.1") },
        async () => {
            const { diagnostics } = await load(`
    ${F2}
    <point name="P">(2,3)</point>
    <math name="a">$$f($P.coords)</math>
    `);
            const messages = diagnostics("doenet-w0249");
            expect(messages).toHaveLength(1);
            // `$P.coords.x` names nothing
            expect(messages[0]).not.toContain("$P.coords.x");
            expect(messages[0]).toContain(
                "Give it 2 arguments, separated by commas, or a list of 2 items.",
            );
        },
    );

    it(
        "a setting after a list a property makes is its owner's (LISTS-2.3)",
        { tags: principle("LISTS-2.3") },
        async () => {
            const { text, diagnostics } = await load(`
    <point name="P">(1,2)</point>
    <polygon name="poly" vertices="(0,0) (1,0) (0,1)"/>
    <p name="p">$P.xs.hide</p>
    <p name="q">$poly.vertices.fixed</p>
    <p name="n">$P.xs.numItems</p>
    `);
            expect(await text("n")).eq("2");
            const messages = diagnostics("doenet-w0200");
            expect(messages).toHaveLength(2);
            expect(messages[0]).toContain("`<point>`'s");
            expect(messages[0]).toContain("Write `$P.hide`");
            expect(messages[1]).toContain("Write `$poly.fixed`");
        },
    );

    it(
        "a function of a function of a tuple loads (DIAGNOSTICS-2.5)",
        { tags: principle("DIAGNOSTICS-2.5") },
        async () => {
            const { text, diagnostics } = await load(`
    <function name="f2" variables="x y">x+y</function>
    <function name="g" variables="x y">$$f2((x, y))</function>
    <p name="p">$$g(1,2)</p>
    `);
            expect(await text("p")).eq("＿");
            expect(diagnostics("doenet-w0249")).toHaveLength(1);
        },
    );

    it(
        "a list where one value is read is a mismatch (LISTS-1.3)",
        { tags: principle("LISTS-1.3") },
        async () => {
            const { diagnostics } = await load(`
    <mathList name="l">1 2</mathList>
    <point name="P">$l</point>
    <vector name="V">$l</vector>
    <point name="Q" coords="$l"/>
    <group name="g"><mathList>1 2</mathList></group>
    <math name="m">$g</math>
    <group name="g2"><repeat for="1 2" valueName="v">$v</repeat></group>
    <math name="m2">$g2</math>
    <group name="g3"><math>5</math></group>
    <math name="m3">$g3+1</math>
    `);
            expect(diagnostics("doenet-w0203")).toHaveLength(5);
        },
    );

    it(
        "a group of one list stands for it as an argument (LISTS-2.4)",
        { tags: principle("LISTS-2.4") },
        async () => {
            const { text, diagnostics } = await load(`
    <function name="f" variables="x y">10x+y</function>
    <mathList name="ml">1 2</mathList>
    <group name="g"><mathList>1 2</mathList></group>
    <group name="gr">$ml</group>
    <group name="gn"><group><mathList>1 2</mathList></group></group>
    <math name="a">$$f($g)</math>
    <math name="b">$$f($ml)</math>
    <math name="c">$$f($gr)</math>
    <math name="d">$$f($gn)</math>
    `);
            expect(await text("a")).eq("12");
            expect(await text("b")).eq("12");
            expect(await text("c")).eq("12");
            expect(await text("d")).eq("12");
            expect(diagnostics("doenet-w0249")).toHaveLength(0);
        },
    );

    it(
        "a scalar tag of a property holding several or none is an error at load (LISTS-1.3, DIAGNOSTICS-1.1)",
        { tags: principle("LISTS-1.3", "DIAGNOSTICS-1.1") },
        async () => {
            const { diagnostics } = await load(`
    <function name="f" variables="x y" domain="(0,1) (0,2)">x+y</function>
    <interval name="i" extend="$f.domain"/>
    <function name="g" variables="x" domain="(0,1)">x</function>
    <interval name="i2" extend="$g.domain"/>
    <triangle name="t" vertices="(0,0) (1,0) (0,1)"/>
    <point name="p" extend="$t.vertices"/>
    <polygon name="poly"/>
    <point name="p0" extend="$poly.vertices"/>
    `);
            const messages = diagnostics("doenet-e0064");
            expect(messages).toHaveLength(3);
            expect(messages[2]).toContain("poly");
        },
    );

    it(
        "an empty composite written in a math is left out (PLACEMENT-1.1)",
        { tags: principle("PLACEMENT-1.1") },
        async () => {
            const { text } = await load(`
    <math name="m">{<sort/>, 7}</math>
    `);
            expect(await text("m")).eq("{7}");
        },
    );

    it(
        "numOutputs 1 of a function from an evaluate agrees with one written as a tuple; with no numOutputs, the numeric route has the whole tuple",
        { tags: ["math"] },
        async () => {
            const { text } = await load(`
    <function name="v" variables="x">(2x, 2)</function>
    <function name="g" numOutputs="1"><evaluate function="$v" input="x"/></function>
    <math name="m">$$g(3)</math>
    <function name="h" numOutputs="1">(2x,2)</function>
    <math name="m2">$$h(3)</math>
    <function name="k" symbolic="false"><evaluate function="$v" input="x"/></function>
    <math name="m4">$$k(3)</math>
    `);
            expect(await text("m")).eq("6");
            expect(await text("m2")).eq("6");
            expect(await text("m4")).eq("(6, 2)");
        },
    );

    it(
        "an extend of a sort in a case is read through to its items (CHOICES-1.5)",
        { tags: principle("CHOICES-1.5") },
        async () => {
            const { codes } = await load(`
    <sort name="s"><math>3</math><math>1</math></sort>
    <booleanInput name="b"/>
    <conditionalContent name="cc">
      <case condition="$b"><sort name="x" extend="$s"/></case>
      <else><textList name="x">a b</textList></else>
    </conditionalContent>
    <p name="p">$cc.x</p>
    <conditionalContent name="cc2">
      <case condition="$b"><sort name="y" extend="$s"/></case>
      <else><mathList name="y">5 6</mathList></else>
    </conditionalContent>
    <p name="p2">$cc2.y</p>
    `);
            expect(codes()).toEqual(["doenet-e0094"]);
        },
    );

    it(
        "a branch whose repeat is in error is not compared again (DIAGNOSTICS-2.4, CHOICES-1.5)",
        { tags: principle("DIAGNOSTICS-2.4", "CHOICES-1.5") },
        async () => {
            const { codes } = await load(`
    <booleanInput name="b"/>
    <conditionalContent name="cc">
      <case condition="$b"><repeat name="r" for="" valueName="v">$v</repeat></case>
      <else><repeat name="r" for="1 2" valueName="v">$v</repeat></else>
    </conditionalContent>
    <p name="p">$cc.r</p>
    `);
            expect(codes()).toEqual(["doenet-e0072"]);
        },
    );

    it(
        "a repeat of a property list in a case is compared by its items (CHOICES-1.5)",
        { tags: principle("CHOICES-1.5") },
        async () => {
            const { codes } = await load(`
    <point name="P">(1,2)</point>
    <booleanInput name="b"/>
    <conditionalContent name="cc">
      <case condition="$b"><repeat name="x" for="1 2">$P.xs</repeat></case>
      <else><textList name="x">a b</textList></else>
    </conditionalContent>
    <p name="p">$cc.x</p>
    `);
            expect(codes()).toEqual(["doenet-e0094"]);
        },
    );

    it(
        "a reference in an attribute the tag doesn't have gives only the attribute's error (DIAGNOSTICS-2.4)",
        { tags: principle("DIAGNOSTICS-2.4") },
        async () => {
            const { codes } = await load(`
    <math name="m" foo="$nothere">x</math>
    `);
            expect(codes()).toEqual(["doenet-e0004"]);
        },
    );

    it(
        "a derivative whose variables drop some of its function's says so where it is written (DIAGNOSTICS-2.1, DIAGNOSTICS-2.2, DIAGNOSTICS-2.4)",
        {
            tags: principle(
                "DIAGNOSTICS-2.1",
                "DIAGNOSTICS-2.2",
                "DIAGNOSTICS-2.4",
            ),
        },
        async () => {
            const { sv, text, diagnostics } = await load(`
    <function name="f" variables="a b">a^2 b</function>
    <derivative name="d" variable="a">$f</derivative>
    <math name="v">$$d(1,2)</math>
    <p name="p">$d</p>
    `);
            // `variable` replaces the function's variables (kept, as
            // `functionoperators.test.ts` pins), so `d` takes one input
            expect((await sv("d")).numInputs).eq(1);
            expect(await text("v")).eq("＿");
            // once at the derivative, not again at its copies; the call is
            // a cause of its own (`w0249`)
            expect(diagnostics("doenet-w0251")).toEqual([
                'warning: `variable="a"` makes this derivative a function of `a` alone, dropping `b`. To differentiate with respect to `a` and keep `b`, write `derivVariable="a"` instead.',
            ]);
            expect(diagnostics("doenet-w0249")).toHaveLength(1);
        },
    );

    it(
        "a derivative's variables give no warning for a formula, a renaming or a reordering, and an info from a value (DIAGNOSTICS-2.1, DIAGNOSTICS-2.2)",
        { tags: principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.2") },
        async () => {
            const { diagnostics } = await load(`
    <function name="f" variables="x y z">x y z</function>
    <function name="g">sin(x)</function>
    <derivative name="formula" variables="t">x cos(t)</derivative>
    <derivative name="renamed" variables="q">$g</derivative>
    <derivative name="reordered" variables="z y x">$f</derivative>
    <derivative name="more" variables="x y z w">$f</derivative>
    <derivative name="dv" derivVariable="x">$f</derivative>
    <derivative name="dropped" derivVariables="x y" variables="z">$f</derivative>
    <mathInput name="mi" prefill="x"/>
    <derivative name="fromInput" variable="$mi">$f</derivative>
    `);
            expect(diagnostics("doenet-w0251")).toEqual([
                'warning: `variables="z"` makes this derivative a function of `z` alone, dropping `x` and `y`. To keep `x` and `y`, leave out `variables`.',
                'info: `variable="$mi"` makes this derivative a function of `x` alone, dropping `y` and `z`. To differentiate with respect to `x` and keep `y` and `z`, write `derivVariable="x"` instead.',
            ]);
        },
    );

    it(
        "a collect with no componentType says so at the collect, and nothing below defers to it (DIAGNOSTICS-2.1, DIAGNOSTICS-2.4)",
        { tags: principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.4") },
        async () => {
            const { text, diagnostics, codes } = await load(`
    <group name="g"><math>1</math><math>2</math></group>
    <collect name="c" from="$g"/>
    <p name="p">$c</p>
    <list name="l">$c</list>
    <booleanInput name="b"/>
    <conditionalContent name="cc">
      <case condition="$b"><collect name="x" from="$g"/></case>
      <else><mathList name="x">1</mathList></else>
    </conditionalContent>
    <p name="q">$cc.x</p>
    <answer><mathInput/><award>$c</award></answer>
    <section name="s"><p>a</p><text>b</text></section>
    <collect name="c2" from="$s"/>
    <collect name="c3" componentType="point" from="$s"/>
    <collect name="c4" extend="$c"/>
    `);
            expect(await text("p")).eq("");
            // the tag of what `from` holds, else an example (`point`)
            expect(diagnostics("doenet-w0252")).toEqual([
                'warning: This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.',
                'warning: This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.',
                'warning: This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="point"`.',
            ]);
            // not `w0213` (the list), `w0224` (the case), `w0221` (the
            // answer)
            expect(codes().filter((code) => code !== "doenet-w0252")).toEqual(
                [],
            );
        },
    );

    it(
        "a copy of such a derivative reports nothing more (DIAGNOSTICS-2.4)",
        { tags: principle("DIAGNOSTICS-2.4") },
        async () => {
            const { diagnostics } = await load(`
    <function name="f" variables="a b">a^2 b</function>
    <derivative name="d" variable="a">$f</derivative>
    <derivative name="e1" copy="$d"/>
    <derivative name="e2" extend="$d"/>
    <p>$d</p>
    `);
            expect(diagnostics("doenet-w0251")).toHaveLength(1);
        },
    );

    it(
        "a derivative's variable the function doesn't have still suggests derivVariable (DIAGNOSTICS-2.3)",
        { tags: principle("DIAGNOSTICS-2.3") },
        async () => {
            // leaving out `variable` would differentiate with respect to
            // `x`, not `z`
            const { diagnostics } = await load(`
    <function name="f" variables="x y">x^2 y</function>
    <derivative name="d" variable="z">$f</derivative>
    `);
            expect(diagnostics("doenet-w0251")).toEqual([
                'warning: `variable="z"` makes this derivative a function of `z` alone, dropping `x` and `y`. To differentiate with respect to `z` and keep `x` and `y`, write `derivVariable="z"` instead.',
            ]);
        },
    );

    it(
        "a blank variable is not named: no message for it (DIAGNOSTICS-2.3, DIAGNOSTICS-2.4)",
        { tags: principle("DIAGNOSTICS-2.3", "DIAGNOSTICS-2.4") },
        async () => {
            const { diagnostics, type } = await load(`
    <function name="f" variables="a b">a^2 b</function>
    <mathInput name="mi" prefill="a"/>
    <derivative name="d" variables="$mi">$f</derivative>
    `);
            expect(diagnostics("doenet-w0251")).toEqual([
                'info: `variables="$mi"` makes this derivative a function of `a` alone, dropping `b`. To differentiate with respect to `a` and keep `b`, write `derivVariable="a"` instead.',
            ]);
            // emptied, the variable is a blank, which `doenet-w0017` reports
            await type("mi", "");
            expect(diagnostics("doenet-w0251")).toEqual([]);
            expect(diagnostics("doenet-w0017")).toHaveLength(1);
        },
    );

    it(
        "a collect from a repeat suggests the tag of its template (DIAGNOSTICS-2.1)",
        { tags: principle("DIAGNOSTICS-2.1") },
        async () => {
            const { diagnostics } = await load(`
    <repeat name="rr" for="1 2" valueName="v"><math>$v</math></repeat>
    <collect name="c" from="$rr"/>
    `);
            expect(diagnostics("doenet-w0252")).toEqual([
                'warning: This `<collect>` has no `componentType`, so it collects nothing. Write which components to collect, such as `componentType="math"`.',
            ]);
        },
    );

    it(
        "a copy or extend that writes its own variables is warned at its tag (DIAGNOSTICS-2.1, DIAGNOSTICS-2.4)",
        { tags: principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.4") },
        async () => {
            const { sv, core, diagnostics } = await load(`
    <function name="f" variables="a b">a^2 b</function>
    <derivative name="d">$f</derivative>
    <derivative name="e" copy="$d" variable="b"/>
    <derivative name="g" extend="$d" variable="a"/>
    <p>$e $g</p>
    `);
            expect((await sv("e")).numInputs).eq(1);
            expect((await sv("g")).numInputs).eq(1);
            // once each, at the copy's and the extend's tags (lines 4, 5),
            // not at `d`, which writes none, nor at `$e`, `$g`
            expect(diagnostics("doenet-w0251")).toEqual([
                'warning: `variable="b"` makes this derivative a function of `b` alone, dropping `a`. To differentiate with respect to `b` and keep `a`, write `derivVariable="b"` instead.',
                'warning: `variable="a"` makes this derivative a function of `a` alone, dropping `b`. To differentiate with respect to `a` and keep `b`, write `derivVariable="a"` instead.',
            ]);
            expect(
                core
                    .core!.diagnostics.filter(
                        (d: any) => d.code === "doenet-w0251",
                    )
                    .map((d: any) => d.position?.start.line),
            ).toEqual([4, 5]);
        },
    );

    it(
        "a copy or extend that writes its variables in another letter case is warned too (DIAGNOSTICS-2.1, DIAGNOSTICS-2.3)",
        { tags: principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.3") },
        async () => {
            const { sv, diagnostics } = await load(`
    <function name="f" variables="a b">a^2 b</function>
    <derivative name="d">$f</derivative>
    <derivative name="e" copy="$d" Variable="b"/>
    <derivative name="g" extend="$d" VARIABLES="a"/>
    `);
            expect((await sv("e")).numInputs).eq(1);
            expect((await sv("g")).numInputs).eq(1);
            // the message quotes the attribute as written
            expect(diagnostics("doenet-w0251")).toEqual([
                'warning: `Variable="b"` makes this derivative a function of `b` alone, dropping `a`. To differentiate with respect to `b` and keep `a`, write `derivVariable="b"` instead.',
                'warning: `VARIABLES="a"` makes this derivative a function of `a` alone, dropping `b`. To differentiate with respect to `a` and keep `b`, write `derivVariable="a"` instead.',
            ]);
        },
    );

    describe("a vector's `xs`: its displacement's entries as a list (PROPERTIES-2.1)", () => {
        it(
            "`$v.xs` of a vector given by displacement, head and tail, xs, and in 3D is its displacement's entries (PROPERTIES-1.1, LISTS-2.3)",
            {
                tags: principle(
                    "PROPERTIES-1.1",
                    "PROPERTIES-2.1",
                    "LISTS-2.3",
                ),
            },
            async () => {
                const { text, codes } = await load(`
    <vector name="vd" displacement="(3,4)"/>
    <vector name="vh" head="(5,7)" tail="(1,2)"/>
    <vector name="vx" xs="6 -1"/>
    <vector name="v3">(1,2,3)</vector>
    <p name="pd">$vd.xs</p>
    <p name="ph">$vh.xs</p>
    <p name="px">$vx.xs</p>
    <p name="p3">$v3.xs</p>
    <p name="unchanged">$vh.x, $vh.x1, $vh.y, $vh.displacement, $vh[1]</p>
    `);
                expect(await text("pd")).eq("3, 4");
                expect(await text("ph")).eq("4, 5");
                expect(await text("px")).eq("6, -1");
                expect(await text("p3")).eq("1, 2, 3");
                expect(await text("unchanged")).eq("4, 4, 5, (4, 5), 4");
                expect(codes()).toEqual([]);
            },
        );

        it(
            "`$v.xs` adds no numbered names of its own: an entry is `$v.xs[1]` (NAMES-1.3, DIAGNOSTICS-2.1)",
            { tags: [...principle("NAMES-1.3", "DIAGNOSTICS-2.1"), "changed"] },
            async () => {
                const { text, codes } = await load(`
    <vector name="v" displacement="(3,4)"/>
    <p name="p1">$v.xsEntry1</p>
    <p name="p3">$v.xs[1]</p>
    `);
                // the entries' internal names (`__xsEntry`) are not
                // numbered names for authors, as `$v.x1` and `$P.x1` are: a
                // property a `<vector>` doesn't have, the error at load (DIAGNOSTICS-2.7)
                expect(await text("p1")).eq("");
                expect(await text("p3")).eq("3");
                expect(codes()).toEqual(["doenet-e0106"]);
            },
        );

        it(
            "`$v.xs` is a list of maths: `$$f($v.xs)` gives a function its entries, a mathList extends it, and `$v.xs[2]` is one (PROPERTIES-1.1, LISTS-2.3)",
            { tags: [...principle("PROPERTIES-1.1", "LISTS-2.3"), "internal"] },
            async () => {
                const doenetML = `
    ${F2}
    <vector name="v" head="(5,7)" tail="(1,2)"/>
    <math name="a">$$f($v.xs)</math>
    <mathList name="ml" extend="$v.xs"/>
    <math name="second">$v.xs[2]</math>
    <math name="d" extend="$v.xs[1]" displayDigits="2"/>
    `;
                const { core, text, sv, codes } = await load(doenetML);
                expect(await text("a")).eq("9");
                expect((await sv("ml")).maths.map((m: any) => m.tree)).toEqual([
                    4, 5,
                ]);
                expect(await text("second")).eq("5");
                expect(await text("d")).eq("4");
                expect(codes()).toEqual([]);
                // the deprecation of the typed list tag is checked apart
                expect(
                    besideTypedListTagDeprecations(
                        core.core!.diagnostics as any[],
                        doenetML,
                    ),
                ).toHaveLength(0);
            },
        );

        it(
            "a write to `$v.xs` goes to the displacement: an updateValue, a mathInput through a mathList, a drag of a point made from its items (PROPERTIES-1.1, LISTS-2.3)",
            { tags: principle("PROPERTIES-1.1", "LISTS-2.3") },
            async () => {
                const {
                    core,
                    sv,
                    text,
                    click,
                    type,
                    diagnostics,
                    resolvePathToNodeIdx,
                } = await load(`
    <graph>
      <vector name="v" displacement="(1,2)"/>
      <vector name="w" head="(5,7)" tail="(1,2)"/>
      <point name="P" x="$w.xs[1]" y="$w.xs[2]"/>
    </graph>
    <updateValue name="u" target="$v.xs" newValue="(3,4)"/>
    <updateValue name="u2" target="$v.xs" newValue="3 4"/>
    <mathList name="ml" extend="$v.xs"/>
    <mathInput name="mi" bindValueTo="$ml[2]"/>
    <p name="vx">$v.xs</p>
    `);
                await click("u");
                expect(await text("vx")).eq("3, 4");
                expect(
                    (await sv("v")).displacement.map((m: any) => m.tree),
                ).toEqual([3, 4]);
                // as for a point's `xs`, `newValue` is one math: `3 4` is
                // one coordinate, which the action refuses (`$P.xs` too)
                await click("u2");
                expect(await text("vx")).eq("3, 4");
                expect(diagnostics("doenet-w0223")).toEqual([
                    "warning: This `<updateValue>` can't set `$v.xs`: it has 2 coordinates, and the new value has 1. An action doesn't change the dimension of a point, vector or other graphical object: give the new value 2 coordinates.",
                ]);

                await type("mi", "9");
                expect(await text("vx")).eq("3, 9");
                expect(
                    (await sv("v")).displacement.map((m: any) => m.tree),
                ).toEqual([3, 9]);

                // a vector from head and tail moves its head, as for `$w.x`
                await movePoint({
                    componentIdx: await resolvePathToNodeIdx("P"),
                    x: 6,
                    y: 1,
                    core,
                });
                expect(
                    (await sv("w")).displacement.map((m: any) => m.tree),
                ).toEqual([6, 1]);
                expect((await sv("w")).head.map((m: any) => m.tree)).toEqual([
                    7, 3,
                ]);
                expect((await sv("w")).tail.map((m: any) => m.tree)).toEqual([
                    1, 2,
                ]);
            },
        );
    });
});
