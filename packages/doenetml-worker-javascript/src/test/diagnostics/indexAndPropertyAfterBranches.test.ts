import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import {
    besideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import {
    updateBooleanInputValue,
    updateMathInputValue,
} from "../utils/actions";
import { principle } from "../principles/principle";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * What a property or an index after a `<select>` or `<conditionalContent>`
 * reaches in its options or cases (#2452, LISTS-2.4 as narrowed by LISTS-1.3;
 * #2520 items 1–6). The warnings decided at load are decided from every
 * option or case, so they are the same whatever is picked or shown, and
 * after a reload (DIAGNOSTICS-2.6, DIAGNOSTICS-1.1).
 */

async function setup(doenetML: string) {
    let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
        doenetML,
    });

    /** The diagnostics other than accessibility ones, as code, type, line and message. */
    function diagnostics() {
        // the deprecation of each typed list tag written is checked apart
        return besideTypedListTagDeprecations(
            (core as any).core.diagnostics as any[],
            doenetML,
        )
            .filter((d: any) => !d.code?.startsWith("doenet-a"))
            .map((d: any) => ({
                code: d.code,
                type: d.type,
                line: d.position?.start.line,
                message: d.message,
            }))
            .sort(
                (a: any, b: any) =>
                    a.line - b.line || a.message.localeCompare(b.message),
            );
    }

    function codes() {
        return diagnostics().map((d: any) => `${d.type} ${d.code}`);
    }

    async function reload() {
        await core.saveImmediately();
        ({ core, resolvePathToNodeIdx, scoreState } = await createTestCore({
            doenetML,
            initialState: scoreState.state,
        }));
    }

    async function text(name = "p") {
        const stateVariables = await core.returnAllStateVariables(false, true);
        return stateVariables[await resolvePathToNodeIdx(name)].stateValues
            .text;
    }

    return {
        diagnostics,
        codes,
        reload,
        text,
        async setBoolean(name: string, boolean: boolean) {
            await updateBooleanInputValue({
                boolean,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        },
        async setMath(name: string, latex: string) {
            await updateMathInputValue({
                latex,
                componentIdx: await resolvePathToNodeIdx(name),
                core,
            });
        },
    };
}

describe("A property some of a collection's items lack (#2452, LISTS-2.4)", () => {
    it("a case and an else holding a math and a text: a warning at load, a blank where it is lacking", async () => {
        const d = await setup(`<booleanInput name="b"/>
<conditionalContent name="cc"><case condition="$b"><math name="m">x</math></case><else><text>hi</text></else></conditionalContent>
<p name="p">[$cc.x] [$cc.value] [$cc.latex]</p>`);
        const expected = [
            {
                code: "doenet-w0192",
                type: "warning",
                line: 3,
                message:
                    "`$cc.latex`: a `<text>` in `cc` has no property `latex`, so it gives a blank there. For a value from each, give every case a component that has `latex`.",
            },
            {
                code: "doenet-w0192",
                type: "warning",
                line: 3,
                message:
                    "`$cc.x`: a `<text>` in `cc` has no property `x`, so it gives a blank there. For a value from each, give every case a component that has `x`.",
            },
        ];
        // `value`, which both have, is silent
        expect(d.diagnostics()).eqls(expected);
        expect(await d.text()).eq("[＿] [hi] [＿]");

        await d.setBoolean("b", true);
        expect(await d.text()).eq("[x] [x] [x]");
        // decided at load, so it does not come and go with the case shown
        expect(d.diagnostics()).eqls(expected);

        await d.setBoolean("b", false);
        expect(await d.text()).eq("[＿] [hi] [＿]");
        expect(d.diagnostics()).eqls(expected);

        await d.reload();
        expect(d.diagnostics()).eqls(expected);
    });

    it("the picks of a select that picks several: a property after it names nothing (LISTS-2.3)", async () => {
        // It was each pick's, with a blank for the text (`[x, ＿] [x, hi]`,
        // `w0192`): a property after a collection is the collection's own.
        const d =
            await setup(`<select name="s" numToSelect="2"><option><math>x</math></option><option><text>hi</text></option></select>
<p name="p">[$s.x] [$s.value]</p><text name="t">$s.x</text>`);
        expect(d.codes()).eqls([
            "warning doenet-w0200",
            "warning doenet-w0200",
            "warning doenet-w0200",
        ]);
        expect(d.diagnostics().map((x: any) => x.message)).toContain(
            "`$s.x` names nothing: a `<select>` has no property `x` of its own, and a property after it does not reach into its items. To read it from one item, give its index, such as `$s[1].x`.",
        );
        expect(await d.text()).eq("[＿] [＿]");
        expect(await d.text("t")).eq("＿");
        await d.reload();
        expect(d.codes()).eqls([
            "warning doenet-w0200",
            "warning doenet-w0200",
            "warning doenet-w0200",
        ]);
        expect(await d.text("t")).eq("＿");
    });

    it("a one-pick select, and a property after an index into what it picks", async () => {
        const d =
            await setup(`<select name="s"><option><math>x</math></option><option><text>hi</text></option></select>
<p name="p">[$s.x] [$s[1].x]</p>`);
        // the same in every variant, whichever option is picked. An index
        // after a one-pick select reaches into what it picks (CHOICES-1.8), and the
        // options hold components of different types, so it is an error at
        // load (CHOICES-1.5).
        expect(d.codes()).eqls(["warning doenet-w0192", "error doenet-e0095"]);
    });

    it("on a tag: the same warning, and the tag follows the case shown", async () => {
        const d = await setup(`<booleanInput name="b"/>
<conditionalContent name="cc"><case condition="$b"><math>x</math></case><else><text>hi</text></else></conditionalContent>
<p name="p">[<math extend="$cc.x"/>]</p>`);
        expect(d.codes()).eqls(["warning doenet-w0192"]);
        expect(await d.text()).eq("[＿]");
        // before, the tag stayed missing, with `w0104`, after the case was shown
        await d.setBoolean("b", true);
        expect(await d.text()).eq("[x]");
        await d.setBoolean("b", false);
        expect(await d.text()).eq("[＿]");
        expect(d.codes()).eqls(["warning doenet-w0192"]);
    });

    it("in a math or an attribute: missing as a math, as a property that names nothing is", async () => {
        const d = await setup(`<booleanInput name="b"/>
<conditionalContent name="cc"><case condition="$b"><math>x</math></case><else><text>hi</text></else></conditionalContent>
<math name="m">$cc.x+1</math><point name="Q" x="$cc.x" y="3"/><mathInput name="mi" bindValueTo="$cc.x"/>
<p name="p">$Q</p>`);
        // not a `_missing` dropped from the math (`+1`), nor an invalid child
        // of the attribute (`doenet-w0106`)
        const expected = [
            "warning doenet-w0192",
            "warning doenet-w0192",
            "warning doenet-w0192",
        ];
        expect(d.codes()).eqls(expected);
        expect(await d.text("m")).eq("＿ + 1");
        expect(await d.text()).eq("(＿, 3)");
        await d.setBoolean("b", true);
        expect(await d.text("m")).eq("x + 1");
        expect(await d.text()).eq("(x, 3)");
        await d.setBoolean("b", false);
        expect(await d.text("m")).eq("＿ + 1");
        expect(d.codes()).eqls(expected);
    });

    it("stays silent when every item has it, and a property none has stays w0104", async () => {
        const d = await setup(`<booleanInput name="b"/>
<conditionalContent name="cc"><case condition="$b"><math>x</math></case><else><math>(1,2)</math></else></conditionalContent>
<select name="s"><option><point>(1,2)</point></option><option><vector>(1,4)</vector></option></select>
<p name="p">[$cc.value] [$cc.x] [$s.x] [$cc.nothing]</p>`);
        expect(d.codes()).eqls(["warning doenet-w0104"]);
        expect(await d.text()).eq("[(1, 2)] [1] [1] [＿]");
    });

    it("is not decided inside a wrapper of several, nor for a reference as the item", async () => {
        const d = await setup(`<booleanInput name="b"/>
<conditionalContent name="cc1"><case condition="$b"><math>x</math> <text>hi</text></case><else><math>y</math> <boolean>true</boolean></else></conditionalContent>
<math name="m">z</math><text name="t">a</text>
<select name="s" numToSelect="2"><option>$m</option><option>$t</option></select>
<p name="p">[$cc1.x]</p>`);
        // Each case is a wrapper of several, so a property after it names
        // nothing (LISTS-2.4, `w0191` at load) rather than being
        // partly held; the options' types are not read from what their
        // references name.
        expect(d.codes()).eqls(["warning doenet-w0191"]);
        expect(await d.text()).eq("[＿]");
    });
});

describe("Options or cases that hold one component and several (#2520 item 1)", () => {
    it("a property and an index after a conditionalContent", async () => {
        const d = await setup(`<booleanInput name="b"/>
<conditionalContent name="cc"><case condition="$b"><point>(1,2)</point></case><else><point>(3,4)</point><point>(5,6)</point></else></conditionalContent>
<p name="p">[$cc.x] [$cc[2]]</p>`);
        // A property is a warning; an index, which reaches into what the
        // case shown holds (CHOICES-1.8), an error in its place (CHOICES-1.5).
        // (The `<else>` shown adds the info `w0193` at run time.)
        const decided = () =>
            d.diagnostics().filter((x: any) => x.code !== "doenet-w0193");
        const atLoad = decided();
        expect(atLoad.map((x: any) => [x.type, x.code, x.message])).eqls([
            [
                "warning",
                "doenet-w0191",
                '`$cc.x`: a property after the case shown by `cc` passes into it only when it holds one component, and the `<else>` holds several. Give the component you mean a name in each, such as `name="P"`, and write `$cc.P.x`.',
            ],
            [
                "error",
                "doenet-e0095",
                "`$cc[2]` can't be used: an index after `cc` reaches into what the case shown holds, which must be one component of one type in every case, and the `<else>` holds several. To use a component inside, give it a name in each and refer to it by that name.",
            ],
        ]);

        await d.setBoolean("b", true);
        expect(await d.text()).eq("[1] []");
        expect(decided()).eqls(atLoad);
        await d.reload();
        expect(decided()).eqls(atLoad);
    });

    it("an index and a property after a select names the options holding several", async () => {
        // A property right after a select that picks several is its own
        // (LISTS-2.3, `w0200`); after an index into the picks it passes into what
        // the pick holds, decided from every option.
        const d =
            await setup(`<select name="s" numToSelect="2"><option><point>(1,2)</point></option><option><point>(3,4)</point><point>(5,6)</point></option><option>hi <math>4</math></option></select>
<p name="p">[$s[1][2]] [$s[1].x] [$s.x]</p>`);
        const messages = d
            .diagnostics()
            .filter((x: any) => x.code === "doenet-w0191")
            .map((x: any) => x.message);
        expect(messages).eqls([
            '`$s[1].x`: a property after a pick of `s` passes into it only when it holds one component, and options 2 and 3 hold several. Give the component you mean a name in each, such as `name="P"`, and write `$s[1].P.x`.',
            '`$s[1][2]`: an index after a pick of `s` passes into it only when it holds one component, and options 2 and 3 hold several. Give the component you mean a name in each, such as `name="P"`, and write `$s[1].P[2]`.',
        ]);
        expect(
            d.diagnostics().filter((x: any) => x.code === "doenet-w0200")
                .length,
        ).eq(1);
    });

    it("for a property also when every option holds several; nothing when every one holds one", async () => {
        const d =
            await setup(`<select name="s" numToSelect="2"><option><point>(3,4)</point><point>(5,6)</point></option><option><point>(3,4)</point><point>(5,6)</point></option></select>
<select name="t" numToSelect="2"><option><point>(3,4)</point></option><option><point>(5,6)</point></option></select>
<p name="p">[$s[1].x] [$t[1][2]] [$t[1].x]</p>`);
        // A property after a pick of several names nothing (LISTS-2.4):
        // decided at load from every option, one warning, nothing more
        // when the document runs.
        expect(d.diagnostics().map((x: any) => x.message)).eqls([
            '`$s[1].x`: a property after a pick of `s` passes into it only when it holds one component, and options 1 and 2 hold several. Give the component you mean a name in each, such as `name="P"`, and write `$s[1].P.x`.',
        ]);
        expect(d.codes()).eqls(["warning doenet-w0191"]);
        const shown = await d.text();
        expect(shown).match(/^\[＿\] \[(4|6)\] \[(3|5)\]$/);
        await d.reload();
        expect(d.codes()).eqls(["warning doenet-w0191"]);
        expect(await d.text()).eq(shown);
    });
});

describe("An index after options or cases that hold several, decided at load (Doenet/DoenetML#2643 items 4 and 5)", () => {
    it(
        "every case holds several: one error at load, nothing more as the case changes",
        { tags: principle("DIAGNOSTICS-1.1", "DIAGNOSTICS-2.6") },
        async () => {
            const d = await setup(`<booleanInput name="b"/>
<conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>3</math><math>4</math></else></conditionalContent>
<p name="p">[$cc[2]]</p>`);
            const atLoad = [
                "`$cc[2]` can't be used: an index after `cc` reaches into what the case shown holds, which must be one component of one type in every case, and case 1 and the `<else>` hold several. To use a component inside, give it a name in each and refer to it by that name.",
            ];
            expect(d.diagnostics().map((x: any) => x.message)).eqls(atLoad);
            expect(d.codes()).eqls(["error doenet-e0095"]);
            expect(await d.text()).eq("[]");
            await d.setBoolean("b", true);
            expect(await d.text()).eq("[]");
            expect(d.codes()).eqls(["error doenet-e0095"]);
            await d.reload();
            expect(d.codes()).eqls(["error doenet-e0095"]);
        },
    );

    it(
        "every option holds several, in a group or not: the same error in every variant",
        { tags: principle("DIAGNOSTICS-1.1") },
        async () => {
            for (const doenetML of [
                `<select name="s"><option><math>1</math><math>2</math></option><option><math>3</math><math>4</math></option></select>
<p name="p">[$s[2]]</p>`,
                `<select name="s"><option><group><math>1</math><math>2</math></group></option><option><group><math>3</math><math>4</math></group></option></select>
<p name="p">[$s[2]]</p>`,
            ]) {
                for (const requestedVariantIndex of [1, 2]) {
                    const { core } = await createTestCore({
                        doenetML,
                        requestedVariantIndex,
                    });
                    const { errors, warnings, infos } =
                        getDiagnosticsByType(core);
                    expect(
                        errors.map((x) => x.code),
                        `${doenetML}, variant ${requestedVariantIndex}`,
                    ).eqls(["doenet-e0095"]);
                    expect(warnings.map((x) => x.code)).eqls([]);
                    expect(infos.map((x) => x.code)).eqls([]);
                }
            }
        },
    );

    it(
        "options of different shapes: the error at load in every variant",
        { tags: principle("DIAGNOSTICS-1.1") },
        async () => {
            // the option holding several written as a group was counted as one
            // component, so only the variants picking it were told, at run time;
            // so was a group written with `extend` or `copy`, or a bare `$g2`,
            // read through the group it names (Doenet/DoenetML#2654 item 6).
            // An index after a one-pick select reaches into what it picks (CHOICES-1.8),
            // an error in its place when an option holds several (CHOICES-1.5).

            // `g1` extends `g2`, so an extend of `g1` reads through both
            const groups = `<setup><group name="g2"><math>3</math><math>4</math></group><group name="g1" extend="$g2"/></setup>`;
            for (const second of [
                "<math>3</math><math>4</math>",
                "<group><math>3</math><math>4</math></group>",
                `<group extend="$g2"/>`,
                `<group copy="$g2"/>`,
                `<group><group extend="$g2"/></group>`,
                `<group extend="$g1"/>`,
                `$g2`,
            ]) {
                const doenetML = `${second.includes("$g") ? groups : ""}<select name="s"><option><math>(1,2)</math></option><option>${second}</option></select>
<p name="p">[$s[2]]</p>`;
                const texts = new Set<string>();
                for (const requestedVariantIndex of [1, 2]) {
                    const { core, resolvePathToNodeIdx } = await createTestCore(
                        {
                            doenetML,
                            requestedVariantIndex,
                        },
                    );
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const text =
                        stateVariables[await resolvePathToNodeIdx("p")]
                            .stateValues.text;
                    texts.add(text);
                    const { errors, warnings, infos } =
                        getDiagnosticsByType(core);
                    expect(
                        errors.map((x) => x.message),
                        second,
                    ).eqls([
                        "`$s[2]` can't be used: an index after `s` reaches into what the pick holds, which must be one component of one type in every option, and option 2 holds several. " +
                            // through a group made from a reference, the advice
                            // names the group too (Doenet/DoenetML#2669 item 8)
                            (/\$g\d/.test(second)
                                ? `To use a component inside, write the group as \`<group name="h" extend="${second.match(/\$g\d/)![0]}"/>\` in each, and refer to the component by both names, such as \`$s.h.P\`: a name inside \`${second.match(/\$g\d/)![0]}\` is the copy's own, and isn't found from \`s\` alone.`
                                : "To use a component inside, give it a name in each and refer to it by that name."),
                    ]);
                    expect(errors.map((x) => x.code)).eqls(["doenet-e0095"]);
                    expect(warnings).eqls([]);
                    expect(infos).eqls([]);
                }
                expect([...texts]).eqls(["[]"]);
            }
        },
    );

    it(
        "a case written as an extend of a group holding several: the error at load, whichever case is shown",
        { tags: principle("DIAGNOSTICS-1.1") },
        async () => {
            // read through what it extends, as is a bare `$g2`
            // (Doenet/DoenetML#2654 item 6), as a group written in the case is
            // (CHOICES-1.5)
            for (const second of [
                `<group extend="$g2"/>`,
                `<group copy="$g2"/>`,
                "<group><math>3</math><math>4</math></group>",
                "$g2",
            ]) {
                const d =
                    await setup(`<setup><group name="g2"><math>3</math><math>4</math></group></setup><booleanInput name="b"/>
<conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case><else>${second}</else></conditionalContent>
<p name="p">[$cc[2]]</p>`);
                expect(d.codes(), second).eqls(["error doenet-e0095"]);
                expect(await d.text()).eq("[]");
                await d.setBoolean("b", true);
                expect(await d.text()).eq("[]");
                expect(d.codes(), second).eqls(["error doenet-e0095"]);
            }
        },
    );

    it("an option written as an extend of a group holding one component passes the index into it", async () => {
        // read through what it extends (Doenet/DoenetML#2654 item 6), as a
        // group written there is
        const doenetML = `<setup><group name="g2"><math>(3,4)</math></group></setup><select name="s"><option><math>(1,2)</math></option><option><group extend="$g2"/></option></select>
<p name="p">[$s[2]]</p>`;
        const texts = new Set<string>();
        for (const requestedVariantIndex of [1, 2]) {
            const { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML,
                requestedVariantIndex,
            });
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            texts.add(
                stateVariables[await resolvePathToNodeIdx("p")].stateValues
                    .text,
            );
            const { warnings, infos } = getDiagnosticsByType(core);
            expect(warnings).eqls([]);
            expect(infos).eqls([]);
        }
        expect([...texts].sort()).eqls(["[2]", "[4]"]);
    });
});

describe("A property after a wrapper of several names nothing (LISTS-2.4)", () => {
    it("a group: a warning naming a child that has it, the group's own settings stay its own", async () => {
        const d =
            await setup(`<group name="g"><point name="A">(1,2)</point><point>(3,4)</point></group>
<group name="h"><point>(5,6)</point></group>
<group name="k">Point: <point>(7,8)</point></group>
<p name="p">[$g.x] [$g.hide] [$g.rendered] [$g.A.x] [$h.x] [$k.x]</p>
<math name="m" extend="$g.x"/>`);
        expect(await d.text()).eq("[＿] [false] [true] [1] [5] [＿]");
        expect(await d.text("m")).eq("＿");
        expect(d.diagnostics().map((x: any) => [x.type, x.message])).eqls([
            [
                "warning",
                "`$g.x` names nothing: the `<group>` holds 2 components, and a property passes into a group only when it holds one. To read the property of a child, write `$g.A.x`.",
            ],
            [
                "warning",
                '`$k.x` names nothing: the `<group>` holds 2 components, and a property passes into a group only when it holds one. To read the property of a child, give it a name, such as `name="P"`, and write `$k.P.x`.',
            ],
            [
                "warning",
                "`$g.x` names nothing: the `<group>` holds 2 components, and a property passes into a group only when it holds one. To read the property of a child, write `$g.A.x`.",
            ],
        ]);
        await d.reload();
        expect(await d.text()).eq("[＿] [false] [true] [1] [5] [＿]");
        expect(d.codes()).eqls([
            "warning doenet-w0193",
            "warning doenet-w0193",
            "warning doenet-w0193",
        ]);
    });

    it("in a math or an attribute: missing as a math, with the warning alone", async () => {
        const d =
            await setup(`<group name="g"><point>(1,2)</point><point>(3,4)</point></group>
<math name="m">$g.x+1</math><point name="Q" x="$g.x" y="3"/><mathInput name="mi" bindValueTo="$g.x"/>
<p name="p">$Q</p>`);
        // not a `_missing` dropped from the math (`+1`), nor an invalid child
        // of the attribute (`doenet-w0106`)
        expect(d.codes()).eqls([
            "warning doenet-w0193",
            "warning doenet-w0193",
            "warning doenet-w0193",
        ]);
        expect(await d.text("m")).eq("＿ + 1");
        expect(await d.text()).eq("(＿, 3)");
    });

    it("in a text and a math, a blank for a pick of several", async () => {
        const d =
            await setup(`<select name="s" numToSelect="2"><option><point>(1,2)</point><point>(3,4)</point></option><option><point>(5,6)</point><point>(7,8)</point></option></select>
<text name="t">$s[1].x</text><math name="m">$s[2].x+1</math>`);
        expect(d.codes()).eqls([
            "warning doenet-w0191",
            "warning doenet-w0191",
        ]);
        expect(await d.text("t")).eq("＿");
        expect(await d.text("m")).eq("＿ + 1");
    });

    it("a child written as a reference alone: suggest writing it as a tag with a name", async () => {
        const d =
            await setup(`<text name="T">hi</text><point name="Q">(1,2)</point>
<group name="g">$T$Q</group><group name="g2">$T<point extend="$Q" name="P"/></group>
<group name="g3">$Q<point>(3,4)</point></group>
<p name="p">[$g.x] [$g2.P.x] [$g3.x]</p>`);
        const messages = d.diagnostics().map((x) => x.message);
        expect(messages).eqls([
            // `$Q` cannot be given a name
            '`$g.x` names nothing: the `<group>` holds 2 components, and a property passes into a group only when it holds one. To read the property of a child, write it as a tag with a name, such as `<point extend="$Q" name="P"/>`, and write `$g.P.x`.',
            // the point written as a tag can
            '`$g3.x` names nothing: the `<group>` holds 2 components, and a property passes into a group only when it holds one. To read the property of a child, give it a name, such as `name="P"`, and write `$g3.P.x`.',
        ]);
        // the suggestion, followed, gives the value
        expect(await d.text()).eq("[＿] [1] [＿]");
    });

    it("a group holding a reference to a group of several, or a group of several", async () => {
        const d =
            await setup(`<group name="g0"><point>(1,2)</point><point>(3,4)</point></group>
<group name="g1">$g0</group>
<group name="g2"><group><point>(1,2)</point><point>(3,4)</point></group></group>
<group name="g3"><mathList>1 2</mathList></group>
<p name="p">[$g1.x] [$g2.x] [$g3.value]</p>`);
        // `$g3.value` was the list's entries (`[12]`): the group stands for
        // the list, after which a property is its own (LISTS-2.3, `w0200`).
        expect(await d.text()).eq("[＿] [＿] [＿]");
        expect(d.codes().sort()).eqls([
            "warning doenet-w0193",
            "warning doenet-w0193",
            "warning doenet-w0200",
        ]);
    });

    it("a repeat's iterations, and an extend of one", async () => {
        const d =
            await setup(`<repeat name="r" for="1 2" valueName="v"><point>($v,1)</point><point>($v,2)</point></repeat>
<repeat name="r1" for="1 2" valueName="v"><point>($v,1)</point></repeat>
<group name="e" extend="$r[1]"/>
<p name="p">[$r[1].x] [$r.x] [$e.x] [$r[1].hide] [$r1[1].x] [$r1.x]</p>`);
        // `$r.x` and `$r1.x` were each iteration's (`[＿, ＿]`, `[1, 2]`):
        // a property after a repeat is its own (LISTS-2.3, `w0200`).
        expect(await d.text()).eq("[＿] [＿] [＿] [false] [1] [＿]");
        const messages = d.diagnostics().map((x: any) => x.message);
        expect(messages).toContain(
            '`$r[1].x` names nothing: what is written inside the `<repeat>` holds 2 components, so each item holds 2, and a property applies to an item only when it is one component. To read the property of a child, give it a name, such as `name="P"`, and write `$r[1].P.x`.',
        );
        expect(d.codes().sort()).eqls([
            "warning doenet-w0193",
            "warning doenet-w0193",
            "warning doenet-w0200",
            "warning doenet-w0200",
        ]);
    });

    it(
        "the settings a composite keeps private are a group's own when it holds several",
        { tags: principle("LISTS-2.3") },
        async () => {
            // LISTS-2.3: `hide`, `fixed` and `disabled` are settings every
            // component has; a wrapper of several keeps them as its own. One
            // holding one stands for it. (Was each child's, run together.)
            const d =
                await setup(`<booleanInput name="bi"/><group name="g" fixed="$bi"><point name="A">(1,2)</point><point>(3,4)</point></group>
<group name="h" disabled><point fixed>(5,6)</point></group>
<p name="p">[$g.fixed] [$g.disabled] [$g.fixLocation] [$g.Fixed] [$h.fixed] [$h.disabled]</p>
<boolean name="b" extend="$g.fixed"/>`);
            expect(await d.text()).eq(
                "[false] [false] [false] [false] [true] [true]",
            );
            expect(await d.text("b")).eq("false");
            expect(d.codes()).eqls([]);
            await d.setBoolean("bi", true);
            expect(await d.text()).eq(
                "[true] [false] [false] [true] [true] [true]",
            );
            expect(await d.text("b")).eq("true");
        },
    );

    it(
        "suggests an index after a repeat, or a select that picks several, and the name after it works",
        { tags: principle("DIAGNOSTICS-2.3") },
        async () => {
            // A property after a repeat or a select of several is its own (LISTS-2.3),
            // so the warning suggests an index (`w0200`); the suggested index
            // and a name after it reach one item (DIAGNOSTICS-2.3). (It suggested
            // `$r.P.x`, every item's `P`, before.)
            const d =
                await setup(`<repeat name="r" for="1 2" valueName="v"><point name="P">($v,1)</point><point>($v,2)</point></repeat>
<group name="g">$r</group>
<select name="s" numToSelect="2"><option><point name="P">(1,2)</point><point>(3,5)</point></option><option><point name="P">(1,4)</point><point>(7,2)</point></option></select>
<p name="p">[$r.x] [$g.x] [$s.x]</p>
<p name="q">[$r[2].P.x] [$g[2].P.x] [$s[1].P.x]</p>`);
            expect(await d.text("q")).eq("[2] [2] [1]");
            const suggestions = d
                .diagnostics()
                .map((x: any) => x.message.match(/such as `([^`]*)`\.$/)?.[1]);
            expect(suggestions).eqls(["$g[1].x", "$r[1].x", "$s[1].x"]);
            expect(d.codes()).eqls([
                "warning doenet-w0200",
                "warning doenet-w0200",
                "warning doenet-w0200",
            ]);
        },
    );

    it("an iteration reached by an index from an input is an info that follows it", async () => {
        const d = await setup(`<mathInput name="mi" prefill="1"/>
<repeatForSequence name="r" to="2" indexName="i"><point>($i,1)</point><point>($i,2)</point></repeatForSequence>
<p name="p">$r[$mi].x</p>`);
        expect(await d.text()).eq("＿");
        expect(d.codes()).eqls(["info doenet-w0193"]);
        await d.setMath("mi", "5");
        expect(d.codes()).eqls(["info doenet-w0181"]);
    });

    it("a case: every case holding several is a warning at load, also with none shown", async () => {
        const d = await setup(`<booleanInput name="b"/>
<conditionalContent name="cc"><case condition="$b"><point>(1,2)</point><point>(3,4)</point></case></conditionalContent>
<p name="p">[$cc.x] [$cc.hide]</p>`);
        expect(await d.text()).eq("[] [false]");
        expect(d.codes()).eqls(["warning doenet-w0191"]);
        await d.setBoolean("b", true);
        expect(await d.text()).eq("[＿] [false]");
        expect(d.codes()).eqls(["warning doenet-w0191"]);
        await d.reload();
        expect(await d.text()).eq("[＿] [false]");
        expect(d.codes()).eqls(["warning doenet-w0191"]);
    });

    it("a case: when only some hold several, the one shown now is an info", async () => {
        const d = await setup(`<booleanInput name="b"/>
<conditionalContent name="cc"><case condition="$b"><point>(1,2)</point><point>(3,4)</point></case><else><point>(5,6)</point></else></conditionalContent>
<p name="p">$cc.x</p>`);
        expect(await d.text()).eq("5");
        expect(d.codes()).eqls(["warning doenet-w0191"]);
        await d.setBoolean("b", true);
        expect(await d.text()).eq("＿");
        expect(d.codes()).eqls(["info doenet-w0193", "warning doenet-w0191"]);
        await d.reload();
        expect(d.codes()).eqls(["info doenet-w0193", "warning doenet-w0191"]);
        await d.setBoolean("b", false);
        expect(await d.text()).eq("5");
        expect(d.codes()).eqls(["warning doenet-w0191"]);
    });

    it("a group in a case shown by an input is a warning: how it is written decides it", async () => {
        const d = await setup(`<booleanInput name="b"/>
<conditionalContent><case condition="$b"><group name="g"><point>(1,2)</point><point>(3,4)</point></group></case></conditionalContent>
<p name="p">$g.x</p>`);
        await d.setBoolean("b", true);
        expect(await d.text()).eq("＿");
        expect(d.codes()).eqls(["warning doenet-w0193"]);
    });
});

describe(
    "An index read from an iteration whose count follows an input (DIAGNOSTICS-2.2, DIAGNOSTICS-2.6)",
    { tags: principle("DIAGNOSTICS-2.2") },
    () => {
        it(
            "is an info that goes with the iteration, as a reload shows",
            { tags: principle("DIAGNOSTICS-2.6") },
            async () => {
                // A select that picks several: an index after a one-pick select
                // reaches into its pick (CHOICES-1.8), so `w0181` does not arise for it.
                const d = await setup(`<mathInput name="mi" prefill="3"/>
<select name="s" numToSelect="2"><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select>
<repeatForSequence from="1" to="$mi" indexName="i"><math>$s[$i].x</math></repeatForSequence>
<p name="p">done</p>`);
                expect(d.codes()).eqls(["info doenet-w0181"]);
                // Was: the w0181 warning stayed, and a w0104 warning came from the
                // iteration going away.
                await d.setMath("mi", "2");
                expect(d.codes()).eqls([]);
                await d.reload();
                expect(d.codes()).eqls([]);
                await d.setMath("mi", "3");
                expect(d.codes()).eqls(["info doenet-w0181"]);
            },
        );

        it("with a fixed number of iterations it stays a warning", async () => {
            const d =
                await setup(`<select name="s" numToSelect="2"><option><point>(1,2)</point></option><option><point>(3,4)</point></option></select>
<repeatForSequence from="1" to="3" indexName="i"><math>$s[$i].x</math></repeatForSequence>`);
            expect(d.codes()).eqls(["warning doenet-w0181"]);
        });
    },
);

describe("An index after a conditionalContent reaches into the case shown (#2520 item 2, CHOICES-1.8)", () => {
    it("is an error at load when a case holds several, also through a group", async () => {
        const d = await setup(`<booleanInput name="b"/>
<conditionalContent name="cc"><case condition="$b"><math>(6,7)</math><math>(8,9)</math></case><else><math>(1,2)</math></else></conditionalContent>
<group name="e"><conditionalContent><case condition="$b"><math>(6,7)</math><math>(8,9)</math></case><else><math>(1,2)</math></else></conditionalContent></group>
<p name="p">[$cc[2]] [$e[2]] [$cc]</p>`);
        // was `2` (and `7, 9` with the case shown); then a blank, the index
        // not applied to what the shown case holds (#2520 item 2). Now an
        // index reaches into the case shown (CHOICES-1.8), and a case holding
        // several makes it an error in its place, whichever is shown (CHOICES-1.5).
        expect(await d.text()).eq("[] [] [(1, 2)]");
        await d.setBoolean("b", true);
        expect(await d.text()).eq("[] [] [(6, 7)(8, 9)]");
        await d.setBoolean("b", false);
        expect(await d.text()).eq("[] [] [(1, 2)]");
        await d.reload();
        expect(await d.text()).eq("[] [] [(1, 2)]");
        expect(d.codes()).eqls(["error doenet-e0095", "error doenet-e0095"]);
    });

    it("with no case shown, `$cc` shows nothing and an index into it is an info that follows the case", async () => {
        const d = await setup(`<booleanInput name="b"/>
<conditionalContent name="cc"><case condition="$b"><math>(6,7)</math></case></conditionalContent>
<p name="p">[$cc] [$cc[2]]</p>`);
        // `$cc` with no case shown shows nothing (VALUES-1.2); an index into it
        // names nothing (CHOICES-1.5)
        expect(await d.text()).eq("[] [＿]");
        expect(d.codes()).eqls(["info doenet-w0104"]);
        await d.setBoolean("b", true);
        expect(await d.text()).eq("[(6, 7)] [7]");
        expect(d.codes()).eqls([]);
        await d.reload();
        expect(d.codes()).eqls([]);
        await d.setBoolean("b", false);
        expect(await d.text()).eq("[] [＿]");
        expect(d.codes()).eqls(["info doenet-w0104"]);
        await d.reload();
        expect(d.codes()).eqls(["info doenet-w0104"]);
    });
});

describe("An index past a repeat through a group holding a reference to it (#2520 item 3)", () => {
    it("says how many it made, as on the repeat itself", async () => {
        const d =
            await setup(`<group name="g2"><repeat name="r" for="1 2" valueName="v"><text>$v</text><text>x</text></repeat></group><group name="g">$g2</group>
<p name="p">[$g[3]] [$r[3]]</p>`);
        // `$g[3]` was `w0104`
        expect(d.diagnostics().map((x: any) => x.message)).eqls([
            "`$g[3]`: the `<repeat>` made only 2 iterations.",
            "`$r[3]`: the `<repeat>` made only 2 iterations.",
        ]);
    });

    it("an info that follows the number of iterations when it can change", async () => {
        const d = await setup(`<mathInput name="n" prefill="2"/>
<group name="g2"><repeatForSequence name="r" length="$n" valueName="v"><text>$v</text><text>x</text></repeatForSequence></group><group name="g">$g2</group>
<p name="p">[$g[3]] [$r[3]]</p>`);
        expect(d.codes()).eqls(["info doenet-w0181", "info doenet-w0181"]);
        await d.setMath("n", "3");
        expect(await d.text()).eq("[3x] [3x]");
        expect(d.codes()).eqls([]);
        await d.setMath("n", "0");
        expect(await d.text()).eq("[＿] [＿]");
        expect(d.diagnostics().map((x: any) => x.message)).eqls([
            "`$g[3]`: the `<repeatForSequence>` made no iterations.",
            "`$r[3]`: the `<repeatForSequence>` made no iterations.",
        ]);
        await d.reload();
        expect(d.codes()).eqls(["info doenet-w0181", "info doenet-w0181"]);
    });
});

// An index after a one-pick select or a conditionalContent reaches into
// what it shows (CHOICES-1.8): these were `$s[1][1]` and `$cc[1][1]`.
describe("An index into a scalar through a pick (#2520 item 4)", () => {
    it("`<option>$g</option>` gives the same level as `<option>$m</option>`", async () => {
        for (const doenetML of [
            `<group name="g"><math>5</math></group><select name="s"><option>$g</option></select>
<p name="p">[$s[1]]</p>`,
            `<math name="m">5</math><select name="s"><option>$m</option></select>
<p name="p">[$s[1]]</p>`,
        ]) {
            const d = await setup(doenetML);
            expect(d.codes()).eqls(["warning doenet-w0100"]);
        }
    });

    it("through a case whose condition is from an input it is an info", async () => {
        const d =
            await setup(`<booleanInput name="b"/><group name="g"><math>5</math></group>
<conditionalContent name="cc"><case condition="$b">$g</case><else><math>(1,2)</math></else></conditionalContent>
<p name="p">[$cc[1]]</p>`);
        await d.setBoolean("b", true);
        expect(d.codes()).eqls(["info doenet-w0100"]);
    });
});

describe("An extend of an iteration holding `$cc.x` follows the case (#2520 item 5)", () => {
    it("indexes the list of the case shown", async () => {
        const d = await setup(`<booleanInput name="b"/>
<conditionalContent name="cc"><case condition="$b"><mathList name="x">1 2 3</mathList></case><else><mathList name="x">4 5</mathList></else></conditionalContent>
<repeat name="r" for="1" valueName="v">$cc.x</repeat><group name="e" extend="$r[1]"/>
<p name="p">[$e[2]] [$e[3]] [$r[1][3]]</p>`);
        expect(await d.text()).eq("[5] [＿] [＿]");
        // which list is shown follows `b`: an info while it names nothing
        expect(d.codes()).eqls(["info doenet-w0104", "info doenet-w0104"]);
        // `$e[2]` and `$e[3]` stayed `＿` before
        await d.setBoolean("b", true);
        expect(await d.text()).eq("[2] [3] [3]");
        expect(d.codes()).eqls([]);
        await d.setBoolean("b", false);
        expect(await d.text()).eq("[5] [＿] [＿]");
        expect(d.codes()).eqls(["info doenet-w0104", "info doenet-w0104"]);
        await d.setBoolean("b", true);
        expect(await d.text()).eq("[2] [3] [3]");
        await d.reload();
        expect(await d.text()).eq("[2] [3] [3]");
        expect(d.codes()).eqls([]);
    });
});

describe("w0188 suggests a child counted as the components are (#2520 item 6)", () => {
    it("skips a setup", async () => {
        const d =
            await setup(`<group name="g"><setup><math name="s1">1</math></setup><math name="a">a</math><math>b</math></group>
<p name="p">[$g[1]]</p>`);
        const [message] = d.diagnostics().map((x: any) => x.message);
        // suggested naming the setup before
        expect(message).eq(
            "`$g[1]` names nothing: the `<group>` holds 2 components, and an index passes into a group only when it holds one. An index never selects a child. To refer to the child, write `$g.a`.",
        );
    });
});
