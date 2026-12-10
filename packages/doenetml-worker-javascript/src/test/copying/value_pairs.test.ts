import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import {
    updateBooleanInputValue,
    updateMathInputValue,
    updateTextInputValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * Which value a tag may be made from (REFERENCES-2.2): a text is never read as a
 * boolean (D68), a component becomes only what it stands in as (D69), an
 * angle is a math both ways (D66 decision 17), a value that doesn't convert
 * is missing with an info, and an input made from a value suggests the
 * input holding it (D65 decision 6). Each is decided when the document
 * loads, so the diagnostics are the same after a reload (DIAGNOSTICS-2.6, DIAGNOSTICS-1.1).
 */
async function load(doenetML: string) {
    let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
        doenetML,
    });

    /** Every diagnostic, as `code: message`, errors first. */
    function diagnostics() {
        const all = getDiagnosticsByType(core);
        return [...all.errors, ...all.warnings, ...all.infos].map(
            (d: any) => `${d.code}: ${d.message}`,
        );
    }

    /** The codes of every diagnostic, errors first. */
    function codes() {
        const all = getDiagnosticsByType(core);
        return [...all.errors, ...all.warnings, ...all.infos].map(
            (d: any) => d.code,
        );
    }

    /** The type of the component `name` names, `_error` for an error. */
    async function typeOf(name: string) {
        return (core as any).core._components[await resolvePathToNodeIdx(name)]
            ?.componentType;
    }

    /** The state value `variable` of the component `name` names. */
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

    async function setBoolean(name: string, boolean: boolean) {
        await updateBooleanInputValue({
            boolean,
            componentIdx: await resolvePathToNodeIdx(name),
            core,
        });
    }

    /** Save the document's state and load it again from what was saved. */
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
        typeOf,
        stateValue,
        text,
        setText,
        setMath,
        setBoolean,
        reload,
    };
}

