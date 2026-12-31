import { afterEach, describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore as createTestCoreBase } from "../utils/test-core";
import { setRepeatListsEnabled } from "../../utils/dast/repeatLists";
import { withListEntriesAsComponents } from "../utils/list-entries";
import {
    besideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import {
    movePoint,
    moveVector,
    submitAnswer,
    updateBooleanInputValue,
    updateMathInputValue,
    updateSelectedIndices,
} from "../utils/actions";

/**
 * Lists to read past the end of, by an index from a value: a reference that
 * names nothing now, and might as the document runs, so it is missing with
 * no error (DIAGNOSTICS-2.7). (`$nothing`, which names nothing whatever the
 * document does, is the error in its place, DIAGNOSTICS-2.7.)
 */
const lists = `<number name="two" hide>2</number><mathList name="noMath" hide>1</mathList><numberList name="noNumber" hide>1</numberList><booleanList name="noBool" hide>true</booleanList><textList name="noText" hide>a</textList><pointList name="noPoint" hide>(1,2)</pointList>`;

/** `doenetML`, with `lists` before it when it reads them. */
const withLists = (doenetML: string) =>
    /\$no(Math|Number|Bool|Text|Point)\[/.test(doenetML)
        ? lists + doenetML
        : doenetML;

/** `createTestCore`, with `lists` before a DoenetML that reads them. */
const createTestCore: typeof createTestCoreBase = (args) =>
    createTestCoreBase({
        ...args,
        doenetML: withLists(args.doenetML),
    });

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * REFERENCES-1.1: a missing value is a blank, and a tag whose source is missing is
 * missing (Doenet/DoenetML#2456).
 *
 * - A reference to one thing (a name, an index, a property, an iteration or
 *   a pick) gives that thing, or a missing value, which never equals
 *   anything.
 * - Missing shows as `＿` inline and is not drawn in a graph.
 * - A tag whose source is missing is itself missing, whatever it adds, and
 *   comes back, with its own children, when the source is there again.
 * - The bare form and the tag report the same warnings and errors, at the
 *   same level: only a type is a load-time error. Only the tag has the info
 *   that its index names nothing now (`doenet-i0054`).
 */

/**
 * The text of `p`, and the diagnostics, of `doenetML`, with the core it
 * made.
 */
async function shownAndReported(doenetML: string) {
    const { core, resolvePathToNodeIdx } = await createTestCore({
        doenetML,
    });
    const stateVariables = await core.returnAllStateVariables(false, true);
    const text =
        stateVariables[await resolvePathToNodeIdx("p")].stateValues.text;
    const { errors, infos, ...all } = getDiagnosticsByType(core);
    // the deprecation of each typed list tag written is checked apart
    const warnings = besideTypedListTagDeprecations(
        all.warnings,
        withLists(doenetML),
    );
    return { text, warnings, errors, infos, core, resolvePathToNodeIdx };
}

/** The renderer type of each component child the renderer of `componentIdx` draws. */
function rendererTypesOf(core: any, componentIdx: number) {
    const rendererState = core.core.rendererInstructionBuilder.rendererState;
    return rendererState[componentIdx].childrenInstructions
        .filter((child: any) => child?.componentIdx !== undefined)
        .map((child: any) => child.rendererType);
}

describe("Missing values and missing tags (REFERENCES-1.1) @group2", () => {
    // A source that names nothing whatever the document does is the error,
    // in place of the tag (DIAGNOSTICS-2.7); a source that names nothing now makes the
    // tag missing (below).
    it(
        "is the error in place of a tag whose source names nothing, whatever it adds (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5)",
        {
            tags: [
                ...principle(
                    "DIAGNOSTICS-2.1",
                    "DIAGNOSTICS-2.5",
                    "DIAGNOSTICS-2.7",
                ),
                "changed",
                "internal",
            ],
        },
        async () => {
            for (const tag of [
                `<math extend="$nothing"/>`,
                `<math extend="$nothing">+1</math>`,
                `<text extend="$nothing">hi</text>`,
                `<mathInput extend="$nothing"/>`,
                `<number extend="$nothing"/>`,
                `<boolean extend="$nothing"/>`,
                `<point extend="$nothing"/>`,
                `<group extend="$nothing">hi</group>`,
                `<math copy="$nothing"/>`,
            ]) {
                const {
                    text,
                    warnings,
                    errors,
                    infos,
                    core,
                    resolvePathToNodeIdx,
                } = await shownAndReported(`<p name="p">[${tag}]</p>`);
                expect(text, tag).eq("[]");
                expect([...warnings, ...infos], tag).eqls([]);
                expect(
                    errors.map((w) => [w.code, w.args.reference]),
                    tag,
                ).eqls([["doenet-e0104", "$nothing"]]);
                expect(
                    rendererTypesOf(core, await resolvePathToNodeIdx("p")),
                    tag,
                ).eqls(["_error"]);
            }
        },
    );

    it(
        "gives the bare form the same error in its place (DIAGNOSTICS-2.1)",
        {
            tags: [
                ...principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.7"),
                "changed",
            ],
        },
        async () => {
            const bare = await shownAndReported(`<p name="p">[$nothing]</p>`);
            const tag = await shownAndReported(
                `<p name="p">[<math extend="$nothing"/>]</p>`,
            );
            expect(bare.text).eq("[]");
            expect(bare.text).eq(tag.text);
            expect(bare.errors.map((w) => [w.code, w.args])).eqls(
                tag.errors.map((w) => [w.code, w.args]),
            );
            expect(bare.errors.map((w) => w.code)).eqls(["doenet-e0104"]);
            expect([...bare.warnings, ...tag.warnings]).eqls([]);
        },
    );

    it(
        "shows a missing paragraph as a blank, without its children",
        { tags: ["internal"] },
        async () => {
            // an index past the end names nothing now (DIAGNOSTICS-2.7)
            const { core, resolvePathToNodeIdx, warnings, errors } =
                await shownAndReported(
                    `<repeatForSequence name="r" length="2" valueName="v"><p>$v</p></repeatForSequence><section name="sec"><p name="p2" extend="$r[5]">note</p></section><p name="p">x</p>`,
                );
            expect(errors).eqls([]);
            expect(warnings).eqls([]);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const p2 = stateVariables[await resolvePathToNodeIdx("p2")];
            expect(p2.componentType).eq("p");
            expect(p2.stateValues.valueMissing).eq(true);
            expect(
                rendererTypesOf(core, await resolvePathToNodeIdx("sec")),
            ).toContain("_blank");
        },
    );

    it("is not `<T/>`: `<T/>` keeps its value, a missing tag reads as missing", async () => {
        const { text } = await shownAndReported(`
    <text name="t"/><number name="n"/><boolean name="b"/><point name="P"/>
    <text name="mt" extend="$noText[$two]"/><number name="mn" extend="$noNumber[$two]"/>
    <p name="p">[$t][$n][$b][$P][$mt][$mn][$mn.value][<number extend="$mn"/>]</p>
    `);
        expect(text).eq("[][NaN][false][(0, 0)][＿][＿][＿][＿]");
    });

    it(
        "hides a hidden missing tag, and draws nothing of a missing point in a graph",
        { tags: ["internal"] },
        async () => {
            const { text, core, resolvePathToNodeIdx } =
                await shownAndReported(`
    <mathList name="l">1</mathList><pointList name="pl">(3,4)</pointList>
    <p name="p">[<math extend="$l[5]" hide/>]</p>
    <graph name="g"><point name="Q" extend="$pl[5]"/><point name="R">(1,2)</point></graph>
    `);
            expect(text).eq("[]");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const Q = stateVariables[await resolvePathToNodeIdx("Q")];
            expect(Q.componentType).eq("point");
            expect(Q.stateValues.valueMissing).eq(true);
            // the blank renderer draws nothing in a graph
            expect(rendererTypesOf(core, await resolvePathToNodeIdx("g"))).eqls(
                ["_blank", "point"],
            );
        },
    );

    it(
        "reports a property the type doesn't have as the error in its place, bare or tag (DIAGNOSTICS-2.1)",
        {
            tags: [
                ...principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-2.7"),
                "changed",
            ],
        },
        async () => {
            const { text, warnings, errors } = await shownAndReported(
                `<number name="n">3</number><p name="p">[$n.nonexistent][<number extend="$n.nonexistent"/>]</p>`,
            );
            expect(text).eq("[][]");
            expect(warnings).eqls([]);
            expect(errors.map((w) => w.code)).eqls([
                "doenet-e0106",
                "doenet-e0106",
            ]);
        },
    );

    it("reports a literal index past the picks as a warning, bare or tag", async () => {
        // (two picks: an index after a one-pick select reaches into the
        // pick, CHOICES-1.8)
        const { text, warnings, errors } = await shownAndReported(
            `<select name="s" numToSelect="2"><option><math name="x">1</math></option><option><math name="x">2</math></option></select><p name="p">[$s[3]][<math extend="$s[3]"/>][<math extend="$s[3].x"/>]</p>`,
        );
        expect(text).eq("[＿][＿][＿]");
        expect(errors).eqls([]);
        expect(warnings.map((w) => w.code)).eqls([
            "doenet-w0181",
            "doenet-w0181",
            "doenet-w0181",
        ]);
    });

    it("makes a tag of a conditionalContent with no else missing, with an info, while no case is active", async () => {
        const { text, errors, infos, core, resolvePathToNodeIdx } =
            await shownAndReported(`
    <booleanInput name="b" />
    <conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case></conditionalContent>
    <p name="p">[<math extend="$cc"/>][$cc.x][<math extend="$cc.x"/>]</p>
    `);
        expect(errors).eqls([]);
        expect(text).eq("[＿][＿][＿]");
        expect(infos.map((i) => i.code)).eqls(["doenet-i0055"]);
        expect(infos[0].args).eqls({
            componentType: "math",
            source: "$cc",
        });

        async function current() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return {
                text: stateVariables[await resolvePathToNodeIdx("p")]
                    .stateValues.text,
                infos: getDiagnosticsByType(core).infos.map((i) => i.code),
            };
        }

        await updateBooleanInputValue({
            boolean: true,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        expect(await current()).eqls({ text: "[1][1][1]", infos: [] });

        await updateBooleanInputValue({
            boolean: false,
            componentIdx: await resolvePathToNodeIdx("b"),
            core,
        });
        expect(await current()).eqls({
            text: "[＿][＿][＿]",
            infos: ["doenet-i0055"],
        });
    });

    it(
        "makes a tag whose index names nothing missing, and remakes it with its children",
        { tags: ["internal"] },
        async () => {
            const { text, infos, core, resolvePathToNodeIdx } =
                await shownAndReported(`
    <mathInput name="i" prefill="5" />
    <repeatForSequence name="r" length="2" valueName="v"><p>$v</p></repeatForSequence>
    <mathList name="l">1 2</mathList>
    <section name="sec"><p name="pr" extend="$r[$i]">note</p></section>
    <p name="p">[$l[$i]][<math extend="$l[$i]"/>]</p>
    `);
            expect(text).eq("[＿][＿]");
            // one for each tag; the bare reference reports nothing past the end
            expect(infos.map((i) => i.code)).eqls([
                "doenet-i0054",
                "doenet-i0054",
            ]);
            expect(infos[0].message).contain("is missing until it does");

            async function shownParagraph() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const sec = stateVariables[await resolvePathToNodeIdx("sec")];
                const replacement =
                    stateVariables[sec.activeChildren[0].componentIdx];
                return {
                    missing: Boolean(replacement.stateValues.valueMissing),
                    text: replacement.stateValues.text,
                };
            }
            expect((await shownParagraph()).missing).eq(true);

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("[2][2]");
            expect(await shownParagraph()).eqls({
                missing: false,
                text: "2note",
            });
            expect(getDiagnosticsByType(core).infos).eqls([]);

            // past the end again, at run time
            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            const stateVariables2 = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables2[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("[＿][＿]");
            expect((await shownParagraph()).missing).eq(true);
            expect(getDiagnosticsByType(core).infos.map((i) => i.code)).eqls([
                "doenet-i0054",
                "doenet-i0054",
            ]);
        },
    );

    it("makes a tag whose value doesn't convert missing", async () => {
        const { text, infos } = await shownAndReported(
            `<math name="m">x</math><p name="p">[<point extend="$m"/>]</p>`,
        );
        expect(text).eq("[＿]");
        expect(infos.map((i) => i.code)).eqls(["doenet-i0053"]);
        expect(infos[0].message).contain("so it is missing until it is");
    });

    it(
        "treats a missing operand as a blank, and a missing value as never equal (VALUES-1.2, VALUES-1.3)",
        { tags: [...principle("VALUES-1.2", "VALUES-1.3"), "changed"] },
        async () => {
            const { text } = await shownAndReported(`
    <mathList name="l">1 2</mathList>
    <numberList name="nl">1 2</numberList>
    <booleanList name="bl">true</booleanList>
    <math name="m" extend="$noMath[$two]"/>
    <p name="p">[<sum>$l[5] 3</sum>][<sum>$nl[5] 3</sum>][<sum>$m 3</sum>][<boolean>$l[5] = $l[5]</boolean>][<boolean>$m = $m</boolean>][<and>$bl[3] true</and>][<or>$bl[3] true</or>]</p>
    `);
            // A missing number entry makes a sum of numbers missing: a number
            // can't hold a blank (VALUES-2.3, #2460). A comparison with a missing
            // operand is false, and a missing operand of a boolean operator is
            // not true: a boolean is never blank (VALUES-1.3).
            expect(text).eq("[＿ + 3][＿][＿ + 3][false][false][false][true]");
        },
    );

    it(
        "treats a bare reference that names nothing now as a blank operand, as the tag (VALUES-1.2)",
        { tags: [...principle("VALUES-1.2"), "changed"] },
        async () => {
            // One that names nothing whatever the document does is the
            // error (DIAGNOSTICS-2.7), shown after the operator, which is made with a
            // blank, as before (DIAGNOSTICS-2.5).
            const { text, warnings } = await shownAndReported(`
    <mathList name="l">1</mathList><booleanList name="bl">true</booleanList>
    <p name="p">[<sum>$l[5] 3</sum>][<sum><math extend="$l[5]"/> 3</sum>][<count>$l[5] 3</count>][<and>$bl[5] true</and>][<or>$bl[5] true</or>]</p>
    `);
            expect(text).eq("[＿ + 3][＿ + 3][2][false][true]");
            expect(warnings).eqls([]);
            const atLoad = await shownAndReported(`
    <number name="n">2</number>
    <p name="p">[<sum>$nothing 3</sum>][<sum>$n.nonexistent 3</sum>][<and>$nothing true</and>]</p>
    `);
            expect(atLoad.text).eq("[＿ + 3][＿ + 3][false]");
            expect(atLoad.warnings).eqls([]);
            expect(atLoad.errors.map((e) => e.code).sort()).eqls([
                "doenet-e0104",
                "doenet-e0104",
                "doenet-e0106",
            ]);
        },
    );

    it("gives the members of an array property, possibly none, and a blank for one entry", async () => {
        const { text } = await shownAndReported(`
    <function name="f" domain="[0,2]">(x+1)(x-2)(x-4)</function>
    <p name="p">[$f.minima][$f.minimumValues][$f.minimumLocations][$f.minimumValue1]</p>
    `);
        expect(text).eq("[][][][＿]");
    });

    it("reads a missing value in a text as a blank", async () => {
        const { text } = await shownAndReported(`
    <textList name="tl">a b</textList>
    <p name="p">[<text>$noMath[$two]</text>][<text>x $tl[5] y</text>][<text>x <text extend="$noText[$two]"/></text>][<text/>]</p>
    `);
        expect(text).eq("[＿][x ＿ y][x ＿][]");
    });

    it("keeps an unlinked copy made while missing missing after a reload", async () => {
        const doenetML = `
    <mathInput name="i" prefill="5" />
    <repeatForSequence name="r" length="2" valueName="v"><math>$v</math></repeatForSequence>
    <p name="p">[<math copy="$r[$i]"/>]</p>
    `;
        let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
        });
        async function text() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx("p")].stateValues
                .text;
        }
        expect(await text()).eq("[＿]");
        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("i"),
            core,
        });
        // a copy is unlinked, so it is not made again
        expect(await text()).eq("[＿]");

        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        }));
        expect(await text()).eq("[＿]");
        expect(getDiagnosticsByType(core).infos.map((i: any) => i.code)).eqls([
            "doenet-i0054",
        ]);
    });

    it("keeps a tag made from a property of a missing component missing", async () => {
        const { text, errors } = await shownAndReported(`
    <number name="n" extend="$noNumber[$two]"/>
    <p name="p">[<number extend="$n.value"/>][<number copy="$n.value"/>][$n.value]</p>
    `);
        expect(errors).eqls([]);
        expect(text).eq("[＿][＿][＿]");
    });

    it(
        "reads a missing child of a label as a blank, as a text does, and a boolean as false (VALUES-1.2, VALUES-1.3)",
        { tags: [...principle("VALUES-1.2", "VALUES-1.3"), "changed"] },
        async () => {
            // A `<label>` makes its text with converters of its own; a missing
            // child is the plain blank there too, not `<T/>`'s value, on its own,
            // on a point and on an input. A boolean is never blank, so one made
            // for nothing is false (VALUES-1.3).
            const { core, resolvePathToNodeIdx } = await shownAndReported(`
    <number name="nm" extend="$noNumber[$two]"/>
    <label name="l1">A <number extend="$noNumber[$two]"/> B</label>
    <label name="l2">A $nm B</label>
    <label name="l3">A <boolean extend="$noBool[$two]"/> B</label>
    <label name="l4">A <text extend="$noText[$two]"/> B</label>
    <label name="l5">A <point extend="$noPoint[$two]"/> B</label>
    <label name="l6">A <math extend="$noMath[$two]"/> B</label>
    <graph><point name="P"><label>A <number extend="$noNumber[$two]"/> B</label></point></graph>
    <mathInput name="mi"><label>A <boolean extend="$noBool[$two]"/> B</label></mathInput>
    <p name="p">x</p>
    `);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name of ["l1", "l2", "l3", "l4", "l5", "l6"]) {
                const label = stateVariables[await resolvePathToNodeIdx(name)];
                const shown = name === "l3" ? "A false B" : "A ＿ B";
                expect(label.stateValues.text, name).eq(shown);
                expect(label.stateValues.value, name).eq(shown);
                expect(label.stateValues.hasLatex, name).eq(false);
            }
            expect(
                stateVariables[await resolvePathToNodeIdx("P")].stateValues
                    .label,
            ).eq("A ＿ B");
            expect(
                stateVariables[await resolvePathToNodeIdx("mi")].stateValues
                    .label,
            ).eq("A false B");
        },
    );

    it("reads a missing child of a text as a blank, hidden or not", async () => {
        // A `<text>` reads its children's values and ignores their `hide`,
        // as a `<math>` does, so a missing child is a blank in it either way.
        const { text } = await shownAndReported(
            `<p name="p">[<text>x <text extend="$noText[$two]" hide/></text>][<text>x <text extend="$noText[$two]"/></text>][<text>x <text hide>y</text></text>]</p>`,
        );
        expect(text).eq("[x ＿][x ＿][x y]");
    });

    it("shows a missing list tag as one blank", async () => {
        const { text, warnings } = await shownAndReported(
            `<p name="p">[<numberList extend="$noNumber[$two]"/>][<mathList name="ml" extend="$noMath[$two]"/>$ml]</p>`,
        );
        expect(text).eq("[＿][＿＿]");
        // past the end, which a list's length can change: nothing to report
        expect(warnings).eqls([]);
    });

    it(
        "shows a choice input's selected value once a choice is made, and a blank before",
        { tags: ["internal"] },
        async () => {
            // The tag is linked to the entry, so a write reaches it, and it is
            // missing only while the entry holds no value (#2487).
            const { text, core, resolvePathToNodeIdx } =
                await shownAndReported(`
    <choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>
    <p name="p">[<text extend="$ci.selectedValue"/>][$ci.selectedValue]</p>
    `);
            expect(text).eq("[＿][＿]");
            expect(rendererTypesOf(core, await resolvePathToNodeIdx("p"))).eqls(
                ["_blank", "_blank"],
            );
            await updateSelectedIndices({
                selectedIndices: [2],
                componentIdx: await resolvePathToNodeIdx("ci"),
                core,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("[b][b]");
            expect(
                rendererTypesOf(core, await resolvePathToNodeIdx("p")),
            ).not.toContain("_blank");
        },
    );

    it("still reports a later branch holding several components after an empty one", async () => {
        for (const branches of [
            `<case condition="$b"></case><else><math>1</math><math>2</math></else>`,
            `<case condition="$b"><math>1</math><math>2</math></case><else></else>`,
        ]) {
            const { errors } = await shownAndReported(`
    <boolean name="b">true</boolean>
    <conditionalContent name="cc">${branches}</conditionalContent>
    <p name="p"><math extend="$cc"/></p>
    `);
            expect(
                errors.map((e) => [e.code, e.args?.reason]),
                branches,
            ).eqls([["doenet-e0064", "count"]]);
        }
    });

    it(
        "gives a missing source's missing value to a math, a fixed reference and a tag",
        { tags: ["internal"] },
        async () => {
            const { text, errors, core, resolvePathToNodeIdx } =
                await shownAndReported(`
    <number name="n" extend="$noNumber[$two]"/>
    <repeatForSequence name="rm" length="1" valueName="v"><math>$v</math></repeatForSequence>
    <repeatForSequence name="rp" length="1"><p>x</p></repeatForSequence>
    <group name="g" extend="$rm[$two]"/>
    <repeatForSequence name="r" length="1"><number name="m" extend="$noNumber[$two]"/><text>t</text></repeatForSequence>
    <p name="src" extend="$rp[$two]"/>
    <p name="p">[<math>$n + 1</math>][<math extend="$g"/>][$r[1].m.value]</p>
    <section name="sec"><p name="target" extend="$src"><text name="child">note</text></p></section>
    `);
            expect(errors).eqls([]);
            expect(text).eq("[＿ + 1][＿][＿]");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const target = stateVariables[await resolvePathToNodeIdx("target")];
            expect(target.stateValues.valueMissing).eq(true);
            expect(target.activeChildren).eqls([]);
        },
    );

    it("shows an index that names nothing the same, bare or as a tag", async () => {
        // `$x` is `<X extend="$x"/>` (rule 5): both show a blank while an
        // index names nothing, and a name of different types in the branches
        // is the same error (only type is an error). The tag says so with the
        // info `doenet-i0054` while the index names nothing now, or the
        // warning that says why it never does; the bare reference reports
        // only those warnings (its info is left for the new core, #2281).
        const before = `<mathInput name="mi" prefill="7"/><number name="i">$mi</number><mathList name="l">1 2 3</mathList><number name="n">5</number><repeatForSequence name="r" length="2"><math name="m">x</math></repeatForSequence><group name="g"><math>a</math><math>b</math></group><select name="s" numToSelect="2"><option><math name="q">q</math></option><option><math name="q">r</math></option></select><booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math name="x">1</math></case><else><text name="x">t</text></else></conditionalContent>`;
        const pairs: [string, string, string, string[]][] = [
            ["$l[$i]", "math", "＿", ["I doenet-i0054"]],
            ["$l[5]", "math", "＿", ["I doenet-i0054"]],
            // a literal index below 1 is the error, in its place (DIAGNOSTICS-2.7)
            ["$l[0]", "math", "", ["E"]],
            ["$r[$i].m", "math", "＿", ["I doenet-i0054"]],
            ["$r[3].m", "math", "＿", ["I doenet-i0054"]],
            // an index after a group holding two components names nothing
            // (NAMES-1.3)
            ["$g[2]", "math", "＿", ["W doenet-w0188"]],
            ["$s[$i]", "math", "＿", ["I doenet-i0054"]],
            ["$s[3]", "math", "＿", ["W doenet-w0181"]],
            ["$n[1]", "number", "＿", ["W doenet-w0100"]],
            ["$x", "math", "", ["E"]],
            ["$cc.x", "math", "", ["E"]],
        ];
        for (const [reference, tag, shown, reportedOnTag] of pairs) {
            const reported = async (written: string) => {
                const { text, warnings, errors, infos } =
                    await shownAndReported(
                        `${before}<p name="p">[${written}]</p>`,
                    );
                expect(text, written).eq(`[${shown}]`);
                return [
                    ...errors.map(() => "E"),
                    ...warnings.map((w) => `W ${w.code}`),
                    ...infos.map((i) => `I ${i.code}`),
                ];
            };
            const onTag = await reported(`<${tag} extend="${reference}"/>`);
            expect(onTag, reference).eqls(reportedOnTag);
            const bare = await reported(reference);
            expect(
                bare.filter((d) => d === "E"),
                reference,
            ).eqls(onTag.filter((d) => d === "E"));
            // An index from a value past what a select picked is an info on
            // the bare reference too, which follows the index (#2506)
            expect(
                bare.filter((d) => d.startsWith("I")),
                reference,
            ).eqls(reference === "$s[$i]" ? ["I doenet-w0181"] : []);
        }

        // once the index names something, nothing is reported
        const { core, resolvePathToNodeIdx } = await shownAndReported(
            `${before}<p name="p">[$l[$i]][<math extend="$l[$i]"/>]</p>`,
        );
        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("[2][2]");
        expect(getDiagnosticsByType(core).infos).eqls([]);
    });

    it(
        "reads a property that holds no value, as `aspectRatio` of an image with none, as missing",
        { tags: ["internal"] },
        async () => {
            // `aspectRatio` is `null` for an image with none known, which is no
            // value (#2416): of an image (`y`), through a composite (`w`, a
            // `<collect>`, read at an index), and with one given (`z`). (This
            // read a `<collect>`'s `maxNumber`, `null` for no limit, which is an
            // attribute and not a property, LISTS-2.3.)
            const {
                text,
                warnings,
                errors,
                infos,
                core,
                resolvePathToNodeIdx,
            } = await shownAndReported(`
    <graph name="gr"><image name="y" source="./a.png"/><image name="z" source="./b.png" aspectRatio="1"/></graph>
    <collect name="w" componentType="image" from="$gr"/>
    <p name="p">[$y.aspectRatio][$z.aspectRatio][$w[1].aspectRatio]</p>
    <p name="pn"><number name="n1" extend="$y.aspectRatio"/><number name="n2" extend="$w[1].aspectRatio"/><number name="n3" extend="$z.aspectRatio"/></p>
    <math name="m1">$y.aspectRatio</math>
    <math name="m2">$y.aspectRatio + 1</math>
    <boolean name="b1">$y.aspectRatio = 3</boolean>
    <boolean name="b2">$z.aspectRatio = 1</boolean>
    `);
            expect(text).eq("[＿][1][＿]");
            expect([...errors, ...warnings, ...infos]).eqls([]);

            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const stateValues = async (name: string) =>
                stateVariables[await resolvePathToNodeIdx(name)].stateValues;
            for (const name of ["n1", "n2"]) {
                expect((await stateValues(name)).valueMissing, name).eq(true);
            }
            expect((await stateValues("n3")).value).eq(1);
            expect((await stateValues("n3")).valueMissing).eq(false);
            expect((await stateValues("m1")).text).eq("＿");
            expect((await stateValues("m2")).text).eq("＿ + 1");
            expect((await stateValues("b1")).value).eq(false);
            expect((await stateValues("b2")).value).eq(true);

            // a missing number is drawn as a blank
            expect(
                rendererTypesOf(core, await resolvePathToNodeIdx("pn")),
            ).eqls(["_blank", "_blank", "number"]);
        },
    );
});

