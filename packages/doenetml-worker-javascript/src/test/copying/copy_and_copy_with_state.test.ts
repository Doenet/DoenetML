import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { principle } from "../principles/principle";
import {
    movePoint,
    updateBooleanInputValue,
    updateMathInputValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * `copy` writes its source's DoenetML again, with no reader state and its
 * own random choices; `copyWithState` duplicates the source with its state
 * and random choices (COPIES-1.1, COPIES-1.2, #2459).
 */

/**
 * A document, its values by name, and the means to reload it from what a
 * save holds.
 */
async function loaded(doenetML: string, requestedVariantIndex = 1) {
    let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
        doenetML,
        requestedVariantIndex,
    });
    async function sv(name: string) {
        const stateVariables = await core.returnAllStateVariables(false, true);
        const idx = await resolvePathToNodeIdx(name);
        if (!stateVariables[idx]) {
            throw Error(`${name} (${idx}) is not made`);
        }
        return stateVariables[idx].stateValues;
    }
    async function reload() {
        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
            requestedVariantIndex,
            initialState: scoreState.state,
        }));
    }
    return {
        sv,
        reload,
        get core() {
            return core;
        },
        resolve: (name: string) => resolvePathToNodeIdx(name),
        diagnostics: () => getDiagnosticsByType(core),
    };
}

/** The choosing tags, each written so that two draws almost never agree. */
const CHOOSING_TAGS: {
    tag: string;
    source: string;
    value: string;
    /**
     * A sampler draws its values when it is first evaluated, on each load,
     * so neither a `copyWithState` made at load nor a reload keeps them.
     */
    sampler?: boolean;
}[] = [
    {
        tag: "select",
        source: `<select name="x" numToSelect="5">${[...Array(10).keys()]
            .map((i) => `<option><number>${i}</number></option>`)
            .join("")}</select>`,
        value: "text",
    },
    {
        tag: "selectFromSequence",
        source: `<selectFromSequence name="x" from="1" to="1000000" numToSelect="2"/>`,
        value: "text",
    },
    {
        tag: "selectRandomNumbers",
        source: `<selectRandomNumbers name="x" numToSelect="2"/>`,
        value: "text",
    },
    {
        tag: "sampleRandomNumbers",
        source: `<sampleRandomNumbers name="x" numSamples="2"/>`,
        value: "text",
        sampler: true,
    },
    {
        tag: "selectPrimeNumbers",
        source: `<selectPrimeNumbers name="x" to="100000" numToSelect="2"/>`,
        value: "text",
    },
    {
        tag: "samplePrimeNumbers",
        source: `<samplePrimeNumbers name="x" to="100000" numSamples="2"/>`,
        value: "text",
        sampler: true,
    },
    {
        tag: "shuffle",
        source: `<shuffle name="x">${[...Array(10).keys()]
            .map((i) => `<number>${i}</number>`)
            .join("")}</shuffle>`,
        value: "text",
    },
    {
        tag: "choiceInput",
        source: `<choiceInput name="x" shuffleOrder>${[...Array(10).keys()]
            .map((i) => `<choice>${i}</choice>`)
            .join("")}</choiceInput>`,
        value: "choiceOrder",
    },
];