describe("A text is never read as a boolean (D68, #2659) @group4", () => {
    const fromText: [string, string, string][] = [
        ["a text", `<text name="t">true</text>`, "text"],
        ["a label", `<label name="t">true</label>`, "label"],
        ["a textInput", `<textInput name="t" prefill="true"/>`, "textInput"],
        [
            "a choiceInput of texts",
            `<choiceInput name="t" preselectChoice="1"><choice>true</choice><choice>false</choice></choiceInput>`,
            "text",
        ],
    ];
    for (const [what, source, sourceType] of fromText) {
        it(
            `<boolean extend> of ${what} is e0065, suggesting a comparison`,
            { tags: ["internal"] },
            async () => {
                const d = await load(
                    `${source}<boolean name="b" extend="$t"/>`,
                );
                const expected = [
                    `doenet-e0065: A \`<boolean>\` can't be made from \`$t\`, which gives a \`<${sourceType}>\`: a text is not true or false. To test it, write a comparison such as \`<boolean>$t = true</boolean>\`.`,
                ];
                expect(d.diagnostics()).eqls(expected);
                expect(await d.typeOf("b")).eq("_error");
                await d.reload();
                expect(d.diagnostics()).eqls(expected);
            },
        );
    }

    it(
        "<boolean copy> of a text is e0065 too",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `<text name="t">true</text><boolean name="b" copy="$t"/>`,
            );
            expect(d.codes()).eqls(["doenet-e0065"]);
        },
    );

    const blanks: [string, string, string][] = [
        [
            "a <boolean>'s content",
            `<text name="t">true</text><boolean name="b">$t</boolean>`,
            "`$t` is a text, not true or false, so it is a blank here. To test it, write a comparison such as `$t = true`.",
        ],
        [
            "a text written in a <boolean>",
            `<boolean name="b"><text>true</text></boolean>`,
            "This `<text>` is a text, not true or false, so it is a blank here. To test it, write a comparison, such as one with `= true`.",
        ],
        [
            "logic in a <boolean>",
            `<text name="t">true</text><boolean name="b">$t and true</boolean>`,
            "`$t` is a text, not true or false, so it is a blank here. To test it, write a comparison such as `$t = true`.",
        ],
        [
            "a textInput in a <boolean>",
            `<textInput name="t" prefill="true"/><boolean name="b">$t</boolean>`,
            "`$t` is a text, not true or false, so it is a blank here. To test it, write a comparison such as `$t = true`.",
        ],
        [
            "a label in a <boolean>",
            `<label name="t">true</label><boolean name="b">$t</boolean>`,
            "`$t` is a text, not true or false, so it is a blank here. To test it, write a comparison such as `$t = true`.",
        ],
    ];
    for (const [what, doenetML, message] of blanks) {
        it(
            `${what} is a blank with w0203, so the boolean is false (VALUES-1.2, D88)`,
            { tags: [...principle("VALUES-1.2"), "changed", "internal"] },
            async () => {
                const d = await load(doenetML);
                expect(d.diagnostics()).eqls([`doenet-w0203: ${message}`]);
                // a boolean is never blank (D88)
                expect(await d.stateValue("b", "value")).eq(false);
                await d.reload();
                expect(d.diagnostics()).eqls([`doenet-w0203: ${message}`]);
            },
        );
    }

    it(
        "a text in a boolean attribute is a blank with w0203, so it doesn't hide",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `<text name="t">true</text><p name="p" hide="$t">hi</p>`,
            );
            expect(d.diagnostics()).eqls([
                "doenet-w0203: `$t` is a text, not true or false, so it is a blank here. To test it, write a comparison such as `$t = true`.",
            ]);
            expect(await d.stateValue("p", "hidden")).eq(false);
        },
    );

    it(
        "a text in a <when> is a blank with w0203, and gives no credit",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `<text name="t">true</text><answer name="a"><booleanInput/><award><when>$t</when></award></answer>`,
            );
            expect(d.codes()).eqls(["doenet-w0203"]);
            expect(await d.stateValue("a", "creditAchieved")).eq(0);
        },
    );

    for (const [what, input] of [
        ["bindValueTo", `<booleanInput name="bi" bindValueTo="$t"/>`],
        ["a reference inside it", `<booleanInput name="bi">$t</booleanInput>`],
    ]) {
        it(
            `a <booleanInput> bound to a text by ${what} is bound to a blank, suggesting a <textInput>`,
            { tags: ["internal"] },
            async () => {
                const d = await load(`<text name="t">true</text>${input}`);
                const expected = [
                    "doenet-w0203: A `<booleanInput>` can't edit `$t`, which is a text, not true or false, so it is bound to a blank. To edit it, write `<textInput>$t</textInput>`.",
                ];
                expect(d.diagnostics()).eqls(expected);
                expect(await d.stateValue("bi", "value")).eq(false);
                await d.reload();
                expect(d.diagnostics()).eqls(expected);
            },
        );
    }

    it(
        "a <booleanList> of a textList is a blank with w0203",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `<textList name="tl">true false</textList><booleanList name="bl">$tl</booleanList>`,
            );
            expect(d.diagnostics()).eqls([
                "doenet-w0203: `$tl` holds texts, not values that are true or false, so it is a blank here. To test one, write a comparison such as `$tl[1] = true`.",
            ]);
        },
    );

    it(
        "a comparison decides a boolean from a text, and the keywords stay",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<text name="t">true</text>
<boolean name="b1">$t = true</boolean>
<boolean name="b2">not ($t = true)</boolean>
<boolean name="b3">true</boolean>
<boolean name="b4">false or true</boolean>
<p name="p" hide="true">hidden</p>
`);
            expect(d.diagnostics()).eqls([]);
            expect(await d.stateValue("b1", "value")).eq(true);
            expect(await d.stateValue("b2", "value")).eq(false);
            expect(await d.stateValue("b3", "value")).eq(true);
            expect(await d.stateValue("b4", "value")).eq(true);
            expect(await d.stateValue("p", "hidden")).eq(true);
        },
    );

    it(
        "a boolean still shows as the word in a text",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<boolean name="b">true</boolean>
<text name="t1">$b</text>
<text name="t2" extend="$b"/>
`);
            expect(d.diagnostics()).eqls([]);
            expect(await d.text("t1")).eq("true");
            expect(await d.text("t2")).eq("true");
        },
    );
});