/**
 * VALUES-2.3 (Doenet/DoenetML#2461, #2487): a component whose value is made from
 * its children is missing while its content is only missing children, a
 * property that holds no value is missing as a tag, and a reference to one
 * thing that makes nothing is a blank in a `<text>` as in a `<p>`.
 */
describe("Missing content and missing values (VALUES-2.3) @group2", () => {
    it(
        "makes a number or function whose content is only a missing reference missing, and a boolean false (VALUES-1.2, VALUES-1.3)",
        {
            tags: [
                ...principle("VALUES-2.3", "VALUES-1.3"),
                "changed",
                "internal",
            ],
        },
        async () => {
            const { text, core, resolvePathToNodeIdx } =
                await shownAndReported(`
    <p name="p"><number name="n1">$noMath[$two]</number><integer name="n2">$noMath[$two]</integer><number name="n3"><math extend="$noMath[$two]"/></number><boolean name="b1">$noMath[$two]</boolean><when name="b2">$noMath[$two]</when><function name="f1">$noMath[$two]</function><function name="f2"><math extend="$noMath[$two]"/></function></p>
    `);
            // a boolean and a `<when>` are never blank (VALUES-1.3)
            expect(text).eq("＿＿＿falsefalse＿＿");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name of ["n1", "n2", "n3", "f1", "f2"]) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .valueMissing,
                    name,
                ).eq(true);
            }
            for (const name of ["b1", "b2"]) {
                const stateValues =
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                expect(stateValues.valueMissing, name).not.eq(true);
                expect(stateValues.value, name).eq(false);
            }
            // all but the `<when>`, which is not drawn
            expect(rendererTypesOf(core, await resolvePathToNodeIdx("p"))).eqls(
                ["_blank", "_blank", "_blank", "boolean", "_blank", "_blank"],
            );
        },
    );

    it(
        "keeps a math or text holding a missing reference as it was, makes a number computed from it missing, and a boolean or comparison false (VALUES-1.2, VALUES-1.3)",
        {
            tags: [
                ...principle("VALUES-2.3", "VALUES-1.3"),
                "changed",
                "internal",
            ],
        },
        async () => {
            // The blank takes part in a math expression (VALUES-2.3). A number computed
            // from it is missing (`n1`, VALUES-2.3, #2460). A comparison with it is
            // false (`b1`, `b2`), and so is a boolean operator of it alone
            // (`a1`): a boolean is never blank (VALUES-1.3).
            const { text, core, resolvePathToNodeIdx } =
                await shownAndReported(`
    <number name="nm" extend="$noNumber[$two]"/>
    <p name="p">[<number name="n1">$noMath[$two] + 1</number>][<boolean name="b1">$noMath[$two] = 1</boolean>][<boolean name="b2">$nm = $nm</boolean>][<function name="f1">$noMath[$two] + 1</function>][<number name="n2">3</number>][<number name="n3"/>][<boolean name="b3"/>][<and name="a1">$noMath[$two]</and>][<math name="m1">$noMath[$two]</math>][<text name="t1">$noMath[$two]</text>][<math name="m2">$noMath[$two] + 1</math>][<text name="t2">x $noMath[$two] y</text>]</p>
    `);
            expect(text).eq(
                "[＿][false][false][＿ + 1][3][NaN][false][false][＿][＿][＿ + 1][x ＿ y]",
            );
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name of ["n1"]) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .valueMissing,
                    name,
                ).eq(true);
            }
            for (const name of [
                "a1",
                "b1",
                "b2",
                "f1",
                "n2",
                "n3",
                "b3",
                "m1",
                "t1",
                "m2",
                "t2",
            ]) {
                expect(
                    Boolean(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.valueMissing,
                    ),
                    name,
                ).eq(false);
            }
        },
    );

    it(
        "makes a shape whose content is only a missing reference missing, not drawn in a graph",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await shownAndReported(`
    <graph name="g"><circle name="c">$noMath[$two]</circle><polygon name="pg">$noMath[$two]</polygon><curve name="cv">$noMath[$two]</curve><circle name="c2"/></graph>
    <p name="p">x</p>
    `);
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name of ["c", "pg", "cv"]) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .valueMissing,
                    name,
                ).eq(true);
            }
            expect(
                stateVariables[await resolvePathToNodeIdx("c2")].stateValues
                    .valueMissing,
            ).eq(false);
            expect(rendererTypesOf(core, await resolvePathToNodeIdx("g"))).eqls(
                ["_blank", "_blank", "_blank", "circle"],
            );
        },
    );

    it(
        "reads a reference to a number whose content is missing as missing, never equal (VALUES-1.2, VALUES-1.3)",
        { tags: [...principle("VALUES-1.2", "VALUES-1.3"), "changed"] },
        async () => {
            const { text } = await shownAndReported(`
    <number name="n">$noMath[$two]</number>
    <boolean name="bb">$noMath[$two]</boolean>
    <p name="p">[$n][$n.value][<boolean>$n = $n</boolean>][<boolean>$bb = $bb</boolean>][<math>$n + 1</math>]</p>
    `);
            // a comparison with a blank is false; a boolean is never blank, so
            // `bb` is false, equal to itself (VALUES-1.3)
            expect(text).eq("[＿][＿][false][true][＿ + 1]");
        },
    );

    it(
        "makes a number whose content is missing from it again once the reference names something",
        { tags: ["internal"] },
        async () => {
            const { text, core, resolvePathToNodeIdx } =
                await shownAndReported(`
    <mathInput name="i" prefill="5" />
    <mathList name="l">1 2</mathList>
    <p name="p"><number name="n">$l[$i]</number></p>
    `);
            expect(text).eq("＿");
            // drawn as a blank now, so the viewer is told to load the renderer
            // it is drawn with once it is not
            expect(core.core!.rendererTypesInDocument).toContain("number");

            async function current() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return {
                    text: stateVariables[await resolvePathToNodeIdx("p")]
                        .stateValues.text,
                    missing:
                        stateVariables[await resolvePathToNodeIdx("n")]
                            .stateValues.valueMissing,
                    drawn: rendererTypesOf(
                        core,
                        await resolvePathToNodeIdx("p"),
                    ),
                };
            }
            expect(await current()).eqls({
                text: "＿",
                missing: true,
                drawn: ["_blank"],
            });

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await current()).eqls({
                text: "2",
                missing: false,
                drawn: ["number"],
            });

            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await current()).eqls({
                text: "＿",
                missing: true,
                drawn: ["_blank"],
            });
        },
    );

    it(
        "makes a tag or a property of a number whose content is missing missing while it is",
        { tags: ["internal"] },
        async () => {
            // A tag of it (`b`), a tag of a property of it (`a`), a tag of
            // another type made around it (`c`, `d`), and the math a math reads
            // of it (its adapter, in `m`) are missing while it is, and come back
            // with it. An unlinked copy made while it is missing stays missing.
            const { core, resolvePathToNodeIdx } = await shownAndReported(`
    <mathInput name="i" prefill="5"/>
    <mathList name="l">1 2</mathList>
    <number name="n">$l[$i]</number>
    <p name="p">[<number name="a" extend="$n.value"/>][<number name="b" extend="$n"/>][<math name="c" extend="$n"/>][<text name="d" extend="$n"/>][<math name="m"><number extend="$n"/></math>][<number name="e" copy="$n.value"/>]</p>
    `);
            async function current() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const missing: Record<string, boolean> = {};
                for (const name of ["a", "b", "c", "d", "e"]) {
                    missing[name] = Boolean(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.valueMissing,
                    );
                }
                return {
                    text: stateVariables[await resolvePathToNodeIdx("p")]
                        .stateValues.text,
                    missing,
                    drawn: rendererTypesOf(
                        core,
                        await resolvePathToNodeIdx("p"),
                    ),
                };
            }
            expect(await current()).eqls({
                text: "[＿][＿][＿][＿][＿][＿]",
                missing: { a: true, b: true, c: true, d: true, e: true },
                drawn: Array(6)
                    .fill("_blank")
                    .map((t, i) => (i === 4 ? "math" : t)),
            });

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await current()).eqls({
                text: "[2][2][2][2][2][＿]",
                missing: { a: false, b: false, c: false, d: false, e: true },
                drawn: ["number", "number", "math", "text", "math", "_blank"],
            });
        },
    );

    it("keeps an unlinked copy of a number whose content is missing as it was made, after a reload too", async () => {
        // Made while `n` is missing, a copy is missing for good; made while
        // it is not, a copy of its value keeps the value it was made with.
        const doenetML = `
    <mathInput name="i" prefill="5"/>
    <mathInput name="j" prefill="1"/>
    <mathList name="l">1 2</mathList>
    <number name="n">$l[$i]</number>
    <number name="n2">$l[$j]</number>
    <p name="p">[<number copy="$n"/>][<number copy="$n.value"/>][<math copy="$n"/>][<number copy="$n2.value"/>]</p>
    `;
        let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
        });
        async function text() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx("p")].stateValues
                .text;
        }
        expect(await text()).eq("[＿][＿][＿][1]");
        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("i"),
            core,
        });
        await updateMathInputValue({
            latex: "5",
            componentIdx: await resolvePathToNodeIdx("j"),
            core,
        });
        expect(await text()).eq("[＿][＿][＿][1]");

        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        }));
        expect(await text()).eq("[＿][＿][＿][1]");
    });

    it("gives no credit for an award whose condition is missing", async () => {
        const { core, resolvePathToNodeIdx } = await shownAndReported(`
    <answer name="a1"><award>$noMath[$two]</award></answer>
    <answer name="a2"><award><when>$noMath[$two]</when></award></answer>
    <p name="p">x</p>
    `);
        for (const name of ["a1", "a2"]) {
            const componentIdx = await resolvePathToNodeIdx(name);
            await submitAnswer({ componentIdx, core });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[componentIdx].stateValues.creditAchieved,
                name,
            ).eq(0);
        }
    });

    it(
        "makes a tag of a property entry that holds no value missing",
        { tags: ["internal"] },
        async () => {
            const { text, errors, warnings, core, resolvePathToNodeIdx } =
                await shownAndReported(`
    <point name="P">(1,2)</point>
    <function name="f">x</function>
    <p name="p">[<number name="n1" extend="$P.z"/>][<number name="n2" extend="$P.x3"/>][<math name="n3" extend="$P.z"/>][<number name="n4" extend="$f.minimumValue1"/>][<number name="n5" copy="$P.z"/>][$P.z][<math name="m" extend="$P.x"/>]</p>
    `);
            expect([...errors, ...warnings]).eqls([]);
            expect(text).eq("[＿][＿][＿][＿][＿][＿][1]");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name of ["n1", "n2", "n3", "n4", "n5"]) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .valueMissing,
                    name,
                ).eq(true);
            }
            // a property of a point that has one is not missing (a point can be
            // missing for a while, so `m` follows it: #2525)
            expect(
                Boolean(
                    stateVariables[await resolvePathToNodeIdx("m")].stateValues
                        .valueMissing,
                ),
            ).eq(false);
        },
    );

    it(
        "keeps a tag of an array that holds no entries, which is a list, not missing",
        { tags: ["internal"] },
        async () => {
            const { text, core, resolvePathToNodeIdx } =
                await shownAndReported(`
    <function name="f">x</function>
    <function name="g">(x-1)^2</function>
    <p name="p">[<text name="t1">$f.minima</text>][<text name="t2">$f.minimumValues</text>][$f.minima][<pointList name="pl1" extend="$f.minima"/>][<pointList name="pl2" extend="$g.minima"/>][<numberList name="nl" extend="$g.minimumValues"/>]</p>
    `);
            // A tag of an array holds its entries, possibly none.
            expect(text).eq("[][][][][(1, 0)][0]");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("t1")].stateValues
                    .value,
            ).eq("");
            for (const name of ["pl1", "pl2", "nl"]) {
                expect(
                    Boolean(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.valueMissing,
                    ),
                    name,
                ).eq(false);
            }
        },
    );

    // The submitted response is the blank of its type before a submission,
    // as `$ans` is (ANSWERS-1.2): a math holding `＿`, not a tag that names nothing.
    it(
        "makes a tag of an answer's submitted response blank before a submission (VALUES-1.2, ANSWERS-1.2)",
        {
            tags: [
                ...principle("VALUES-1.2", "ANSWERS-1.2"),
                "changed",
                "internal",
            ],
        },
        async () => {
            const { text, core, resolvePathToNodeIdx } =
                await shownAndReported(`
    <answer name="ans"><mathInput name="mi"/><award>x</award></answer>
    <p name="p">[<math name="m" extend="$ans.submittedResponse"/>][<boolean>$m = $m</boolean>]</p>
    `);
            expect(text).eq("[＿][false]");
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("m")].stateValues
                    .value.tree,
            ).eq("＿");
            expect(rendererTypesOf(core, await resolvePathToNodeIdx("p"))).eqls(
                ["math", "boolean"],
            );

            await updateMathInputValue({
                latex: "y",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            await submitAnswer({
                componentIdx: await resolvePathToNodeIdx("ans"),
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("[y][true]");
            expect(rendererTypesOf(core, await resolvePathToNodeIdx("p"))).eqls(
                ["math", "boolean"],
            );
        },
    );

    it(
        "shows a reference to one thing that makes nothing through a composite as a blank in a text, a p and a math (VALUES-1.2)",
        { tags: [...principle("VALUES-1.2"), "changed"] },
        async () => {
            const doenetML = `
    <p name="src"><text>a</text></p>
    <collect name="c" componentType="text" from="$src"/>
    <function name="f">x</function>
    <repeatForSequence name="r" length="2" valueName="v"><math>$v</math></repeatForSequence>
    <group name="terms"><text>a</text></group>
    `;
            for (const reference of [
                "$c.maxNumber",
                "$f.minimumValue1",
                "$r[3]",
                "$terms.maths",
            ]) {
                const { text, core, resolvePathToNodeIdx } =
                    await shownAndReported(
                        `${doenetML}
    <p name="p">[<text name="t1">${reference}</text>][<text name="t2">x ${reference} y</text>][${reference}][<math name="m">${reference}</math>][<boolean name="b">${reference} = ${reference}</boolean>]</p>`,
                    );
                // a comparison with a blank is false (VALUES-1.3)
                expect(text, reference).eq("[＿][x ＿ y][＿][＿][false]");
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const stateValues = async (name: string) =>
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                expect((await stateValues("t1")).value, reference).eq("＿");
                expect((await stateValues("t2")).value, reference).eq("x ＿ y");
                expect((await stateValues("m")).text, reference).eq("＿");
                expect((await stateValues("b")).value, reference).eq(false);
            }
        },
    );
});

