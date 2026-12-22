import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore } from "../utils/test-core";
import {
    besideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import {
    updateBooleanInputValue,
    updateMathInputValue,
    updateTextInputValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * An input written as a tag is an input, shown where it is written (REFERENCES-1.3).
 * Written as a child of a tag that doesn't show its children (a list
 * operator, a value or an operator, a graphical object, a row of a
 * `<matrix>`, a `<label>`, …), at any depth, also in a wrapper or a `<p>`
 * there, it is an error at load, `doenet-e0100`, at the input, and nothing else is
 * reported. A tag that shows its children, and a `<setup>`, may hold one.
 * (The collections, `<list>`, `<sort>`, `<shuffle>`, are in
 * `listTypeDiagnostics.test.ts` and `sortShuffleOneType.test.ts`.)
 */
describe("inputs written where they are not shown @group4", async () => {
    async function load(doenetML: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        async function component(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)];
        }
        async function textOf(name: string) {
            return (await component(name)).stateValues.text;
        }
        async function typeOf(name: string) {
            return (await component(name)).componentType;
        }
        const diagnostics = getDiagnosticsByType(core);
        return { textOf, typeOf, diagnostics };
    }

    function message(input: string, tag: string) {
        const why = ["label", "title", "shortDescription"].includes(tag)
            ? "names something in a few words, so an input in it has no meaning"
            : tag === "ref"
              ? "is the text of a link, clicked as a whole, so an input in it can't be used"
              : tag === "choice"
                ? "is a choice of an inline `<choiceInput>`, shown as text in its menu, so it can't show an input"
                : "doesn't show its children";
        return `This \`<${input}>\` is an input, which is shown where it is written, but the \`<${tag}>\` it is written in ${why}. Write the \`<${input}>\` outside the \`<${tag}>\` with a name, such as \`<${input} name="x"/>\`, and put \`$x\`, its value, in the \`<${tag}>\`.`;
    }

    /** Each tag of `cases`, holding `<input prefill="7"/>` (or written whole). */
    async function expectErrors(
        cases: {
            tag: string;
            input?: string;
            doenetML?: string;
            /** written as a block, not in a `<p>` */
            block?: boolean;
        }[],
    ) {
        const doenetML = cases
            .map(({ tag, input = "mathInput", doenetML, block }, i) => {
                const written =
                    doenetML ?? `<${tag} name="t${i}"><${input}/></${tag}>`;
                return block ? written : `<p name="p${i}">${written}</p>`;
            })
            .join("\n");
        const { textOf, diagnostics } = await load(doenetML);
        expect(diagnostics.errors.map(({ code }) => code)).eqls(
            Array(cases.length).fill("doenet-e0100"),
        );
        expect(diagnostics.errors.map(({ message }) => message)).eqls(
            cases.map(({ tag, input = "mathInput" }) => message(input, tag)),
        );
        // at the input
        diagnostics.errors.forEach(({ position }, i) => {
            expect(position?.start.line).eq(i + 1);
        });
        expect(
            besideTypedListTagDeprecations(diagnostics.warnings, doenetML),
        ).eqls([]);
        expect(diagnostics.infos).eqls([]);
        return { textOf };
    }

    it(
        "an input written in a list operator or a collect is an error",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            const { textOf } = await expectErrors([
                {
                    tag: "sortIndices",
                    doenetML: `<sortIndices><mathInput prefill="7"/> 3 1</sortIndices>`,
                },
                { tag: "tally", doenetML: `<tally><mathInput/> 3</tally>` },
                {
                    tag: "argMin",
                    doenetML: `<argMin><mathInput/> 3 1</argMin>`,
                },
                {
                    tag: "argMax",
                    doenetML: `<argMax><mathInput/> 3 1</argMax>`,
                },
                {
                    tag: "indexOf",
                    doenetML: `<indexOf target="3"><mathInput/> 3 1</indexOf>`,
                },
                {
                    tag: "searchSorted",
                    doenetML: `<searchSorted target="3"><mathInput/> 3 5</searchSorted>`,
                },
                {
                    tag: "binCounts",
                    doenetML: `<binCounts bins="0 5 10"><mathInput/> 3 6</binCounts>`,
                },
                // (with `componentType`, so no `doenet-w0252`)
                {
                    tag: "collect",
                    doenetML: `<collect componentType="math"><mathInput/></collect>`,
                },
            ]);
            // the operator is the error
            expect(await textOf("p0")).eq("");
            expect(await textOf("p1")).eq("");
        },
    );

    it(
        "an input written in a row or column of a matrix is an error",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            await expectErrors([
                {
                    tag: "row",
                    doenetML: `<matrix><row><mathInput/> 2</row><row>3 4</row></matrix>`,
                },
                {
                    tag: "column",
                    doenetML: `<matrix><column><mathInput/> 2</column><column>3 4</column></matrix>`,
                },
                // a row a repeat makes is a row of the matrix
                {
                    tag: "row",
                    doenetML: `<matrix><repeat for="1" valueName="v"><row><mathInput/> $v</row></repeat></matrix>`,
                },
            ]);
            // a `<row>` of a `<tabular>` shows its cells
            const { diagnostics } = await load(
                `<tabular><row><cell><mathInput/></cell></row></tabular>`,
            );
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
        },
    );

    it(
        "an input written in a value, an operator or a graphical object is an error",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            await expectErrors([
                { tag: "math" },
                { tag: "text", input: "textInput" },
                { tag: "boolean", input: "booleanInput" },
                { tag: "number", input: "slider" },
                { tag: "sum" },
                { tag: "when" },
                { tag: "function" },
                { tag: "point" },
                // inside another such tag: the error is the one holding it
                {
                    tag: "math",
                    doenetML: `<math>1 + <math><mathInput/></math></math>`,
                },
                {
                    tag: "math",
                    doenetML: `<tally><math><mathInput/></math> 3</tally>`,
                },
                // the graph leaves out the point in error, and draws the rest
                // (#2738 item 2), so it is written where a graph goes
                {
                    tag: "point",
                    doenetML: `<graph><point><mathInput/></point></graph>`,
                    block: true,
                },
                {
                    tag: "award",
                    doenetML: `<answer><mathInput name="mi"/><award><mathInput/></award></answer>`,
                },
                // in a `<solution>`, which shows it, inside a tag that doesn't
                {
                    tag: "math",
                    doenetML: `<solution><math>1 + <mathInput/></math></solution>`,
                    block: true,
                },
            ]);
        },
    );

    it(
        "an input written in a label, title, short description or a choice of an inline choice input is an error",
        { tags: principle("REFERENCES-1.11", "LISTS-2.4") },
        async () => {
            await expectErrors([
                { tag: "label", doenetML: `<label><mathInput/></label>` },
                {
                    tag: "label",
                    doenetML: `<textInput><label>Name <mathInput/></label></textInput>`,
                },
                // through a wrapper of one (LISTS-2.4)
                {
                    tag: "label",
                    doenetML: `<label><group><mathInput/></group></label>`,
                },
                {
                    tag: "title",
                    block: true,
                    doenetML: `<section><title>Part <mathInput/></title></section>`,
                },
                {
                    tag: "shortDescription",
                    block: true,
                    doenetML: `<graph><shortDescription><mathInput/></shortDescription></graph>`,
                },
                {
                    tag: "choice",
                    doenetML: `<choiceInput inline><choice><mathInput/></choice><choice>b</choice></choiceInput>`,
                },
                {
                    tag: "choice",
                    input: "textInput",
                    doenetML: `<choiceInput inline="true"><choice>a <textInput/></choice><choice>b</choice></choiceInput>`,
                },
                {
                    tag: "choice",
                    doenetML: `<choiceInput inline><choice><group><mathInput/> a</group></choice><choice>b</choice></choiceInput>`,
                },
                // inline from the `<answer>` holding it
                {
                    tag: "choice",
                    doenetML: `<answer inline><choiceInput><choice><mathInput/></choice><choice>b</choice></choiceInput></answer>`,
                },
                {
                    tag: "choice",
                    doenetML: `<answer inline><choice><mathInput/></choice><choice>b</choice></answer>`,
                },
                {
                    tag: "choice",
                    doenetML: `<answer inline=" TRUE "><choice><mathInput/></choice><choice>b</choice></answer>`,
                },
            ]);
            // an input's own label is no error
            const { diagnostics } = await load(
                `<p><mathInput><label>x</label></mathInput></p>`,
            );
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
        },
    );

    it(
        "a choice of a choice input shown as a list may hold an input, which works",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            // the user's decision: shown there, so allowed; also with
            // `inline="false"`, in an `<answer>`, and a copy not writing
            // `inline` (an extend may not add choices, `doenet-e0058`); and with
            // `inline=""` or `inline=" "`, which the document reads as false
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <choiceInput name="ci1">
      <choice><textInput name="ti" prefill="alpha"/></choice>
      <choice>dog</choice>
    </choiceInput>
    <choiceInput name="ci2" selectMultiple inline="false">
      <choice><mathInput name="mi"/></choice>
      <choice>cat</choice>
    </choiceInput>
    <answer><choiceInput name="ci3"><choice><mathInput name="mi3"/></choice><choice>c</choice></choiceInput></answer>
    <choiceInput name="ci4" copy="$ci1"><choice><mathInput name="mi4"/></choice></choiceInput>
    <answer inline=""><choiceInput name="ci5"><choice><mathInput name="mi5"/></choice><choice>e</choice></choiceInput></answer>
    <choiceInput name="ci6" copy="$ci1" inline=" "><choice><mathInput name="mi6"/></choice></choiceInput>
    <p name="pt">$ti</p>
    <p name="pm">$mi</p>
    `,
            });
            const diagnostics = getDiagnosticsByType(core);
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
            await updateTextInputValue({
                text: "alpha1",
                componentIdx: await resolvePathToNodeIdx("ti"),
                core,
            });
            await updateMathInputValue({
                latex: "x",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("pt")].stateValues
                    .text,
            ).eq("alpha1");
            expect(
                stateVariables[await resolvePathToNodeIdx("pm")].stateValues
                    .text,
            ).eq("x");
            expect(
                stateVariables[await resolvePathToNodeIdx("mi3")].componentType,
            ).eq("mathInput");
            expect(
                stateVariables[await resolvePathToNodeIdx("ci4.mi4")]
                    .componentType,
            ).eq("mathInput");
            for (const [ci, mi] of [
                ["ci5", "mi5"],
                ["ci6", "ci6.mi6"],
            ]) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(ci)].stateValues
                        .inline,
                ).eq(false);
                expect(
                    stateVariables[await resolvePathToNodeIdx(mi)]
                        .componentType,
                ).eq("mathInput");
            }
        },
    );

    it(
        "a choice input's or an answer's inline is literal: a reference there is an error",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            // REFERENCES-1.3 (8612a0a): a dropdown or a list of choices is part of what
            // the input is; `doenet-e0090`, alone, also with an input in a
            // choice. An `<answer>`'s too (the user's decision): it decides
            // whether its choices, or its `<choiceInput>`, are inline
            const { diagnostics } = await load(`
    <boolean name="b">true</boolean>
    <p><choiceInput inline="$b"><choice>a</choice><choice>b</choice></choiceInput></p>
    <p><choiceInput inline="$b"><choice><mathInput/></choice><choice>b</choice></choiceInput></p>
    <p><answer inline="$b"><choice credit="1">a</choice><choice>b</choice></answer></p>
    <p><answer inline="$b"><choice><mathInput/></choice><choice>b</choice></answer></p>
    <p><answer inline="$b"><choiceInput><choice><mathInput/></choice><choice>b</choice></choiceInput></answer></p>
    <p><answer inline="$b"><mathInput name="mi"/><award><when>$mi = 1</when></award></answer></p>
    `);
            expect(diagnostics.errors.map(({ code }) => code)).eqls(
                Array(6).fill("doenet-e0090"),
            );
            expect(diagnostics.errors[0].message).eq(
                "The attribute `inline` can't be written with a reference: it is read when the document loads, before references are. Write its value as text.",
            );
            expect(diagnostics.warnings).eqls([]);
        },
    );

    it(
        "an input as the one component of a wrapper there is the same error",
        { tags: principle("REFERENCES-1.11", "LISTS-2.4") },
        async () => {
            const { textOf } = await expectErrors([
                {
                    tag: "tally",
                    doenetML: `<tally><group><mathInput/></group></tally>`,
                },
                {
                    tag: "math",
                    doenetML: `<math><select><option><mathInput/></option></select></math>`,
                },
                {
                    tag: "text",
                    input: "textInput",
                    doenetML: `<text><conditionalContent><case condition="true"><textInput/></case></conditionalContent></text>`,
                },
                {
                    tag: "sum",
                    doenetML: `<sum><repeat for="1 2" valueName="v"><mathInput/></repeat></sum>`,
                },
            ]);
            expect(await textOf("p1")).eq("＿");
        },
    );

    it(
        "an input in a ref's link text, at any depth, is an error",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            // a `<ref>`'s children are the text of its link, clicked as a
            // whole, as a `<label>`'s name what it labels
            await expectErrors([
                {
                    tag: "ref",
                    doenetML: `<ref to="$s"><mathInput/></ref>`,
                },
                {
                    tag: "ref",
                    input: "textInput",
                    doenetML: `<ref to="$s">go to <textInput/></ref>`,
                },
                {
                    tag: "ref",
                    doenetML: `<ref to="$s"><em>go <mathInput/></em></ref>`,
                },
                {
                    tag: "ref",
                    input: "booleanInput",
                    doenetML: `<ref to="$s"><group><booleanInput/></group></ref>`,
                },
                {
                    tag: "ref",
                    input: "choiceInput",
                    doenetML: `<ref to="$s"><choiceInput><choice>a</choice></choiceInput></ref>`,
                },
                // a copy of a ref is a ref
                {
                    tag: "ref",
                    doenetML: `<ref copy="$r0"><mathInput/></ref>`,
                },
                {
                    tag: "ref",
                    block: true,
                    doenetML: `<section name="s"><title>S</title><ref name="r0" to="$s">a</ref></section><div><ref to="$s"><p>go <mathInput/></p></ref></div>`,
                },
            ]);
            // a reference to an input there is its value
            const { textOf, diagnostics } = await load(`
    <section name="s"><title>S</title></section>
    <mathInput name="mi" prefill="7"/>
    <p name="p"><ref to="$s">go to $mi</ref></p>
    `);
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
            expect(await textOf("p")).eq("go to 7");
        },
    );

    it(
        "an inline copy or extend of a choice input: an input in a choice it adds is an error",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            // its `inline` is decided at load: its own, else its source's (the
            // attribute is copied), else an `<answer>` holding it
            await expectErrors([
                {
                    tag: "choice",
                    block: true,
                    doenetML: `<choiceInput name="c0" inline><choice>a</choice></choiceInput><choiceInput copy="$c0"><choice><mathInput/></choice></choiceInput>`,
                },
                // a copy of a copy, and of an extend
                {
                    tag: "choice",
                    block: true,
                    doenetML: `<choiceInput name="c1" inline><choice>a</choice></choiceInput><choiceInput name="c2" copy="$c1"/><choiceInput copy="$c2"><choice><mathInput/></choice></choiceInput>`,
                },
                {
                    tag: "choice",
                    block: true,
                    doenetML: `<choiceInput name="c3" inline><choice>a</choice></choiceInput><choiceInput name="c4" extend="$c3"/><choiceInput copy="$c4"><choice><mathInput/></choice></choiceInput>`,
                },
                // its own written `inline` first
                {
                    tag: "choice",
                    block: true,
                    doenetML: `<choiceInput name="c5"><choice>a</choice></choiceInput><choiceInput copy="$c5" inline><choice><mathInput/></choice></choiceInput>`,
                },
                // the source's written `inline`, before an `<answer>` holding it
                {
                    tag: "choice",
                    block: true,
                    doenetML: `<choiceInput name="c6" inline><choice>a</choice></choiceInput><answer inline="false"><choiceInput copy="$c6"><choice><mathInput/></choice></choiceInput></answer>`,
                },
                // none written: the `<answer>` holding it
                {
                    tag: "choice",
                    block: true,
                    doenetML: `<choiceInput name="c7"><choice>a</choice></choiceInput><answer inline><choiceInput copy="$c7"><choice><mathInput/></choice></choiceInput></answer>`,
                },
                // a copy of an inline `<answer>`
                {
                    tag: "choice",
                    block: true,
                    doenetML: `<answer name="a0" inline><choice credit="1">a</choice></answer><answer copy="$a0"><choice><mathInput/></choice></answer>`,
                },
            ]);

            // an extend may not add choices (`doenet-e0058`); one of an inline
            // source is inline, so an input in a choice there is also `e0100`
            const { diagnostics } = await load(
                `<choiceInput name="c0" inline><choice>a</choice></choiceInput><choiceInput extend="$c0"><choice><mathInput/></choice></choiceInput>`,
            );
            expect(diagnostics.errors.map(({ code }) => code).sort()).eqls([
                "doenet-e0058",
                "doenet-e0100",
            ]);

            // not inline, so shown as a list, where the input works: the
            // source's `inline="false"` or its own; a source inline only from
            // the `<answer>` holding it (that isn't copied)
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <choiceInput name="c0" inline><choice>a</choice></choiceInput>
    <choiceInput name="ci1" copy="$c0" inline="false"><choice><mathInput name="mi1"/></choice></choiceInput>
    <choiceInput name="c1" inline="false"><choice>a</choice></choiceInput>
    <answer inline><choiceInput name="ci2" copy="$c1"><choice><mathInput name="mi2"/></choice></choiceInput></answer>
    <answer inline><choiceInput name="c2"><choice>a</choice></choiceInput></answer>
    <choiceInput name="ci3" copy="$c2"><choice><mathInput name="mi3"/></choice></choiceInput>
    <p name="p">$ci1.mi1 $mi2 $ci3.mi3</p>
    `,
            });
            const noErrors = getDiagnosticsByType(core);
            expect(noErrors.errors).eqls([]);
            expect(noErrors.warnings).eqls([]);
            for (const [i, mi] of [
                [1, "ci1.mi1"],
                [2, "mi2"],
                [3, "ci3.mi3"],
            ] as const) {
                await updateMathInputValue({
                    latex: `${i}`,
                    componentIdx: await resolvePathToNodeIdx(mi),
                    core,
                });
            }
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const ci of ["ci1", "ci2", "ci3"]) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(ci)].stateValues
                        .inline,
                ).eq(false);
            }
            expect(
                stateVariables[await resolvePathToNodeIdx("c2")].stateValues
                    .inline,
            ).eq(true);
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("1 2 3");
        },
    );

    it(
        "an inline copy or extend of a choice input whose source's choice holds an input is an error at the copy",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            const source = `<choiceInput name="ci"><choice>x</choice><choice><mathInput/></choice></choiceInput>
    <answer name="a0"><choiceInput><choice credit="1">x</choice><choice><textInput/></choice></choiceInput></answer>`;
            for (const [written, copyTag, verb, input] of [
                [
                    `<choiceInput copy="$ci" inline/>`,
                    "choiceInput copy",
                    "pastes",
                    "mathInput",
                ],
                [
                    `<choiceInput extend="$ci" inline/>`,
                    "choiceInput extend",
                    "shows",
                    "mathInput",
                ],
                [
                    `<answer inline><choiceInput copy="$ci"/></answer>`,
                    "choiceInput copy",
                    "pastes",
                    "mathInput",
                ],
                [
                    `<answer copy="$a0" inline/>`,
                    "answer copy",
                    "pastes",
                    "textInput",
                ],
                // a copy of a copy shown as a list
                [
                    `<choiceInput name="c2" copy="$ci"/><choiceInput copy="$c2" inline/>`,
                    "choiceInput copy",
                    "pastes",
                    "mathInput",
                ],
            ]) {
                const { diagnostics } = await load(
                    `${source}<p name="p">${written}</p>`,
                );
                expect(
                    diagnostics.errors.map(({ code }) => code),
                    written,
                ).eqls(["doenet-e0100"]);
                expect(diagnostics.errors[0].message, written).eq(
                    `This \`<${copyTag}>\` is inline, a menu showing each choice as text, but a choice it ${verb} from its source holds a \`<${input}>\`, an input, which can't be shown there. Make it from a source whose choices hold no input, or show it as a list of choices, not inline.`,
                );
                expect(diagnostics.warnings, written).eqls([]);
            }
            // shown as a list, or of a source holding no input: no error
            const { diagnostics } = await load(`${source}
    <p><choiceInput copy="$ci"/></p>
    <choiceInput name="c3" inline><choice>x</choice></choiceInput>
    <p><choiceInput copy="$c3"/></p>
    `);
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
        },
    );

    it(
        "a copy whose source is a name in an iteration of a repeat is read from the template",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            const repeat = `<repeat name="r" for="1 2" valueName="v"><choiceInput name="c" inline><choice>x</choice><choice>y</choice></choiceInput><group name="g"><mathInput prefill="$v"/></group></repeat>`;
            for (const [written, tag] of [
                // inline by its source's `inline`, so an input in a choice it
                // adds is the error
                [
                    `<choiceInput copy="$r[1].c"><choice><mathInput/></choice></choiceInput>`,
                    "choice",
                ],
                [
                    `<choiceInput name="c2" copy="$r[2].c"/><choiceInput copy="$c2"><choice><mathInput/></choice></choiceInput>`,
                    "choice",
                ],
                // pastes the group's input in a tag that doesn't show it
                [`<text><group copy="$r[1].g"/></text>`, "text"],
            ]) {
                const { diagnostics } = await load(
                    `${repeat}<p name="p">${written}</p>`,
                );
                expect(
                    diagnostics.errors.map(({ code }) => code),
                    written,
                ).eqls(["doenet-e0100"]);
                expect(diagnostics.errors[0].message, written).contain(
                    `the \`<${tag}>\``,
                );
                expect(diagnostics.warnings, written).eqls([]);
            }
        },
    );

    it(
        "a choice input or other input made from an answer is e0065, with no e0100 for a choice it adds, and the document runs",
        { tags: principle("REFERENCES-2.2") },
        async () => {
            // REFERENCES-2.2: an input is no answer, so it can't be made from one (REFERENCES-2.2);
            // it is not inline by the answer's `inline`, so a choice it adds
            // is no more said of
            const answer = `<answer name="a0" inline><choiceInput><choice credit="1">x</choice><choice>y</choice></choiceInput></answer>
    <answer name="a1"><mathInput/><award>1</award></answer>`;
            for (const written of [
                `<choiceInput copy="$a0"><choice><mathInput/></choice></choiceInput>`,
                `<choiceInput copy="$a0"/>`,
                `<choiceInput extend="$a0"/>`,
                `<choiceInput copy="$a1"/>`,
                `<mathInput copy="$a1"/>`,
                `<textInput extend="$a1"/>`,
            ]) {
                const { diagnostics, textOf } = await load(
                    `${answer}<p name="p">${written}</p>`,
                );
                expect(
                    diagnostics.errors.map(({ code }) => code),
                    written,
                ).eqls(["doenet-e0065"]);
                expect(diagnostics.warnings, written).eqls([]);
                expect(await textOf("p"), written).eq("");
            }
        },
    );

    it(
        "a reference to a group or repeat holding an input is its value, as a reference to the input is",
        { tags: principle("REFERENCES-1.3") },
        async () => {
            // the user's decision: `$g`, `<group extend="$g"/>` and `$r` are the
            // input's value, side by side with `$mi`, no diagnostic, also in a
            // `<text>`. (A `copy` is a new input pasted there, COPIES-1.1: the
            // error, below.)
            const tags = ["sum", "tally", "math", "text", "label", "list"];
            const forms = ["$mi", "$g", `<group extend="$g"/>`];
            // a tally counts its items, written apart, without a comma
            // and a math takes a list in brackets (LISTS-2.9): outside them it is a
            // mismatch (LISTS-1.7)
            const repeatForms = (tag: string) =>
                tag === "tally"
                    ? ["$a $b", "$r"]
                    : tag === "math"
                      ? ["($a, $b)", "($r)"]
                      : ["$a, $b", "$r"];
            const doenetML =
                `<group name="g"><mathInput name="mi" prefill="7"/></group>
    <repeat name="r" for="1 2" valueName="v"><mathInput prefill="$v"/></repeat>
    <mathInput name="a" prefill="1"/><mathInput name="b" prefill="2"/>
` +
                tags
                    .flatMap((tag) =>
                        [...forms, ...repeatForms(tag)].map(
                            (form, i) =>
                                `<p name="${tag}${i}"><${tag}>${form}</${tag}></p>`,
                        ),
                    )
                    .join("\n");
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
            });
            const diagnostics = getDiagnosticsByType(core);
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
            expect(diagnostics.infos).eqls([]);
            async function texts() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const result: Record<string, string[]> = {};
                for (const tag of tags) {
                    result[tag] = [];
                    for (let i = 0; i < forms.length + 2; i++) {
                        result[tag].push(
                            stateVariables[
                                await resolvePathToNodeIdx(`${tag}${i}`)
                            ].stateValues.text,
                        );
                    }
                }
                return result;
            }
            const expected = (value: string) => ({
                sum: [value, value, value, "3", "3"],
                tally: ["1", "1", "1", "1, 1", "1, 1"],
                math: [value, value, value, "(1, 2)", "(1, 2)"],
                text: [value, value, value, "1, 2", "1, 2"],
                label: [value, value, value, "1, 2", "1, 2"],
                list: [value, value, value, "1, 2", "1, 2"],
            });
            expect(await texts()).eqls(expected("7"));
            await updateMathInputValue({
                latex: "5",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect(await texts()).eqls(expected("5"));
        },
    );

    it(
        "a reference brings an input to a tag reading its children as its value, of each input with one value (not a choiceInput); a tag showing its children shows it",
        { tags: [...principle("REFERENCES-1.3"), "internal"] },
        async () => {
            // `<text>$g</text>` is as `<text>$mi</text>` (REFERENCES-1.3), for inputs
            // whose value a `<text>`, `<number>` or `<math>` takes only through
            // a value: a `<mathInput>`'s math in a `<text>`, a `<slider>`'s
            // number, a `<textInput>`'s text, a `<booleanInput>`'s boolean
            const inputs = {
                mi: `<mathInput name="mi" prefill="7"/>`,
                sl: `<slider name="sl" from="1" to="5" initialValue="3"/>`,
                ti: `<textInput name="ti" prefill="2"/>`,
                bi: `<booleanInput name="bi" prefill="true"/>`,
            };
            const tagsOf: Record<string, string[]> = {
                mi: ["text"],
                sl: ["text", "number", "math"],
                ti: ["text", "number", "math"],
                bi: ["text"],
            };
            const lines: string[] = [];
            for (const [name, input] of Object.entries(inputs)) {
                lines.push(`<group name="g${name}">${input}</group>`);
                for (const tag of tagsOf[name]) {
                    lines.push(
                        `<p><${tag} name="${tag}V${name}">$${name}</${tag}></p>`,
                        `<p><${tag} name="${tag}G${name}">$g${name}</${tag}></p>`,
                        `<p><${tag} name="${tag}E${name}"><group extend="$g${name}"/></${tag}></p>`,
                    );
                }
            }
            lines.push(`<p name="shown">$gmi</p>`);
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: lines.join("\n"),
            });
            const diagnostics = getDiagnosticsByType(core);
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
            expect(diagnostics.infos).eqls([]);
            async function values() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const result: Record<string, any[]> = {};
                for (const name of Object.keys(inputs)) {
                    for (const tag of tagsOf[name]) {
                        result[`${tag} ${name}`] = [];
                        for (const form of ["V", "G", "E"]) {
                            const sv =
                                stateVariables[
                                    await resolvePathToNodeIdx(
                                        `${tag}${form}${name}`,
                                    )
                                ].stateValues;
                            result[`${tag} ${name}`].push(
                                tag === "math" ? sv.text : sv.value,
                            );
                        }
                    }
                }
                return result;
            }
            expect(await values()).eqls({
                "text mi": ["7", "7", "7"],
                "text sl": ["3", "3", "3"],
                "number sl": [3, 3, 3],
                "math sl": ["3", "3", "3"],
                "text ti": ["2", "2", "2"],
                "number ti": [2, 2, 2],
                "math ti": ["2", "2", "2"],
                "text bi": ["true", "true", "true"],
            });
            await updateMathInputValue({
                latex: "5",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            await updateTextInputValue({
                text: "4",
                componentIdx: await resolvePathToNodeIdx("ti"),
                core,
            });
            const changed = await values();
            expect(changed["text mi"]).eqls(["5", "5", "5"]);
            expect(changed["number ti"]).eqls([4, 4, 4]);
            expect(changed["text ti"]).eqls(["4", "4", "4"]);
            // a `<p>` shows the input, linked (REFERENCES-1.3)
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const [shownIdx] = stateVariables[
                await resolvePathToNodeIdx("shown")
            ].activeChildren
                .filter((child: any) => child.componentIdx !== undefined)
                .map((child: any) => child.componentIdx);
            expect(stateVariables[shownIdx].componentType).eq("mathInput");
            expect(stateVariables[shownIdx].stateValues.value.tree).eq(5);
        },
    );

    it(
        "a copy or copyWithState of a group holding an input, where it is shown, is a new input: copy from the prefill, copyWithState from the source's state then; neither tied to the source",
        { tags: principle("COPIES-1.1", "COPIES-1.2") },
        async () => {
            // COPIES-1.1, COPIES-1.2: both paste a new, unlinked input; `copyWithState`
            // carries the reader's state at the time it is made
            const doenetML = `
<group name="g"><mathInput name="mi" prefill="7"/></group>
<booleanInput name="show"/>
<conditionalContent condition="$show">
  <p><group name="c" copy="$g"/> <group name="w" copyWithState="$g"/></p>
</conditionalContent>
`;
            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                });
            expect(getDiagnosticsByType(core).errors).eqls([]);
            async function values() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const result: Record<string, any> = {};
                for (const name of ["mi", "c.mi", "w.mi"]) {
                    const component =
                        stateVariables[await resolvePathToNodeIdx(name)];
                    result[name] = [
                        component.componentType,
                        component.stateValues.value.tree,
                    ];
                }
                return result;
            }
            async function type(name: string, latex: string) {
                await updateMathInputValue({
                    latex,
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });
            }
            // the reader types in the source before the copies are made
            await type("mi", "5");
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("show"),
                core,
            });
            expect(await values()).eqls({
                mi: ["mathInput", 5],
                "c.mi": ["mathInput", 7],
                "w.mi": ["mathInput", 5],
            });
            // and after: neither copy follows, nor changes the source
            await type("mi", "6");
            await type("c.mi", "8");
            await type("w.mi", "9");
            expect(await values()).eqls({
                mi: ["mathInput", 6],
                "c.mi": ["mathInput", 8],
                "w.mi": ["mathInput", 9],
            });
            // each keeps what the reader left through a reload
            await core.saveImmediately();
            ({ core, resolvePathToNodeIdx, scoreState } = await createTestCore({
                doenetML,
                initialState: scoreState.state,
            }));
            expect(await values()).eqls({
                mi: ["mathInput", 6],
                "c.mi": ["mathInput", 8],
                "w.mi": ["mathInput", 9],
            });
        },
    );

    it(
        "where a value is read, a wrapper of one stands for its input, which is its value, as a path to the input is; a wrapper of several or a container in a text is not read",
        { tags: principle("REFERENCES-1.3", "LISTS-2.4") },
        async () => {
            // REFERENCES-1.3 as amended for #2727: one meaning per place
            const tags = ["text", "math", "number", "sum", "list"];
            const forms = [
                "$mi",
                "$g",
                `<group extend="$g"/>`,
                "$r[2]",
                "$cc",
                "$g.mi",
                "$r[2].mi",
                "$s.ms",
            ];
            const lines = [
                `<group name="g"><mathInput name="mi" prefill="7"/></group>`,
                `<repeat name="r" for="1 7" valueName="v"><mathInput name="mi" prefill="$v"/></repeat>`,
                `<conditionalContent name="cc" condition="true"><mathInput prefill="7"/></conditionalContent>`,
                `<section name="s"><mathInput name="ms" prefill="7"/></section>`,
                `<group name="gb"><booleanInput name="bi" prefill="true"/></group>`,
                `<p><boolean name="b1">$gb</boolean> <boolean name="b2">$gb.bi</boolean> <boolean name="b3">$r[2] = 7</boolean></p>`,
            ];
            tags.forEach((tag) =>
                forms.forEach((form, i) =>
                    lines.push(
                        `<p name="${tag}${i}"><${tag}>${form}</${tag}></p>`,
                    ),
                ),
            );
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: lines.join("\n"),
            });
            const diagnostics = getDiagnosticsByType(core);
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const tag of tags) {
                const texts: string[] = [];
                for (let i = 0; i < forms.length; i++) {
                    texts.push(
                        stateVariables[await resolvePathToNodeIdx(`${tag}${i}`)]
                            .stateValues.text,
                    );
                }
                expect(texts, tag).eqls(Array(forms.length).fill("7"));
            }
            for (const name of ["b1", "b2", "b3"]) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .value,
                    name,
                ).eq(true);
            }

            // a group of several, or a `<p>`, is content: in a `<text>` it is
            // not read, with the "Invalid children" warning it gave before; so
            // is one whose input is in a group of one in it, and an iteration
            // holding such a group and more. A group of one group of one input
            // stands for the input.
            const several = await load(`
    <group name="g2"><mathInput prefill="7"/> <math>2</math></group>
    <p name="pp"><mathInput prefill="7"/></p>
    <group name="g3"><group><mathInput prefill="7"/></group><math>2</math></group>
    <repeat name="r3" for="1 2"><group><mathInput prefill="7"/></group><math>2</math></repeat>
    <group name="g4"><group><mathInput prefill="7"/></group></group>
    <p><text name="t1">$g2</text> <text name="t2">$pp</text> <math name="m2">$pp</math> <number name="n2">$pp</number></p>
    <p><text name="t3">$g3</text> <text name="t4">$r3</text> <text name="t5">$g4</text></p>
`);
            expect(several.diagnostics.errors).eqls([]);
            expect(
                several.diagnostics.warnings.map(({ code, message }) => [
                    code,
                    message,
                ]),
            ).eqls([
                [
                    "doenet-w0107",
                    "Invalid children for `<text>`: Found invalid children: `<mathInput>`",
                ],
                [
                    "doenet-w0107",
                    "Invalid children for `<text>`: Found invalid children: `<p>`",
                ],
                [
                    "doenet-w0107",
                    "Invalid children for `<math>`: Found invalid children: `<p>`",
                ],
                [
                    "doenet-w0107",
                    "Invalid children for `<number>`: Found invalid children: `<p>`",
                ],
                [
                    "doenet-w0107",
                    "Invalid children for `<text>`: Found invalid children: `<mathInput>`",
                ],
                [
                    "doenet-w0107",
                    "Invalid children for `<text>`: Found invalid children: `<mathInput>`, `<mathInput>`",
                ],
            ]);
            expect(await several.textOf("t3")).eq("2");
            expect(await several.textOf("t4")).eq("2, 2");
            expect(await several.textOf("t5")).eq("7");
        },
    );

    it(
        "a wrapper whose content changes: its one input is its value while it holds it alone, also after a condition turns off again",
        { tags: principle("REFERENCES-1.3", "LISTS-2.4") },
        async () => {
            // what a wrapper holds is its active replacements; one withheld (a
            // conditional turned off) is not held
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<booleanInput name="b"/><booleanInput name="c"/>
<group name="g"><mathInput name="mi" prefill="7"/><conditionalContent condition="$b"><math>2</math></conditionalContent></group>
<group name="h"><conditionalContent condition="$c"><mathInput name="mj" prefill="8"/></conditionalContent></group>
<mathInput name="n" prefill="1"/>
<repeatForSequence name="r" from="1" to="$n" valueName="v"><mathInput prefill="$v+10"/></repeatForSequence>
<p><text name="tg">$g</text> <text name="th">$h</text> <text name="tr">$r</text></p>
`,
            });
            async function texts() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const result: string[] = [];
                for (const name of ["tg", "th", "tr"]) {
                    result.push(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.text,
                    );
                }
                return result;
            }
            async function set(name: string, boolean: boolean) {
                await updateBooleanInputValue({
                    boolean,
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });
            }
            expect(await texts()).eqls(["7", "", "1 + 10"]);
            await set("b", true);
            await set("c", true);
            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
            // `g` holds two, read as is (its math); `h` and each iteration one
            expect(await texts()).eqls(["2", "8", "1 + 10, 2 + 10"]);
            await set("b", false);
            await set("c", false);
            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("n"),
                core,
            });
            expect(await texts()).eqls(["7", "", "1 + 10"]);
            await set("c", true);
            expect(await texts()).eqls(["7", "8", "1 + 10"]);
        },
    );

    it(
        "an input written in a mathInput, matrixInput or textInput, which read their children as their value, is an error",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            await expectErrors(
                [
                    { tag: "mathInput" },
                    { tag: "matrixInput" },
                    // its children are its value, in a `<text>` its sugar makes
                    { tag: "textInput" },
                    { tag: "textInput", input: "textInput" },
                    {
                        tag: "textInput",
                        doenetML: `<textInput><label>x</label><group><mathInput/></group></textInput>`,
                    },
                    { tag: "mathInput", input: "booleanInput" },
                    {
                        tag: "mathInput",
                        doenetML: `<mathInput><group><mathInput/></group></mathInput>`,
                    },
                    {
                        tag: "mathInput",
                        input: "textInput",
                        doenetML: `<mathInput><label>x</label><p><textInput/></p></mathInput>`,
                    },
                    {
                        tag: "mathInput",
                        doenetML: `<mathInput copy="$m0"><mathInput/></mathInput>`,
                    },
                    {
                        tag: "mathInput",
                        doenetML: `<setup><mathInput><mathInput/></mathInput></setup>`,
                    },
                ].map((c, i) =>
                    i === 0
                        ? {
                              ...c,
                              doenetML: `<mathInput name="m0"/><mathInput><mathInput/></mathInput>`,
                          }
                        : c,
                ),
            );
            // its own label and description show their content; a
            // `<callAction>`'s children are what its action adds, not read here
            const { diagnostics, typeOf } = await load(`
    <p><mathInput name="a"><description><p>Type <textInput name="t1"/></p></description></mathInput></p>
    <p><matrixInput name="b"><description><textInput name="t2"/></description></matrixInput></p>
    <p><textInput name="e"><description><p>Type <mathInput name="t3"/></p></description></textInput></p>
    <p name="p"><callAction name="c" triggerWhen="false" actionName="x" target="$p"><mathInput/></callAction></p>
    <p><mathInput name="d">$t1</mathInput></p>
`);
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
            expect(await typeOf("a")).eq("mathInput");
            expect(await typeOf("t1")).eq("textInput");
            expect(await typeOf("t2")).eq("textInput");
            expect(await typeOf("t3")).eq("mathInput");
            expect(await typeOf("c")).eq("callAction");
        },
    );

    it(
        "a copy of something holding an input pastes a new input: the error in a tag that doesn't show its children",
        { tags: principle("COPIES-1.1", "REFERENCES-1.11") },
        async () => {
            // COPIES-1.1: `copy` is the source's DoenetML pasted in place, so the
            // source's input is a new input written there
            function copyMessage(
                copy: string,
                input: string,
                tag: string,
                attribute = "copy",
            ) {
                const why =
                    tag === "label"
                        ? "names something in a few words, so an input in it has no meaning"
                        : "doesn't show its children";
                return `This \`<${copy} ${attribute}>\` pastes its source's \`<${input}>\` here as a new input, which is shown where it is written, but the \`<${tag}>\` it is in ${why}. To use the input's value there, put a reference to the input, such as \`$x\` for a \`<${input} name="x"/>\`, in place of the copy.`;
            }
            const cases = [
                { tag: "text", written: `<text><group copy="$g"/></text>` },
                { tag: "sum", written: `<sum><group copy="$g"/></sum>` },
                { tag: "math", written: `<math>1 + <group copy="$g"/></math>` },
                { tag: "tally", written: `<tally><group copy="$g"/></tally>` },
                { tag: "label", written: `<label><group copy="$g"/></label>` },
                { tag: "point", written: `<point><group copy="$g"/></point>` },
                { tag: "list", written: `<list><group copy="$g"/> 3</list>` },
                {
                    tag: "list",
                    written: `<list><group><group copy="$g"/></group> 3</list>`,
                },
                {
                    tag: "math",
                    written: `<math><group copyWithState="$g"/></math>`,
                    attribute: "copyWithState",
                },
                // at any depth of the source, through a copy in it
                {
                    tag: "math",
                    written: `<math><p copy="$pp"/></math>`,
                    copy: "p",
                },
                { tag: "text", written: `<text><group copy="$h"/></text>` },
                // what an `extend` in the source adds is written there, pasted
                { tag: "text", written: `<text><group copy="$adds"/></text>` },
                {
                    tag: "sum",
                    written: `<sum><repeat copy="$r"/></sum>`,
                    copy: "repeat",
                },
                // a `<group>` copy of a `<conditionalContent>` or `<select>`
                // pastes what its cases or options hold (#2731 item 7)
                { tag: "text", written: `<text><group copy="$cc"/></text>` },
                { tag: "text", written: `<text><group copy="$sel"/></text>` },
                {
                    tag: "number",
                    written: `<number><group copy="$gs"/></number>`,
                    input: "slider",
                },
            ];
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML:
                    cases.map(({ written }) => `<p>${written}</p>`).join("\n") +
                    `
<group name="g"><mathInput name="mi" prefill="7"/></group>
<p name="pp">x <mathInput prefill="7"/></p>
<group name="h"><group copy="$g"/></group>
<group name="adds" extend="$plain"><mathInput prefill="7"/></group>
<group name="plain"><text>a</text></group>
<repeat name="r" for="1 2" valueName="v"><mathInput prefill="$v"/></repeat>
<group name="gs"><slider/></group>
<conditionalContent name="cc"><case condition="true"><mathInput prefill="7"/></case></conditionalContent>
<select name="sel"><option><mathInput prefill="7"/></option></select>
<group name="several"><mathInput prefill="7"/> and text</group>
<group name="linked"><group extend="$g"/></group>
<group name="defines"><setup><mathInput name="x" prefill="8"/></setup>$x</group>
<p><point name="pt">(<number copy="$mi"/>, <number copyWithState="$mi"/>)</point> <text name="t3"><math copy="$g"/></text></p>
<p name="kept"><list name="l1"><group copy="$several"/></list> <text name="t1"><group copy="$linked"/></text> <text name="t2"><group copy="$defines"/></text></p>
`,
            });
            const diagnostics = getDiagnosticsByType(core);
            const errors = [...diagnostics.errors].sort(
                (a, b) =>
                    (a.position?.start.line ?? 0) -
                    (b.position?.start.line ?? 0),
            );
            expect(errors.map(({ code }) => code)).eqls(
                Array(cases.length).fill("doenet-e0100"),
            );
            expect(errors.map(({ message }) => message)).eqls(
                cases.map(
                    ({ tag, copy = "group", input = "mathInput", attribute }) =>
                        copyMessage(copy, input, tag, attribute),
                ),
            );
            // at the copy
            errors.forEach(({ position }, i) => {
                expect(position?.start.line).eq(i + 1);
            });
            expect(diagnostics.warnings).eqls([]);
            expect(diagnostics.infos).eqls([]);

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            async function sv(name: string) {
                return stateVariables[await resolvePathToNodeIdx(name)];
            }
            // a wrapper of several in a list is content, shown; a copy of an
            // extend pastes the extend, linked, so a value; a setup isn't shown
            expect((await sv("t1")).stateValues.value).eq("7");
            expect((await sv("t2")).stateValues.value).eq("8");
            expect((await sv("l1")).componentType).not.eq("_error");
            // a copy of another tag is made from the input's value (REFERENCES-2.2;
            // LISTS-2.4 for a group of one), not pasted
            expect(
                (await sv("pt")).stateValues.xs.map((x: any) => x.tree),
            ).eqls([7, 7]);
            expect((await sv("t3")).stateValues.value).eq("7");
        },
    );

    it(
        "an input in a tag that shows its children, or in a setup, is no error",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            const { textOf, diagnostics } = await load(`
    <setup><mathInput name="m" prefill="7"/></setup>
    <p name="p1">$m</p>
    <p name="p2"><mathInput prefill="2"/></p>
    <div><mathInput/></div>
    <section><mathInput/></section>
    <ol><li><mathInput/></li></ol>
    <p><span><mathInput/></span> <em><mathInput/></em> <m><mathInput/></m></p>
    <p name="p3"><group><mathInput prefill="3"/></group></p>
    <p name="p4"><repeat for="1 2" valueName="v"><mathInput prefill="4"/></repeat></p>
    <p><select><option><mathInput/></option></select></p>
    <p><module><mathInput/></module></p>
    <answer><mathInput name="a"/><award><when>$a = x</when></award></answer>
    <graph><shortDescription>a graph</shortDescription><description><mathInput/></description></graph>
    <figure><caption>Enter <mathInput/></caption><p>a</p></figure>
    <graph><mathInput/><point>(1,2)</point></graph>
    <tabular><row><cell><mathInput/></cell></row></tabular>
    <feedback condition="true"><mathInput/></feedback>
    <solution><mathInput/></solution>
    <aside postponeRendering><title>A</title><mathInput/></aside>
    <proof postponeRendering><mathInput/></proof>
    <pretzel><problem><statement>s</statement><answer><mathInput/></answer></problem><problem><statement>t</statement><answer>t</answer></problem></pretzel>
    `);
            // (the parser's sugar puts the children of a `<solution>`, an
            // `<aside>` or `<proof>` with `postponeRendering`, a pretzel's
            // `<answer>` and a `<pretzel>` in a container of its own, which holds
            // them for that tag)
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
            expect(await textOf("p1")).eq("7");
            expect(await textOf("p2")).eq("2");
            expect(await textOf("p3")).eq("3");
            expect(await textOf("p4")).eq("4, 4");
        },
    );

    it(
        "an input in a setup is no error: \$mi is its value, and extends show it, tied together",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `<setup><mathInput name="mi" prefill="1"/></setup>
    <p name="p1"><mathInput name="e1" extend="$mi"/></p>
    <p name="p2"><mathInput name="e2" extend="$mi"/></p>
    <p name="p3">$mi</p>`,
            });
            const diagnostics = getDiagnosticsByType(core);
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
            async function values() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const of = async (name: string) =>
                    stateVariables[await resolvePathToNodeIdx(name)];
                return {
                    e1: (await of("e1")).stateValues.value.tree,
                    e2: (await of("e2")).stateValues.value.tree,
                    e1Type: (await of("e1")).componentType,
                    p3: (await of("p3")).stateValues.text,
                };
            }
            expect(await values()).eqls({
                e1: 1,
                e2: 1,
                e1Type: "mathInput",
                p3: "1",
            });
            await updateMathInputValue({
                latex: "5",
                componentIdx: await resolvePathToNodeIdx("e1"),
                core,
            });
            expect(await values()).eqls({
                e1: 5,
                e2: 5,
                e1Type: "mathInput",
                p3: "5",
            });
            await updateMathInputValue({
                latex: "x",
                componentIdx: await resolvePathToNodeIdx("e2"),
                core,
            });
            expect(await values()).eqls({
                e1: "x",
                e2: "x",
                e1Type: "mathInput",
                p3: "x",
            });
        },
    );

    it(
        "an input at any depth in a tag that doesn't show its children is an error",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            // REFERENCES-1.3 (98b44b0): a wrapper of several, a `<p>` or a `<module>`
            // under such a tag isn't shown either; the nearest such tag is named
            await expectErrors([
                {
                    tag: "tally",
                    doenetML: `<tally name="t0"><group><mathInput/> <math>4</math></group> <math>3</math></tally>`,
                },
                {
                    tag: "math",
                    doenetML: `<math name="t1"><group><mathInput/> + 4</group></math>`,
                },
                {
                    tag: "list",
                    doenetML: `<mathList name="t2"><group><mathInput/> 4</group> 3</mathList>`,
                },
                {
                    tag: "math",
                    doenetML: `<math name="t3"><module><mathInput/></module></math>`,
                },
                {
                    tag: "sum",
                    doenetML: `<sum name="t4"><repeat for="1 2" valueName="v"><mathInput/> $v</repeat></sum>`,
                },
                {
                    tag: "math",
                    doenetML: `<math name="t5"><select><option><mathInput/> 2</option></select></math>`,
                },
                {
                    tag: "label",
                    doenetML: `<label name="t6"><group><mathInput/> a</group></label>`,
                },
                {
                    tag: "row",
                    doenetML: `<matrix name="t7"><row><cell><mathInput/></cell> 2</row></matrix>`,
                },
                // inside a list in a math: the math, which doesn't show it
                {
                    tag: "math",
                    doenetML: `<math name="t8"><list><group><mathInput/> 4</group></list></math>`,
                },
                // in a container there: an input must be written where it is shown
                {
                    tag: "tally",
                    doenetML: `<tally name="t9"><p><mathInput/></p></tally>`,
                },
            ]);
            // a `<p>` in a `<math>`: the math is the error, so its invalid
            // child isn't reported as well
            const { diagnostics } = await load(
                `<p><math><p><mathInput/></p></math></p>`,
            );
            expect(diagnostics.errors.map(({ code }) => code)).eqls([
                "doenet-e0100",
            ]);
            expect(diagnostics.errors[0].message).eq(
                message("mathInput", "math"),
            );
            expect(diagnostics.warnings).eqls([]);
        },
    );

    it(
        "a shuffle or list of content shows groups holding inputs, which work",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <shuffle name="sh">
      <group><p>Part a: <mathInput name="a"/></p> <text>first</text></group>
      <group><p>Part b: <mathInput name="b"/></p> <text>second</text></group>
    </shuffle>
    <list name="l"><group><mathInput name="c"/> <text>third</text></group> <group><text>x</text> <text>y</text></group></list>
    <p name="pa">$a</p>
    <p name="pc">$c</p>
    `,
            });
            const diagnostics = getDiagnosticsByType(core);
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
            for (const name of ["a", "b", "c"]) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .componentType,
                ).eq("mathInput");
            }
            await updateMathInputValue({
                latex: "y",
                componentIdx: await resolvePathToNodeIdx("a"),
                core,
            });
            await updateMathInputValue({
                latex: "z",
                componentIdx: await resolvePathToNodeIdx("c"),
                core,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("pa")].stateValues
                    .text,
            ).eq("y");
            expect(
                stateVariables[await resolvePathToNodeIdx("pc")].stateValues
                    .text,
            ).eq("z");
        },
    );

    it(
        "a wrapper of several in a tag that shows its children, or its items, may hold an input, but not in a math in a setup",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            // a `<list>`, `<sort>` or `<shuffle>` shows an item that is content
            // (LISTS-1.8, REFERENCES-1.3 98b44b0)
            const { textOf, diagnostics } = await load(`
    <p name="p1"><group><mathInput prefill="7"/> <math>4</math></group></p>
    <p name="p2"><list><group><mathInput/> <text>b</text></group> <group><text>a</text> <text>c</text></group></list></p>
    <p name="p3"><shuffle><group><mathInput/> <text>b</text></group> <group><text>a</text> <text>c</text></group></shuffle></p>
    <div name="p4"><list><p><mathInput/></p> <p>a</p></list></div>
    <setup><math name="m"><group><mathInput/> 4</group></math></setup>
    `);
            expect(diagnostics.errors.map(({ code }) => code)).eqls([
                "doenet-e0100",
            ]);
            expect(diagnostics.errors[0].message).eq(
                message("mathInput", "math"),
            );
            expect(diagnostics.errors[0].position?.start.line).eq(6);
            expect(diagnostics.warnings).eqls([]);
            expect(await textOf("p1")).eq("7 4");
        },
    );

    it(
        "a setup holding a tag that doesn't show its children still errs there",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            const { textOf, diagnostics } = await load(`
    <setup><math name="m"><mathInput/></math></setup>
    <p name="p">$m</p>
    `);
            expect(diagnostics.errors.map(({ message }) => message)).eqls([
                message("mathInput", "math"),
            ]);
            expect(await textOf("p")).eq("＿");
        },
    );

    it(
        "an input written in an extend is its own error, not also children written in an extend (DIAGNOSTICS-2.4)",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            const { diagnostics } = await load(`
    <math name="m0">1</math>
    <mathInput name="mi0"/>
    <p><math name="a" extend="$m0"><mathInput/></math></p>
    <p><mathInput name="b" extend="$mi0"><mathInput/></mathInput></p>
    `);
            expect(diagnostics.errors.map(({ code }) => code)).eqls([
                "doenet-e0100",
                "doenet-e0100",
            ]);
            expect(diagnostics.warnings).eqls([]);
        },
    );

    it(
        "children in an extend beside an input there suggest a form without the input",
        { tags: principle("REFERENCES-1.11") },
        async () => {
            const { diagnostics } = await load(`
    <math name="m0">1</math>
    <p><math name="a" extend="$m0"><mathInput/> + 1</math></p>
    `);
            expect(diagnostics.errors.map(({ code }) => code)).eqls([
                "doenet-e0100",
                "doenet-e0057",
            ]);
            expect(diagnostics.errors[1].message).contain(
                "write `<math>$m0 + 1</math>`",
            );
        },
    );

    it(
        "a reference to, or a repeat over, a tag made an error this way runs",
        { tags: principle("REFERENCES-1.11", "DIAGNOSTICS-2.5") },
        async () => {
            const { textOf, diagnostics } = await load(`
    <tally name="t1"><mathInput/> 3</tally>
    <sortIndices name="t2"><mathInput/> 3 1</sortIndices>
    <indexOf name="t3" target="3"><mathInput/> 3 1</indexOf>
    <list name="l"><math><mathInput/></math> 3</list>
    <matrix name="M"><row><mathInput/> 2</row><row>3 4</row></matrix>
    <p name="p1"><repeat for="$t1" valueName="v"><math>$v</math></repeat></p>
    <p name="p2"><repeat for="$t3" valueName="v"><math>$v</math></repeat></p>
    <p name="p3"><repeat for="$l" valueName="v"><math>$v</math></repeat></p>
    <p name="p4"><list>$t1 4</list></p>
    <p name="p5"><list>$t2 <text>a</text></list></p>
    <p name="p6"><math>$M + 1</math></p>
    `);
            expect(diagnostics.errors.map(({ code }) => code)).eqls(
                Array(5).fill("doenet-e0100"),
            );
            expect(diagnostics.warnings).eqls([]);
            expect(await textOf("p1")).eq("＿");
            expect(await textOf("p2")).eq("＿");
            expect(await textOf("p3")).eq("＿");
            expect(await textOf("p4")).eq("＿, 4");
            expect(await textOf("p5")).eq("＿, a");
            expect(await textOf("p6")).eq("＿ + 1");
        },
    );
});