describe("copy and copyWithState @group3", () => {
    describe("a choosing tag", () => {
        for (const { tag, source, value, sampler } of CHOOSING_TAGS) {
            const doenetML = `
<p name="p0">${source}</p>
<p name="p1"><${tag} name="c1" copy="$x"/></p>
<p name="p2"><${tag} name="c2" copy="$x"/></p>
<p name="pw"><${tag} name="w" copyWithState="$x"/></p>
`;
            /** What each of the source, the two copies and the `copyWithState` chose. */
            async function choices(doc: Awaited<ReturnType<typeof loaded>>) {
                const result: string[] = [];
                // one at a time: the core evaluates one request at a time
                for (const name of value === "text"
                    ? ["p0", "p1", "p2", "pw"]
                    : ["x", "c1", "c2", "w"]) {
                    const stateValues = await doc.sv(name);
                    result.push(
                        value === "text"
                            ? stateValues.text
                            : JSON.stringify(stateValues[value]),
                    );
                }
                return result;
            }

            it(
                `${tag}: copy draws its own values, fixed for a variant and kept through a reload; copyWithState keeps the source's`,
                // A `<choiceInput>`'s order is `choiceOrder`, not a property.
                { tags: value === "text" ? [] : ["internal"] },
                async () => {
                    for (const variant of [1, 2, 3]) {
                        const doc = await loaded(doenetML, variant);
                        const [x, c1, c2, w] = await choices(doc);
                        expect(c1, `variant ${variant}`).not.eq(x);
                        expect(c2, `variant ${variant}`).not.eq(x);
                        expect(c1, `variant ${variant}`).not.eq(c2);
                        if (!sampler) {
                            expect(w, `variant ${variant}`).eq(x);
                        }

                        // the same for a given variant (a sampler draws anew on
                        // each load, as its source does)
                        if (!sampler) {
                            const again = await loaded(doenetML, variant);
                            expect(await choices(again)).eqls([x, c1, c2, w]);
                        }

                        // and kept through a reload (a sampler's values are
                        // drawn anew on a reload, its source's too)
                        if (!sampler) {
                            await doc.reload();
                            expect(await choices(doc)).eqls([x, c1, c2, w]);
                        }
                    }
                },
            );
        }
    });

    it(
        "an input: copy starts at the prefill, copyWithState where the reader left it, each kept through a reload",
        { tags: principle("COPIES-1.1", "COPIES-1.2") },
        async () => {
            const doc = await loaded(`
<mathInput name="mi" prefill="1"/>
<graph><point name="P">(1,2)</point></graph>
<booleanInput name="show"/>
<conditionalContent condition="$show">
  <mathInput name="mic" copy="$mi"/>
  <mathInput name="miw" copyWithState="$mi"/>
  <graph><point name="Pc" copy="$P"/><point name="Pw" copyWithState="$P"/></graph>
</conditionalContent>
`);
            await updateMathInputValue({
                latex: "5",
                componentIdx: await doc.resolve("mi"),
                core: doc.core,
            });
            await movePoint({
                componentIdx: await doc.resolve("P"),
                x: 7,
                y: 8,
                core: doc.core,
            });
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await doc.resolve("show"),
                core: doc.core,
            });

            async function check() {
                expect((await doc.sv("mic")).value.tree).eq(1);
                expect((await doc.sv("miw")).value.tree).eq(5);
                expect((await doc.sv("Pc")).xs.map((x) => x.tree)).eqls([1, 2]);
                expect((await doc.sv("Pw")).xs.map((x) => x.tree)).eqls([7, 8]);
            }
            await check();

            // a copy is changed on its own, and keeps the change through a reload
            await updateMathInputValue({
                latex: "3",
                componentIdx: await doc.resolve("mic"),
                core: doc.core,
            });
            expect((await doc.sv("mic")).value.tree).eq(3);
            expect((await doc.sv("mi")).value.tree).eq(5);

            await doc.reload();
            expect((await doc.sv("mic")).value.tree).eq(3);
            expect((await doc.sv("miw")).value.tree).eq(5);
            expect((await doc.sv("Pc")).xs.map((x) => x.tree)).eqls([1, 2]);
            expect((await doc.sv("Pw")).xs.map((x) => x.tree)).eqls([7, 8]);
        },
    );

    it(
        "a copy of a select that picks more makes four new picks",
        { tags: principle("COPIES-1.1") },
        async () => {
            const doc = await loaded(`
<p name="p0"><select name="x" numToSelect="2">${[...Array(10).keys()]
                .map((i) => `<option><number>${i}</number></option>`)
                .join("")}</select></p>
<p name="p1"><select copy="$x" numToSelect="4"/></p>
`);
            expect((await doc.sv("p0")).text.split(", ").length).eq(2);
            expect((await doc.sv("p1")).text.split(", ").length).eq(4);
            expect(doc.diagnostics().errors).eqls([]);
        },
    );

    describe("copyWithState: what decides what a choosing tag chooses is an error", () => {
        const attributeCases: {
            source: string;
            copy: string;
            attribute: string;
        }[] = [
            {
                source: `<select name="x" numToSelect="2"><option>a</option><option>b</option><option>c</option></select>`,
                copy: `<select copyWithState="$x" numToSelect="3"/>`,
                attribute: "numToSelect",
            },
            {
                source: `<select name="x" numToSelect="2"><option>a</option><option>b</option><option>c</option></select>`,
                copy: `<select copyWithState="$x" numToSelect="2"/>`,
                attribute: "numToSelect",
            },
            {
                source: `<select name="x" numToSelect="2"><option>a</option><option>b</option><option>c</option></select>`,
                copy: `<select copyWithState="$x" numToSelect="$n"/>`,
                attribute: "numToSelect",
            },
            {
                source: `<select name="x"><option>a</option><option>b</option><option>c</option></select>`,
                copy: `<select copyWithState="$x" withReplacement/>`,
                attribute: "withReplacement",
            },
            {
                source: `<selectFromSequence name="x" to="10"/>`,
                copy: `<selectFromSequence copyWithState="$x" to="20"/>`,
                attribute: "to",
            },
            {
                source: `<selectFromSequence name="x" to="10"/>`,
                copy: `<selectFromSequence copyWithState="$x" exclude="3"/>`,
                attribute: "exclude",
            },
            {
                source: `<sampleRandomNumbers name="x"/>`,
                copy: `<sampleRandomNumbers copyWithState="$x" numSamples="3"/>`,
                attribute: "numSamples",
            },
            {
                source: `<sampleRandomNumbers name="x"/>`,
                copy: `<sampleRandomNumbers copyWithState="$x" type="gaussian"/>`,
                attribute: "type",
            },
            {
                source: `<choiceInput name="x"><choice>a</choice><choice>b</choice></choiceInput>`,
                copy: `<choiceInput copyWithState="$x" shuffleOrder/>`,
                attribute: "shuffleOrder",
            },
        ];
        for (const { source, copy, attribute } of attributeCases) {
            it(copy, { tags: principle("COPIES-1.3") }, async () => {
                const doc = await loaded(`
<number name="n">2</number>
<p name="p0">${source}</p>
<p name="p1">${copy}</p>
<p name="p2">${copy.replace("copyWithState", "copy")}</p>
`);
                const errors = doc.diagnostics().errors;
                expect(errors.map((e: any) => e.code)).eqls(["doenet-e0068"]);
                expect(errors[0].args.attribute).eq(attribute);
                expect(errors[0].message).contain("Use `copy`");
                expect(errors[0].position.start.line).eq(4);
                // `copy` makes a new one, which chooses again
                expect((await doc.sv("p2")).text).not.eq("");
            });
        }

        const childCases = [
            {
                source: `<select name="x"><option>a</option><option>b</option></select>`,
                copy: `<select copyWithState="$x"><option>c</option></select>`,
                childType: "option",
            },
            {
                source: `<choiceInput name="x" shuffleOrder><choice>a</choice><choice>b</choice></choiceInput>`,
                copy: `<choiceInput copyWithState="$x"><choice>c</choice></choiceInput>`,
                childType: "choice",
            },
            {
                source: `<shuffle name="x"><text>a</text><text>b</text></shuffle>`,
                copy: `<shuffle copyWithState="$x"><text>c</text></shuffle>`,
                childType: "text",
            },
        ];
        for (const { source, copy, childType } of childCases) {
            it(copy, { tags: principle("COPIES-1.3") }, async () => {
                const doc = await loaded(`
<p name="p0">${source}</p>
<p name="p1">${copy}</p>
<p name="p2">${copy.replace("copyWithState", "copy")}</p>
`);
                const errors = doc.diagnostics().errors;
                expect(errors.map((e: any) => e.code)).eqls(["doenet-e0069"]);
                expect(errors[0].args.childType).eq(childType);
                expect(errors[0].position.start.line).eq(3);
            });
        }

        it(
            "a choice added to a choiceInput that does not shuffle is allowed",
            { tags: principle("COPIES-1.3") },
            async () => {
                const doc = await loaded(`
<choiceInput name="x"><choice>a</choice><choice>b</choice></choiceInput>
<choiceInput name="w" copyWithState="$x"><choice>c</choice></choiceInput>
`);
                expect(doc.diagnostics().errors).eqls([]);
                expect((await doc.sv("w")).choiceTexts).eqls(["a", "b", "c"]);
            },
        );

        it(
            "appearance attributes are allowed and take precedence over carried state",
            { tags: principle("COPIES-1.2", "COPIES-1.3") },
            async () => {
                const doc = await loaded(`
<p name="p0"><select name="x" numToSelect="2"><option><number>1</number></option><option><number>2</number></option><option><number>3</number></option></select></p>
<p name="pw"><select copyWithState="$x" hide/></p>
<graph><point name="P">(1,2)</point><point name="Pw" copyWithState="$P" x="3"/></graph>
`);
                expect(doc.diagnostics().errors).eqls([]);
                expect((await doc.sv("pw")).text).eq("");
                expect((await doc.sv("Pw")).xs.map((x) => x.tree)).eqls([3, 2]);
            },
        );
    });

    it(
        "copyWithState of a module: a module attribute reaching a nested choice keeps the carried choices, with a warning",
        { tags: principle("PLACEMENT-1.3", "COPIES-1.3") },
        async () => {
            const doc = await loaded(`
<setup>
  <module name="m">
    <moduleAttributes><integer name="k">2</integer></moduleAttributes>
    <p name="picks"><select numToSelect="$k">${[...Array(10).keys()]
        .map((i) => `<option><number>${i}</number></option>`)
        .join("")}</select></p>
    <p name="kp">$k</p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" k="4"/>
<module name="mc" copy="$m1" k="4"/>
`);
            const source = (await doc.sv("m1.picks")).text;
            expect(source.split(", ").length).eq(2);
            // the carried choices win, and `k` takes the written value
            expect((await doc.sv("mw.picks")).text).eq(source);
            expect((await doc.sv("mw.kp")).text).eq("4");
            // a copy chooses again
            expect((await doc.sv("mc.picks")).text.split(", ").length).eq(4);

            const warnings = doc
                .diagnostics()
                .warnings.filter((w: any) => w.code === "doenet-w0186");
            expect(warnings.length).eq(1);
            expect(warnings[0].args.attribute).eq("k");
            expect(warnings[0].position.start.line).eq(10);
            expect(doc.diagnostics().errors).eqls([]);
        },
    );

    it(
        "copyWithState of a module: a module attribute reaching a nested choice through a number list keeps the carried choices",
        { tags: principle("COPIES-1.3") },
        async () => {
            const doc = await loaded(`
<setup>
  <module name="m">
    <moduleAttributes><numberList name="ex">2 3</numberList></moduleAttributes>
    <p name="picks"><selectPrimeNumbers to="30" numToSelect="4" exclude="$ex"/></p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" ex="5 7 11 13 17"/>
`);
            expect((await doc.sv("mw.picks")).text).eq(
                (await doc.sv("m1.picks")).text,
            );
            expect(
                doc
                    .diagnostics()
                    .warnings.filter((w: any) => w.code === "doenet-w0186")
                    .map((w: any) => w.args.attribute),
            ).eqls(["ex"]);
            expect(doc.diagnostics().errors).eqls([]);
        },
    );

    for (const { list, type, written, given } of [
        {
            list: "mathList",
            type: 'to="30"',
            written: "2 3",
            given: "5 7 11 13 17",
        },
        {
            list: "textList",
            type: 'type="letters" from="a" to="z"',
            written: "b c",
            given: "d e f g h",
        },
    ]) {
        it(
            `copyWithState of a module: a module attribute reaching a nested choice through a ${list} keeps the carried choices`,
            { tags: ["internal"] },
            async () => {
                // the `exclude` of a `<selectFromSequence>`, a list of the
                // sequence's type, held at the value the source chose with
                // (#2477 item 2)
                const doc = await loaded(`
<setup>
  <module name="m">
    <moduleAttributes><${list} name="ex">${written}</${list}></moduleAttributes>
    <p name="picks"><selectFromSequence name="s" ${type} numToSelect="4" exclude="$ex"/></p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" ex="${given}"/>
`);
                expect((await doc.sv("mw.picks")).text).eq(
                    (await doc.sv("m1.picks")).text,
                );
                // what it excludes is held at what the source chose with
                expect((await doc.sv("mw.s")).exclude).eqls(
                    (await doc.sv("m1.s")).exclude,
                );
                expect(
                    doc
                        .diagnostics()
                        .warnings.filter((w: any) => w.code === "doenet-w0186")
                        .map((w: any) => w.args.attribute),
                ).eqls(["ex"]);
                expect(doc.diagnostics().errors).eqls([]);
            },
        );
    }

    it(
        "copyWithState of a module: a module attribute reaching a nested choice through a one-entry list whose entry is written with a space keeps the carried choices",
        { tags: ["internal"] },
        async () => {
            // `2x` is written `2 x`, which the list rule alone would read as two
            // entries (#2553 item 3)
            const doc = await loaded(`
<setup>
  <module name="m">
    <moduleAttributes><mathList name="ex">2x</mathList></moduleAttributes>
    <p name="picks"><selectFromSequence name="s" type="math" from="x" step="x" length="5" numToSelect="3" exclude="$ex"/></p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" ex="3x"/>
`);
            expect((await doc.sv("mw.picks")).text).eq(
                (await doc.sv("m1.picks")).text,
            );
            // what it excludes is held at what the source chose with
            const exclude = (await doc.sv("mw.s")).exclude;
            expect(exclude.map((e: any) => e.tree)).eqls([["*", 2, "x"]]);
            expect(exclude.map((e: any) => e.tree)).eqls(
                (await doc.sv("m1.s")).exclude.map((e: any) => e.tree),
            );
            expect(
                doc
                    .diagnostics()
                    .warnings.filter((w: any) => w.code === "doenet-w0186")
                    .map((w: any) => w.args.attribute),
            ).eqls(["ex"]);
            expect(
                doc
                    .diagnostics()
                    .errors.map((e: any) => e.code + " " + e.message),
            ).eqls([]);
        },
    );

    it(
        "copyWithState of a module: a module attribute reaching a nested choice through a one-entry text list whose entry holds a space keeps the carried choices",
        { tags: ["internal"] },
        async () => {
            // No text written as a list by the rule reads back as one text entry
            // holding a space, so the list is held with its entries split at
            // commas (`_listSplitting`, #2598 item 4). `a b` is not a letter, so
            // the source excludes nothing; read as two entries, the copy would
            // exclude `a` and `b`.
            const doenetML = `
<setup>
  <module name="m">
    <moduleAttributes><textList name="ex"><text>a b</text></textList></moduleAttributes>
    <p name="picks"><selectFromSequence name="s" type="letters" from="a" to="e" numToSelect="5" exclude="$ex"/></p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" ex="c"/>
`;
            for (const variant of [1, 2, 3]) {
                const doc = await loaded(doenetML, variant);
                async function check() {
                    const source = (await doc.sv("m1.s")).selectedValues;
                    expect([...source].sort()).eqls(["a", "b", "c", "d", "e"]);
                    expect((await doc.sv("mw.s")).selectedValues).eqls(source);
                    // what it excludes is held at what the source chose with
                    expect((await doc.sv("mw.s")).exclude).eqls(
                        (await doc.sv("m1.s")).exclude,
                    );
                    return source;
                }
                const before = await check();
                expect(
                    doc
                        .diagnostics()
                        .warnings.filter((w: any) => w.code === "doenet-w0186")
                        .map((w: any) => w.args.attribute),
                ).eqls(["ex"]);
                expect(doc.diagnostics().errors).eqls([]);
                await doc.reload();
                expect(await check()).eqls(before);
            }
        },
    );

    for (const [form, open, close] of [
        [
            "repeatForSequence",
            `<repeatForSequence name="r" length="2">`,
            `</repeatForSequence>`,
        ],
        ["repeat", `<repeat name="r" for="x y" valueName="v">`, `</repeat>`],
    ]) {
        it(
            `copyWithState of a module: a one-entry text list whose entry holds a space, reaching a choice in a ${form} template, keeps the carried choices`,
            { tags: ["internal"] },
            async () => {
                // As above, held at what each of the source's iterations chose
                // with (#2598 item 4): read as written on the copy, `c` would be
                // excluded.
                const doenetML = `
<setup>
  <module name="m">
    <moduleAttributes><textList name="ex"><text>a b</text></textList></moduleAttributes>
    <p name="picks">${open}<selectFromSequence name="s" type="letters" from="a" to="e" numToSelect="5" exclude="$ex"/>${close}</p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" ex="c"/>
`;
                const doc = await loaded(doenetML);
                async function check() {
                    const source = (await doc.sv("m1.picks")).text;
                    expect(source.split(", ").length).eq(10);
                    expect((await doc.sv("mw.picks")).text).eq(source);
                    for (const iter of [1, 2]) {
                        expect((await doc.sv(`mw.r[${iter}].s`)).exclude).eqls(
                            (await doc.sv(`m1.r[${iter}].s`)).exclude,
                        );
                    }
                }
                await check();
                expect(
                    doc
                        .diagnostics()
                        .warnings.filter((w: any) => w.code === "doenet-w0186")
                        .map((w: any) => w.args.attribute),
                ).eqls(["ex"]);
                expect(doc.diagnostics().errors).eqls([]);
                await doc.reload();
                await check();
            },
        );
    }

    for (const tag of ["selectRandomNumbers", "selectFromSequence"]) {
        it(
            `copyWithState of a section: a ${tag} whose range comes from a group written later selects once, from the range (#2553 item 2)`,
            { tags: principle("CHOICES-2.7", "COPIES-1.3") },
            async () => {
                // The selection is made once its parameters are there, whatever
                // order the document is written in (CHOICES-2.7), so the copy carries
                // a selection from the range, not one made without it.
                const doenetML = `
<section name="sec"><${tag} name="s" from="$g.a" to="$g.b" numToSelect="2"/></section>
<section name="sec2" copyWithState="$sec"/>
<group name="g"><number name="a">1</number><number name="b">10</number></group>
`;
                for (const variant of [1, 2, 3]) {
                    const doc = await loaded(doenetML, variant);
                    async function check() {
                        const source = (await doc.sv("s")).selectedValues;
                        expect(source.length).eq(2);
                        for (const x of source) {
                            expect(x).within(1, 10);
                        }
                        expect((await doc.sv("sec2.s")).selectedValues).eqls(
                            source,
                        );
                        return source;
                    }
                    const before = await check();
                    expect(doc.diagnostics().errors).eqls([]);
                    await doc.reload();
                    expect(await check()).eqls(before);
                }
            },
        );
    }

    it(
        "copyWithState of a container keeps the draws of a copy inside it of a source inside it",
        { tags: principle("COPIES-1.3") },
        async () => {
            for (const variant of [1, 2, 3]) {
                const doc = await loaded(
                    `
<group name="g">
  <p name="ps"><selectFromSequence name="s" to="1000000" numToSelect="3"/></p>
  <p name="pc"><selectFromSequence copy="$s"/></p>
</group>
<group name="g2" copyWithState="$g"/>
`,
                    variant,
                );
                const values: string[] = [];
                for (const name of ["g.ps", "g.pc", "g2.ps", "g2.pc"]) {
                    values.push((await doc.sv(name)).text);
                }
                expect(values[1], `variant ${variant}`).not.eq(values[0]);
                expect(values[2], `variant ${variant}`).eq(values[0]);
                expect(values[3], `variant ${variant}`).eq(values[1]);
            }
        },
    );

    it(
        "each copy of a module draws its own values",
        { tags: principle("PLACEMENT-1.3", "COPIES-1.1") },
        async () => {
            const doc = await loaded(`
<setup>
  <module name="m">
    <p name="v"><selectFromSequence from="1" to="1000000" /></p>
  </module>
</setup>
<module name="a" copy="$m"/>
<module name="b" copy="$m"/>
<module name="c" copyWithState="$a"/>
`);
            const a = (await doc.sv("a.v")).text;
            expect((await doc.sv("b.v")).text).not.eq(a);
            expect((await doc.sv("c.v")).text).eq(a);
        },
    );

    it(
        "a copy of a copyWithState starts as its source was written, through a reload",
        { tags: principle("COPIES-1.1") },
        async () => {
            const doc = await loaded(`
<mathInput name="mi" prefill="1"/>
<graph><point name="P">(1,2)</point></graph>
<booleanInput name="show"/>
<conditionalContent condition="$show">
  <mathInput name="w" copyWithState="$mi"/>
  <mathInput name="c" copy="$w"/>
  <mathInput name="ww" copyWithState="$w"/>
  <graph><point name="Pw" copyWithState="$P"/><point name="Pc" copy="$Pw"/></graph>
</conditionalContent>
`);
            await updateMathInputValue({
                latex: "5",
                componentIdx: await doc.resolve("mi"),
                core: doc.core,
            });
            await movePoint({
                componentIdx: await doc.resolve("P"),
                x: 7,
                y: 8,
                core: doc.core,
            });
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await doc.resolve("show"),
                core: doc.core,
            });
            async function check() {
                expect((await doc.sv("w")).value.tree).eq(5);
                expect((await doc.sv("c")).value.tree).eq(1);
                expect((await doc.sv("ww")).value.tree).eq(5);
                expect((await doc.sv("Pw")).xs.map((x) => x.tree)).eqls([7, 8]);
                expect((await doc.sv("Pc")).xs.map((x) => x.tree)).eqls([1, 2]);
            }
            await check();
            await doc.reload();
            await check();
        },
    );

    it("a copy of an extend does not take a reader's write to a literal attribute", async () => {
        const doc = await loaded(`
<text name="t" hide="false">a</text>
<text name="e" extend="$t"/>
<booleanInput name="b" bindValueTo="$t.hide"/>
<booleanInput name="show"/>
<conditionalContent condition="$show">
  <text name="c" copy="$e"/>
  <text name="w" copyWithState="$e"/>
</conditionalContent>
`);
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await doc.resolve("b"),
            core: doc.core,
        });
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await doc.resolve("show"),
            core: doc.core,
        });
        expect((await doc.sv("e")).hidden).eq(true);
        expect((await doc.sv("c")).hidden).eq(false);
        expect((await doc.sv("w")).hidden).eq(true);
    });

    it("a copy of a copyWithState does not take a reader's write to a literal attribute it carried, through a reload", async () => {
        const doc = await loaded(`
<text name="t" hide="false">hi</text>
<booleanInput name="b" bindValueTo="$t.hide"/>
<booleanInput name="show"/>
<conditionalContent condition="$show">
  <text name="w" copyWithState="$t"/>
  <text name="c" copy="$w"/>
  <text name="ww" copyWithState="$w"/>
  <text name="cww" copy="$ww"/>
</conditionalContent>
`);
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await doc.resolve("b"),
            core: doc.core,
        });
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await doc.resolve("show"),
            core: doc.core,
        });
        async function check() {
            expect((await doc.sv("t")).hidden).eq(true);
            expect((await doc.sv("w")).hidden).eq(true);
            expect((await doc.sv("c")).hidden).eq(false);
            expect((await doc.sv("ww")).hidden).eq(true);
            expect((await doc.sv("cww")).hidden).eq(false);
        }
        await check();
        await doc.reload();
        await check();
    });

    it("a copy of a copyWithState of a point written with a reference starts as written, through a reload", async () => {
        const doc = await loaded(`
<math name="a">1</math>
<graph><point name="P">($a, 0)</point></graph>
<booleanInput name="show"/>
<conditionalContent condition="$show">
  <graph>
    <point name="Pw" copyWithState="$P"/>
    <point name="Pc" copy="$Pw"/>
    <point name="Pww" copyWithState="$Pw"/>
    <point name="Pcww" copy="$Pww"/>
  </graph>
</conditionalContent>
`);
        await movePoint({
            componentIdx: await doc.resolve("P"),
            x: 1,
            y: 7,
            core: doc.core,
        });
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await doc.resolve("show"),
            core: doc.core,
        });
        async function check() {
            const xs = async (name: string) =>
                (await doc.sv(name)).xs.map((x: any) => x.tree);
            expect(await xs("P")).eqls([1, 7]);
            expect(await xs("Pw")).eqls([1, 7]);
            expect(await xs("Pc")).eqls([1, 0]);
            expect(await xs("Pww")).eqls([1, 7]);
            expect(await xs("Pcww")).eqls([1, 0]);
        }
        await check();
        await doc.reload();
        await check();
    });

    for (const repeat of [
        `<repeatForSequence name="r" from="1" to="2" valueName="v">`,
        `<repeat name="r" for="1 2" valueName="v">`,
    ]) {
        const tag = repeat.split(" ")[0].slice(1);
        it(`${tag}: a copy of a member of a copyWithState starts as written, through a reload`, async () => {
            const doc = await loaded(`
${repeat}
  <mathInput name="mi" prefill="1"/>
  <text name="t" hide="false">$v</text>
</${tag}>
<booleanInput name="b" bindValueTo="$r[1].t.hide"/>
<booleanInput name="show"/>
<conditionalContent condition="$show">
  <${tag} name="rw" copyWithState="$r"/>
  <mathInput name="c" copy="$rw[1].mi"/>
  <text name="ct" copy="$rw[1].t"/>
  <${tag} name="rc" copy="$rw"/>
</conditionalContent>
`);
            await updateMathInputValue({
                latex: "5",
                componentIdx: await doc.resolve("r[1].mi"),
                core: doc.core,
            });
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await doc.resolve("b"),
                core: doc.core,
            });
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await doc.resolve("show"),
                core: doc.core,
            });
            async function check() {
                expect((await doc.sv("rw[1].mi")).value.tree).eq(5);
                expect((await doc.sv("rw[1].t")).hidden).eq(true);
                expect((await doc.sv("c")).value.tree).eq(1);
                expect((await doc.sv("ct")).hidden).eq(false);
                expect((await doc.sv("rc[1].mi")).value.tree).eq(1);
                expect((await doc.sv("rc[1].t")).hidden).eq(false);
            }
            await check();
            await doc.reload();
            await check();
        });
    }

    it(
        "a copy of an extend of an input starts at the prefill",
        { tags: principle("COPIES-1.1") },
        async () => {
            const doc = await loaded(`
<mathInput name="mi" prefill="1"/>
<mathInput extend="$mi" name="e"/>
<booleanInput name="show"/>
<conditionalContent condition="$show">
  <mathInput name="c" copy="$e"/>
  <mathInput name="w" copyWithState="$e"/>
</conditionalContent>
`);
            await updateMathInputValue({
                latex: "5",
                componentIdx: await doc.resolve("mi"),
                core: doc.core,
            });
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await doc.resolve("show"),
                core: doc.core,
            });
            expect((await doc.sv("e")).value.tree).eq(5);
            expect((await doc.sv("c")).value.tree).eq(1);
            expect((await doc.sv("w")).value.tree).eq(5);
            await doc.reload();
            expect((await doc.sv("c")).value.tree).eq(1);
            expect((await doc.sv("w")).value.tree).eq(5);
        },
    );

    it(
        "a copy of a property or a list entry keeps the value it was made with through a reload",
        { tags: ["internal"] },
        async () => {
            const doc = await loaded(`
<mathInput name="mi" prefill="1"/>
<mathList name="ml">1 2</mathList>
<mathInput name="mi2" bindValueTo="$ml[1]"/>
<math name="v" extend="$mi.value"/>
<math name="c" copy="$mi.value"/>
<math name="d" copy="$ml[1]"/>
<math name="cv" copy="$v"/>
`);
            async function check() {
                expect((await doc.sv("c")).value.tree).eq(1);
                expect((await doc.sv("d")).value.tree).eq(1);
                expect((await doc.sv("cv")).value.tree).eq(1);
            }
            await check();
            await updateMathInputValue({
                latex: "5",
                componentIdx: await doc.resolve("mi"),
                core: doc.core,
            });
            await updateMathInputValue({
                latex: "6",
                componentIdx: await doc.resolve("mi2"),
                core: doc.core,
            });
            expect((await doc.sv("ml")).maths.map((m: any) => m.tree)).eqls([
                6, 2,
            ]);
            await check();
            await doc.reload();
            expect((await doc.sv("mi")).value.tree).eq(5);
            expect((await doc.sv("ml")).maths.map((m: any) => m.tree)).eqls([
                6, 2,
            ]);
            await check();
        },
    );

    for (const repeat of [
        `<repeatForSequence name="r" from="1" to="2" valueName="v">`,
        `<repeat name="r" for="1 2" valueName="v">`,
    ]) {
        const tag = repeat.split(" ")[0].slice(1);
        it(
            `${tag}: a copy starts at the prefill and draws its own values; copyWithState keeps both`,
            { tags: principle("COPIES-1.1", "COPIES-1.2", "COPIES-1.3") },
            async () => {
                const doc = await loaded(`
${repeat}
  <mathInput name="mi" prefill="1"/>
  <p name="s"><selectFromSequence to="1000000" numToSelect="3"/></p>
  <point name="Q">($v, 0)</point>
</${tag}>
<booleanInput name="show"/>
<conditionalContent condition="$show">
  <${tag} name="rc" copy="$r"/>
  <${tag} name="rw" copyWithState="$r"/>
</conditionalContent>
`);
                await updateMathInputValue({
                    latex: "5",
                    componentIdx: await doc.resolve("r[1].mi"),
                    core: doc.core,
                });
                await updateBooleanInputValue({
                    boolean: true,
                    componentIdx: await doc.resolve("show"),
                    core: doc.core,
                });
                async function check() {
                    for (const i of [1, 2]) {
                        const s = (await doc.sv(`r[${i}].s`)).text;
                        expect((await doc.sv(`rc[${i}].s`)).text).not.eq(s);
                        expect((await doc.sv(`rw[${i}].s`)).text).eq(s);
                        // a reference to the value resolves in each iteration
                        for (const r of ["r", "rc", "rw"]) {
                            expect(
                                (await doc.sv(`${r}[${i}].Q`)).xs.map(
                                    (x: any) => x.tree,
                                ),
                            ).eqls([i, 0]);
                        }
                    }
                    expect((await doc.sv("rc[1].mi")).value.tree).eq(1);
                    expect((await doc.sv("rw[1].mi")).value.tree).eq(5);
                }
                await check();
                await doc.reload();
                await check();
            },
        );
    }

    it("copyWithState of a module: a module attribute reaching a choice through another component keeps the carried choices", async () => {
        const doc = await loaded(`
<setup>
  <module name="m">
    <moduleAttributes><integer name="k">1</integer></moduleAttributes>
    <integer name="n">$k+1</integer>
    <p name="picks"><select numToSelect="$n">${[...Array(10).keys()]
        .map((i) => `<option><number>${i}</number></option>`)
        .join("")}</select></p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" k="3"/>
`);
        const source = (await doc.sv("m1.picks")).text;
        expect(source.split(", ").length).eq(2);
        expect((await doc.sv("mw.picks")).text).eq(source);
        expect(
            doc
                .diagnostics()
                .warnings.filter((w: any) => w.code === "doenet-w0186")
                .map((w: any) => w.args.attribute),
        ).eqls(["k"]);
        expect(doc.diagnostics().errors).eqls([]);
    });

    it("a copy of a copyWithState of a property's copy keeps the value captured, not a reader's write to it, through a reload", async () => {
        const doc = await loaded(`
<mathInput name="mi" prefill="1"/>
<math name="v" extend="$mi.value"/>
<math name="w" copyWithState="$v"/>
<mathInput name="wi" bindValueTo="$w"/>
<booleanInput name="show"/>
<conditionalContent condition="$show">
  <math name="c" copy="$w"/>
  <math name="ww" copyWithState="$w"/>
  <math name="cww" copy="$ww"/>
</conditionalContent>
`);
        await updateMathInputValue({
            latex: "5",
            componentIdx: await doc.resolve("mi"),
            core: doc.core,
        });
        await updateMathInputValue({
            latex: "7",
            componentIdx: await doc.resolve("wi"),
            core: doc.core,
        });
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await doc.resolve("show"),
            core: doc.core,
        });
        async function check() {
            expect((await doc.sv("v")).value.tree).eq(5);
            expect((await doc.sv("w")).value.tree).eq(7);
            expect((await doc.sv("c")).value.tree).eq(1);
            expect((await doc.sv("ww")).value.tree).eq(7);
            expect((await doc.sv("cww")).value.tree).eq(1);
        }
        await check();
        await doc.reload();
        await check();
    });

    it(
        "copyWithState of a module: a module attribute reaching a choice through a point's coordinates is an error at load",
        { tags: principle("CHOICES-2.6") },
        async () => {
            // A point's coordinate isn't a form the load-time check can
            // analyse, so a selection can't read one (CHOICES-2.6): the select
            // is an error in every instance of the module, and has no choices
            // to carry.
            const doc = await loaded(`
<setup>
  <module name="m">
    <moduleAttributes><integer name="k">2</integer></moduleAttributes>
    <point name="P">($k, 0)</point>
    <p name="picks"><select numToSelect="$P.x">${[...Array(10).keys()]
        .map((i) => `<option><number>${i}</number></option>`)
        .join("")}</select></p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" k="4"/>
`);
            expect(doc.diagnostics().errors.map((e: any) => e.code)).eqls([
                "doenet-e0074",
            ]);
        },
    );

    it(
        "a copy of a copyWithState of a module chooses again from the module attribute written on it",
        { tags: principle("COPIES-1.1") },
        async () => {
            const doc = await loaded(`
<setup>
  <module name="m">
    <moduleAttributes><integer name="k">2</integer></moduleAttributes>
    <p name="picks"><select numToSelect="$k">${[...Array(10).keys()]
        .map((i) => `<option><number>${i}</number></option>`)
        .join("")}</select></p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" k="4"/>
<module name="mc" copy="$mw" k="6"/>
<module name="mww" copyWithState="$mw"/>
<module name="mcww" copy="$mww" k="5"/>
`);
            async function check() {
                const source = (await doc.sv("m1.picks")).text;
                expect(source.split(", ").length).eq(2);
                expect((await doc.sv("mw.picks")).text).eq(source);
                expect((await doc.sv("mww.picks")).text).eq(source);
                expect((await doc.sv("mc.picks")).text.split(", ").length).eq(
                    6,
                );
                expect((await doc.sv("mcww.picks")).text.split(", ").length).eq(
                    5,
                );
            }
            await check();
            await doc.reload();
            await check();
        },
    );

    it("a copy of an extend of a copyWithState of a module chooses again from the module attribute written on it", async () => {
        // The extend reads the module's frozen choice attribute from what it
        // shadows (`serializeShadowedAttributes`), so the definition written
        // for it has to come along from there too.
        const doc = await loaded(`
<setup>
  <module name="m">
    <moduleAttributes><integer name="k">2</integer></moduleAttributes>
    <p name="picks"><select numToSelect="$k">${[...Array(10).keys()]
        .map((i) => `<option><number>${i}</number></option>`)
        .join("")}</select></p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" k="4"/>
<module name="me" extend="$mw"/>
<module name="mc" copy="$me" k="6"/>
<module name="mc2" copy="$mc" k="3"/>
<module name="mee" extend="$me"/>
<module name="mce" copy="$mee" k="7"/>
<module name="mwe" copyWithState="$me"/>
<module name="mcwe" copy="$mwe" k="5"/>
`);
        async function check() {
            const source = (await doc.sv("m1.picks")).text;
            expect(source.split(", ").length).eq(2);
            expect((await doc.sv("mw.picks")).text).eq(source);
            expect((await doc.sv("me.picks")).text).eq(source);
            expect((await doc.sv("mwe.picks")).text).eq(source);
            expect((await doc.sv("mc.picks")).text.split(", ").length).eq(6);
            expect((await doc.sv("mc2.picks")).text.split(", ").length).eq(3);
            expect((await doc.sv("mee.picks")).text).eq(source);
            expect((await doc.sv("mce.picks")).text.split(", ").length).eq(7);
            expect((await doc.sv("mcwe.picks")).text.split(", ").length).eq(5);
        }
        await check();
        await doc.reload();
        await check();
    });

    it("copyWithState of a module: a module attribute reaching a choice inside an attribute component keeps the carried choices", async () => {
        const doc = await loaded(`
<setup>
  <module name="m">
    <moduleAttributes><integer name="k">1000000</integer></moduleAttributes>
    <angle name="a"><selectFromSequence from="1" to="$k"/></angle>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" k="3"/>
`);
        expect((await doc.sv("mw.a")).radians.tree).eq(
            (await doc.sv("m1.a")).radians.tree,
        );
        expect(
            doc
                .diagnostics()
                .warnings.filter((w: any) => w.code === "doenet-w0186")
                .map((w: any) => w.args.attribute),
        ).eqls(["k"]);
        expect(doc.diagnostics().errors).eqls([]);
    });

    it("copyWithState of a module: a module attribute reaching a selectable-type attribute of a choice keeps the carried choices", async () => {
        const doc = await loaded(`
<setup>
  <module name="m">
    <moduleAttributes><integer name="k">1000000</integer></moduleAttributes>
    <p name="picks"><selectFromSequence from="1" to="$k" numToSelect="2"/></p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" k="3"/>
<module name="mc" copy="$mw" k="2"/>
`);
        expect((await doc.sv("mw.picks")).text).eq(
            (await doc.sv("m1.picks")).text,
        );
        expect((await doc.sv("mc.picks")).text).oneOf(["1, 2", "2, 1"]);
        expect(
            doc
                .diagnostics()
                .warnings.filter((w: any) => w.code === "doenet-w0186")
                .map((w: any) => w.args.attribute),
        ).eqls(["k"]);
        expect(doc.diagnostics().errors).eqls([]);
    });

    it(
        "copyWithState: a label or description added to a shuffled choiceInput is allowed",
        { tags: ["internal"] },
        async () => {
            const doc = await loaded(`
<choiceInput name="x" shuffleOrder><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>
<choiceInput name="w" copyWithState="$x"><label>Pick one</label><description><p>Some choices</p></description><shortDescription>choices</shortDescription></choiceInput>
`);
            expect(doc.diagnostics().errors).eqls([]);
            expect((await doc.sv("w")).label).eq("Pick one");
            expect((await doc.sv("w")).choiceOrder).eqls(
                (await doc.sv("x")).choiceOrder,
            );

            // a choice added with them is still an error, also one written as a
            // reference. A choice can only be copied (ANSWERS-2.2), so an extend of one
            // is its own error too.
            for (const [added, codes] of [
                [`<choice>d</choice>`, ["doenet-e0069"]],
                [`<choice copy="$c"/>`, ["doenet-e0069"]],
                [`<choice extend="$c"/>`, ["doenet-e0078", "doenet-e0069"]],
            ]) {
                const withChoice = await loaded(`
<choiceInput name="x" shuffleOrder><choice name="c">a</choice><choice>b</choice><choice>c</choice></choiceInput>
<choiceInput name="w" copyWithState="$x"><label>Pick one</label>${added}</choiceInput>
`);
                expect(
                    withChoice.diagnostics().errors.map((e: any) => e.code),
                    added as string,
                ).eqls(codes);
            }
        },
    );

    it("copyWithState of a module: a module attribute reaching a choice through a reference's index keeps the carried choices", async () => {
        const doc = await loaded(`
<setup>
  <module name="m">
    <moduleAttributes><integer name="k">1</integer></moduleAttributes>
    <numberList name="ns">1 3</numberList>
    <p name="picks"><select numToSelect="$ns[$k]">${[...Array(10).keys()]
        .map((i) => `<option><number>${i}</number></option>`)
        .join("")}</select></p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" k="2"/>
<module name="mc" copy="$mw" k="2"/>
`);
        const source = (await doc.sv("m1.picks")).text;
        expect(source.split(", ").length).eq(1);
        expect((await doc.sv("mw.picks")).text).eq(source);
        expect((await doc.sv("mc.picks")).text.split(", ").length).eq(3);
        expect(
            doc
                .diagnostics()
                .warnings.filter((w: any) => w.code === "doenet-w0186")
                .map((w: any) => w.args.attribute),
        ).eqls(["k"]);
        expect(doc.diagnostics().errors).eqls([]);
    });

    it("a copy of a value reference in a container holds the value it captured through a reload", async () => {
        // The container is a list, as an index never selects a child of a
        // group (NAMES-1.3).
        const doc = await loaded(`
<math name="m">x</math>
<mathList name="g">$m</mathList>
<math name="c" copy="$g[1]"/>
<mathInput name="mi" bindValueTo="$m"/>
`);
        expect((await doc.sv("c")).value.tree).eq("x");
        await updateMathInputValue({
            latex: "y",
            componentIdx: await doc.resolve("mi"),
            core: doc.core,
        });
        async function check() {
            expect((await doc.sv("m")).value.tree).eq("y");
            expect((await doc.sv("c")).value.tree).eq("x");
        }
        await check();
        await doc.reload();
        await check();
    });

    it("a copy of a copyWithState of a value reference in a container holds the value captured, not a reader's write to it, through a reload", async () => {
        // The container is a list, as an index never selects a child of a
        // group (NAMES-1.3).
        const doc = await loaded(`
<math name="m">x</math>
<mathList name="g">$m</mathList>
<math name="w" copyWithState="$g[1]"/>
<math name="c" copy="$w"/>
<mathInput name="wi" bindValueTo="$w"/>
<booleanInput name="show"/>
<conditionalContent condition="$show">
  <math name="c2" copy="$w"/>
</conditionalContent>
`);
        expect((await doc.sv("w")).value.tree).eq("x");
        expect((await doc.sv("c")).value.tree).eq("x");
        await updateMathInputValue({
            latex: "y",
            componentIdx: await doc.resolve("wi"),
            core: doc.core,
        });
        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await doc.resolve("show"),
            core: doc.core,
        });
        async function check() {
            expect((await doc.sv("m")).value.tree).eq("x");
            expect((await doc.sv("w")).value.tree).eq("y");
            expect((await doc.sv("c")).value.tree).eq("x");
            expect((await doc.sv("c2")).value.tree).eq("x");
        }
        await check();
        await doc.reload();
        await check();
    });

    it("copyWithState of a module: a module attribute reaching a choice attribute written on a copy of a choosing tag keeps the carried choices", async () => {
        const doc = await loaded(`
<p name="ps"><select name="s">${[...Array(10).keys()]
            .map((i) => `<option><number>${i}</number></option>`)
            .join("")}</select></p>
<setup>
  <module name="m">
    <moduleAttributes><integer name="k">2</integer></moduleAttributes>
    <p name="picks"><select copy="$s" numToSelect="$k"/></p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" k="4"/>
<module name="mc" copy="$mw" k="5"/>
<module name="mww" copyWithState="$mw"/>
<module name="mcww" copy="$mww" k="3"/>
`);
        async function check() {
            const source = (await doc.sv("m1.picks")).text;
            expect(source.split(", ").length).eq(2);
            expect((await doc.sv("mw.picks")).text).eq(source);
            expect((await doc.sv("mww.picks")).text).eq(source);
            // a copy chooses again from the module attribute written on it
            expect((await doc.sv("mc.picks")).text.split(", ").length).eq(5);
            expect((await doc.sv("mcww.picks")).text.split(", ").length).eq(3);
        }
        await check();
        expect(
            doc
                .diagnostics()
                .warnings.filter((w: any) => w.code === "doenet-w0186")
                .map((w: any) => w.args.attribute),
        ).eqls(["k"]);
        expect(doc.diagnostics().errors).eqls([]);
        await doc.reload();
        await check();
    });

    it("copyWithState of a module: a choice attribute written on an extend of a choosing tag is an error, which the copy keeps", async () => {
        // An extend can't change what its source chooses (D32), so its
        // `numToSelect` is an error, and nothing is chosen again.
        const doc = await loaded(`
<p name="ps"><select name="s">${[...Array(10).keys()]
            .map((i) => `<option><number>${i}</number></option>`)
            .join("")}</select></p>
<setup>
  <module name="m">
    <moduleAttributes><integer name="k">2</integer></moduleAttributes>
    <p name="picks"><select extend="$s" numToSelect="$k"/></p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" k="4"/>
<module name="mc" copy="$mw" k="5"/>
`);
        async function check() {
            expect((await doc.sv("m1.picks")).text).eq("");
            expect((await doc.sv("mw.picks")).text).eq("");
            expect((await doc.sv("mc.picks")).text).eq("");
        }
        await check();
        expect(new Set(doc.diagnostics().errors.map((e: any) => e.code))).eqls(
            new Set(["doenet-e0056"]),
        );
        await doc.reload();
        await check();
    });

    it("a copy of a container holding a choosing tag written with copy keeps its choices", async () => {
        // The copy waits for the selects in the container to be expanded
        // (`unlinkedSelectsExpanded`), which includes one a `_copy` that is
        // not yet expanded stands for, in the container's replacements.
        const doc = await loaded(`
<p name="ps"><select name="s">${[...Array(10).keys()]
            .map((i) => `<option><number>${i}</number></option>`)
            .join("")}</select></p>
<group name="g"><p name="picks"><select copy="$s" numToSelect="2"/></p></group>
<group name="gc" copy="$g"/>
<group name="gw" copyWithState="$g"/>
`);
        const source = (await doc.sv("g.picks")).text;
        expect(source.split(", ").length).eq(2);
        expect((await doc.sv("gc.picks")).text.split(", ").length).eq(2);
        expect((await doc.sv("gw.picks")).text).eq(source);
    });

    it("copyWithState: text added to a shuffle or a select made from text is an error, whitespace is not", async () => {
        for (const { source, copy, kind } of [
            {
                source: `<shuffle name="x">1 2 3</shuffle>`,
                copy: `<shuffle name="w" copyWithState="$x">4 5</shuffle>`,
                kind: "text",
            },
            {
                source: `<shuffle name="x">a b c</shuffle>`,
                copy: `<shuffle name="w" copyWithState="$x">d</shuffle>`,
                kind: "text",
            },
            {
                source: `<shuffle name="x"><text>a</text><text>b</text></shuffle>`,
                copy: `<shuffle name="w" copyWithState="$x">c</shuffle>`,
                kind: "text",
            },
            {
                // made into options by the select's sugar
                source: `<select name="x">a b c</select>`,
                copy: `<select name="w" copyWithState="$x">d e</select>`,
                kind: "element",
            },
        ]) {
            const doc = await loaded(`
<p name="p0">${source}</p>
<p name="p1">${copy}</p>
`);
            const errors = doc.diagnostics().errors;
            expect(
                errors.map((e: any) => e.code),
                copy,
            ).eqls(["doenet-e0069"]);
            expect(errors[0].position.start.line, copy).eq(3);
            expect(errors[0].args.kind, copy).eq(kind);
            if (kind === "text") {
                expect(errors[0].message, copy).eq(
                    "Adding text to a `copyWithState` of a `<shuffle>` would add to what it chooses from, which a `copyWithState` keeps. Use `copy` to make a new `<shuffle>` that chooses again.",
                );
            }
        }

        for (const { source, copy } of [
            {
                source: `<shuffle name="x">1 2 3</shuffle>`,
                copy: `<shuffle name="w" copyWithState="$x">
</shuffle>`,
            },
            {
                source: `<select name="x">a b c</select>`,
                copy: `<select name="w" copyWithState="$x"> </select>`,
            },
        ]) {
            const doc = await loaded(`
<p name="p0">${source}</p>
<p name="p1">${copy}</p>
`);
            expect(doc.diagnostics().errors, copy).eqls([]);
            expect((await doc.sv("p1")).text, copy).eq(
                (await doc.sv("p0")).text,
            );
        }
    });
    const options = [...Array(10).keys()]
        .map((i) => `<option><number>${i}</number></option>`)
        .join("");
    for (const [form, open, close] of [
        [
            "repeatForSequence",
            `<repeatForSequence length="2">`,
            `</repeatForSequence>`,
        ],
        ["repeat", `<repeat for="a b" valueName="v">`, `</repeat>`],
    ])
        for (const [written, select] of [
            ["", `<select numToSelect="$k">${options}</select>`],
            [" written with copy", `<select copy="$s" numToSelect="$k"/>`],
        ]) {
            it(`copyWithState of a module: a module attribute reaching a choice attribute${written} in a ${form} template keeps the carried choices`, async () => {
                const doc = await loaded(`
<p name="ps"><select name="s">${options}</select></p>
<setup>
  <module name="m">
    <moduleAttributes><integer name="k">1</integer></moduleAttributes>
    <p name="picks">${open}${select}${close}</p>
    <p name="kp">$k</p>
  </module>
</setup>
<module name="m1" copy="$m"/>
<module name="mw" copyWithState="$m1" k="2"/>
<module name="mc" copy="$mw" k="3"/>
`);
                async function check() {
                    const source = (await doc.sv("m1.picks")).text;
                    expect(source.split(", ").length).eq(2);
                    // the carried choices win, and `k` takes the written value
                    expect((await doc.sv("mw.picks")).text).eq(source);
                    expect((await doc.sv("mw.kp")).text).eq("2");
                    // a copy chooses again from the module attribute written on it
                    expect(
                        (await doc.sv("mc.picks")).text.split(", ").length,
                    ).eq(6);
                }
                await check();
                expect(
                    doc
                        .diagnostics()
                        .warnings.filter((w: any) => w.code === "doenet-w0186")
                        .map((w: any) => w.args.attribute),
                ).eqls(["k"]);
                expect(doc.diagnostics().errors).eqls([]);
                await doc.reload();
                await check();
            });
        }

    it(
        "children written in a copy are read as on the tag written on its own",
        { tags: ["internal"] },
        async () => {
            // Each child is read as it would be on a `<vector>`, `<sum>`, ...
            // written on its own (#2395), where it was ignored with an "invalid
            // children" warning, and `<substitute copy>` given a child loads.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <vector name="v">(1,2)</vector>
    <vector name="vc" copy="$v">(3,4)</vector>
    <line name="l">y=x</line>
    <line name="lc" copy="$l">y=2x</line>
    <angle name="a">pi/2</angle>
    <angle name="ac" copy="$a">pi/3</angle>
    <sum name="s">1 2</sum>
    <sum name="sc" copy="$s">3</sum>
    <sortIndices name="si">3 1</sortIndices>
    <sortIndices name="sic" copy="$si">2</sortIndices>
    <mathInput name="mi" prefill="x"><label>mi</label></mathInput>
    <mathInput name="mic" copy="$mi">y</mathInput>
    <textInput name="ti" prefill="x"><label>ti</label></textInput>
    <textInput name="tic" copy="$ti">y</textInput>
    <booleanInput name="bi"><label>bi</label></booleanInput>
    <booleanInput name="bic" copy="$bi">true</booleanInput>
    <substitute name="sub" match="x" replacement="y">x+1</substitute>
    <substitute name="subc" copy="$sub">x+2</substitute>
    `,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            // The component, not its `stateValues`, is awaited, so that the
            // Rust core's lazy `stateValues` is not read as a promise.
            const component = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)];

            expect(
                (await component("vc")).stateValues.displacement.map(
                    (x: any) => x.tree,
                ),
            ).eqls([3, 4]);
            expect((await component("lc")).stateValues.equation.tree).eqls([
                "=",
                "y",
                ["*", 2, "x"],
            ]);
            expect((await component("ac")).stateValues.radians.tree).eqls([
                "/",
                "pi",
                3,
            ]);
            // the child is the sum's content, in place of the source's (D78
            // decision 2): it was added to it, `6`
            expect((await component("sc")).stateValues.value.tree).eq(3);
            expect((await component("sic")).stateValues.sortedIndices).eqls([
                2, 3, 1,
            ]);
            expect((await component("mic")).stateValues.value.tree).eq("y");
            expect((await component("tic")).stateValues.value).eq("y");
            expect((await component("bic")).stateValues.value).eq(true);
            // the child replaces the source's, as a substitute reads one
            // (REFERENCES-1.7, #2546)
            expect((await component("subc")).stateValues.value.tree).eqls([
                "+",
                "y",
                2,
            ]);

            const { errors, warnings } = getDiagnosticsByType(core);
            expect([...errors, ...warnings]).eqls([]);
        },
    );

    it("a child of an input copy binds its value, as `bindValueTo` does", async () => {
        // On an input written on its own, a child is what the input's value
        // is bound to, as with `bindValueTo`: typing writes to it. A copy
        // reads the child it is given the same way: the text and reference
        // `$x+1` are made one `<math>`, which the copy is bound to (#2395).
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <math name="x">1</math>
    <mathInput name="mi" prefill="7"/>
    <mathInput name="own">$x+1</mathInput>
    <mathInput name="child" copy="$mi">$x+1</mathInput>
    <mathInput name="attr" copy="$mi" bindValueTo="$x+1"/>
    `,
        });
        const values = async () => {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const values: Record<string, any> = {};
            for (const name of ["x", "mi", "own", "child", "attr"]) {
                values[name] =
                    stateVariables[
                        await resolvePathToNodeIdx(name)
                    ].stateValues.value.tree;
            }
            return values;
        };

        const plusOne = (x: number) => ["+", x, 1];
        expect(await values()).eqls({
            x: 1,
            mi: 7,
            own: plusOne(1),
            child: plusOne(1),
            attr: plusOne(1),
        });

        await updateMathInputValue({
            latex: "5",
            componentIdx: await resolvePathToNodeIdx("child"),
            core,
        });
        // typing 5 writes 4 to `x`, through the `+1`
        expect(await values()).eqls({
            x: 4,
            mi: 7,
            own: plusOne(4),
            child: plusOne(4),
            attr: plusOne(4),
        });

        const { errors, warnings } = getDiagnosticsByType(core);
        expect([...errors, ...warnings]).eqls([]);
    });
});