describe("A component becomes only what it stands in as (D69, #2659) @group4", () => {
    const line = `<line name="l" through="(0,0) (1,1)"/>`;

    const allowed: [string, string, string][] = [
        [
            "<math> of a line",
            `${line}<math name="x" extend="$l"/>`,
            "0 = -x + y",
        ],
        [
            "<text> of an ion",
            `<ion name="i" symbol="Na"/><text name="x" extend="$i"/>`,
            "Sodium",
        ],
        [
            "<math> of an <m>",
            `<m name="e">x^2</m><math name="x" extend="$e"/>`,
            "x²",
        ],
        [
            "<text> of an <m>",
            `<m name="e">x^2</m><text name="x" extend="$e"/>`,
            "x²",
        ],
        [
            "<text> of a label",
            `<label name="lb">hi</label><text name="x" extend="$lb"/>`,
            "hi",
        ],
        [
            "<math> of a function",
            `<function name="f">x^2</function><math name="x" extend="$f"/>`,
            "x²",
        ],
        [
            "<number> of an angle",
            `<angle name="a" radians="1"/><number name="x" extend="$a"/>`,
            "1",
        ],
        [
            "<text> of an angle",
            `<angle name="a" radians="1"/><text name="x" extend="$a"/>`,
            "1",
        ],
        [
            "<number> of a mathInput",
            `<mathInput name="mi" prefill="2"/><number name="x" extend="$mi"/>`,
            "2",
        ],
    ];
    for (const [what, doenetML, expected] of allowed) {
        it(`${what} is allowed`, { tags: ["internal"] }, async () => {
            const d = await load(doenetML);
            expect(d.diagnostics()).eqls([]);
            expect(await d.text("x")).eq(expected);
        });
    }

    it(
        "<point extend> of a mathInput holding a tuple is allowed (#2484)",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `<mathInput name="mi" prefill="(1,2)"/><point name="P" extend="$mi"/>`,
            );
            expect(d.diagnostics()).eqls([]);
            expect(
                (await d.stateValue("P", "xs")).map((x: any) => x.tree),
            ).eqls([1, 2]);
        },
    );

    const errors: [string, string, string][] = [
        [
            "<number> of a line",
            `${line}<number name="x" extend="$l"/>`,
            "A `<number>` can't be made from `$l`, which gives a `<line>`: a `<line>` is read only as a `<math>`, not as anything that could be made from one. To use its slope, write `<number>$l.slope</number>`.",
        ],
        [
            "<text> of a line",
            `${line}<text name="x" extend="$l"/>`,
            "A `<text>` can't be made from `$l`, which gives a `<line>`: a `<line>` is read only as a `<math>`, not as anything that could be made from one. To use its equation, write `<text>$l.equation</text>`.",
        ],
        [
            "<text> of a function",
            `<function name="f">x^2</function><text name="x" extend="$f"/>`,
            "A `<text>` can't be made from `$f`, which gives a `<function>`: a `<function>` is read only as one of `<curve>`, `<math>`, not as anything that could be made from them. To use its formula, write `<text>$f.formula</text>`.",
        ],
        [
            "<number> of an ion",
            `<ion name="i" symbol="Na"/><number name="x" extend="$i"/>`,
            "A `<number>` can't be made from `$i`, which gives a `<ion>`: a `<ion>` is read only as one of `<math>`, `<text>`, not as anything that could be made from them. To use its charge, write `<number>$i.charge</number>`.",
        ],
        [
            "<boolean> of an ion",
            `<ion name="i" symbol="Na"/><boolean name="x" extend="$i"/>`,
            "A `<boolean>` can't be made from `$i`, which gives a `<ion>`: a `<ion>` is read only as one of `<math>`, `<text>`, not as anything that could be made from them.",
        ],
        [
            "<number> of a label",
            `<label name="lb">2</label><number name="x" extend="$lb"/>`,
            "A `<number>` can't be made from `$lb`, which gives a `<label>`: a `<label>` is read only as a `<text>`, not as anything that could be made from one. To use its text, write `<number>$lb.text</number>`.",
        ],
        [
            "<math> of a label",
            `<label name="lb">x</label><math name="x" extend="$lb"/>`,
            "A `<math>` can't be made from `$lb`, which gives a `<label>`: a `<label>` is read only as a `<text>`, not as anything that could be made from one. To use its text, write `<math>$lb.text</math>`.",
        ],
        [
            "<number> of an <me>",
            `<me name="e">2</me><number name="x" extend="$e"/>`,
            "A `<number>` can't be made from `$e`, which gives a `<me>`: a `<me>` is read only as one of `<math>`, `<text>`, not as anything that could be made from them. To use its math, write `<number>$e.math</number>`.",
        ],
        [
            "<label> of a math",
            `<math name="m">x</math><label name="x" extend="$m"/>`,
            "A `<label>` can't be made from `$m`, which gives a `<math>`. To show it in a `<label>`, write `<label>$m</label>`.",
        ],
    ];
    for (const [what, doenetML, message] of errors) {
        it(
            `${what} is e0065, naming what to write`,
            { tags: ["internal"] },
            async () => {
                const d = await load(doenetML);
                expect(d.diagnostics()).eqls([`doenet-e0065: ${message}`]);
                expect(await d.typeOf("x")).eq("_error");
                await d.reload();
                expect(d.diagnostics()).eqls([`doenet-e0065: ${message}`]);
            },
        );
    }

    it("each suggested form works", { tags: ["internal"] }, async () => {
        const d = await load(`
${line}
<function name="f">x^2</function>
<ion name="i" symbol="Na"/>
<label name="lb">2</label>
<number name="n1">$l.slope</number>
<text name="t1">$l.equation</text>
<text name="t2">$f.formula</text>
<number name="n2">$i.charge</number>
<number name="n3">$lb.text</number>
<label name="lb2">$n1</label>
`);
        expect(d.diagnostics()).eqls([]);
        expect(await d.text("n1")).eq("1");
        expect(await d.text("t1")).eq("0 = -x + y");
        expect(await d.text("t2")).eq("x²");
        expect(await d.text("n2")).eq("1");
        expect(await d.text("n3")).eq("2");
        expect(await d.text("lb2")).eq("1");
    });

    const inContent: [string, string, string][] = [
        [
            "a line in a <number>",
            `${line}<number name="x">$l</number>`,
            "`$l` is a `<line>`, which is read only as a `<math>`, which a `<number>` doesn't take, so it is a blank here. To use its slope, write `$l.slope`.",
        ],
        [
            "a line in a <text>",
            `${line}<text name="x">$l</text>`,
            "`$l` is a `<line>`, which is read only as a `<math>`, which a `<text>` doesn't take, so it is a blank here. To use its equation, write `$l.equation`.",
        ],
        [
            "a line written as a tag in a <number>",
            `<number name="x"><line through="(0,0) (1,1)"/></number>`,
            "This `<line>` is read only as a `<math>`, which a `<number>` doesn't take, so it is a blank here. To use its slope, give it a name and write that name followed by `.slope`.",
        ],
        [
            "a line in a <boolean>",
            `${line}<boolean name="x">$l</boolean>`,
            "`$l` is a `<line>`, which is read only as a `<math>`, which a `<boolean>` doesn't take, so it is a blank here. To show it, write it outside the `<boolean>`.",
        ],
        [
            "a function in a <number>",
            `<function name="f">x^2</function><number name="x">$f</number>`,
            "`$f` is a `<function>`, which is read only as one of `<curve>`, `<math>`, none of which a `<number>` takes, so it is a blank here. To show it, write it outside the `<number>`.",
        ],
        [
            "an ion in a <number>",
            `<ion name="i" symbol="Na"/><number name="x">$i</number>`,
            "`$i` is a `<ion>`, which is read only as one of `<math>`, `<text>`, none of which a `<number>` takes, so it is a blank here. To use its charge, write `$i.charge`.",
        ],
        [
            "a label in a <math>",
            `<label name="lb">x</label><math name="x">$lb</math>`,
            "`$lb` is a `<label>`, which is read only as a `<text>`, which a `<math>` doesn't take, so it is a blank here. To use its text, write `$lb.text`.",
        ],
    ];
    for (const [what, doenetML, message] of inContent) {
        it(
            `${what} is a blank with w0203, naming the property (VALUES-1.2, D88)`,
            { tags: [...principle("VALUES-1.2"), "changed", "internal"] },
            async () => {
                const d = await load(doenetML);
                expect(d.diagnostics()).eqls([`doenet-w0203: ${message}`]);
                // a boolean holding a blank is false, never blank (D88)
                expect(
                    (await d.stateValue("x", "valueMissing")) === true ||
                        (await d.text("x")) === "＿" ||
                        (what.includes("<boolean>") &&
                            (await d.stateValue("x", "value")) === false),
                ).eq(true);
                await d.reload();
                expect(d.diagnostics()).eqls([`doenet-w0203: ${message}`]);
            },
        );
    }

    it(
        "what a value tag takes as it stands in stays",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
${line}
<ion name="i" symbol="Na"/>
<m name="e">x</m>
<label name="lb">hi</label>
<angle name="a" radians="1"/>
<point name="P">(1,2)</point>
<math name="m1">$l</math>
<math name="m2">$i</math>
<text name="t1">$i</text>
<math name="m3">$e</math>
<text name="t2">$e</text>
<text name="t3">$lb</text>
<number name="n1">$a</number>
<text name="t4">$P</text>
`);
            expect(d.diagnostics()).eqls([]);
            expect(await d.text("m1")).eq("0 = -x + y");
            expect(await d.text("t1")).eq("Sodium");
            expect(await d.text("m3")).eq("x");
            expect(await d.text("t2")).eq("x");
            expect(await d.text("t3")).eq("hi");
            expect(await d.text("n1")).eq("1");
            expect(await d.text("t4")).eq("(1, 2)");
        },
    );
});

describe("An angle is a math, both ways (D66 decision 17, #478) @group4", () => {
    it(
        "<angle extend> of a math, a number and a text",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<math name="m">pi/2</math>
<number name="n">1</number>
<text name="t">2</text>
<angle name="a1" extend="$m"/>
<angle name="a2" extend="$n"/>
<angle name="a3" extend="$t"/>
<number name="d1" extend="$a1.degrees"/>
<math name="r2" extend="$a2.radians"/>
<math name="r3" extend="$a3.radians"/>
`);
            expect(d.diagnostics()).eqls([]);
            expect(await d.text("d1")).eq("90");
            expect(await d.text("r2")).eq("1");
            expect(await d.text("r3")).eq("2");
        },
    );

    it(
        "an angle made from a math follows it",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<mathInput name="mi" prefill="1"/>
<angle name="a" extend="$mi"/>
<math name="r" extend="$a.radians"/>
`);
            expect(await d.text("r")).eq("1");
            await d.setMath("mi", "2");
            expect(await d.text("r")).eq("2");
        },
    );
});

describe("An angle is made only from a value (user decision on D66 decision 17, 2026-11-24) @group4", () => {
    /** The error for an angle made from what is no measure. */
    function notAMeasure(source: string, sourceType: string) {
        return `doenet-e0065: A \`<angle>\` can't be made from \`${source}\`, which gives a \`<${sourceType}>\`: an angle is made only from its measure, a math, a number or a text. To show it as it is, write \`${source}\`.`;
    }

    it(
        "from a point, a vector, a coords, a matrix or a line is an error at load",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<point name="P">(1,2)</point>
<vector name="v">(1,2)</vector>
<coords name="c">(1,2)</coords>
<matrix name="M"><row>1 2</row></matrix>
<line name="l">y=x</line>
<angle name="a1" extend="$P"/>
<angle name="a2" copy="$P"/>
<angle name="a3" extend="$v"/>
<angle name="a4" extend="$c"/>
<angle name="a5" extend="$M"/>
<angle name="a6" extend="$l"/>
<math name="r1">$a1</math>
`);
            const expected = [
                notAMeasure("$P", "point"),
                notAMeasure("$P", "point"),
                notAMeasure("$v", "vector"),
                notAMeasure("$c", "coords"),
                notAMeasure("$M", "matrix"),
                notAMeasure("$l", "line"),
            ];
            expect(d.diagnostics()).eqls(expected);
            for (const name of ["a1", "a2", "a3", "a4", "a5", "a6"]) {
                expect(await d.typeOf(name)).eq("_error");
            }
            expect(await d.text("r1")).eq("＿");
            await d.reload();
            expect(d.diagnostics()).eqls(expected);
        },
    );

    it(
        "in a case that isn't true, at load",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<booleanInput name="bi"/>
<point name="P">(1,2)</point>
<conditionalContent>
  <case condition="$bi"><angle name="a" extend="$P"/></case>
</conditionalContent>
`);
            expect(d.diagnostics()).eqls([notAMeasure("$P", "point")]);
            await d.setBoolean("bi", true);
            expect(d.diagnostics()).eqls([notAMeasure("$P", "point")]);
            expect(await d.typeOf("a")).eq("_error");
        },
    );

    it(
        "from a math that is a tuple is missing with an info, and follows the math",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<mathInput name="mi" prefill="1"/>
<math name="m">$mi</math>
<angle name="a" extend="$m"/>
<angle name="a2" extend="$mi"/>
<math name="r" extend="$a.radians"/>
<p name="p">$a</p>
`);
            expect(d.diagnostics()).eqls([]);
            expect(await d.text("r")).eq("1");

            await d.setMath("mi", "(1,2)");
            expect(d.diagnostics()).eqls([
                "doenet-i0053: A `<angle>` can't be made from `$m` while its value, (1, 2), isn't the measure of an angle, so it is missing until it is.",
                "doenet-i0053: A `<angle>` can't be made from `$mi` while its value, (1, 2), isn't the measure of an angle, so it is missing until it is.",
            ]);
            expect(await d.stateValue("a", "valueMissing")).eq(true);
            expect(await d.stateValue("a2", "valueMissing")).eq(true);
            expect(await d.text("p")).eq("＿");

            await d.reload();
            expect(d.codes()).eqls(["doenet-i0053", "doenet-i0053"]);
            expect(await d.stateValue("a", "valueMissing")).eq(true);

            await d.setMath("mi", "2");
            expect(d.diagnostics()).eqls([]);
            expect(await d.stateValue("a", "valueMissing")).eq(false);
            expect(await d.text("r")).eq("2");
        },
    );

    // (a `<math>` written `1,2` is `doenet-e0098` since a math is one value,
    // D81; the tuple stands in for it)
    it(
        "from a math that is a vector, a tuple or an interval is missing with an info",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<math name="m1">⟨1,2⟩</math>
<math name="m2">(1,2)</math>
<math name="m3">(1,2]</math>
<angle name="a1" extend="$m1"/>
<angle name="a2" extend="$m2"/>
<angle name="a3" extend="$m3"/>
`);
            expect(d.codes()).eqls([
                "doenet-i0053",
                "doenet-i0053",
                "doenet-i0053",
            ]);
            for (const name of ["a1", "a2", "a3"]) {
                expect(await d.stateValue(name, "valueMissing")).eq(true);
            }
        },
    );

    it(
        "from a text, reads it as a math (D78 decision 3), missing with an info only while that is no measure",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<textInput name="ti" prefill="(1,2)"/>
<angle name="a" extend="$ti"/>
<text name="t">x</text>
<angle name="a2" extend="$t"/>
<text name="t3">hello</text>
<angle name="a3" extend="$t3"/>
<math name="m3" extend="$t3"/>
<math name="r" extend="$a.radians"/>
<math name="r2" extend="$a2.radians"/>
`);
            // a text `x` makes the angle a math `x` makes, as `<angle
            // extend="$m"/>` of a math `x` does; it was missing, as a text was
            // read as a number
            expect(d.diagnostics()).eqls([
                "doenet-i0053: A `<angle>` can't be made from `$ti` while its value, (1,2), isn't the measure of an angle, so it is missing until it is.",
            ]);
            expect(await d.stateValue("a", "valueMissing")).eq(true);
            expect(await d.stateValue("a2", "valueMissing")).eq(false);
            expect(await d.text("r2")).eq("x");
            // `hello` makes what `<math extend="$t"/>` makes
            expect(await d.stateValue("a3", "valueMissing")).eq(false);
            expect(
                (await d.stateValue("a3", "radians")).equals(
                    await d.stateValue("m3", "value"),
                ),
            ).eq(true);

            await d.reload();
            expect(d.codes()).eqls(["doenet-i0053"]);

            await d.setText("ti", "1");
            expect(d.codes()).eqls([]);
            expect(await d.stateValue("a", "valueMissing")).eq(false);
            expect(await d.text("r")).eq("1");
        },
    );

    it(
        "from a measure, a property, an angle, or given children, is unchanged",
        { tags: ["internal"] },
        async () => {
            const d = await load(`
<point name="P">(1,2)</point>
<math name="m">(1,2)</math>
<angle name="A">pi/3</angle>
<text name="t">pi/2</text>
<angle name="a1" extend="$P.x"/>
<angle name="a2" extend="$A"/>
<angle name="a3" extend="$t"/>
<angle name="a4"><math>pi</math></angle>
<angle name="a5">$m</angle>
<math name="r1" extend="$a1.radians"/>
<math name="r2" extend="$a2.radians"/>
<number name="d3" extend="$a3.degrees"/>
<math name="r4" extend="$a4.radians"/>
<math name="r5" extend="$a5.radians"/>
`);
            expect(d.diagnostics()).eqls([]);
            expect(await d.text("r1")).eq("1");
            expect(await d.text("r2")).eq("π/3");
            expect(await d.text("d3")).eq("90");
            expect(await d.text("r4")).eq("π");
            expect(await d.text("r5")).eq("(1, 2)");
        },
    );
});