describe("A missing entry of a list is a blank entry (VALUES-2.3) @group2", () => {
    /** The `text` of each of `names`. */
    async function texts(
        core: any,
        resolvePathToNodeIdx: any,
        names: string[],
    ) {
        const stateVariables = await core.returnAllStateVariables(false, true);
        const result: Record<string, string> = {};
        for (const name of names) {
            result[name] =
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.text;
        }
        return result;
    }

    it("shows a reference that names nothing as a blank entry, in every list", async () => {
        const { text, warnings } = await shownAndReported(`
    <mathList name="l">1 2 3</mathList>
    <numberList name="nl">1 2 3</numberList>
    <textList name="tl">a b</textList>
    <repeatForSequence name="r" length="2" valueName="v"><number>10$v</number></repeatForSequence>
    <p name="p">[<mathList>$l[5] 2</mathList>][<numberList>$nl[5] 2</numberList>][<textList>$tl[5] x</textList>][<mathList>$noMath[$two] 2</mathList>][<numberList>0 $r.x 9</numberList>][<mathList><math extend="$noMath[$two]"/> 2</mathList>][<numberList><number>$noMath[$two]</number> 2</numberList>]</p>
    `);
        expect(text).eq("[＿, 2][＿, 2][＿, x][＿, 2][0, ＿, 9][＿, 2][＿, 2]");
        // `$r.x` names nothing: a property after a repeat is its own (LISTS-2.3)
        expect(warnings.map((w) => w.code).sort()).eqls(["doenet-w0200"]);
    });

    it(
        "makes a blank entry of a list of points missing, not drawn, and a shape made from it missing",
        { tags: [...principle("VALUES-1.2", "VALUES-2.3"), "internal"] },
        async () => {
            // A missing point is not `<point/>`'s (0, 0) (VALUES-1.2): it shows `＿`
            // inline and is not drawn, and a shape whose points include it is
            // missing (VALUES-2.3), until the reference names a point again.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <pointList name="pts">(1,2) (3,4)</pointList>
    <mathInput name="i" prefill="3"/>
    <point name="M" extend="$noPoint[$two]"/>
    <graph name="g">
      <pointList name="q">$pts[$i] (5,6)</pointList>
      <angle name="A" through="(1,0) (0,0) $pts[$i]" />
      <polygon name="poly" vertices="(1,0) (0,0) $pts[$i]" />
      <polygon name="poly2" vertices="(1,0) (0,0) $M" />
      <polygon name="poly3" vertices="$q" />
      <lineSegment name="ls" endpoints="(1,0) $pts[$i]" />
      <circle name="c" through="(1,0) $pts[$i] (0,1)" />
      <line name="l" through="(1,0) $pts[$i]" />
    </graph>
    <p name="p">[$q][$q[1]][$q[1].x][<point extend="$q[1]"/>]</p>
    `,
            });
            const shapes = ["A", "poly", "ls", "c", "l", "poly3"];
            async function check(missing: boolean) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const sv = async (name: string) =>
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                expect((await sv("q")).entriesMissing).eqls([missing, false]);
                for (const name of shapes) {
                    expect((await sv(name)).valueMissing, name).eq(missing);
                }
                expect((await sv("poly2")).valueMissing).eq(true);
                const rendererState =
                    core.core!.rendererInstructionBuilder.rendererState;
                const drawn = rendererState[
                    await resolvePathToNodeIdx("g")
                ].childrenInstructions.map((child: any) => child.rendererType);
                const blank = missing ? "_blank" : undefined;
                expect(drawn).eqls([
                    blank ?? "point",
                    "point",
                    blank ?? "angle",
                    blank ?? "polygon",
                    "_blank",
                    blank ?? "polygon",
                    blank ?? "lineSegment",
                    blank ?? "circle",
                    blank ?? "line",
                ]);
            }
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("[＿, (5, 6)][＿][＿][＿]");
            await check(true);

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("[(3, 4), (5, 6)][(3, 4)][3][(3, 4)]");
            await check(false);

            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            await check(true);
        },
    );

    it(
        "gives a blank point entry no action, and moves the entry after it, through a `<collect>` too",
        { tags: [...principle("VALUES-1.2"), "internal"] },
        async () => {
            // A blank point can't be dragged (VALUES-1.2); the entries after it keep
            // their places, so a drag of one moves that point, and only it.
            const { core, resolvePathToNodeIdx } = withListEntriesAsComponents(
                await createTestCore({
                    doenetML: `
    <pointList name="pts">(1,2) (3,4)</pointList>
    <mathInput name="i" prefill="3"/>
    <graph name="g">
      <pointList name="pl">(1,2) $pts[$i] (5,6) <point name="Q">(7,8)</point></pointList>
    </graph>
    <graph name="g2"><collect name="c" from="$pl" componentType="point"/></graph>
    <p name="p">[$pl][$Q][$pts]</p>
    `,
                }),
            );
            async function shown() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[await resolvePathToNodeIdx("p")]
                    .stateValues.text;
            }
            const rendererState = (core as any).core.rendererInstructionBuilder
                .rendererState;
            for (const graph of ["g", "g2"]) {
                expect(
                    rendererState[
                        await resolvePathToNodeIdx(graph)
                    ].childrenInstructions.map(
                        (child: any) => Object.keys(child.actions).length > 0,
                    ),
                    graph,
                ).eqls([true, false, true, true]);
            }
            expect(await shown()).eq(
                "[(1, 2), ＿, (5, 6), (7, 8)][(7, 8)][(1, 2), (3, 4)]",
            );

            await movePoint({
                componentIdx: await resolvePathToNodeIdx("pl[3]"),
                x: -1,
                y: -2,
                core,
            });
            expect(await shown()).eq(
                "[(1, 2), ＿, (-1, -2), (7, 8)][(7, 8)][(1, 2), (3, 4)]",
            );
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("c[4]"),
                x: -3,
                y: -4,
                core,
            });
            expect(await shown()).eq(
                "[(1, 2), ＿, (-1, -2), (-3, -4)][(-3, -4)][(1, 2), (3, 4)]",
            );
            // a move sent to the blank is not taken
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("pl[2]"),
                x: 9,
                y: 9,
                core,
            });
            expect(await shown()).eq(
                "[(1, 2), ＿, (-1, -2), (-3, -4)][(-3, -4)][(1, 2), (3, 4)]",
            );

            // once the entry names a point, it is dragged as the others
            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(
                rendererState[
                    await resolvePathToNodeIdx("g")
                ].childrenInstructions.map(
                    (child: any) => Object.keys(child.actions).length > 0,
                ),
            ).eqls([true, true, true, true]);
            await movePoint({
                componentIdx: await resolvePathToNodeIdx("pl[2]"),
                x: 9,
                y: 9,
                core,
            });
            expect(await shown()).eq(
                "[(1, 2), (9, 9), (-1, -2), (-3, -4)][(-3, -4)][(1, 2), (9, 9)]",
            );
        },
    );

    it(
        "makes a blank entry of a list of vectors missing and not drawn",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <vectorList name="vs">(1,2) (3,4)</vectorList>
    <mathInput name="i" prefill="3"/>
    <graph name="g">
      <vectorList name="vl">(1,2) $vs[$i]</vectorList>
      <vector name="v" extend="$vl[2]"/>
    </graph>
    <p name="p">[$vl][$vl[2]][$v]</p>
    `,
            });
            async function check(missing: boolean) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const sv = async (name: string) =>
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                expect((await sv("vl")).entriesMissing).eqls([false, missing]);
                expect((await sv("v")).valueMissing).eq(missing);
                expect((await sv("p")).text).eq(
                    missing
                        ? "[(1, 2), ＿][＿][＿]"
                        : "[(1, 2), (3, 4)][(3, 4)][(3, 4)]",
                );
                const blank = missing ? "_blank" : undefined;
                expect(
                    rendererTypesOf(core, await resolvePathToNodeIdx("g")),
                ).eqls(["vector", blank ?? "vector", blank ?? "vector"]);
            }
            await check(true);

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            await check(false);

            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            await check(true);
        },
    );

    it(
        "makes a function through, or a best-fit line of, a missing point missing, not made through the origin",
        { tags: [...principle("VALUES-2.3"), "internal"] },
        async () => {
            // A blank point among a function's `through` or a best-fit line's
            // `data` is missing, as it is among a shape's points (VALUES-2.3, VALUES-1.2),
            // rather than a point at (0, 0) it is made through.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <pointList name="pts">(1,2) (3,4)</pointList>
    <mathInput name="i" prefill="3"/>
    <function name="f" through="(0,1) $pts[$i] (5,1)"/>
    <graph name="g">
      <curve name="c">$f</curve>
      <bestFitLine name="b" data="(0,1) $pts[$i] (5,7)"/>
    </graph>
    <derivative name="d">$f</derivative>
    `,
            });
            async function check(missing: boolean) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const sv = async (name: string) =>
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                for (const name of ["f", "c", "b"]) {
                    expect((await sv(name)).valueMissing, name).eq(missing);
                }
                const blank = missing ? "_blank" : undefined;
                expect(
                    rendererTypesOf(core, await resolvePathToNodeIdx("g")),
                ).eqls([blank ?? "curve", blank ?? "line"]);
                return (await sv("b")).slope.evaluate_to_constant();
            }
            await check(true);

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            // the line fit to (0, 1), (3, 4), (5, 7)
            expect(await check(false)).closeTo(45 / 38, 1e-12);

            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            await check(true);
        },
    );

    it("holds no blank entry in a list tag that removes empty entries", async () => {
        const { text, core, resolvePathToNodeIdx } = await shownAndReported(`
    <numberList name="nl">1 2 3</numberList>
    <pointList name="pts">(1,2) (3,4)</pointList>
    <point name="P">(5,6)</point>
    <mathInput name="i" prefill="5"/>
    <p name="p">[<numberList name="a" extend="$nl[$i]" removeEmptyArrayEntries/>][<pointList name="b" extend="$pts[$i]" removeEmptyArrayEntries/>][<mathList name="c" extend="$P.xs[$i]" removeEmptyArrayEntries/>][<numberList name="d" extend="$nl[$i]"/>]</p>
    `);
        // an index that names nothing is a blank entry (VALUES-2.3), except where
        // the tag asks to remove empty entries
        expect(text).eq("[][][][＿]");
        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("i"),
            core,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("[2][(3, 4)][6][2]");
    });

    it(
        "shows a list tag over an index that names nothing as one blank entry",
        { tags: ["internal"] },
        async () => {
            const { text, core, resolvePathToNodeIdx } =
                await shownAndReported(`
    <mathList name="l">1 2 3</mathList>
    <numberList name="nl">1 2 3</numberList>
    <mathInput name="i" prefill="5"/>
    <p name="p">[<numberList name="a" extend="$nl[$i]"/>][<mathList name="b" extend="$l[5]"/>]</p>
    `);
            expect(text).eq("[＿][＿]");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name of ["a", "b"]) {
                const sv = stateVariables[await resolvePathToNodeIdx(name)];
                expect(sv.stateValues.entriesMissing, name).eqls([true]);
            }
            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect((await texts(core, resolvePathToNodeIdx, ["p"])).p).eq(
                "[2][＿]",
            );
        },
    );

    it(
        "is missing, as is what reads it, until the reference names something again (VALUES-1.2)",
        { tags: [...principle("VALUES-1.2"), "changed", "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <numberList name="nl">1 2 3</numberList>
    <textList name="tl">a b</textList>
    <mathInput name="i" prefill="5"/>
    <p name="p1"><numberList name="a">$nl[$i] 2</numberList> $a.numItems</p>
    <p name="p2"><textList name="b">$tl[$i] x</textList></p>
    <p name="p3"><number name="n1">$a[1]</number> <math name="m1" extend="$a[1]"/> [$a[1]] <number name="n2" extend="$a[1]"/></p>
    <p name="p4"><numberList name="c" extend="$a"/> <numberList name="d" copy="$a"/></p>
    <p name="p5"><boolean name="eq">$a = $a</boolean></p>
    <mathInput name="w" bindValueTo="$a[1]"/>
    `,
            });
            const names = ["p1", "p2", "p3", "p4", "p5"];
            async function check(missing: boolean) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const sv = async (name: string) =>
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                for (const name of ["a", "b", "c", "d"]) {
                    expect((await sv(name)).entriesMissing, name).eqls([
                        missing,
                        false,
                    ]);
                }
                for (const name of ["n1", "m1", "n2"]) {
                    expect((await sv(name)).valueMissing, name).eq(missing);
                }
            }

            expect(await texts(core, resolvePathToNodeIdx, names)).eqls({
                p1: "＿, 2 2",
                p2: "＿, x",
                p3: "＿ ＿ [＿] ＿",
                p4: "＿, 2 ＿, 2",
                // a blank entry equals nothing, so the lists are not equal (VALUES-1.3)
                p5: "false",
            });
            await check(true);

            // a blank entry has no source to take a write
            await updateMathInputValue({
                latex: "7",
                componentIdx: await resolvePathToNodeIdx("w"),
                core,
            });
            expect((await texts(core, resolvePathToNodeIdx, ["p1"])).p1).eq(
                "＿, 2 2",
            );

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await texts(core, resolvePathToNodeIdx, names)).eqls({
                p1: "2, 2 2",
                p2: "b, x",
                p3: "2 2 [2] 2",
                p4: "2, 2 2, 2",
                p5: "true",
            });
            await check(false);

            await updateMathInputValue({
                latex: "9",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect((await texts(core, resolvePathToNodeIdx, ["p3"])).p3).eq(
                "＿ ＿ [＿] ＿",
            );
            await check(true);
        },
    );

    it(
        "makes a reference to a blank entry through a path resolved at run time missing (VALUES-1.2)",
        { tags: [...principle("VALUES-1.2"), "changed", "internal"] },
        async () => {
            // `$r[1].a[1]` is a reference a copy makes once it has resolved the
            // path, which is missing while the entry is blank, as `$a[1]` is.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="i" prefill="5"/>
    <numberList name="l">1 2</numberList>
    <repeat for="1" name="r">
      <numberList name="a">$l[$i] 2</numberList>
      <textList name="t">$l[$i] x</textList>
    </repeat>
    <p name="p1">[$r[1].a[1]] [$r[1].t[1]] $r[1].a</p>
    <p name="p2"><number name="n">$r[1].a[1]</number> <number name="n2" extend="$r[1].a[1]"/></p>
    <p name="p3"><boolean name="eq">$r[1].a[1] = $r[1].a[1]</boolean></p>
    `,
            });
            async function check(missing: boolean) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                for (const name of ["n", "n2"]) {
                    expect(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.valueMissing,
                        name,
                    ).eq(missing);
                }
            }
            const names = ["p1", "p2", "p3"];

            expect(await texts(core, resolvePathToNodeIdx, names)).eqls({
                p1: "[＿] [＿] ＿, 2",
                p2: "＿ ＿",
                // a comparison with a blank is false (VALUES-1.3)
                p3: "false",
            });
            await check(true);

            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await texts(core, resolvePathToNodeIdx, names)).eqls({
                p1: "[1] [1] 1, 2",
                p2: "1 1",
                p3: "true",
            });
            await check(false);

            await updateMathInputValue({
                latex: "5",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await texts(core, resolvePathToNodeIdx, names)).eqls({
                p1: "[＿] [＿] ＿, 2",
                p2: "＿ ＿",
                // a comparison with a blank is false (VALUES-1.3)
                p3: "false",
            });
            await check(true);
        },
    );

    it(
        "keeps an unlinked copy of a blank entry missing, after a reload too",
        { tags: ["internal"] },
        async () => {
            // Made while the entry is a blank entry, a `copy` is missing for
            // good, as an unlinked copy made while its source is missing is; made
            // while it is not, it keeps the value it was made with.
            const doenetML = `
    <mathInput name="i" prefill="5"/>
    <mathInput name="j" prefill="1"/>
    <numberList name="l">1 2</numberList>
    <pointList name="pts">(1,2) (3,4)</pointList>
    <numberList name="a">$l[$i] 2</numberList>
    <pointList name="pl">(0,0) $pts[$i]</pointList>
    <numberList name="b">$l[$j] 2</numberList>
    <repeat for="1" name="r"><numberList name="a">$l[$i] 2</numberList></repeat>
    <p name="p">[<number name="c1" copy="$a[1]"/>][<math name="c2" copy="$pl[2].x"/>][<number name="c3" copy="$r[1].a[1]"/>][<number name="c4" copy="$a[2]"/>][<number name="c5" copy="$b[1]"/>]</p>
    <boolean name="eq">$c1 = $c1</boolean>
    <graph name="g"><point name="c6" copy="$pl[2]"/></graph>
    `;
            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                });
            async function check() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const sv = async (name: string) =>
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                for (const name of ["c1", "c2", "c3", "c6"]) {
                    expect((await sv(name)).valueMissing, name).eq(true);
                }
                for (const name of ["c4", "c5"]) {
                    expect((await sv(name)).valueMissing, name).not.eq(true);
                }
                expect((await sv("eq")).value).eq(false);
                expect(
                    rendererTypesOf(core, await resolvePathToNodeIdx("g")),
                ).eqls(["_blank"]);
                expect((await sv("p")).text).eq("[＿][＿][＿][2][1]");
            }
            await check();

            // unlinked, so made neither again nor from the new entry
            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            await updateMathInputValue({
                latex: "5",
                componentIdx: await resolvePathToNodeIdx("j"),
                core,
            });
            await check();

            await core.saveImmediately();
            ({ core, resolvePathToNodeIdx, scoreState } = await createTestCore({
                doenetML,
                initialState: scoreState.state,
            }));
            await check();
        },
    );

    it(
        "keeps an unlinked copy made before its entry was blank as made, after a reload too",
        { tags: ["internal"] },
        async () => {
            // A copy holds the value it was made with. Made again on reload from
            // the entry, now blank, it pastes fewer attribute components (the
            // entry's `styleNumber` is not pasted), which must not change its
            // `stateId`, or its held snapshot would not apply, and pastes them
            // anyway where its snapshot holds them, to take what they held.
            const doenetML = `
    <mathInput name="i" prefill="1"/>
    <pointList name="pts"><point styleNumber="3">(1,2)</point> (3,4)</pointList>
    <vectorList name="vs">(5,6) (7,8)</vectorList>
    <numberList name="l" displayDigits="2">1.23456 2</numberList>
    <pointList name="pl">(0,0) $pts[$i]</pointList>
    <vectorList name="vl">(0,0) $vs[$i]</vectorList>
    <numberList name="a">7 $l[$i]</numberList>
    <graph name="g"><point name="gp" copy="$pl[2]"/><vector name="gv" copy="$vl[2]"/></graph>
    <p name="p"><number name="n" copy="$a[2]"/> <math name="x" copy="$pl[2].x"/></p>
    `;
            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                });
            async function check() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const sv = async (name: string) =>
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                expect((await sv("gp")).coords.tree).eqls(["vector", 1, 2]);
                // what it took from the entry's source and the list too
                expect((await sv("gp")).styleNumber).eq(3);
                expect((await sv("n")).displayDigits).eq(2);
                expect(
                    (await sv("gv")).displacement.map((x: any) => x.tree),
                ).eqls([5, 6]);
                for (const name of ["gp", "gv", "n", "x"]) {
                    expect((await sv(name)).valueMissing, name).not.eq(true);
                }
                expect(
                    rendererTypesOf(core, await resolvePathToNodeIdx("g")),
                ).eqls(["point", "vector"]);
                expect((await sv("p")).text).eq("1.2 1");
            }
            await check();

            await updateMathInputValue({
                latex: "5",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            await check();

            await core.saveImmediately();
            ({ core, resolvePathToNodeIdx, scoreState } = await createTestCore({
                doenetML,
                initialState: scoreState.state,
            }));
            await check();
        },
    );

    it("gives a property computed from each entry's value the blank for a blank entry", async () => {
        // The `y` of every entry, read by a repeat over the list (`$pl.y`
        // names nothing, as a property after a list is its own, LISTS-2.3), is a
        // blank for a blank point, not the `0` of its second coordinate.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathInput name="i" prefill="5"/>
    <pointList name="pts">(1,2) (3,4)</pointList>
    <numberList name="l">1 2</numberList>
    <pointList name="pl">(5,6) $pts[$i]</pointList>
    <numberList name="nl">7 $l[$i]</numberList>
    <collect name="c" from="$pl" componentType="point"/>
    <p name="p1"><repeat for="$pl" valueName="ev">$ev.y</repeat>; $pl[1].xs, $pl[2].xs; <repeat for="$c" valueName="ev">$ev.y</repeat></p>
    <p name="p2"><math>(<repeat for="$pl" valueName="ev">$ev.y</repeat>)</math>; <math copy="$pl[2].y"/>; <repeat for="$nl" valueName="ev">$ev.math</repeat></p>
    `,
        });
        expect(await texts(core, resolvePathToNodeIdx, ["p1", "p2"])).eqls({
            p1: "6, ＿; 5, 6, ＿; 6, ＿",
            p2: "(6, ＿); ＿; 7, ＿",
        });

        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("i"),
            core,
        });
        // the unlinked copy keeps what it was made with
        expect(await texts(core, resolvePathToNodeIdx, ["p1", "p2"])).eqls({
            p1: "6, 2; 5, 6, 1, 2; 6, 2",
            p2: "(6, 2); ＿; 7, 1",
        });
    });

    it(
        "keeps a blank entry of a list a `<collect>` collects missing",
        { tags: [...principle("VALUES-1.2"), "internal"] },
        async () => {
            // A `<collect>` of a list with a blank entry has that blank entry:
            // a blank point is not drawn, a shape made from it is missing, and a
            // reference to it is missing (VALUES-2.3, VALUES-1.2), until it names a point.
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <pointList name="pts">(1,2) (3,4)</pointList>
    <mathInput name="i" prefill="3"/>
    <graph name="g">
      <pointList name="pl">(0,0) (1,0) $pts[$i]</pointList>
      <collect name="c" from="$pl" componentType="point"/>
      <polygon name="poly" vertices="$c"/>
      <point name="P" extend="$c[3]"/>
    </graph>
    <mathList name="ml">$pts[$i] 2</mathList>
    <collect name="cm" from="$ml" componentType="math"/>
    <p name="p">[$c][$c[3]][<math name="m" extend="$cm[1]"/>]</p>
    `,
            });
            async function check(missing: boolean) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const sv = async (name: string) =>
                    stateVariables[await resolvePathToNodeIdx(name)]
                        .stateValues;
                expect((await sv("c")).entriesMissing).eqls([
                    false,
                    false,
                    missing,
                ]);
                expect((await sv("cm")).entriesMissing).eqls([missing, false]);
                for (const name of ["poly", "P", "m"]) {
                    expect((await sv(name)).valueMissing, name).eq(missing);
                }
                const blank = missing ? "_blank" : undefined;
                expect(
                    rendererTypesOf(core, await resolvePathToNodeIdx("g")),
                ).eqls([
                    "point",
                    "point",
                    blank ?? "point",
                    "point",
                    "point",
                    blank ?? "point",
                    blank ?? "polygon",
                    blank ?? "point",
                ]);
                return (await sv("p")).text;
            }
            expect(await check(true)).eq("[(0, 0), (1, 0), ＿][＿][＿]");

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await check(false)).eq(
                "[(0, 0), (1, 0), (3, 4)][(3, 4)][(3, 4)]",
            );

            await updateMathInputValue({
                latex: "5",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            await check(true);
        },
    );
});

/**
 * VALUES-2.3, VALUES-1.2 (#2460, #2516, #2525): the type of a result decides how a
 * missing input acts. A math holds the blank; a number or a boolean computed
 * from a missing input is missing; a comparison with a blank is false. `null`
 * is never shown: where it means "no value", the value is missing.
 */
describe("A value computed from a missing input (VALUES-2.3) @group2", () => {
    async function textsOf(doenetML: string, names: string[]) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const texts: Record<string, string> = {};
        for (const name of names) {
            texts[name] =
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.text;
        }
        return { texts, stateVariables, core, resolvePathToNodeIdx };
    }

    it(
        "makes a number computed from a missing input missing, and keeps a NaN from present inputs (VALUES-1.2)",
        { tags: [...principle("VALUES-2.3"), "changed", "internal"] },
        async () => {
            const { texts, stateVariables, resolvePathToNodeIdx } =
                await textsOf(
                    `
    <numberList name="l">1 2</numberList>
    <p name="p">[<number name="n1">$noMath[$two] + 1</number>][<number name="n2">$l[5] + 1</number>][<number name="n3"><math>＿</math> + 1</number>][<integer name="n4">$noMath[$two] + 2</integer>][<number name="n5">x</number>][<number name="n6">0/0</number>][<number name="n7" valueOnNaN="0">$noMath[$two] + 1</number>]</p>
    <p name="p2">[$n1][<math>$n1 + 1</math>][<boolean>$n1 = $n1</boolean>]</p>
    `,
                    ["p", "p2"],
                );
            expect(texts.p).eq("[＿][＿][＿][＿][NaN][NaN][0]");
            // a comparison with a blank is false (VALUES-1.3)
            expect(texts.p2).eq("[＿][＿ + 1][false]");
            for (const [name, missing] of [
                ["n1", true],
                ["n2", true],
                ["n3", true],
                ["n4", true],
                ["n5", false],
                ["n6", false],
                ["n7", false],
            ] as const) {
                expect(
                    Boolean(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.valueMissing,
                    ),
                    name,
                ).eq(missing);
            }
        },
    );

    it(
        "makes a number operator over a blank entry missing, keeps a math one holding the blank, and counts it",
        { tags: principle("VALUES-2.3") },
        async () => {
            const { texts } = await textsOf(
                `
    <numberList name="nl">1 $noMath[$two] 3</numberList>
    <mathList name="ml">1 $noMath[$two] 3</mathList>
    <p name="p">[<sum>$nl</sum>][<mean>$nl</mean>][<product>$nl</product>][<max>$nl</max>][<count>$nl</count>][<sum>$ml</sum>][<sum forceSymbolic>$nl</sum>][<sum>$noMath[$two] 3</sum>][<sum>$noMath[$two] x</sum>]</p>
    `,
                ["p"],
            );
            expect(texts.p).eq(
                "[＿][＿][＿][＿][3][1 + ＿ + 3][1 + ＿ + 3][＿ + 3][＿ + x]",
            );
        },
    );

    it(
        "makes a NaN that an operator computes from a blank missing, and keeps one from present inputs",
        { tags: principle("VALUES-2.3") },
        async () => {
            const { texts } = await textsOf(
                `
    <p name="p">[<median><math>＿</math></median>][<clampNumber>$noMath[$two]</clampNumber>][<wrapNumberPeriodic>$noMath[$two]</wrapNumberPeriodic>][<median>1 2 x</median>][<clampNumber>x</clampNumber>]</p>
    `,
                ["p"],
            );
            expect(texts.p).eq("[＿][＿][＿][NaN][NaN]");
        },
    );

    it(
        "makes a numeric function at a blank, or a missing function, missing, and a symbolic one hold the blank",
        { tags: principle("VALUES-2.3") },
        async () => {
            const { texts } = await textsOf(
                `
    <function variables="u" name="f">1+u</function>
    <function variables="u" name="fn" symbolic="false">1+u</function>
    <pointList name="pl">(1,2) (3,4)</pointList>
    <function name="g" through="$pl[1] $pl[3]"/>
    <answer name="ans"><mathInput name="mi"/><award>1</award></answer>
    <p name="p">[$$f($noMath[$two])][<evaluate function="$f" input="$ans.submittedResponse"/>][$$fn($noMath[$two])][<evaluate function="$fn" input="$noMath[$two]"/>][<evaluate function="$fn" input="$ans.submittedResponse"/>][$$fn(2)][$$g(2)][<number>$$fn($noMath[$two])</number>]</p>
    `,
                ["p"],
            );
            expect(texts.p).eq("[1 + ＿][1 + ＿][＿][＿][＿][3][＿][＿]");
        },
    );

    it(
        "makes a boolean computed from a missing operand true or false, never blank, a comparison included (VALUES-1.2, VALUES-1.3)",
        { tags: [...principle("VALUES-1.3"), "changed", "internal"] },
        async () => {
            const { texts, stateVariables, resolvePathToNodeIdx } =
                await textsOf(
                    `
    <booleanList name="bl">true</booleanList>
    <p name="p">[<boolean name="b1">not $noMath[$two]</boolean>][<boolean name="b2">$noMath[$two] and true</boolean>][<boolean name="b3">$noMath[$two] or true</boolean>][<boolean name="b4">$noMath[$two] = 1</boolean>][<boolean name="b5">($noMath[$two] = 1) or true</boolean>][<boolean name="b6"/>][<boolean name="b7">$bl[3] and false</boolean>]</p>
    <p name="p2">[<and>$noMath[$two] true</and>][<or>$noMath[$two] true</or>][<not>$noMath[$two]</not>][<xor>$bl[3] true</xor>][<isNumber>$noMath[$two]</isNumber>][<and>true true</and>]</p>
    `,
                    ["p", "p2"],
                );
            // A missing operand of `not`, `and`, `or` is not true, and a
            // comparison with it is false (VALUES-1.3).
            expect(texts.p).eq(
                "[true][false][true][false][true][false][false]",
            );
            // a test of a missing value is false (VALUES-1.3)
            expect(texts.p2).eq("[false][true][true][true][false][true]");
            for (const name of ["b1", "b3", "b4", "b5", "b6"]) {
                expect(
                    Boolean(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.valueMissing,
                    ),
                    name,
                ).eq(false);
            }
        },
    );

    // A missing operand of a boolean operator is not true (VALUES-1.3), so `not`
    // of it and `or` with true hold. With `$nothing`, every one of these gave
    // no credit; `$nothing` is now the error at load (DIAGNOSTICS-2.7), and a blank that
    // the document decides gives what is pinned here, as on main for it.
    // `!=` with a blank gives no credit, though VALUES-1.3 says a negated
    // relation with a blank operand is true: listed in #2674's PR as found,
    // not fixed.
    it(
        "a condition reading a missing operand is two-valued (VALUES-1.2, VALUES-1.3)",
        { tags: [...principle("VALUES-1.3"), "changed"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <answer name="a"><award><when>not $noMath[$two]</when></award></answer>
    <answer name="b"><award><when>$noMath[$two] or true</when></award></answer>
    <answer name="c"><award><when>$noMath[$two] != 1</when></award></answer>
    <answer name="d"><award><when>$noMath[$two] and true</when></award></answer>
    `,
            });
            for (const name of ["a", "b", "c", "d"]) {
                await submitAnswer({
                    componentIdx: await resolvePathToNodeIdx(name),
                    core,
                });
            }
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const [name, credit] of [
                ["a", 1],
                ["b", 1],
                ["c", 0],
                ["d", 0],
            ] as const) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .creditAchieved,
                    name,
                ).eq(credit);
            }
        },
    );

    it(
        "comes back once the missing input names something (VALUES-1.2)",
        { tags: [...principle("VALUES-1.2"), "changed"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <numberList name="l">1 2</numberList>
    <booleanList name="bl">true false</booleanList>
    <mathInput name="i" prefill="5"/>
    <p name="p">[<number>$l[$i] + 1</number>][<boolean>not $bl[$i]</boolean>][<sum>$l[$i] 3</sum>]</p>
    `,
            });
            async function text() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return stateVariables[await resolvePathToNodeIdx("p")]
                    .stateValues.text;
            }
            // `not` of a missing boolean is true (VALUES-1.3)
            expect(await text()).eq("[＿][true][＿]");
            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await text()).eq("[3][true][5]");
            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await text()).eq("[＿][true][＿]");
        },
    );

    it(
        "shows a blank entry of a list as a blank in the list's text, LaTeX and matrix size",
        { tags: principle("VALUES-1.2") },
        async () => {
            const { texts } = await textsOf(
                `
    <numberList name="nl">1 $noMath[$two] 3</numberList>
    <mathList name="ml">1 $noMath[$two] 3</mathList>
    <booleanList name="bl">true $noMath[$two]</booleanList>
    <textList name="tl">a $noMath[$two]</textList>
    <p name="p">[<text>$nl</text>][<text>$bl</text>][<text>$tl</text>][$ml[1].latex, $ml[2].latex, $ml[3].latex][$nl[2].text]</p>
    <p name="pOld">[$nl.text][$ml.latex]</p>
    <p name="p2">[$ml[3].matrixSize][$ml[2].matrixSize][$ml[1].matrixSize]</p>
    `,
                ["p", "p2", "pOld"],
            );
            // the list's text read as a text, and each entry's LaTeX: a list's
            // text and LaTeX are not properties of its own (LISTS-2.3), so
            // `$nl.text` and `$ml.latex` name nothing
            // a math among booleans is false, as in a `<boolean>` (VALUES-1.4,
            // LISTS-2.8)
            expect(texts.p).eq("[1, ＿, 3][true, false][a, ＿][1, ＿, 3][＿]");
            expect(texts.pOld).eq("[＿][＿]");
            // each entry's by index: `$ml.matrixSize` was every entry's (LISTS-1.3); a
            // property after a list is its own (LISTS-2.3)
            expect(texts.p2).eq("[1, 1][＿][1, 1]");
        },
    );

    it(
        "reads a property that holds null as missing, never as null",
        { tags: principle("VALUES-2.3") },
        async () => {
            const { texts } = await textsOf(
                `
    <award name="aw"><math>1</math></award>
    <graph><image name="c" source="./a.png"/></graph>
    <p name="p">[$aw.feedbackText][<text extend="$aw.feedbackText"/>][<text>$aw.feedbackText</text>][$c.aspectRatio]</p>
    `,
                ["p"],
            );
            expect(texts.p).eq("[＿][＿][＿][＿]");
        },
    );

    it("writes through an input bound to a property that holds null, which then has a value", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph><image source="./a.png" name="im"/></graph>
    <mathInput name="mi" bindValueTo="$im.aspectRatio"/>
    <p name="p">[$im.aspectRatio][<number extend="$im.aspectRatio"/>][<number copy="$im.aspectRatio"/>]</p>
    `,
        });
        async function shown() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return {
                aspectRatio:
                    stateVariables[await resolvePathToNodeIdx("im")].stateValues
                        .aspectRatio,
                text: stateVariables[await resolvePathToNodeIdx("p")]
                    .stateValues.text,
            };
        }
        expect(await shown()).eqls({
            aspectRatio: null,
            text: "[＿][＿][＿]",
        });

        await updateMathInputValue({
            latex: "1/2",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        // the unlinked copy, made while it held null, stays missing
        expect(await shown()).eqls({
            aspectRatio: 0.5,
            text: "[0.5][0.5][＿]",
        });

        await updateMathInputValue({
            latex: "",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await shown()).eqls({
            aspectRatio: null,
            text: "[＿][＿][＿]",
        });
    });

    it("keeps an unlinked copy made while a property held null missing through a reload", async () => {
        const doenetML = `
    <graph><image source="./a.png" name="im"/></graph>
    <mathInput name="mi" bindValueTo="$im.aspectRatio"/>
    <p name="p">[<number extend="$im.aspectRatio"/>][<number copy="$im.aspectRatio"/>]</p>
    `;
        let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
        });
        async function text() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx("p")].stateValues
                .text;
        }
        await updateMathInputValue({
            latex: "1/2",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await text()).eq("[0.5][＿]");

        // made again on a reload while the property has a value, it is made
        // as it was: missing
        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        }));
        expect(await text()).eq("[0.5][＿]");
        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await text()).eq("[3][＿]");
    });

    it("keeps unlinked copies of a property of several components as made through a reload, where one held null", async () => {
        // Only the image whose aspect ratio held null when the copy was
        // made gives nothing; a reload decides it by image, not for all.
        // Copied per item by a repeat over the collect: `$c.aspectRatio`
        // was each image's (LISTS-1.3); a property after a collect is its own
        // (LISTS-2.3).
        const doenetML = `
    <graph name="gr"><image source="./a.png" name="ia"/><image source="./b.png" name="ib" aspectRatio="2"/></graph>
    <mathInput name="mi" bindValueTo="$ia.aspectRatio"/>
    <collect name="c" componentType="image" from="$gr"/>
    <p name="p">[<repeat for="$c" valueName="ev"><math copy="$ev.aspectRatio"/></repeat>]</p>
    `;
        let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
        });
        async function text() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx("p")].stateValues
                .text;
        }
        expect(await text()).eq("[＿, 2]");
        await updateMathInputValue({
            latex: "1/2",
            componentIdx: await resolvePathToNodeIdx("mi"),
            core,
        });
        expect(await text()).eq("[＿, 2]");

        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        }));
        expect(await text()).eq("[＿, 2]");
    });
});