describe("descendant dependency traversal", () => {
    it(
        "checks each descendant once for unexpanded composites",
        { tags: ["internal"] },
        async () => {
            const { DescendantDependency } =
                await import("../../core/dependencies/childDependencies");
            const original =
                DescendantDependency.prototype.gatherUnexpandedComposites;
            let depth = 0;
            let visits: number[] = [];
            let maxRepeatVisits = 0;
            const spy = vi
                .spyOn(
                    DescendantDependency.prototype,
                    "gatherUnexpandedComposites",
                )
                .mockImplementation(function (this: any, ...args: any[]) {
                    if (depth === 0) {
                        visits = [];
                    }
                    visits.push(args[0].componentIdx);
                    const counts: Record<number, number> = {};
                    for (const v of visits) {
                        counts[v] = (counts[v] ?? 0) + 1;
                        maxRepeatVisits = Math.max(maxRepeatVisits, counts[v]);
                    }
                    depth++;
                    try {
                        return (original as any).apply(this, args);
                    } finally {
                        depth--;
                    }
                });
            try {
                const nested = (inner: string, n: number): string =>
                    n === 0 ? inner : `<group>${nested(inner, n - 1)}</group>`;
                const doc = await loaded(`
<p name="ps"><select name="s">${[...Array(10).keys()]
                    .map((i) => `<option><number>${i}</number></option>`)
                    .join("")}</select></p>
<group name="g">${nested(`<p name="picks"><select copy="$s" numToSelect="2"/></p>`, 6)}</group>
<group name="gc" copy="$g"/>
<group name="gw" copyWithState="$g"/>
`);
                const source = (await doc.sv("g.picks")).text;
                expect(source.split(", ").length).eq(2);
                expect((await doc.sv("gc.picks")).text.split(", ").length).eq(
                    2,
                );
                expect((await doc.sv("gw.picks")).text).eq(source);
                expect(spy).toHaveBeenCalled();
                expect(maxRepeatVisits).eq(1);
            } finally {
                spy.mockRestore();
            }
        },
    );
});