describe(
    "A value that doesn't convert is missing, with an info (REFERENCES-2.2, #2659) @group4",
    { tags: principle("REFERENCES-2.2") },
    () => {
        it(
            "<number extend> of a text that isn't a number",
            { tags: ["internal"] },
            async () => {
                const d = await load(`
<textInput name="ti" prefill="hello"/>
<number name="n" extend="$ti"/>
<p name="p">$n</p>
`);
                expect(d.diagnostics()).eqls([
                    "doenet-i0053: A `<number>` can't be made from `$ti` while its value, “hello”, isn't a number, so it is missing until it is.",
                ]);
                expect(await d.stateValue("n", "valueMissing")).eq(true);
                expect(await d.text("p")).eq("＿");
                await d.reload();
                expect(d.codes()).eqls(["doenet-i0053"]);

                await d.setText("ti", "7");
                expect(d.codes()).eqls([]);
                expect(await d.text("n")).eq("7");
            },
        );

        // `Number()` reads `1e3` and a blank as numbers, but a `<number>` reads a
        // text through its math, where they are not: the check follows the
        // `<number>`, so these are missing with the info, not a silent `NaN`.
        for (const value of ["1e3", "   ", "0x10"]) {
            it(
                `<number extend> of a text holding “${value}”`,
                { tags: ["internal"] },
                async () => {
                    const d = await load(`
<text name="t">${value}</text>
<number name="n" extend="$t"/>
<textInput name="ti" prefill="${value}"/>
<number name="m" extend="$ti"/>
`);
                    expect(d.codes()).eqls(["doenet-i0053", "doenet-i0053"]);
                    expect(await d.stateValue("n", "valueMissing")).eq(true);
                    expect(await d.stateValue("m", "valueMissing")).eq(true);
                },
            );
        }

        it(
            "<number extend> of a text that is a number has no info",
            { tags: ["internal"] },
            async () => {
                const d = await load(
                    `<text name="t">3</text><number name="n" extend="$t"/>
<text name="t2">3+4i</text><number name="n2" extend="$t2"/>
<text name="t3">Infinity</text><number name="n3" extend="$t3"/>`,
                );
                expect(d.diagnostics()).eqls([]);
                expect(await d.text("n")).eq("3");
                expect(await d.text("n2")).eq("3 + 4 i");
                expect(await d.text("n3")).eq("∞");
            },
        );

        // A `<number>` reads a text that is LaTeX (`isLatex`, a `<latex>`, a
        // math's `latex`) as LaTeX, and so does the check.
        it(
            "<number extend> of a LaTeX text reads it as LaTeX",
            { tags: ["internal"] },
            async () => {
                const d = await load(`
<text name="t" isLatex>\\frac{1}{2}</text><number name="n" extend="$t"/>
<latex name="lx">2^{3}</latex><number name="n2" extend="$lx"/>
<math name="m">1/4</math><number name="n3" extend="$m.latex"/>
<textInput name="c" prefill="a"/>
<conditionalContent name="cc">
  <case condition="$c = a"><latex>\\pi</latex></case>
  <else><latex>x</latex></else>
</conditionalContent>
<number name="n4" extend="$cc"/>
<latex name="lx5">hello</latex><number name="n5" extend="$lx5"/>
`);
                expect(d.diagnostics()).eqls([
                    "doenet-i0053: A `<number>` can't be made from `$lx5` while its value, “hello”, isn't a number, so it is missing until it is.",
                ]);
                expect(await d.stateValue("n", "value")).eq(0.5);
                expect(await d.stateValue("n2", "value")).eq(8);
                expect(await d.stateValue("n3", "value")).eq(0.25);
                expect(await d.stateValue("n4", "value")).closeTo(
                    Math.PI,
                    1e-12,
                );
                expect(await d.stateValue("n5", "valueMissing")).eq(true);

                await d.setText("c", "b");
                expect(d.codes()).eqls(["doenet-i0053", "doenet-i0053"]);
                expect(await d.stateValue("n4", "valueMissing")).eq(true);
                await d.reload();
                expect(d.codes()).eqls(["doenet-i0053", "doenet-i0053"]);
                expect(await d.stateValue("n", "value")).eq(0.5);
            },
        );

        // The check is made again as the text changes, also the text a
        // composite holds or a list's one entry, and as whether it is LaTeX
        // changes.
        it(
            "<number extend> follows the text it is made from",
            { tags: ["internal"] },
            async () => {
                const d = await load(`
<textInput name="ti" prefill="hello"/>
<conditionalContent name="cc"><else><text>$ti</text></else></conditionalContent>
<number name="n1" extend="$cc"/>
<group name="g"><text>$ti</text></group>
<number name="n2" extend="$g"/>
<textList name="tl">$ti</textList>
<number name="n3" extend="$tl"/>
<textInput name="c" prefill="no"/>
<text name="t" isLatex="$c = yes">\\frac{1}{2}</text>
<number name="n4" extend="$t"/>
<group name="g2"><text isLatex="$c = yes">\\frac{1}{4}</text></group>
<number name="n5" extend="$g2"/>
`);
                const names = ["n1", "n2", "n3", "n4", "n5"];
                async function missing() {
                    const result: boolean[] = [];
                    for (const name of names) {
                        result.push(await d.stateValue(name, "valueMissing"));
                    }
                    return result;
                }
                expect(d.codes()).eqls(Array(5).fill("doenet-i0053"));
                expect(await missing()).eqls([true, true, true, true, true]);

                await d.setText("ti", "5");
                await d.setText("c", "yes");
                expect(d.codes()).eqls([]);
                expect(await missing()).eqls([
                    false,
                    false,
                    false,
                    false,
                    false,
                ]);
                expect(await d.text("n1")).eq("5");
                expect(await d.text("n2")).eq("5");
                expect(await d.text("n3")).eq("5");
                expect(await d.stateValue("n4", "value")).eq(0.5);
                expect(await d.stateValue("n5", "value")).eq(0.25);

                await d.setText("ti", "hi");
                await d.setText("c", "no");
                expect(d.codes()).eqls(Array(5).fill("doenet-i0053"));
                expect(await missing()).eqls([true, true, true, true, true]);

                await d.setText("ti", "7");
                await d.reload();
                expect(d.codes()).eqls(["doenet-i0053", "doenet-i0053"]);
                expect(await d.text("n1")).eq("7");
                expect(await d.text("n3")).eq("7");
            },
        );
    },
);

