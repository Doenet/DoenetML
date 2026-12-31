import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore } from "../utils/test-core";
import {
    besideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import {
    triggerActions,
    updateMathInputValue,
    updateTextInputValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * The leftovers of #2672 (#2677, PR 68 of #2509): stand-ins read through
 * composites (REFERENCES-2.2), a number made from a text in content (REFERENCES-2.2, VALUES-1.2),
 * writing back through an angle and a number made from a text (INTERACTION-1.1), the
 * diagnostics of an extend given children (REFERENCES-1.9, DIAGNOSTICS-2.1), an unlinked copy of
 * a text as a number, children written on a copy of a value or an object
 * (COPIES-1.10), and an angle made from a text (REFERENCES-2.2, in
 * `value_pairs.test.ts`).
 */
async function load(doenetML: string) {
    let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
        doenetML,
    });

    /** Every diagnostic, as `code: message`, errors first. */
    function diagnostics() {
        const all = getDiagnosticsByType(core);
        // the deprecation of each typed list tag written is checked apart
        return besideTypedListTagDeprecations(
            [...all.errors, ...all.warnings, ...all.infos],
            doenetML,
        ).map((d: any) => `${d.code}: ${d.message}`);
    }

    /** The codes of every diagnostic, errors first. */
    function codes() {
        const all = getDiagnosticsByType(core);
        // the deprecation of each typed list tag written is checked apart
        return besideTypedListTagDeprecations(
            [...all.errors, ...all.warnings, ...all.infos],
            doenetML,
        ).map((d: any) => d.code);
    }

    async function stateValue(name: string, variable: string) {
        const stateVariables = await core.returnAllStateVariables(false, true);
        return stateVariables[await resolvePathToNodeIdx(name)].stateValues[
            variable
        ];
    }

    async function text(name: string) {
        return await stateValue(name, "text");
    }

    async function setText(name: string, text: string) {
        await updateTextInputValue({
            text,
            componentIdx: await resolvePathToNodeIdx(name),
            core,
        });
    }

    async function setMath(name: string, latex: string) {
        await updateMathInputValue({
            latex,
            componentIdx: await resolvePathToNodeIdx(name),
            core,
        });
    }

    async function reload() {
        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        }));
    }

    return {
        diagnostics,
        codes,
        stateValue,
        text,
        setText,
        setMath,
        reload,
        core: () => core,
        resolvePathToNodeIdx: (name: string) => resolvePathToNodeIdx(name),
    };
}

const LINE = `<line through="(0,0) (1,2)"/>`;