/**
 * A copy of a `<conditionalContent>` written as one is a new one, which
 * decides its own case from what its pasted DoenetML refers to, and whose
 * references keep their referents (#2476): `$n` in the copy is the `n` in
 * `s0`, not the `n` declared where the copy sits. It does so on a reload too,
 * with what the reader entered in each of its cases.
 */
describe("A copy of a conditionalContent @group4", () => {
    for (const form of ["copy", "copyWithState"]) {
        it(`${form} follows its condition and keeps its referents`, async () => {
            const r = await loaded(`
    <booleanInput name="b"/>
    <section name="s0">
      <number name="n">1</number>
      <p name="p0"><conditionalContent name="cc">
        <case condition="$b"><text>true $n</text><mathInput name="a"/></case>
        <else><text>false $n</text><mathInput name="a"/></else>
      </conditionalContent></p>
    </section>
    <section name="s1">
      <number name="n">2</number>
      <p name="p1"><conditionalContent ${form}="$s0.cc" name="cc"/></p>
    </section>
    `);
            async function setB(boolean: boolean) {
                await updateBooleanInputValue({
                    boolean,
                    componentIdx: await r.resolve("b"),
                    core: r.core,
                });
            }
            async function type(name: string, latex: string) {
                await updateMathInputValue({
                    latex,
                    componentIdx: await r.resolve(name),
                    core: r.core,
                });
            }
            expect((await r.sv("s0.p0")).text).eq("false 1＿");
            expect((await r.sv("s1.p1")).text).eq("false 1＿");
            await type("s1.cc.a", "5");
            await setB(true);
            expect((await r.sv("s0.p0")).text).eq("true 1＿");
            expect((await r.sv("s1.p1")).text).eq("true 1＿");
            await type("s1.cc.a", "6");
            expect((await r.sv("s1.p1")).text).eq("true 16");

            await r.reload();
            expect((await r.sv("s0.p0")).text).eq("true 1＿");
            expect((await r.sv("s1.p1")).text).eq("true 16");
            await setB(false);
            expect((await r.sv("s1.p1")).text).eq("false 15");
            await r.reload();
            expect((await r.sv("s1.p1")).text).eq("false 15");
        });
    }
});