describe(
    "A list tag made from a list of a type it can't be made from is an error at load (REFERENCES-2.2, #2649) @group4",
    { tags: principle("REFERENCES-2.2") },
    () => {
        for (const [what, doenetML, written, sourceType] of [
            [
                "<booleanList> of a mathList",
                `<mathList name="s">1 2</mathList><booleanList name="x" extend="$s"/>`,
                "booleanList",
                "mathList",
            ],
            [
                "<mathList> of a booleanList",
                `<booleanList name="s">true</booleanList><mathList name="x" extend="$s"/>`,
                "mathList",
                "booleanList",
            ],
            [
                "<booleanList> of a textList",
                `<textList name="s">true</textList><booleanList name="x" copy="$s"/>`,
                "booleanList",
                "textList",
            ],
        ]) {
            it(
                what,
                { tags: [...principle("DIAGNOSTICS-2.6"), "internal"] },
                async () => {
                    const d = await load(doenetML);
                    const expected = [
                        `doenet-e0065: A \`<${written}>\` can't be made from \`$s\`, which gives a \`<${sourceType}>\`. To show it as it is, write \`$s\`.`,
                    ];
                    expect(d.diagnostics()).eqls(expected);
                    await d.reload();
                    expect(d.diagnostics()).eqls(expected);
                },
            );
        }

        it(
            "list pairs that convert stay allowed",
            { tags: ["internal"] },
            async () => {
                const d = await load(`
<mathList name="ml">1 2</mathList>
<textList name="tl">a b</textList>
<numberList name="x1" extend="$ml"/>
<textList name="x2" extend="$ml"/>
<mathList name="x3" extend="$tl"/>
`);
                expect(d.diagnostics()).eqls([]);
            },
        );
    },
);