describe("A stand-in is judged through a composite (REFERENCES-2.2, #2677 item 1) @group4", () => {
    const throughComposites: [string, string, string][] = [
        [
            "a <conditionalContent>",
            `<conditionalContent name="x"><case condition="true">${LINE}</case></conditionalContent>`,
            "$x",
        ],
        [
            "a <conditionalContent> showing a reference",
            `<line name="l" through="(0,0) (1,2)"/><conditionalContent name="x"><case condition="true">$l</case></conditionalContent>`,
            "$x",
        ],
        ["a <group>", `<group name="x">${LINE}</group>`, "$x"],
        [
            "a <select>",
            `<select name="x"><option>${LINE}</option></select>`,
            "$x",
        ],
        [
            "an iteration",
            `<repeat name="r" for="1 2">${LINE}</repeat>`,
            "$r[1]",
        ],
    ];
    for (const [what, source, reference] of throughComposites) {
        it(
            `<number> of a line through ${what} is a blank with w0203, naming the slope`,
            { tags: ["internal"] },
            async () => {
                const d = await load(
                    `${source}<number name="n">${reference}</number><number name="s">${reference}.slope</number>`,
                );
                const expected = [
                    `doenet-w0203: \`${reference}\` is a \`<line>\`, which is read only as a \`<math>\`, which a \`<number>\` doesn't take, so it is a blank here. To use its slope, write \`${reference}.slope\`.`,
                ];
                expect(d.diagnostics()).eqls(expected);
                expect(await d.stateValue("n", "valueMissing")).eq(true);
                // the form suggested gives what is meant
                expect(await d.stateValue("s", "value")).eq(2);
                await d.reload();
                expect(d.diagnostics()).eqls(expected);
            },
        );
    }

    it(
        "<boolean> of a label through a <conditionalContent> is a text, a blank with w0203, so false (VALUES-1.2, VALUES-1.3)",
        { tags: [...principle("VALUES-1.2"), "changed"] },
        async () => {
            const d = await load(
                `<conditionalContent name="cc"><case condition="true"><label>true</label></case></conditionalContent><boolean name="b">$cc</boolean>`,
            );
            expect(d.diagnostics()).eqls([
                "doenet-w0203: `$cc` is a text, not true or false, so it is a blank here. To test it, write a comparison such as `$cc = true`.",
            ]);
            // a boolean is never blank (VALUES-1.3)
            expect(await d.stateValue("b", "value")).eq(false);
        },
    );

    it("a composite that may show several components is not judged as a stand-in, since a property after it reaches into none", async () => {
        const d = await load(
            `<repeat name="r" for="1 2">${LINE}</repeat><number name="n">$r</number>
<select name="s" numToSelect="2"><option>${LINE}</option><option>${LINE}</option></select><number name="n2">$s</number>
<group name="g"><repeat for="1">${LINE}</repeat></group><number name="n3">$g</number>`,
        );
        expect(d.diagnostics()).eqls([]);
        // the silent `NaN` it was (no one property to suggest)
        expect(await d.stateValue("n", "value")).eqls(NaN);
    });

    it("a composite showing values, or components of several tags, is not judged as a stand-in", async () => {
        const d = await load(
            `<group name="g"><math>2</math></group><number name="n">$g</number>
<group name="g2">${LINE}<math>1</math></group><p>$g2</p>`,
        );
        expect(d.diagnostics()).eqls([]);
        expect(await d.stateValue("n", "value")).eq(2);
    });
});

describe(
    "A text in content (VALUES-1.4, REFERENCES-2.2) @group4",
    { tags: principle("REFERENCES-2.2") },
    () => {
        it(
            "a text in a <group> in a <booleanList> is a blank with w0203, as directly in the list (#2677 item 2)",
            { tags: principle("VALUES-1.2") },
            async () => {
                const message =
                    "doenet-w0203: `$t` is a text, not true or false, so it is a blank here. To test it, write a comparison such as `$t = true`.";
                for (const list of [
                    `<booleanList name="bl">true <group>false $t</group></booleanList>`,
                    `<booleanList name="bl">true false $t</booleanList>`,
                ]) {
                    const d = await load(`<text name="t">true</text>${list}`);
                    expect(d.diagnostics()).eqls([message]);
                }
            },
        );

        it(
            "<number>$t</number> of a text that isn't a number is missing with an info, and follows the text (#2677 item 3)",
            { tags: [...principle("VALUES-1.2"), "internal"] },
            async () => {
                const d = await load(`
<textInput name="ti" prefill="hello"/>
<number name="n">$ti</number>
<number name="n2"><text>abc</text></number>
<number name="n3">$ti + 1</number>
<p name="p">$n</p>
`);
                const info = (value: string) =>
                    `doenet-i0053: This \`<number>\` reads the text “${value}”, which isn't a number, so it is missing until it is.`;
                expect(d.diagnostics()).eqls([info("hello"), info("abc")]);
                expect(await d.stateValue("n", "valueMissing")).eq(true);
                expect(await d.stateValue("n2", "valueMissing")).eq(true);
                expect(await d.text("p")).eq("＿");
                // Several children are one `<math>` (the sugar), which reads the
                // text as math (`hello + 1`): a `NaN` from what is written, as
                // `<number>x + 1</number>` is (VALUES-2.3), not missing.
                expect(await d.stateValue("n3", "value")).eqls(NaN);
                expect(await d.stateValue("n3", "valueMissing")).eq(false);

                await d.reload();
                expect(d.codes()).eqls(["doenet-i0053", "doenet-i0053"]);

                await d.setText("ti", "7");
                expect(d.diagnostics()).eqls([info("abc")]);
                expect(await d.stateValue("n", "value")).eq(7);
                expect(await d.stateValue("n", "valueMissing")).eq(false);
                expect(await d.stateValue("n3", "value")).eq(8);
            },
        );

        it(
            "a number written as a number, or not, is unchanged",
            { tags: ["internal"] },
            async () => {
                const d = await load(`
<text name="t">5</text>
<number name="n">$t</number>
<number name="x">x</number>
<number name="c" convertBoolean>$t = 5</number>
`);
                expect(d.diagnostics()).eqls([]);
                expect(await d.stateValue("n", "value")).eq(5);
                // a NaN from what is written stays NaN, not missing (VALUES-2.3)
                expect(await d.stateValue("x", "value")).eqls(NaN);
                expect(await d.stateValue("x", "valueMissing")).eq(false);
                expect(await d.stateValue("c", "value")).eq(1);
            },
        );
    },
);