describe("Missing content read by a math and a list (#2516, #2525) @group2", () => {
    it("reads a missing child of a math as a blank, not the NaN it holds, and follows it", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <numberList name="l">1 2</numberList>
    <mathInput name="i" prefill="5"/>
    <number name="n">$l[$i]</number>
    <p name="p">[<math><math extend="$n"/></math>][<math><math extend="$n.value"/></math>][<math><number>$n</number></math>][<math><number>$noMath[$two]</number></math>][<math>$n</math>][<math><math extend="$n"/> + 1</math>]</p>
    `,
        });
        async function text() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx("p")].stateValues
                .text;
        }
        expect(await text()).eq("[＿][＿][＿][＿][＿][＿ + 1]");
        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("i"),
            core,
        });
        expect(await text()).eq("[2][2][2][＿][2][2 + 1]");
    });

    it(
        "redraws the parent of a component that can be missing only when whether it is missing changes",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathInput name="x" prefill="1"/>
    <numberList name="l">1 2</numberList>
    <mathInput name="i" prefill="1"/>
    <p name="p"><number name="n">$x</number> <number name="m">$l[$i]</number></p>
    `,
            });
            const builder = (core.core as any).rendererInstructionBuilder;
            const pIdx = await resolvePathToNodeIdx("p");
            const original =
                builder.markParentRenderedChildrenChanged.bind(builder);
            const marked: number[] = [];
            builder.markParentRenderedChildrenChanged = (component: any) => {
                marked.push(component.componentIdx);
                return original(component);
            };

            // typing changes what `n` reads, not whether it is missing
            for (const latex of ["2", "3", "4"]) {
                await updateMathInputValue({
                    latex,
                    componentIdx: await resolvePathToNodeIdx("x"),
                    core,
                });
            }
            expect(marked).eqls([]);

            // `m` becomes missing, and is drawn as a blank
            await updateMathInputValue({
                latex: "5",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(marked).eqls([await resolvePathToNodeIdx("m")]);
            expect(rendererTypesOf(core, pIdx)).eqls(["number", "_blank"]);

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(rendererTypesOf(core, pIdx)).eqls(["number", "number"]);
        },
    );

    it(
        "makes a math list entry whose content is a reference past the end a blank entry (VALUES-1.2)",
        { tags: [...principle("VALUES-1.2"), "changed", "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathList name="l">1 2</mathList>
    <mathInput name="i" prefill="5"/>
    <mathList name="ml"><math>$l[$i]</math> 3</mathList>
    <p name="p">[$ml][<boolean>$ml[1] = $ml[1]</boolean>]</p>
    `,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("ml")].stateValues
                    .entriesMissing,
            ).eqls([true, false]);
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("[＿, 3][false]");
        },
    );

    it("reads the blank entries of a property of every entry, by a repeat, while they are blank", async () => {
        // `$pl.y` read the y of every entry, as a list whose blank entries
        // were marked (LISTS-1.3, #2525); a property after a list is the list's
        // own (LISTS-2.3), so it names nothing, and every entry's is read by a
        // repeat over the list
        const doenetML = `
    <pointList name="pts">(3,4)</pointList>
    <mathInput name="i" prefill="5"/>
    <pointList name="pl">(1,2) $pts[$i]</pointList>
    <p name="p"><repeat for="$pl" valueName="ev">$ev.y</repeat></p>
    <p name="old">$pl.y</p>
    `;
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        async function shown() {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return [
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
                stateVariables[await resolvePathToNodeIdx("old")].stateValues
                    .text,
            ];
        }
        expect(await shown()).eqls(["2, ＿", "＿"]);
        expect(
            besideTypedListTagDeprecations(
                core.core!.diagnostics.filter(
                    (d: any) => !d.code?.startsWith("doenet-a"),
                ),
                withLists(doenetML),
            ).map((d: any) => d.code),
        ).eqls(["doenet-w0200"]);
        for (const [latex, expected] of [
            ["1", "2, 4"],
            ["7", "2, ＿"],
        ] as const) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await shown()).eqls([expected, "＿"]);
        }
    });

    it("reads a point with a label in a point list through an index", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <pointList name="pts"><point styleNumber="3"><label>A</label>(1,2)</point> (3,4)</pointList>
    <mathInput name="i" prefill="1"/>
    <pointList name="pl">(0,0) $pts[$i]</pointList>
    <p name="p">[$pts[$i]][$pl][$pl[2].coords]</p>
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("[(1, 2)][(0, 0), (1, 2)][(1, 2)]");
        expect(getDiagnosticsByType(core).errors).eqls([]);
    });
});

describe("Missing values, round 3 (#2544) @group2", () => {
    it(
        "makes a tag of a property missing while the property holds null, though it had a value when made",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph><image source="./a.png" name="im" aspectRatio="2"/></graph>
    <mathInput name="mi" bindValueTo="$im.aspectRatio"/>
    <p name="p">[$im.aspectRatio][<number extend="$im.aspectRatio"/>][<math extend="$im.aspectRatio"/>][<text>$im.aspectRatio</text>][<number>$im.aspectRatio + 1</number>][<math copy="$im.aspectRatio"/>]</p>
    <math name="m" extend="$im.aspectRatio"/>
    <math name="m2" extend="$m"/>
    `,
            });
            async function shown() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return {
                    text: stateVariables[await resolvePathToNodeIdx("p")]
                        .stateValues.text,
                    input: stateVariables[await resolvePathToNodeIdx("mi")]
                        .stateValues.text,
                    mMissing:
                        stateVariables[await resolvePathToNodeIdx("m")]
                            .stateValues.valueMissing,
                    m2Missing:
                        stateVariables[await resolvePathToNodeIdx("m2")]
                            .stateValues.valueMissing,
                };
            }
            expect(await shown()).eqls({
                text: "[2][2][2][2][3][2]",
                input: "2",
                mMissing: false,
                m2Missing: false,
            });

            await updateMathInputValue({
                latex: "",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            // the unlinked copy, made while it had a value, keeps it
            expect(await shown()).eqls({
                text: "[＿][＿][＿][＿][＿][2]",
                input: "＿",
                mMissing: true,
                m2Missing: true,
            });
            expect(rendererTypesOf(core, await resolvePathToNodeIdx("p"))).eqls(
                ["_blank", "_blank", "_blank", "text", "_blank", "math"],
            );

            await updateMathInputValue({
                latex: "3",
                componentIdx: await resolvePathToNodeIdx("mi"),
                core,
            });
            expect(await shown()).eqls({
                text: "[3][3][3][3][4][2]",
                input: "3",
                mMissing: false,
                m2Missing: false,
            });
        },
    );

    it(
        "makes a point or vector holding a reference past the end, or a blank entry, missing while it does (VALUES-1.2)",
        {
            tags: [
                ...principle("VALUES-1.2", "VALUES-2.6"),
                "changed",
                "internal",
            ],
        },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <pointList name="pl">(1,2) (3,4)</pointList>
    <pointList name="pb">(1,2) $noMath[$two]</pointList>
    <mathInput name="i" prefill="3"/>
    <graph name="g">
      <point name="P">$pl[$i]</point>
      <vector name="v">$pl[$i]</vector>
      <point name="Q" extend="$P"/>
      <point name="B">$pb[2]</point>
      <point name="N">$noMath[$two]</point>
    </graph>
    <p name="p">[$P][$v][$Q][$B][$N][<boolean>$P = $P</boolean>]</p>
    `,
            });
            // a comparison with a blank is false (VALUES-1.3)
            async function missing() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const result: Record<string, boolean> = {};
                for (const name of ["P", "v", "Q", "B", "N"]) {
                    result[name] =
                        stateVariables[
                            await resolvePathToNodeIdx(name)
                        ].stateValues.valueMissing;
                }
                return {
                    result,
                    text: stateVariables[await resolvePathToNodeIdx("p")]
                        .stateValues.text,
                };
            }
            expect(await missing()).eqls({
                result: { P: true, v: true, Q: true, B: true, N: true },
                text: "[＿][＿][＿][＿][＿][false]",
            });
            // not drawn in the graph
            expect(rendererTypesOf(core, await resolvePathToNodeIdx("g"))).eqls(
                ["_blank", "_blank", "_blank", "_blank", "_blank"],
            );

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await missing()).eqls({
                result: { P: false, v: false, Q: false, B: true, N: true },
                text: "[(3, 4)][(3, 4)][(3, 4)][＿][＿][true]",
            });
            expect(rendererTypesOf(core, await resolvePathToNodeIdx("g"))).eqls(
                ["point", "vector", "point", "_blank", "_blank"],
            );

            await updateMathInputValue({
                latex: "5",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await missing()).eqls({
                result: { P: true, v: true, Q: true, B: true, N: true },
                text: "[＿][＿][＿][＿][＿][false]",
            });
        },
    );

    it(
        "makes a point or vector given a blank entry of a pointList, as content or by an attribute, missing",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <pointList name="pb">(1,2) $noMath[$two]</pointList>
    <graph name="g">
      <point name="B">$pb[2]</point>
      <vector name="VB">$pb[2]</vector>
      <point name="C" coords="$pb[2]"/>
      <vector name="D" displacement="$pb[2]"/>
      <point name="E">$pb[1]</point>
    </graph>
    <p name="p">[$B][$VB][$C][$D][$E]</p>
    `,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name of ["B", "VB", "C", "D"]) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .valueMissing,
                    name,
                ).eq(true);
            }
            expect(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            ).eq("[＿][＿][＿][＿][(1, 2)]");
            expect(rendererTypesOf(core, await resolvePathToNodeIdx("g"))).eqls(
                ["_blank", "_blank", "_blank", "_blank", "point"],
            );
        },
    );

    it(
        "keeps an unlinked copy of a point made while it is missing missing, after a reload too",
        { tags: ["internal"] },
        async () => {
            // As a copy of a missing number is: made while `P` is missing, `C`
            // is missing for good.
            const doenetML = `
    <pointList name="pl">(1,2) (3,4)</pointList>
    <mathInput name="i" prefill="3"/>
    <graph name="g"><point name="P">$pl[$i]</point><point name="C" copy="$P"/></graph>
    <p name="p">[$P][$C]</p>
    `;
            let { core, resolvePathToNodeIdx, scoreState } =
                await createTestCore({
                    doenetML,
                });
            async function shown() {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                return {
                    text: stateVariables[await resolvePathToNodeIdx("p")]
                        .stateValues.text,
                    drawn: rendererTypesOf(
                        core,
                        await resolvePathToNodeIdx("g"),
                    ),
                };
            }
            expect(await shown()).eqls({
                text: "[＿][＿]",
                drawn: ["_blank", "_blank"],
            });
            await updateMathInputValue({
                latex: "1",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(await shown()).eqls({
                text: "[(1, 2)][＿]",
                drawn: ["point", "_blank"],
            });

            await core.saveImmediately();
            ({ core, resolvePathToNodeIdx, scoreState } = await createTestCore({
                doenetML,
                initialState: scoreState.state,
            }));
            expect(await shown()).eqls({
                text: "[(1, 2)][＿]",
                drawn: ["point", "_blank"],
            });
        },
    );

    it(
        "keeps a point and a vector defined from each other free of a cycle",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <vector name="v1" head="$(v1.tail)" tail="(3,4)" />
      <vector name="v5" displacement="$(v5.head)" head="(3,4)" />
    </graph>
    `,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name of ["v1", "v5"]) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .valueMissing,
                ).eq(false);
            }
        },
    );
});

describe("Missing values, round 4 (#2596) @group2", () => {
    afterEach(() => setRepeatListsEnabled(true));

    /**
     * Whether each of `names` is missing, the text of `p`, and the codes of
     * the warnings, of the document `core` made.
     */
    async function missingAndShown(
        core: any,
        resolvePathToNodeIdx: any,
        names: string[],
    ) {
        const stateVariables = await core.returnAllStateVariables(false, true);
        const missing: Record<string, boolean> = {};
        for (const name of names) {
            missing[name] =
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.valueMissing;
        }
        return {
            missing,
            text: stateVariables[await resolvePathToNodeIdx("p")].stateValues
                .text,
        };
    }

    /** The codes of the warnings `core` reported, `doenet-` dropped. */
    function warningCodes(core: any) {
        return getDiagnosticsByType(core).warnings.map((d: any) =>
            d.code.replace("doenet-", ""),
        );
    }

    it(
        "makes a point or vector holding a value reference to a list entry past the end or blank, or to a missing point, missing (VALUES-1.2)",
        {
            tags: [
                ...principle("VALUES-1.2", "VALUES-2.6"),
                "changed",
                "internal",
            ],
        },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathList name="ml">1 2</mathList>
    <mathList name="mb">1 $noMath[$two]</mathList>
    <numberList name="nl">1 2</numberList>
    <point name="Q">$noMath[$two]</point>
    <mathInput name="i" prefill="3"/>
    <graph name="g">
      <point name="A">$ml[$i]</point>
      <point name="B">$mb[2]</point>
      <point name="C">$Q</point>
      <vector name="D">$ml[$i]</vector>
      <vector name="E">$Q</vector>
      <point name="F">$nl[$i]</point>
    </graph>
    <p name="p">[$A][$B][$C][$D][$E][$F][<boolean>$A = $A</boolean>]</p>
    `,
            });
            const names = ["A", "B", "C", "D", "E", "F"];
            expect(
                await missingAndShown(core, resolvePathToNodeIdx, names),
            ).eqls({
                missing: {
                    A: true,
                    B: true,
                    C: true,
                    D: true,
                    E: true,
                    F: true,
                },
                // a comparison with a blank is false (VALUES-1.3)
                text: "[＿][＿][＿][＿][＿][＿][false]",
            });
            // not drawn, rather than drawn with blank coordinates
            expect(rendererTypesOf(core, await resolvePathToNodeIdx("g"))).eqls(
                Array(6).fill("_blank"),
            );

            // it is a point again once the reference names an entry
            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(
                await missingAndShown(core, resolvePathToNodeIdx, names),
            ).eqls({
                missing: {
                    A: false,
                    B: true,
                    C: true,
                    D: false,
                    E: true,
                    F: false,
                },
                text: "[2][＿][＿][2][＿][2][true]",
            });
            expect(rendererTypesOf(core, await resolvePathToNodeIdx("g"))).eqls(
                ["point", "_blank", "_blank", "vector", "_blank", "point"],
            );
        },
    );

    it(
        "keeps a point holding a present entry, or a point, not missing",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <mathList name="ml">1 2</mathList>
    <point name="Q">(1,2)</point>
    <graph>
      <point name="A">$ml[2]</point>
      <point name="B">$Q</point>
      <point name="C">($noMath[$two], 2)</point>
      <point name="D">(1, $noMath[$two] + 2)</point>
      <point name="E" coords="($noMath[$two], 2)"/>
      <vector name="F" displacement="(1, $noMath[$two])"/>
    </graph>
    <p name="p">[$A][$B][$C][$D][$E][$F]</p>
    `,
            });
            // A blank in one coordinate takes part in that coordinate's math
            // (VALUES-2.3), written as content or as `coords` or `displacement`.
            expect(
                await missingAndShown(core, resolvePathToNodeIdx, [
                    "A",
                    "B",
                    "C",
                    "D",
                    "E",
                    "F",
                ]),
            ).eqls({
                missing: {
                    A: false,
                    B: false,
                    C: false,
                    D: false,
                    E: false,
                    F: false,
                },
                text: "[2][(1, 2)][(＿, 2)][(1, ＿ + 2)][(＿, 2)][(1, ＿)]",
            });
        },
    );

    it(
        "makes a point missing only when a coordinate it uses is missing (VALUES-2.6)",
        { tags: [...principle("VALUES-2.6"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <point name="A" x="3" y="4">(5,6)</point>
      <point name="B" x="3">(5,6)</point>
      <point name="C" coords="(3,4)">(5,6)</point>
      <point name="D" coords="(5,6)" x="3"/>
      <point name="E" x="3" y="4">$noMath[$two]</point>
      <point name="F" x="3">$noMath[$two]</point>
      <point name="G" x="3" z="5">$noMath[$two]</point>
      <point name="H" x="3" y="4" z="5">$noMath[$two]</point>
      <point name="I" coords="$noMath[$two]" x="3" y="4"/>
      <point name="J" x="3" y="4"><point>$noMath[$two]</point></point>
    </graph>
    <p name="p">[$A][$B][$C][$D][$E][$F][$G][$H][$I][$J]</p>
    `,
            });
            expect(
                await missingAndShown(core, resolvePathToNodeIdx, [
                    "A",
                    "B",
                    "C",
                    "D",
                    "E",
                    "F",
                    "G",
                    "H",
                    "I",
                    "J",
                ]),
            ).eqls({
                missing: {
                    A: false,
                    B: false,
                    C: false,
                    D: false,
                    E: false,
                    // its `y` comes from the content
                    F: true,
                    // its `y` comes from the content
                    G: true,
                    H: false,
                    I: false,
                    J: false,
                },
                text: "[(3, 4)][(3, 6)][(3, 4)][(3, 6)][(3, 4)][＿][＿][(3, 4, 5)][(3, 4)][(3, 4)]",
            });
        },
    );

    it(
        "warns at load of content the attributes override entirely, and only then (VALUES-2.6)",
        { tags: principle("DIAGNOSTICS-2.8", "VALUES-2.6") },
        async () => {
            async function warningsOf(doenetML: string) {
                const { core } = await createTestCore({
                    doenetML: `<graph>${doenetML}</graph>`,
                });
                return warningCodes(core).filter((code) => code === "w0202");
            }
            // every coordinate given by the attributes
            for (const doenetML of [
                `<point x="3" y="4">(5,6)</point>`,
                `<point x="3" y="4" z="5">(5,6)</point>`,
                `<point x="3">(5)</point>`,
                `<point coords="(3,4)">(5,6)</point>`,
                `<point coords="(3,4)">$noMath[$two]</point>`,
                `<point coords="(3,4)"><point>(5,6)</point></point>`,
                `<vector displacement="(3,4)">(5,6)</vector>`,
                `<vector displacement="(3,4)">$noMath[$two]</vector>`,
                `<vector displacement="(3,4)"><point>(5,6)</point></vector>`,
                `<point coords="(3,4)"> <a/> 5</point>`,
                // a vector takes the point's order (VALUES-2.6)
                `<vector x="3" y="4">(5,6)</vector>`,
                `<vector x="3">(5)</vector>`,
                // a written `xs` gives the whole value (VALUES-2.6)
                `<point xs="3 4">(5,6)</point>`,
                `<point xs="3 4">$noMath[$two]</point>`,
                `<point xs="3 4"><point>(5,6)</point></point>`,
                `<vector xs="3 4">(5,6)</vector>`,
                `<vector xs="3 4"><point>(5,6)</point></vector>`,
                // content that isn't a tuple, of one coordinate (#2655)
                `<point x="1">5</point>`,
                `<point x="1" y="2">2x</point>`,
                `<vector x="1">5</vector>`,
                // or whose number of coordinates is decided as its value is,
                // a value the DoenetML decides (VALUES-2.6, DIAGNOSTICS-2.2; #2737)
                `<point x="1"><math>5</math></point>`,
                `<vector x="1"><math>5</math></vector>`,
                // or a vector in angle brackets (#2737)
                `<point x="1" y="2">⟨5,6⟩</point>`,
                `<vector x="1" y="2">⟨5,6⟩</vector>`,
            ]) {
                expect(await warningsOf(doenetML), doenetML).eqls(["w0202"]);
            }
            // the content gives a coordinate that is used, or how many it gives
            // isn't known at load
            for (const doenetML of [
                `<point x="3">(5,6)</point>`,
                `<point x="3" y="4">(5,6,7)</point>`,
                `<point x="3" z="5">(5,6,7)</point>`,
                `<point coords="(5,6)" x="3"/>`,
                `<point>(5,6)</point>`,
                `<point x="3" y="4">$noMath[$two]</point>`,
                `<point x="3" y="4"><point>(5,6,7)</point></point>`,
                `<vector x="3">(5,6)</vector>`,
                `<vector x="3" y="4">$noMath[$two]</vector>`,
                `<vector head="(1,2)" tail="(3,4)">$noMath[$two]</vector>`,
                // content that isn't a tuple and gives a coordinate the
                // attributes don't
                `<point x="1">(1,2)+(3,4)</point>`,
                `<point x="1"><math>(5,6)</math></point>`,
                `<point x="1">⟨5,6⟩</point>`,
                `<point y="1">5</point>`,
                `<point>5</point>`,
                `<vector y="1">5</vector>`,
                `<vector displacement="(3,4)"/>`,
                // content that is only an error, which reports itself: an
                // unclosed tag, or an invalid one
                `<point coords="(4,5)"\n`,
                `<vector displacement="(4,5)"\n`,
                `<point coords="(3,4)"> <a/> </point>`,
                `<vector displacement="(3,4)"><a/></vector>`,
            ]) {
                expect(await warningsOf(doenetML), doenetML).eqls([]);
            }
            // the message names what overrides the content
            const messages = {
                [`<point coords="(3,4)">(5,6)</point>`]:
                    "`coords` gives every coordinate of this `<point>`, so its content isn't used. Remove the content or `coords`.",
                [`<vector displacement="(3,4)">(5,6)</vector>`]:
                    "`displacement` gives this `<vector>` its whole value, so its content isn't used. Remove the content or `displacement`.",
                [`<point x="3" y="4">(5,6)</point>`]:
                    "Every coordinate the content of this `<point>` would give is given by `x` and `y`, so its content isn't used. Remove the content or `x` and `y`.",
                [`<point x="3">(5)</point>`]:
                    "Every coordinate the content of this `<point>` would give is given by `x`, so its content isn't used. Remove the content or `x`.",
                [`<point xs="3 4">(5,6)</point>`]:
                    "`xs` gives every coordinate of this `<point>`, so its content isn't used. Remove the content or `xs`.",
                [`<vector xs="3 4">(5,6)</vector>`]:
                    "`xs` gives every coordinate of this `<vector>`, so its content isn't used. Remove the content or `xs`.",
                [`<vector x="3" y="4">(5,6)</vector>`]:
                    "Every coordinate the content of this `<vector>` would give is given by `x` and `y`, so its content isn't used. Remove the content or `x` and `y`.",
                [`<point coords="(3,4)" xs="1 2">(5,6)</point>`]:
                    "`coords` gives every coordinate of this `<point>`, so its content isn't used. Remove the content or `coords`.",
            };
            for (const [doenetML, message] of Object.entries(messages)) {
                const { core } = await createTestCore({
                    doenetML: `<graph>${doenetML}</graph>`,
                });
                expect(
                    getDiagnosticsByType(core)
                        .warnings.filter((d: any) => d.code === "doenet-w0202")
                        .map((d) => d.message),
                    doenetML,
                ).eqls([message]);
            }
        },
    );

    it(
        "gives a point or vector its written coords or displacement over its content, whatever form the content takes (VALUES-2.6)",
        { tags: [...principle("VALUES-2.6"), "internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <point name="Q">(7,8)</point>
    <graph>
      <point name="A" coords="(3,4)">$Q</point>
      <point name="B" coords="(3,4)">$noMath[$two]</point>
      <point name="C" coords="(3,4)"><point>(5,6)</point></point>
      <vector name="D" displacement="(3,4)">$Q</vector>
      <vector name="E" displacement="(3,4)">$noMath[$two]</vector>
      <vector name="F" displacement="(3,4)"><point>(5,6)</point></vector>
      <vector name="G" x="3" y="4">$noMath[$two]</vector>
      <vector name="H" head="(1,2)" tail="(3,4)">$noMath[$two]</vector>
    </graph>
    <p name="p">[$A][$B][$C][$D][$E][$F][$G][$H]</p>
    `,
            });
            // A vector's content is its displacement, which `head` and `tail`
            // don't override, so `H`'s is used, and missing. `x` and `y` come
            // first, as for a point, so `G`'s isn't (VALUES-2.6).
            expect(
                await missingAndShown(core, resolvePathToNodeIdx, [
                    "A",
                    "B",
                    "C",
                    "D",
                    "E",
                    "F",
                    "G",
                    "H",
                ]),
            ).eqls({
                missing: {
                    A: false,
                    B: false,
                    C: false,
                    D: false,
                    E: false,
                    F: false,
                    G: false,
                    H: true,
                },
                text: "[(3, 4)][(3, 4)][(3, 4)][(3, 4)][(3, 4)][(3, 4)][(3, 4)][＿]",
            });
        },
    );

    it(
        "makes a vector whose head or tail it uses names nothing missing",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <pointList name="pl">(1,2) (3,4)</pointList>
    <mathInput name="i" prefill="3"/>
    <graph name="g">
      <vector name="A" tail="$pl[$i]" head="(5,5)"/>
      <vector name="B" head="$pl[$i]"/>
      <vector name="C" tail="$pl[$i]" displacement="(1,1)"/>
      <vector name="D" head="$pl[$i]" tail="(0,0)" displacement="(1,1)"/>
    </graph>
    <p name="p">[$A][$B][$C][$D]</p>
    `,
            });
            // `D`'s head is overridden by its tail and displacement
            // (`doenet-w0007`), so it isn't used
            expect(
                await missingAndShown(core, resolvePathToNodeIdx, [
                    "A",
                    "B",
                    "C",
                    "D",
                ]),
            ).eqls({
                missing: { A: true, B: true, C: true, D: false },
                text: "[＿][＿][＿][(1, 1)]",
            });
            expect(rendererTypesOf(core, await resolvePathToNodeIdx("g"))).eqls(
                ["_blank", "_blank", "_blank", "vector"],
            );
            // a missing vector has no dimensions to disagree
            const { warnings, infos } = getDiagnosticsByType(core);
            expect(
                [...warnings, ...infos].filter(
                    (d: any) => d.code === "doenet-w0008",
                ),
            ).eqls([]);

            await updateMathInputValue({
                latex: "2",
                componentIdx: await resolvePathToNodeIdx("i"),
                core,
            });
            expect(
                await missingAndShown(core, resolvePathToNodeIdx, [
                    "A",
                    "B",
                    "C",
                    "D",
                ]),
            ).eqls({
                missing: { A: false, B: false, C: false, D: false },
                text: "[(2, 1)][(3, 4)][(1, 1)][(1, 1)]",
            });
        },
    );

    it(
        "keeps vectors and points defined from each other free of a cycle",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <vector name="v1" head="$(v1.tail)" tail="(3,4)" />
      <vector name="v2" tail="$(v1.head)" head="(5,5)" />
      <vector name="v3" tail="$(v2.head)" head="$(v2.tail)" />
      <vector name="v5" displacement="$(v5.head)" head="(3,4)" />
      <point name="P">$(v5.head)</point>
      <vector name="v6" tail="$P" head="$(v6.tail)" />
    </graph>
    `,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            for (const name of ["v1", "v2", "v3", "v5", "P", "v6"]) {
                expect(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .valueMissing,
                    name,
                ).eq(false);
            }
            expect(getDiagnosticsByType(core).errors).eqls([]);
        },
    );

    it(
        "makes a ray through two things in one point, or a shape whose center is a property of a missing shape, missing, with no w0006",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <pointList name="pl">(1,2)</pointList>
    <graph name="g">
      <ray name="A" through="(1,2) $noMath[$two]"/>
      <point name="B">(1,2) + $noMath[$two]</point>
      <circle name="Q">$noMath[$two]</circle>
      <circle name="C" center="$(Q.center)"/>
      <circle name="D" center="$Q.center"/>
      <ray name="E" endpoint="(0,0)" through="$pl[2]"/>
      <ray name="F" direction="$pl[2]" through="(1,1)"/>
    </graph>
    <p name="p">[$B]</p>
    `,
            });
            expect(
                await missingAndShown(core, resolvePathToNodeIdx, [
                    "A",
                    "B",
                    "Q",
                    "C",
                    "D",
                    "E",
                    "F",
                ]),
            ).eqls({
                missing: {
                    A: true,
                    B: true,
                    Q: true,
                    C: true,
                    D: true,
                    E: true,
                    F: true,
                },
                text: "[＿]",
            });
            // a missing ray has no dimensions to disagree
            const { warnings, infos } = getDiagnosticsByType(core);
            expect(
                [...warnings, ...infos].filter(
                    (d: any) => d.code === "doenet-w0006",
                ),
            ).eqls([]);
        },
    );

    it(
        "makes a numeric evaluate in a repeat missing at a missing input, as a list and as a composite",
        { tags: ["internal"] },
        async () => {
            const doenetML = `
    <function name="f" symbolic="false">x^2</function>
    <function name="g">x^2</function>
    <mathList name="l">1 2</mathList>
    <p name="p"><repeatForSequence name="r" from="1" to="3" indexName="i"><evaluate function="$g" input="$l[$i]" forceNumeric/></repeatForSequence></p>
    <p name="p2"><repeatForSequence name="r2" from="1" to="3" indexName="i"><math>$$f($l[$i])</math></repeatForSequence></p>
    <p name="p3"><repeatForSequence name="r3" from="1" to="3" indexName="i"><evaluate function="$f" input="$l[$i]"/></repeatForSequence></p>
    <p name="p4"><repeatForSequence name="r4" from="1" to="3" indexName="i"><evaluate function="$g" input="$l[$i]"/></repeatForSequence></p>
    `;
            for (const asList of [true, false]) {
                setRepeatListsEnabled(asList);
                const { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML,
                });
                setRepeatListsEnabled(true);
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                const texts = [];
                for (const name of ["p", "p2", "p3", "p4"]) {
                    texts.push(
                        stateVariables[await resolvePathToNodeIdx(name)]
                            .stateValues.text,
                    );
                }
                // a symbolic function holds the blank
                expect(texts, `asList: ${asList}`).eqls([
                    "1, 4, ＿",
                    "1, 4, ＿",
                    "1, 4, ＿",
                    "1, 4, ＿²",
                ]);
                expect(
                    core.core!._components[await resolvePathToNodeIdx("r")]
                        .componentType,
                ).eq(asList ? "_repeatValueList" : "repeatForSequence");
            }
        },
    );

    it(
        "makes a number computed from a missing reference in a repeat missing, as outside it (VALUES-1.2)",
        { tags: [...principle("VALUES-2.3"), "changed"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <p name="p"><repeatForSequence name="r" from="1" to="2" indexName="i"><number>$i + $noMath[$two]</number></repeatForSequence></p>
    <p name="p2"><repeatForSequence name="r2" from="1" to="2" indexName="i"><math>$i + $noMath[$two]</math></repeatForSequence></p>
    <p name="p3"><number>1 + $noMath[$two]</number></p>
    <p name="p4">[<boolean>$r[1] = $r[1]</boolean>]</p>
    `,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const texts = [];
            for (const name of ["p", "p2", "p3", "p4"]) {
                texts.push(
                    stateVariables[await resolvePathToNodeIdx(name)].stateValues
                        .text,
                );
            }
            // a comparison with a blank is false (VALUES-1.3)
            expect(texts).eqls(["＿, ＿", "1 + ＿, 2 + ＿", "＿", "[false]"]);
        },
    );

    it(
        "makes a point, vector or shape holding a reference that names nothing in a repeat missing, as outside it",
        { tags: [...principle("VALUES-1.2"), "internal"] },
        async () => {
            // An iteration's copy of `$noMath[$two]` is a typeless `_missing`, not a
            // missing point, and it names nothing as one does (VALUES-2.6, VALUES-1.2).
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
    <repeatForSequence name="r" from="1" to="1" indexName="i">
        <point name="P">$noMath[$two]</point>
        <vector name="v">$noMath[$two]</vector>
        <circle name="c" center="$noMath[$two]"/>
        <point name="Q" x="$i">$noMath[$two]</point>
        <point name="R" x="$i" y="2">$noMath[$two]</point>
        <point name="S">($i, $noMath[$two])</point>
    </repeatForSequence>
    <point name="P0">$noMath[$two]</point>
    </graph>
    `,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            const missing = {};
            for (const name of [
                "r[1].P",
                "r[1].v",
                "r[1].c",
                "r[1].Q",
                "r[1].R",
                "r[1].S",
                "P0",
            ]) {
                missing[name] =
                    stateVariables[
                        await resolvePathToNodeIdx(name)
                    ].stateValues.valueMissing;
            }
            expect(missing).eqls({
                "r[1].P": true,
                "r[1].v": true,
                "r[1].c": true,
                "r[1].Q": true,
                "r[1].R": false,
                "r[1].S": false,
                P0: true,
            });
        },
    );

    it(
        "makes a math holding only a reference that names nothing the error in a repeat and a case, as outside them (DIAGNOSTICS-2.1, DIAGNOSTICS-1.1)",
        {
            tags: [
                ...principle("DIAGNOSTICS-2.1", "DIAGNOSTICS-1.1"),
                "changed",
            ],
        },
        async () => {
            // A copy made as a shadow (an iteration, a case) in a `<math>` once
            // made a `_missing`, which couldn't be written through (#2596).
            // `$nothing` names nothing whatever the document does, so it is the
            // error at load, in place of the math, there as outside (DIAGNOSTICS-2.7), with
            // one error for each reference written, a case not shown included.
            const { core } = await createTestCore({
                doenetML: `
    <repeatForSequence name="r" from="1" to="2" indexName="i">
        <math name="m">$nothing</math>
    </repeatForSequence>
    <repeat name="r2" for="1 2" valueName="i">
        <graph><point name="P">($i, $nothing)</point></graph>
    </repeat>
    <conditionalContent name="c" condition="false">
        <math name="m">$nothing</math>
    </conditionalContent>
    <math name="m0">$nothing</math>
    <p name="p">shown</p>
    `,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                Object.values(stateVariables).filter(
                    (c: any) => c.componentType === "p",
                )[0].stateValues.text,
            ).eq("shown");
            const { errors, warnings } = getDiagnosticsByType(core);
            expect(warnings).eqls([]);
            expect(errors.map((e) => [e.code, e.position?.start.line])).eqls([
                ["doenet-e0104", 3],
                ["doenet-e0104", 6],
                ["doenet-e0104", 9],
                ["doenet-e0104", 11],
            ]);
        },
    );

    it(
        "makes a boolean holding a reference that names nothing in a repeat false, and not written to, as outside it (VALUES-1.2, VALUES-1.3)",
        {
            tags: [
                ...principle("VALUES-1.2", "VALUES-1.3"),
                "changed",
                "internal",
            ],
        },
        async () => {
            // A copy made as a shadow in a `<boolean>` makes what it makes
            // outside one (#2596). A boolean is never blank (VALUES-1.3).
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <repeatForSequence name="r" from="1" to="1">
        <boolean name="b">$noMath[$two]</boolean><booleanInput name="bi" bindValueTo="$b"/>
        <boolean name="b2">$noMath[$two] or true</boolean>
    </repeatForSequence>
    <boolean name="b">$noMath[$two]</boolean><booleanInput name="bi" bindValueTo="$b"/>
    <boolean name="b2">$noMath[$two] or true</boolean>
    `,
            });
            const stateValues = async (name: string) =>
                (await core.returnAllStateVariables(false, true))[
                    await resolvePathToNodeIdx(name)
                ].stateValues;
            for (const prefix of ["r[1].", ""]) {
                expect((await stateValues(prefix + "b2")).value).eq(true);
                await updateBooleanInputValue({
                    boolean: true,
                    componentIdx: await resolvePathToNodeIdx(prefix + "bi"),
                    core,
                });
                const b = await stateValues(prefix + "b");
                expect(b.value, prefix).eq(false);
                expect(b.valueMissing, prefix).not.eq(true);
            }
        },
    );
});

describe("After #2650: a vector's order, a written xs, latex (#2655) @group2", () => {
    /** Whether each of `names` is missing, and the text of `p`. */
    async function missingAndShown(
        core: any,
        resolvePathToNodeIdx: any,
        names: string[],
    ) {
        const stateVariables = await core.returnAllStateVariables(false, true);
        const missing: Record<string, boolean> = {};
        for (const name of names) {
            missing[name] =
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.valueMissing;
        }
        return {
            missing,
            text: stateVariables[await resolvePathToNodeIdx("p")].stateValues
                .text,
        };
    }

    it(
        "gives a vector's x, y and z before its displacement, xs and content, coordinate by coordinate, as a point's (VALUES-2.6)",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <graph>
      <vector name="A" x="3" y="4">(5,6)</vector>
      <vector name="B" x="3">(5,6)</vector>
      <vector name="C" x="3" displacement="(5,6)"/>
      <vector name="D" y="4" xs="5 6"/>
      <vector name="E" x="3" y="4">$noMath[$two]</vector>
      <vector name="F" x="3">$noMath[$two]</vector>
      <vector name="G" x="3" z="5">$noMath[$two]</vector>
      <vector name="H" x="3" y="4" z="5">$noMath[$two]</vector>
      <vector name="I" displacement="$noMath[$two]" x="3" y="4"/>
      <vector name="J" x="3" y="4"><point>$noMath[$two]</point></vector>
    </graph>
    <p name="p">[$A][$B][$C][$D][$E][$F][$G][$H][$I][$J]</p>
    `,
            });
            const names = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"];
            expect(
                await missingAndShown(core, resolvePathToNodeIdx, names),
            ).eqls({
                missing: {
                    A: false,
                    B: false,
                    C: false,
                    D: false,
                    E: false,
                    // its `y` comes from the content
                    F: true,
                    // its `y` comes from the content
                    G: true,
                    H: false,
                    I: false,
                    J: false,
                },
                text: "[(3, 4)][(3, 6)][(3, 6)][(5, 4)][(3, 4)][＿][＿][(3, 4, 5)][(3, 4)][(3, 4)]",
            });

            // a drag writes `x` and `y` where they give a coordinate, and the
            // rest where it comes from
            for (const name of ["A", "B", "C", "D"]) {
                await moveVector({
                    componentIdx: await resolvePathToNodeIdx(name),
                    tailcoords: [0, 0],
                    headcoords: [7, 8],
                    core,
                });
            }
            expect(
                (await missingAndShown(core, resolvePathToNodeIdx, [])).text,
            ).eq(
                "[(7, 8)][(7, 8)][(7, 8)][(7, 8)][(3, 4)][＿][＿][(3, 4, 5)][(3, 4)][(3, 4)]",
            );
        },
    );

    it(
        "gives a written xs before the content, as coords and displacement (VALUES-2.6)",
        { tags: ["internal"] },
        async () => {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <point name="Q">(7,8)</point>
    <graph>
      <point name="A" xs="3 4">(5,6)</point>
      <point name="B" xs="3 4">$noMath[$two]</point>
      <point name="C" xs="3 4"><point>$noMath[$two]</point></point>
      <point name="D" xs="3 4">$Q</point>
      <point name="E" xs="3 4" x="5"/>
      <vector name="F" xs="3 4">(5,6)</vector>
      <vector name="G" xs="3 4">$noMath[$two]</vector>
      <vector name="H" xs="3 4"><point>$noMath[$two]</point></vector>
      <point name="I" coords="(1,2)" xs="3 4">(5,6)</point>
      <vector name="J" displacement="(1,2)" xs="3 4">(5,6)</vector>
    </graph>
    <p name="p">[$A][$B][$C][$D][$E][$F][$G][$H][$I][$J]</p>
    `,
            });
            const names = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"];
            expect(
                await missingAndShown(core, resolvePathToNodeIdx, names),
            ).eqls({
                missing: Object.fromEntries(names.map((name) => [name, false])),
                text: "[(3, 4)][(3, 4)][(3, 4)][(3, 4)][(5, 4)][(3, 4)][(3, 4)][(3, 4)][(1, 2)][(1, 2)]",
            });
            // each one whose content is unused, and only those
            expect(
                getDiagnosticsByType(core)
                    .warnings.filter((d: any) => d.code === "doenet-w0202")
                    .map((d: any) => d.position?.start.line),
            ).eqls([4, 5, 6, 7, 9, 10, 11, 12, 13]);
        },
    );

    it("replaces the attributes a copy's source gives its coordinates with, with content written on the copy (COPIES-1.10)", async () => {
        // A copy's written content replaces its source's (COPIES-1.10),
        // and the source's `x`, `y`, `z`, `xs`, `coords` or `displacement`,
        // which come before the content (VALUES-2.6), with it. Those written
        // on the copy still come first.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <point name="S" x="1" y="2"/>
      <point name="Q" xs="1 2"/>
      <point name="R" coords="(1,2)"/>
      <vector name="V" x="1" y="2"/>
      <vector name="W" xs="1 2"/>
      <vector name="D" displacement="(1,2)"/>
      <point name="A" copy="$S">(3,4)</point>
      <point name="B" copy="$Q">(3,4)</point>
      <point name="C" copy="$R">(3,4)</point>
      <vector name="E" copy="$V">(3,4)</vector>
      <vector name="F" copy="$W"><point>(3,4)</point></vector>
      <vector name="G" copy="$D">(3,4)</vector>
      <point name="H" copy="$S" x="9">(3,4)</point>
      <vector name="I" copy="$V" y="9">(3,4)</vector>
    </graph>
    <p name="p">[$A][$B][$C][$E][$F][$G][$H][$I]</p>
    `,
        });
        expect((await missingAndShown(core, resolvePathToNodeIdx, [])).text).eq(
            "[(3, 4)][(3, 4)][(3, 4)][(3, 4)][(3, 4)][(3, 4)][(9, 4)][(3, 9)]",
        );
        expect(
            getDiagnosticsByType(core).warnings.map((d: any) => d.code),
        ).eqls([]);
    });

    it("keeps the attribute a copy given content writes itself, when its source's sugar made one of that name", async () => {
        // The source's `xs`, `coords` or `displacement` that its sugar made
        // of its content is dropped with that content, but the same
        // attribute written on the copy is the copy's own, and comes before
        // the copy's content (VALUES-2.6), with a warning.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <point name="S">(1,2)</point>
      <point name="T"><math>(1,2)</math></point>
      <vector name="V">(1,2)</vector>
      <vector name="W"><math>(1,2)</math></vector>
      <point name="A" copy="$S" xs="7 8">(3,4)</point>
      <point name="B" copy="$T" coords="(7,8)">(3,4)</point>
      <vector name="C" copy="$V" xs="7 8">(3,4)</vector>
      <vector name="D" copy="$W" displacement="(7,8)">(3,4)</vector>
    </graph>
    <p name="p">[$A][$B][$C][$D]</p>
    `,
        });
        expect((await missingAndShown(core, resolvePathToNodeIdx, [])).text).eq(
            "[(7, 8)][(7, 8)][(7, 8)][(7, 8)]",
        );
        expect(
            getDiagnosticsByType(core)
                .warnings.filter((d: any) => d.code === "doenet-w0202")
                .map((d: any) => d.position?.start.line),
        ).eqls([7, 8, 9, 10]);
    });

    it("replaces the value of a copy of a property with content written on the copy (COPIES-1.10)", async () => {
        // A point or vector made from a property's value holds it in its
        // `xs` or `displacement`, which the written content replaces, as it
        // replaces a whole source's. Those written on the copy still come
        // first.
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <vector name="V">(1,2)</vector>
      <polygon name="pg" vertices="(1,2) (3,4) (5,1)"/>
      <point name="A" copy="$V.head">(7,8)</point>
      <point name="B" copy="$pg.vertices[1]">(7,8)</point>
      <vector name="C" copy="$V.displacement">(7,8)</vector>
      <point name="D" copy="$V.head" x="9">(7,8)</point>
      <point name="E" copyWithState="$V.head">(7,8)</point>
      <point name="F" copy="$V.head"><label>L</label></point>
    </graph>
    <p name="p">[$A][$B][$C][$D][$E][$F]</p>
    `,
        });
        expect((await missingAndShown(core, resolvePathToNodeIdx, [])).text).eq(
            "[(7, 8)][(7, 8)][(7, 8)][(9, 8)][(7, 8)][(1, 2)]",
        );
        expect(
            getDiagnosticsByType(core).warnings.map((d: any) => d.code),
        ).eqls([]);
    });

    it("writes a drag of a point or vector whose x is written to the rest of a vector inside it", async () => {
        // `x` takes the first coordinate, so the vector inside is written
        // only its second, and keeps its first
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <graph>
      <vector name="U">(1,2)</vector>
      <vector name="V">(1,2)</vector>
      <vector name="A" x="3">$U</vector>
      <point name="B" x="3">$V</point>
    </graph>
    <p name="p">[$U][$V][$A][$B]</p>
    `,
        });
        expect((await missingAndShown(core, resolvePathToNodeIdx, [])).text).eq(
            "[(1, 2)][(1, 2)][(3, 2)][(3, 2)]",
        );
        await moveVector({
            componentIdx: await resolvePathToNodeIdx("A"),
            headcoords: [5, 7],
            core,
        });
        await movePoint({
            componentIdx: await resolvePathToNodeIdx("B"),
            x: 5,
            y: 7,
            core,
        });
        expect((await missingAndShown(core, resolvePathToNodeIdx, [])).text).eq(
            "[(1, 7)][(1, 7)][(5, 7)][(5, 7)]",
        );
    });

    it("shows a missing child of a latex as a blank, in a repeat or not", async () => {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <mathList name="ml">1 5</mathList>
    <latex name="L1">a $noMath[$two] b</latex>
    <latex name="L2">a $ml[5] b</latex>
    <repeat name="r" for="1 2" valueName="v">
      <latex name="L">a $noMath[$two] $ml[$v+1] b</latex>
    </repeat>
    `,
        });
        const stateVariables = await core.returnAllStateVariables(false, true);
        const values: Record<string, string> = {};
        for (const name of ["L1", "L2", "r[1].L", "r[2].L"]) {
            values[name] =
                stateVariables[
                    await resolvePathToNodeIdx(name)
                ].stateValues.value;
        }
        expect(values).eqls({
            L1: "a ＿ b",
            L2: "a ＿ b",
            "r[1].L": "a ＿ 5 b",
            "r[2].L": "a ＿ ＿ b",
        });
    });
});