describe("An input made from a value suggests the input holding it (D65 decision 6) @group4", () => {
    it("<mathInput extend> of a math", { tags: ["internal"] }, async () => {
        const d = await load(
            `<math name="m">x</math><mathInput name="x" extend="$m"/>`,
        );
        expect(d.diagnostics()).eqls([
            "doenet-e0062: A `<mathInput>` can't be made from `$m`, a `<math>`: an input isn't the same thing as its value. To edit `$m`, write `<mathInput>$m</mathInput>`. To start from its value, write `<mathInput prefill=\"$m\"/>`.",
        ]);
    });

    it(
        "<choiceInput extend> of a text keeps bindValueTo",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `<text name="t">a</text><choiceInput name="x" extend="$t"/>`,
            );
            expect(d.diagnostics()).eqls([
                "doenet-e0062: A `<choiceInput>` can't be made from `$t`, a `<text>`: an input isn't the same thing as its value. To edit `$t`, write `<choiceInput bindValueTo=\"$t\"/>`.",
            ]);
        },
    );

    // An input whose value would be a type mix with the source's can't
    // edit it either way (D47, D68), so the input that can is named.
    for (const [written, source, sourceType, reason, fitting] of [
        [
            "booleanInput",
            '<number name="s">2</number>',
            "number",
            "a number is not true or false",
            "mathInput",
        ],
        [
            "booleanInput",
            '<math name="s">x</math>',
            "math",
            "a number is not true or false",
            "mathInput",
        ],
        [
            "booleanInput",
            '<text name="s">hi</text>',
            "text",
            "a text is not true or false",
            "textInput",
        ],
        [
            "mathInput",
            '<boolean name="s">true</boolean>',
            "boolean",
            "true or false is not a number",
            "booleanInput",
        ],
        [
            "matrixInput",
            '<boolean name="s">true</boolean>',
            "boolean",
            "true or false is not a number",
            "booleanInput",
        ],
    ]) {
        it(
            `<${written} extend> of a ${sourceType} names the <${fitting}>`,
            { tags: ["internal"] },
            async () => {
                const d = await load(
                    `${source}<${written} name="x" extend="$s"/>`,
                );
                const expected = [
                    `doenet-e0062: A \`<${written}>\` can't be made from \`$s\`, a \`<${sourceType}>\`: an input isn't the same thing as its value, and ${reason}. To edit \`$s\`, write \`<${fitting}>$s</${fitting}>\`.`,
                ];
                expect(d.diagnostics()).eqls(expected);
                await d.reload();
                expect(d.diagnostics()).eqls(expected);
            },
        );
    }

    it("the input named edits the value", { tags: ["internal"] }, async () => {
        const d = await load(`
<number name="n">2</number>
<text name="t">hi</text>
<boolean name="b">true</boolean>
<mathInput name="x1">$n</mathInput>
<textInput name="x2">$t</textInput>
<booleanInput name="x3">$b</booleanInput>
`);
        expect(d.diagnostics()).eqls([]);
        await d.setMath("x1", "5");
        expect(await d.text("n")).eq("5");
        await d.setText("x2", "bye");
        expect(await d.text("t")).eq("bye");
        await d.setBoolean("x3", false);
        expect(await d.stateValue("b", "value")).eq(false);
    });

    it(
        "the suggested form edits the value",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `<math name="m">x</math><mathInput name="mi">$m</mathInput>`,
            );
            expect(d.diagnostics()).eqls([]);
            await d.setMath("mi", "y");
            expect(await d.text("m")).eq("y");
        },
    );
});