describe("What stands in as more than a text is not one (REFERENCES-2.2, #2677 item 4) @group4", () => {
    for (const [what, source, tag] of [
        ["an <ion>", `<ion name="x" symbol="Cl"/>`, "ion"],
        ["an <m>", `<m name="x">x</m>`, "m"],
    ]) {
        it(
            `<boolean> of ${what} is a blank naming what it is read as, suggesting no comparison, so false (VALUES-1.2, VALUES-1.3)`,
            { tags: [...principle("VALUES-1.2"), "changed"] },
            async () => {
                const d = await load(`${source}<boolean name="b">$x</boolean>`);
                expect(d.diagnostics()).eqls([
                    `doenet-w0203: \`$x\` is a \`<${tag}>\`, which is read only as one of \`<math>\`, \`<text>\`, none of which a \`<boolean>\` takes, so it is a blank here. To show it, write it outside the \`<boolean>\`.`,
                ]);
                // a boolean is never blank (VALUES-1.3)
                expect(await d.stateValue("b", "value")).eq(false);
            },
        );
    }
});

describe(
    "Writing back (INTERACTION-1.1) @group4",
    { tags: principle("INTERACTION-1.1") },
    () => {
        it("through an angle made from a math (#2677 item 5)", async () => {
            const d = await load(`
<math name="m">pi/2</math>
<angle name="a" extend="$m"/>
<mathInput name="mi">$a</mathInput>
<math name="m2">pi/3</math>
<angle name="a2" extend="$m2"/>
<math name="mm" extend="$a2"/>
<mathInput name="mi2">$mm</mathInput>
`);
            expect(d.diagnostics()).eqls([]);
            await d.setMath("mi", "1");
            expect((await d.stateValue("m", "value")).tree).eq(1);
            expect((await d.stateValue("a", "radians")).tree).eq(1);
            await d.setMath("mi2", "2");
            expect((await d.stateValue("m2", "value")).tree).eq(2);
            expect((await d.stateValue("a2", "radians")).tree).eq(2);
        });

        it("through an angle given its radians or degrees", async () => {
            const d = await load(`
<math name="m">pi/2</math>
<angle name="a" radians="$m"/>
<mathInput name="mi">$a</mathInput>
<math name="dm">90</math>
<angle name="d" degrees="$dm"/>
<mathInput name="mid">$d</mathInput>
<angle name="t" through="(1,0) (0,0) (0,1)"/>
<mathInput name="mit">$t</mathInput>
`);
            expect(d.diagnostics()).eqls([]);
            await d.setMath("mi", "1");
            expect((await d.stateValue("m", "value")).tree).eq(1);
            await d.setMath("mid", "\\pi");
            expect((await d.stateValue("dm", "value")).tree).eq(180);
            // an angle its points measure is not changed
            await d.setMath("mit", "1");
            expect(
                (await d.stateValue("t", "radians")).evaluate_to_constant(),
            ).eq(Math.PI / 2);
        });

        it("through a number made from a text input or a text (#2677 item 6)", async () => {
            const d = await load(`
<textInput name="ti" prefill="3"/>
<number name="N" extend="$ti"/>
<mathInput name="mi" bindValueTo="$N"/>
<text name="t">4</text>
<number name="N2" extend="$t"/>
<mathInput name="mi2" bindValueTo="$N2"/>
<number name="N3">$ti</number>
<mathInput name="mi3" bindValueTo="$N3"/>
`);
            expect(d.diagnostics()).eqls([]);
            await d.setMath("mi", "7");
            expect(await d.stateValue("ti", "value")).eq("7");
            expect(await d.stateValue("N", "value")).eq(7);
            await d.setMath("mi2", "9");
            expect(await d.stateValue("t", "value")).eq("9");
            await d.setMath("mi3", "2");
            expect(await d.stateValue("ti", "value")).eq("2");
            expect(await d.stateValue("N", "value")).eq(2);
        });

        it("not a NaN, which a text can't hold as a number: the input snaps back", async () => {
            const d = await load(`
<textInput name="ti" prefill="3"/>
<number name="N">$ti</number>
<mathInput name="mi" bindValueTo="$N"/>
<text name="t">4</text>
<number name="N2" extend="$t"/>
<mathInput name="mi2" bindValueTo="$N2"/>
`);
            await d.setMath("mi", "x");
            expect(await d.stateValue("ti", "value")).eq("3");
            expect(await d.stateValue("N", "value")).eq(3);
            await d.setMath("mi2", "x");
            expect(await d.stateValue("t", "value")).eq("4");
            // and the number made from the text is still edited after
            await d.setMath("mi2", "7");
            expect(await d.stateValue("t", "value")).eq("7");
            expect(await d.stateValue("N2", "value")).eq(7);
            expect(d.diagnostics()).eqls([]);
        });
    },
);

describe("The diagnostics of an extend given children (REFERENCES-1.9, DIAGNOSTICS-2.1) @group4", () => {
    it(
        "a list's extend given children is reported once, as the list holding the reference and them is (#2677 item 7, REFERENCES-1.9)",
        { tags: principle("DIAGNOSTICS-2.1") },
        async () => {
            const d = await load(`
<boolean name="b">true</boolean>
<mathList name="ml">1 2</mathList>
<mathList extend="$ml">$b</mathList>
<number name="n">1</number>
<booleanList name="bl">true</booleanList>
<booleanList extend="$bl">$n</booleanList>
<mathList name="written">$ml $b</mathList>
`);
            // as `<mathList>$ml $b</mathList>`: a blank, with its warning,
            // once for each
            const blank =
                "doenet-w0203: `$b` is true or false, not a number, so it is a blank here. To count it as 1 or 0, write `<number convertBoolean>$b</number>`.";
            expect(d.diagnostics()).eqls([
                blank,
                "doenet-w0203: `$n` is a number, not true or false, so it is a blank here. To test it, write a comparison such as `$n != 0`.",
                blank,
            ]);
        },
    );

    it("a label on a <matrixInput>'s extend is applied, with no warning (#2677 item 8)", async () => {
        const d = await load(`
<matrixInput name="mi"><label>A</label></matrixInput>
<matrixInput name="m2" extend="$mi"><label>L</label></matrixInput>
`);
        expect(d.diagnostics()).eqls([]);
        expect(await d.stateValue("m2", "label")).eq("L");
        expect(await d.stateValue("mi", "label")).eq("A");
    });

    it(
        "an extend of a <slider>, a <codeEditor> or another input not built on _input given children suggests copy, as an input's does (#2677 item 9)",
        { tags: principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.3") },
        async () => {
            const d = await load(`
<slider name="s"/>
<slider extend="$s">x</slider>
<codeEditor name="c"/>
<codeEditor extend="$c">x</codeEditor>
<subsetOfRealsInput name="r"/>
<subsetOfRealsInput extend="$r">x</subsetOfRealsInput>
`);
            expect(d.diagnostics()).eqls([
                'doenet-e0057: Children written inside an `extend` of a `<slider>` would change what it is, but an extend is the same `<slider>` as `$s`. To make a new `<slider>` starting from `$s`, use `copy`: `<slider copy="$s">x</slider>`.',
                'doenet-e0057: Children written inside an `extend` of a `<codeEditor>` would change what it is, but an extend is the same `<codeEditor>` as `$c`. To make a new `<codeEditor>` starting from `$c`, use `copy`: `<codeEditor copy="$c">x</codeEditor>`.',
                'doenet-e0057: Children written inside an `extend` of a `<subsetOfRealsInput>` would change what it is, but an extend is the same `<subsetOfRealsInput>` as `$r`. To make a new `<subsetOfRealsInput>` starting from `$r`, use `copy`: `<subsetOfRealsInput copy="$r">x</subsetOfRealsInput>`.',
            ]);
        },
    );

    it(
        "an extend of a test of its children given children suggests no form (#2677 item 9)",
        { tags: principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.3") },
        async () => {
            const d = await load(`
<isNumber name="a">5</isNumber>
<isNumber extend="$a">x</isNumber>
<isBetween name="b" limits="(1,2)">5</isBetween>
<isBetween extend="$b">x</isBetween>
<matchesPattern name="c" pattern="x">x</matchesPattern>
<matchesPattern extend="$c">y</matchesPattern>
<isInteger name="e">5</isInteger>
<isInteger extend="$e">x</isInteger>
<hasSameFactoring name="f"><math>x</math><math>x</math></hasSameFactoring>
<hasSameFactoring extend="$f">x</hasSameFactoring>
`);
            expect(d.diagnostics()).eqls([
                "doenet-e0057: An `extend` of `$a` is the same `<isNumber>`, so it takes no children.",
                "doenet-e0057: An `extend` of `$b` is the same `<isBetween>`, so it takes no children.",
                "doenet-e0057: An `extend` of `$c` is the same `<matchesPattern>`, so it takes no children.",
                "doenet-e0057: An `extend` of `$e` is the same `<isInteger>`, so it takes no children.",
                "doenet-e0057: An `extend` of `$f` is the same `<hasSameFactoring>`, so it takes no children.",
            ]);
        },
    );

    it(
        "the children quoted are written so the form works (#2677 item 9)",
        { tags: principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.3") },
        async () => {
            const d = await load(
                '<math name="m">x</math><math extend="$m">`y`</math>' +
                    `<boolean name="b">true</boolean><boolean extend="$b">= false</boolean>` +
                    `<boolean name="c">true</boolean><boolean extend="$c">false</boolean>`,
            );
            expect(d.diagnostics()).eqls([
                "doenet-e0057: Children written inside an `extend` of a `<math>` would change what it holds, but an extend is the same `<math>` as `$m`. To make a new `<math>` from `$m` and more, write `<math>$m …</math>`.",
                "doenet-e0057: Children written inside an `extend` of a `<boolean>` would change what it holds, but an extend is the same `<boolean>` as `$b`. To make a new `<boolean>` from `$b` and more, write `<boolean>$b = false</boolean>`.",
                "doenet-e0057: Children written inside an `extend` of a `<boolean>` would change what it holds, but an extend is the same `<boolean>` as `$c`. To make a new `<boolean>` from `$c` and more, write a `<boolean>` joining them with `and` or `or`, such as `<boolean>$c and false</boolean>`.",
            ]);
        },
    );

    it(
        "a list's extend given a reference keeps what is written an entry of its own, as the list holding both does (REFERENCES-1.9)",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<math name="c">3</math>
<mathList name="ml">1 2</mathList>
<mathList name="e" extend="$ml">$c</mathList>
<mathList name="written">$ml $c</mathList>
`);
            expect(d.diagnostics()).eqls([]);
            for (const name of ["e", "written"]) {
                expect(
                    (await d.stateValue(name, "maths")).map((m: any) => m.tree),
                ).eqls([1, 2, 3]);
            }
        },
    );

    it(
        "a <booleanInput> made from a point is e0065, suggesting no input (#2677 item 10)",
        { tags: principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.3") },
        async () => {
            const d = await load(`
<point name="P">(1,2)</point>
<booleanInput extend="$P"/>
<mathInput name="mi" extend="$P"/>
`);
            expect(d.codes()).eqls(["doenet-e0065", "doenet-e0062"]);
            expect(d.diagnostics()[0]).eq(
                "doenet-e0065: A `<booleanInput>` can't be made from `$P`, which gives a `<point>`. To show it as it is, write `$P`.",
            );
        },
    );
});

describe("An unlinked copy of a text as a number follows what the text holds (COPIES-1.5, #2677 item 11) @group4", () => {
    it(
        "from a text that isn't a number at first",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<textInput name="ti" prefill="hello"/>
<text name="t">$ti</text>
<number name="n" copy="$t"/>
`);
            expect(d.diagnostics()).eqls([
                "doenet-i0053: This `<number>` reads the text “hello”, which isn't a number, so it is missing until it is.",
            ]);
            expect(await d.stateValue("n", "valueMissing")).eq(true);
            await d.setText("ti", "5");
            expect(d.diagnostics()).eqls([]);
            expect(await d.stateValue("n", "value")).eq(5);
            await d.setText("ti", "bye");
            expect(d.codes()).eqls(["doenet-i0053"]);
            expect(await d.stateValue("n", "valueMissing")).eq(true);
        },
    );

    it(
        "a copy of a property still holds its value",
        { tags: principle("COPIES-1.5") },
        async () => {
            const d = await load(`
<textInput name="ti" prefill="3"/>
<number name="n" copy="$ti.value"/>
`);
            expect(await d.stateValue("n", "value")).eq(3);
            await d.setText("ti", "5");
            expect(await d.stateValue("n", "value")).eq(3);
        },
    );
});

describe("Children written on a copy of a value or an object replace its content (COPIES-1.10, #2677 item 12) @group4", () => {
    it("of values", { tags: ["internal"] }, async () => {
        const d = await load(`
<number name="n">2</number>
<number name="nc" copy="$n">5</number>
<math name="m">x+1</math>
<math name="mc" copy="$m">y</math>
<text name="t">hi</text>
<text name="tc" copy="$t">there</text>
<boolean name="b">true</boolean>
<boolean name="bc" copy="$b">false</boolean>
<line name="l" through="(0,0) (1,1)"/>
<number name="sc" copy="$l.slope">5</number>
<mathList name="ml">1 2</mathList>
<mathList name="mlc" copy="$ml">3</mathList>
<numberList name="nl" displayDigits="2">1.2345 2</numberList>
<numberList name="nlc" copy="$nl">7.123</numberList>
<p name="pnl">$nlc</p>
`);
        expect(d.diagnostics()).eqls([]);
        expect(await d.stateValue("nc", "value")).eq(5);
        expect((await d.stateValue("mc", "value")).tree).eq("y");
        expect(await d.stateValue("tc", "value")).eq("there");
        expect(await d.stateValue("bc", "value")).eq(false);
        expect(await d.stateValue("sc", "value")).eq(5);
        // a list's entries are added after its source's (REFERENCES-1.9)
        expect(
            (await d.stateValue("mlc", "maths")).map((m: any) => m.tree),
        ).eqls([1, 2, 3]);
        // the attributes are still the source's
        expect(await d.text("pnl")).eq("1.2, 2, 7.1");
        // and the source is unchanged
        expect(await d.stateValue("n", "value")).eq(2);
        expect(
            (await d.stateValue("ml", "maths")).map((m: any) => m.tree),
        ).eqls([1, 2]);
    });

    it("of objects, also content the sugar made into an attribute", async () => {
        const d = await load(`
<point name="P">(1,2)</point>
<point name="Pc" copy="$P">(3,4)</point>
<point name="Q"><math>(1,2)</math></point>
<point name="Qc" copy="$Q">(3,4)</point>
<point name="Qm" copy="$Q"><math>(5,6)</math></point>
<function name="f">x^2</function>
<function name="fc" copy="$f">x^3</function>
`);
        expect(d.diagnostics()).eqls([]);
        for (const [name, xs] of [
            ["Pc", [3, 4]],
            ["Qc", [3, 4]],
            ["Qm", [5, 6]],
        ] as const) {
            expect(
                (await d.stateValue(name, "xs")).map((x: any) => x.tree),
                name,
            ).eqls(xs);
        }
        expect((await d.stateValue("fc", "formula")).tree).eqls(["^", "x", 3]);
    });

    it("a label written replaces only the label, and one not written comes from the source", async () => {
        const d = await load(`
<point name="P"><label>A</label>(1,2)</point>
<point name="Pl" copy="$P"><label>B</label></point>
<point name="Pc" copy="$P">(3,4)</point>
<point name="Pb" copy="$P"><label>C</label>(5,6)</point>
`);
        expect(d.diagnostics()).eqls([]);
        expect(await d.stateValue("Pl", "label")).eq("B");
        expect((await d.stateValue("Pl", "xs")).map((x: any) => x.tree)).eqls([
            1, 2,
        ]);
        expect(await d.stateValue("Pc", "label")).eq("A");
        expect((await d.stateValue("Pc", "xs")).map((x: any) => x.tree)).eqls([
            3, 4,
        ]);
        expect(await d.stateValue("Pb", "label")).eq("C");
        expect((await d.stateValue("Pb", "xs")).map((x: any) => x.tree)).eqls([
            5, 6,
        ]);
    });

    it("a constraint written is added beside the source's, and keeps the source's content", async () => {
        const d = await load(`
<graph>
<point name="P">(1.2,3.4)</point>
<point name="Pg" copy="$P"><constrainToGrid/></point>
<point name="Ps" copyWithState="$P"><constrainToGrid/></point>
<point name="Pb" copy="$P">(5.3,6.2)<constrainToGrid/></point>
<point name="Q">(1.2,3.4)<constrainToGrid/></point>
<point name="Qc" copy="$Q">(5.3,6.2)</point>
<pointList name="pl">(1.2,3.4) (5.1,6.2)</pointList>
<pointList name="plg" copy="$pl"><constrainToGrid/></pointList>
</graph>
`);
        expect(d.diagnostics()).eqls([]);
        for (const [name, xs] of [
            ["Pg", [1, 3]],
            ["Ps", [1, 3]],
            ["Pb", [5, 6]],
            ["Qc", [5, 6]],
        ] as const) {
            expect(
                (await d.stateValue(name, "xs")).map((x: any) => x.tree),
                name,
            ).eqls(xs);
        }
        expect(
            (await d.stateValue("plg", "points")).map((p: any) =>
                p.map((x: any) => x.tree),
            ),
        ).eqls([
            [1, 3],
            [5, 6],
        ]);
    });

    it(
        "a container's children are still added after the source's (REFERENCES-1.6)",
        { tags: [...principle("REFERENCES-1.6"), "internal"] },
        async () => {
            const d = await load(`
<p name="p">a</p>
<p name="pc" copy="$p">b</p>
<section name="s"><title>T</title><p>one</p></section>
<section name="sc" copy="$s"><p name="two">two</p></section>
`);
            expect(d.diagnostics()).eqls([]);
            expect(await d.text("pc")).eq("ab");
            expect(await d.stateValue("sc", "title")).eq("T");
            const sc = (d.core() as any).core._components[
                await d.resolvePathToNodeIdx("sc")
            ];
            expect(
                sc.activeChildren
                    .filter((c: any) => c.componentType === "p")
                    .map((c: any) => c.stateValues.text),
            ).toHaveLength(2);
        },
    );

    it("a <triggerSet>'s actions are still added after the source's", async () => {
        const d = await load(`
<number name="n">1</number>
<number name="m">1</number>
<triggerSet name="ts"><updateValue target="$n" newValue="$n+1"/></triggerSet>
<triggerSet name="ts2" copy="$ts"><updateValue target="$m" newValue="$m+1"/></triggerSet>
`);
        expect(d.diagnostics()).eqls([]);
        await triggerActions({
            componentIdx: await d.resolvePathToNodeIdx("ts2"),
            core: d.core(),
        });
        expect(await d.stateValue("n", "value")).eq(2);
        expect(await d.stateValue("m", "value")).eq(2);
    });

    it("after a reload", async () => {
        const d = await load(`
<number name="n">2</number>
<number name="nc" copy="$n">5</number>
<mathInput name="mi" bindValueTo="$nc"/>
`);
        await d.setMath("mi", "8");
        expect(await d.stateValue("nc", "value")).eq(8);
        expect(await d.stateValue("n", "value")).eq(2);
        await d.reload();
        expect(await d.stateValue("nc", "value")).eq(8);
        expect(await d.stateValue("n", "value")).eq(2);
    });
});
