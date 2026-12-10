import { describe, expect, it, vi } from "vitest";
import { principle } from "../principles/principle";
import { createTestCore } from "../utils/test-core";
import { getDiagnosticsByType } from "../utils/diagnostics";
import { updateBooleanInputValue } from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * A `<conditionalContent>` and a chooser that picks one are not collections
 * (D72, LISTS-1.3): each stands for what it shows, so an index after one reaches
 * into what it shows, and neither has a `numItems`. One with nothing to show
 * shows nothing (D73). A reference whose meaning would change with the branch
 * shown is an error, decided when the document loads (D74).
 */
async function load(doenetML: string, requestedVariantIndex?: number) {
    let { core, resolvePathToNodeIdx, scoreState } = await createTestCore({
        doenetML,
        requestedVariantIndex,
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

    /** The text of the component `name` names. */
    async function text(name: string) {
        const stateVariables = await core.returnAllStateVariables(false, true);
        return stateVariables[await resolvePathToNodeIdx(name)].stateValues
            .text;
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

    return { diagnostics, codes, typeOf, text, setBoolean, reload };
}

const cc = (a: string, b: string) =>
    `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b">${a}</case><else>${b}</else></conditionalContent>`;

describe(
    "An index after a one-shown-thing reaches into what it shows (D72) @group4",
    { tags: principle("LISTS-1.3") },
    () => {
        it(
            "of a conditionalContent, live and after a reload",
            { tags: ["internal"] },
            async () => {
                const d = await load(
                    `${cc("<math>(1,2)</math>", "<math>(3,4)</math>")}<p name="p1">$cc[1]</p><p name="p2">$cc[2]</p><p name="p3">$cc[3]</p><math name="m" extend="$cc[2]"/>`,
                );
                expect(await d.text("p1")).eq("3");
                expect(await d.text("p2")).eq("4");
                expect(await d.text("p3")).eq("＿");
                expect(await d.text("m")).eq("4");
                expect(d.codes()).eqls([]);
                await d.setBoolean("b", true);
                expect(await d.text("p1")).eq("1");
                expect(await d.text("p2")).eq("2");
                expect(await d.text("m")).eq("2");
                await d.reload();
                expect(await d.text("p2")).eq("2");
                expect(await d.text("m")).eq("2");
            },
        );

        it(
            "of a one-pick select, with no warning past the pick",
            { tags: ["internal"] },
            async () => {
                for (const select of [
                    `<select name="s"><option><point>(3,4)</point></option></select>`,
                    `<select name="s" numToSelect="1"><option><point>(3,4)</point></option></select>`,
                ]) {
                    const d = await load(
                        `${select}<p name="p0">$s</p><p name="p1">$s[1]</p><p name="p2">$s[2]</p>`,
                    );
                    expect(await d.text("p0")).eq("(3, 4)");
                    expect(await d.text("p1")).eq("3");
                    expect(await d.text("p2")).eq("4");
                    expect(d.codes()).eqls([]);
                }
            },
        );

        it(
            "of a select picking several still selects a pick",
            { tags: ["internal"] },
            async () => {
                const d = await load(
                    `<select name="s" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select><p name="p">$s[1]$s[2]</p><p name="n">$s.numItems</p>`,
                );
                expect((await d.text("p")).split("").sort().join("")).eq("12");
                expect(await d.text("n")).eq("2");
            },
        );

        it(
            "through a group holding a reference to one",
            { tags: ["internal"] },
            async () => {
                const d = await load(
                    `<conditionalContent name="cc"><case condition="true"><math>(1,2)</math></case></conditionalContent><select name="s"><option><math>(3,4)</math></option></select><group name="g">$cc</group><group name="h">$s</group><p name="p1">$g[1]</p><p name="p2">$g[2]</p><p name="p3">$h[1]</p><p name="p4">$h[2]</p>`,
                );
                expect(await d.text("p1")).eq("1");
                expect(await d.text("p2")).eq("2");
                expect(await d.text("p3")).eq("3");
                expect(await d.text("p4")).eq("4");
                expect(d.codes()).eqls([]);
            },
        );

        it(
            "into a case holding a repeat is an iteration",
            { tags: ["internal"] },
            async () => {
                const d = await load(
                    `<conditionalContent name="cc"><case condition="true"><repeat for="5 6" valueName="v"><math>$v</math></repeat></case></conditionalContent><p name="p">$cc[2]</p><repeat name="e" extend="$cc[1]"/>`,
                );
                expect(await d.text("p")).eq("6");
                expect(d.diagnostics()).eqls([
                    "doenet-e0071: A `<repeat>` makes its content itself, so it can be made only from another `<repeat>`, and `$cc[1]` isn't one. To show it as it is, write `$cc[1]`.",
                ]);
            },
        );

        it(
            "a list in a case is indexed by its entries, as the message says",
            { tags: ["internal"] },
            async () => {
                const d = await load(
                    `<conditionalContent name="cc"><case condition="true"><mathList>1 2</mathList></case></conditionalContent><math name="e" extend="$cc"/><math name="f" extend="$cc[2]"/>`,
                );
                expect(d.diagnostics()).eqls([
                    'doenet-e0064: A `<math>` can be made from a `<mathList>` only when it holds one component, and `$cc` holds 2. To use one of them, write `$cc[1]`. To keep them all, write `<list extend="$cc"/>`.',
                ]);
                expect(await d.text("f")).eq("2");
            },
        );

        it(
            "a tag made from it is typed at load",
            { tags: ["internal"] },
            async () => {
                const d = await load(
                    `${cc("<math>(1,2)</math>", "<math>(3,4)</math>")}<boolean name="e" extend="$cc[1]"/>`,
                );
                const expected = [
                    "doenet-e0065: A `<boolean>` can't be made from `$cc[1]`, which gives a `<math>`: a number is not true or false. To test it, write a comparison such as `<boolean>$cc[1] != 0</boolean>`.",
                ];
                expect(d.diagnostics()).eqls(expected);
                expect(await d.typeOf("e")).eq("_error");
                await d.setBoolean("b", true);
                expect(d.diagnostics()).eqls(expected);
                await d.reload();
                expect(d.diagnostics()).eqls(expected);
            },
        );

        it(
            "of a one-pick chooser of values reaches into its one value",
            { tags: ["internal"] },
            async () => {
                const d = await load(
                    `<selectFromSequence name="s" from="5" to="5"/><p name="p0">$s</p><p name="p1">$s[1]</p><p name="n">$s.numItems</p>`,
                );
                expect(await d.text("p0")).eq("5");
                expect(await d.text("p1")).eq("＿");
                expect(await d.text("n")).eq("＿");
                expect(d.codes()).eqls(["doenet-w0100", "doenet-w0104"]);
                const several = await load(
                    `<selectFromSequence name="s" from="5" to="6" numToSelect="2"/><p name="p1">$s[1]</p><p name="n">$s.numItems</p>`,
                );
                expect(["5", "6"]).includes(await several.text("p1"));
                expect(await several.text("n")).eq("2");
            },
        );
    },
);

describe(
    "A one-shown-thing has no numItems (D72) @group4",
    { tags: principle("LISTS-1.3") },
    () => {
        it(
            "of a conditionalContent or a one-pick select names nothing",
            { tags: ["internal"] },
            async () => {
                const d = await load(
                    `<conditionalContent name="cc"><case condition="true"><math>(1,2)</math></case></conditionalContent><select name="s"><option><math>3</math></option></select><p name="p1">$cc.numItems</p><p name="p2">$s.numItems</p>`,
                );
                expect(await d.text("p1")).eq("＿");
                expect(await d.text("p2")).eq("＿");
                expect(d.codes()).eqls(["doenet-w0104", "doenet-w0104"]);
            },
        );

        it(
            "a copy picks one by its own numToSelect, not its source's",
            { tags: ["internal"] },
            async () => {
                // a copy picking several of a one-pick chooser is a collection
                const d = await load(
                    `<select name="s"><option><math>1</math></option><option><math>2</math></option></select><select name="s2" copy="$s" numToSelect="2"/><selectFromSequence name="q" from="1" to="5"/><selectFromSequence name="q2" copy="$q" numToSelect="3"/><p name="p1">$s2.numItems</p><p name="p2">$q2.numItems</p><p name="p3">$q2[2]</p>`,
                );
                expect(await d.text("p1")).eq("2");
                expect(await d.text("p2")).eq("3");
                expect(Number(await d.text("p3"))).within(1, 5);
                expect(d.codes()).eqls([]);

                // a copy picking one of a select of several has no numItems
                const e = await load(
                    `<select name="s" numToSelect="2"><option><math>1</math></option><option><math>2</math></option></select><select name="s2" copy="$s" numToSelect="1"/><p name="p1">$s2.numItems</p>`,
                );
                expect(await e.text("p1")).eq("＿");
                expect(e.codes()).eqls(["doenet-w0104"]);

                // a copy that doesn't say picks as many as its source (COPIES-1.1)
                const f = await load(
                    `<select name="s"><option><math>1</math></option></select><select name="s2" copy="$s"/><p name="p1">$s2.numItems</p>`,
                );
                expect(await f.text("p1")).eq("＿");
                expect(f.codes()).eqls(["doenet-w0104"]);
            },
        );
    },
);

describe("A chooser written with extend, or copy, of one that picks one picks one (D72, REFERENCES-1.9, COPIES-1.1) @group4", () => {
    it(
        "an index after it reaches into the pick, and it has no numItems",
        { tags: [...principle("REFERENCES-1.9", "COPIES-1.1"), "internal"] },
        async () => {
            for (const how of ["extend", "copy"]) {
                const d = await load(
                    `<select name="s"><option><point>(1,2)</point></option></select><select name="s2" ${how}="$s"/><select name="s3" copy="$s2"/><p name="p0">$s2</p><p name="p1">$s2[1]</p><p name="p2">$s2[2]</p><p name="p3">$s3[1]</p><p name="n">$s2.numItems</p>`,
                );
                expect(await d.text("p0")).eq("(1, 2)");
                expect(await d.text("p1")).eq("1");
                expect(await d.text("p2")).eq("2");
                expect(await d.text("p3")).eq("1");
                expect(await d.text("n")).eq("＿");
                expect(d.codes()).eqls(["doenet-w0104"]);
                await d.reload();
                expect(await d.text("p1")).eq("1");
                expect(await d.text("p3")).eq("1");
            }
        },
    );

    it(
        "of a one-pick chooser of values, an index after it reaches into its one value",
        { tags: [...principle("REFERENCES-1.9", "COPIES-1.1"), "internal"] },
        async () => {
            for (const how of ["extend", "copy"]) {
                const d = await load(
                    `<selectFromSequence name="a" from="5" to="5"/><selectFromSequence name="a2" ${how}="$a"/><p name="p0">$a2</p><p name="p1">$a2[1]</p>`,
                );
                expect(await d.text("p0")).eq("5");
                expect(await d.text("p1")).eq("＿");
                expect(d.codes()).eqls(["doenet-w0100"]);
            }
        },
    );

    it(
        "an index after it is decided at load from its source's options (D74)",
        { tags: [...principle("REFERENCES-1.9", "COPIES-1.1"), "internal"] },
        async () => {
            for (const how of ["extend", "copy"]) {
                const d = await load(
                    `<select name="s"><option><point>(1,2)</point></option><option><text>hi</text></option></select><select name="s2" ${how}="$s"/><p name="p1">$s2[1]</p><math name="m" extend="$s2[1]"/>`,
                );
                expect(await d.typeOf("p1")).eq("p");
                expect(await d.typeOf("m")).eq("_error");
                // named as written, `s2`, not its source
                const expected =
                    "doenet-e0095: `$s2[1]` can't be used: an index after `s2` reaches into what the pick holds, which must be one component of one type in every option, and one holds a `<point>` and another a `<text>`. Hold one type in each.";
                expect(d.diagnostics()).eqls([expected, expected]);
            }
        },
    );

    it(
        "a name some option lacks, or of different types, is named after it, not its source",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `<select name="s"><option><math name="x">1</math><math name="y">2</math></option><option><text name="x">t</text></option></select><select name="s2" extend="$s"/><p name="p1">$s2.x</p><p name="p2">$s2.y</p>`,
            );
            expect(d.diagnostics()).eqls([
                "doenet-e0094: `$s2.x` can't be used: `x` is a `<math>` in one option of `s2` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
                "doenet-e0093: `$s2.y` can't be used: option 2 of `s2` has no `y`, so what it names would change with what is shown. Give it one, or use a name every option has.",
            ]);
        },
    );

    it(
        "through a copy with no name, it is named after the nearest copy with one, or its source",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `<select name="s"><option><math name="x">1</math><math name="y">2</math></option><option><text name="x">t</text></option></select><select name="s2" extend="$s"/><group name="g">$s</group><group name="h"><group extend="$s2"/></group><p name="p1">$g.x</p><p name="p2">$g.y</p><p name="p3">$h.x</p>`,
            );
            expect(d.diagnostics()).eqls([
                "doenet-e0094: `$g.x` can't be used: `x` is a `<math>` in one option of `s` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
                "doenet-e0093: `$g.y` can't be used: option 2 of `s` has no `y`, so what it names would change with what is shown. Give it one, or use a name every option has.",
                "doenet-e0094: `$h.x` can't be used: `x` is a `<math>` in one option of `s2` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
            ]);
        },
    );

    it(
        "a copy picking several of one picking one is still a collection",
        { tags: [...principle("COPIES-1.1"), "internal"] },
        async () => {
            const d = await load(
                `<select name="s"><option><math>1</math></option><option><math>2</math></option></select><select name="s2" copy="$s" numToSelect="2"/><select name="s3" copy="$s2"/><p name="p1">$s3.numItems</p><p name="p2">$s3[2]</p>`,
            );
            expect(await d.text("p1")).eq("2");
            expect(["1", "2"]).includes(await d.text("p2"));
            expect(d.codes()).eqls([]);
        },
    );
});

describe(
    'A copy written with numToSelect="1" of a select of several is decided at load (DIAGNOSTICS-2.6) @group4',
    { tags: principle("DIAGNOSTICS-2.6") },
    () => {
        it(
            "an index after it is read at load as reaching into the pick",
            { tags: ["internal"] },
            async () => {
                const d = await load(
                    `<select name="s" numToSelect="2"><option><point>(1,2)</point></option><option><text>hi</text></option></select><select name="s2" copy="$s" numToSelect="1"/><p name="p1">$s2[1]</p><point name="P" extend="$s2[1]"/>`,
                );
                expect(await d.typeOf("p1")).eq("p");
                expect(await d.typeOf("P")).eq("_error");
                expect(d.codes()).eqls(["doenet-e0095", "doenet-e0095"]);
                await d.reload();
                expect(await d.typeOf("P")).eq("_error");
            },
        );
    },
);

describe("A one-shown-thing with nothing to show shows nothing (D73) @group4", () => {
    it(
        "while no case is shown, and while the case shown is empty",
        { tags: ["internal"] },
        async () => {
            for (const cases of [
                `<case condition="$b"><math>(1,2)</math></case>`,
                `<case condition="$b"><math>(1,2)</math></case><else/>`,
            ]) {
                const d = await load(
                    `<booleanInput name="b"/><conditionalContent name="cc">${cases}</conditionalContent><p name="p0">$cc</p><p name="p1">$cc[1]</p><math name="m" extend="$cc"/>`,
                );
                const check = async () => {
                    expect(await d.text("p0")).eq("");
                    expect(await d.text("p1")).eq("＿");
                    expect(await d.text("m")).eq("＿");
                    expect(d.codes()).includes("doenet-i0055");
                };
                await check();
                await d.setBoolean("b", true);
                expect(await d.text("p0")).eq("(1, 2)");
                expect(await d.text("p1")).eq("1");
                expect(await d.text("m")).eq("(1, 2)");
                await d.setBoolean("b", false);
                await check();
                await d.reload();
                await check();
            }
        },
    );
});

describe("A group holding a one-shown-thing that shows nothing holds nothing (D73) @group4", () => {
    it(
        "an index after it reports what an index after the one-shown-thing reports",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case></conditionalContent><group name="g">$cc</group><p name="p1">$cc[1]</p><p name="p2">$g[1]</p><math name="m1" extend="$cc[1]"/><math name="m2" extend="$g[1]"/>`,
            );
            const check = async () => {
                for (const name of ["p1", "p2", "m1", "m2"]) {
                    expect(await d.text(name)).eq("＿");
                }
                // infos, in the order reported
                expect(d.diagnostics().sort()).eqls([
                    "doenet-i0054: `$cc[1]` names nothing now, so this `<math>` is missing until it does.",
                    "doenet-i0054: `$g[1]` names nothing now, so this `<math>` is missing until it does.",
                    "doenet-w0104: No referent found for reference: `$cc[1]`",
                    "doenet-w0104: No referent found for reference: `$g[1]`",
                ]);
            };
            await check();
            await d.setBoolean("b", true);
            for (const name of ["p1", "p2", "m1", "m2"]) {
                expect(await d.text(name)).eq("1");
            }
            expect(d.diagnostics()).eqls([]);
            await d.setBoolean("b", false);
            await check();
            await d.reload();
            await check();
        },
    );

    it(
        "through a group holding such a group, and not for a group holding an empty group",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>(1,2)</math></case></conditionalContent><group name="g">$cc</group><group name="h">$g</group><group name="e"/><group name="f">$e</group><p name="p1">$h[1]</p><p name="p2">$e[1]</p><p name="p3">$f[1]</p>`,
            );
            expect(d.codes()).eqls([
                "doenet-w0104",
                "doenet-w0188",
                "doenet-w0188",
            ]);
            await d.setBoolean("b", true);
            expect(await d.text("p1")).eq("1");
        },
    );

    it(
        "of a one-pick select with no options, an index after it reports that the select made no picks",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `<select name="s"/><group name="g">$s</group><group name="h">$g</group><p name="p1">$s[1]</p><p name="p2">$g[1]</p><p name="p3">$h[1]</p><math name="m" extend="$g[1]"/>`,
            );
            expect(d.diagnostics()).eqls([
                // an index right into a select with no options is an error at
                // load (D75); through a group holding it, it is still a warning
                "doenet-e0103: `$s[1]` can't be used: `s` is a `<select>` with no options, so it never picks anything and an index into it names nothing. Give it options, or remove the reference.",
                "doenet-w0181: `$g[1]`: the `<select>` made no picks.",
                "doenet-w0181: `$h[1]`: the `<select>` made no picks.",
                // the tag's, as for `<math extend="$s[1]"/>`
                "doenet-i0054: `$g[1]` names nothing now, so this `<math>` is missing until it does.",
            ]);
        },
    );
});

describe("A reference whose meaning depends on the branch shown is an error (D74) @group4", () => {
    it(
        "a name missing from a branch, bare or on a tag, in place of the reference",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `${cc('<math name="x">1</math>', "<text>hi</text>")}<p name="p">$cc.x</p><math name="e" extend="$cc.x"/>`,
            );
            const expected =
                "doenet-e0093: `$cc.x` can't be used: the `<else>` of `cc` has no `x`, so what it names would change with what is shown. Give it one, or use a name every case has.";
            expect(d.diagnostics()).eqls([expected, expected]);
            expect(await d.typeOf("e")).eq("_error");
            await d.setBoolean("b", true);
            expect(d.diagnostics()).eqls([expected, expected]);
            expect(await d.typeOf("e")).eq("_error");
            await d.reload();
            expect(d.diagnostics()).eqls([expected, expected]);
        },
    );

    it(
        "a name of different types, bare, in place of the reference",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `${cc('<math name="x">1</math>', '<text name="x">hi</text>')}<p name="p">$cc.x</p>`,
            );
            expect(d.diagnostics()).eqls([
                "doenet-e0094: `$cc.x` can't be used: `x` is a `<math>` in one case of `cc` and a `<text>` in another, so its type would change with what is shown. Use the same type, or different names.",
            ]);
            expect(await d.text("p")).eq("");
        },
    );

    it(
        "an index after a conditionalContent of a case holding several",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `${cc("<math>1</math><math>2</math>", "<math>3</math>")}<p name="p">$cc[1]</p><math name="e" extend="$cc[1]"/>`,
            );
            const expected =
                "doenet-e0095: `$cc[1]` can't be used: an index after `cc` reaches into what the case shown holds, which must be one component of one type in every case, and case 1 holds several. To use a component inside, give it a name in each and refer to it by that name.";
            // decided at load, in the case not shown
            expect(d.diagnostics()).eqls([expected, expected]);
            expect(await d.typeOf("e")).eq("_error");
            await d.setBoolean("b", true);
            expect(d.diagnostics()).eqls([expected, expected]);
            await d.reload();
            expect(d.diagnostics()).eqls([expected, expected]);
        },
    );

    it(
        "an index after a conditionalContent of components of different types",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `${cc("<math>(1,2)</math>", "<text>hi</text>")}<p name="p">$cc[2]</p><math name="e" extend="$cc[2]"/>`,
            );
            const expected =
                "doenet-e0095: `$cc[2]` can't be used: an index after `cc` reaches into what the case shown holds, which must be one component of one type in every case, and one holds a `<math>` and another a `<text>`. Hold one type in each.";
            expect(d.diagnostics()).eqls([expected, expected]);
            expect(await d.typeOf("e")).eq("_error");
        },
    );

    it(
        "an index after a one-pick select, in every variant",
        { tags: ["internal"] },
        async () => {
            const doenetML = `<select name="s"><option><math>(1,2)</math></option><option><math>3</math><math>4</math></option></select><p name="p">$s[1]</p>`;
            for (const variant of [1, 2, 3, 4]) {
                const d = await load(doenetML, variant);
                expect(d.diagnostics()).eqls([
                    "doenet-e0095: `$s[1]` can't be used: an index after `s` reaches into what the pick holds, which must be one component of one type in every option, and option 2 holds several. To use a component inside, give it a name in each and refer to it by that name.",
                ]);
            }
        },
    );

    it(
        "an index after one named in each branch or item, decided from all of them",
        { tags: ["internal"] },
        async () => {
            // `cc` is named in each option of `s` (and of `s2`, which picks
            // several), in each case of `outer`, and in the item of `r`: an
            // index after `cc` may reach into any of them
            const inner = (a: string, b: string) =>
                `<conditionalContent name="cc"><case condition="$b">${a}</case><else>${b}</else></conditionalContent>`;
            const several = inner(
                "<math>1</math><math>2</math>",
                "<math>3</math>",
            );
            const d = await load(
                `<booleanInput name="b"/><select name="s"><option>${several}</option><option>${several}</option></select><select name="s2" numToSelect="2"><option>${several}</option><option>${several}</option></select><conditionalContent name="outer"><case condition="true">${several}</case><else>${several}</else></conditionalContent><repeat name="r" for="1 2">${several}</repeat><select name="t"><option>${inner("<math>1</math>", "<math>2</math>")}</option><option>${inner("<text>a</text>", "<text>b</text>")}</option></select><p name="p1">$s.cc[1]</p><p name="p2">$s2[2].cc[1]</p><p name="p3">$outer.cc[1]</p><p name="p4">$r[1].cc[1]</p><math name="e" extend="$s.cc[1]"/><p name="p5">$t.cc[1]</p>`,
            );
            const severalMessage = (reference: string) =>
                `doenet-e0095: \`${reference}\` can't be used: an index after \`cc\` reaches into what the case shown holds, which must be one component of one type in every case, and case 1 holds several. To use a component inside, give it a name in each and refer to it by that name.`;
            // decided at load, in the case not shown
            expect(d.diagnostics()).eqls([
                severalMessage("$s.cc[1]"),
                severalMessage("$s2[2].cc[1]"),
                severalMessage("$outer.cc[1]"),
                severalMessage("$r[1].cc[1]"),
                "doenet-e0095: `$t.cc[1]` can't be used: an index after `cc` reaches into what the case shown holds, which must be one component of one type in every case, and one holds a `<math>` and another a `<text>`. Hold one type in each.",
                // the tag's, reported as it is made
                severalMessage("$s.cc[1]"),
            ]);
            expect(await d.typeOf("e")).eq("_error");
        },
    );

    it(
        "an index after one named in an option copied into each option",
        { tags: ["internal"] },
        async () => {
            // both options are copies of `o`, which holds `cc` once
            const d = await load(
                `<booleanInput name="b"/><option name="o"><conditionalContent name="cc"><case condition="$b"><math>1</math><math>2</math></case><else><math>(3,4)</math></else></conditionalContent></option><select name="s"><option copy="$o"/><option copy="$o"/></select><p name="p">$s.cc[1]</p>`,
            );
            expect(d.codes()).eqls(["doenet-e0095"]);
        },
    );

    it(
        "an index after one named through another that shows one, decided from each of their branches",
        { tags: ["internal"] },
        async () => {
            // `cc` is named in each option of an `s` named in each case of
            // `outer` (and of `m2`, a copy, and in a repeat's item, and in a
            // select's pick), and in each option of a select with no name in a
            // case of `outer2`: the index may reach into any `cc`
            const inner = (a: string) =>
                `<conditionalContent name="cc"><case condition="$b">${a}</case><else><math>(3,4)</math></else></conditionalContent>`;
            const several = inner("<math>1</math><math>2</math>");
            const one = inner("<math>(1,2)</math>");
            const s = (a: string, b: string) =>
                `<select name="s"><option>${a}</option><option>${b}</option></select>`;
            const d = await load(
                `<booleanInput name="b"/><conditionalContent name="outer"><case condition="$b">${s(several, one)}</case><else>${s(one, one)}</else></conditionalContent><module name="m">${s(several, one)}</module><module name="m2" extend="$m"/><repeat name="r" for="1 2">${s(several, one)}</repeat><select name="t" numToSelect="2"><option>${s(several, one)}</option><option>${s(one, one)}</option></select><conditionalContent name="outer2"><case condition="$b"><select><option>${several}</option><option>${one}</option></select></case><else>${one}</else></conditionalContent><conditionalContent name="ok"><case condition="$b">${s(one, one)}</case><else>${s(one, one)}</else></conditionalContent><p name="p1">$outer.s.cc[1]</p><p name="p2">$m2.s.cc[1]</p><p name="p3">$r[1].s.cc[1]</p><p name="p4">$t[2].s.cc[1]</p><p name="p5">$outer2.cc[1]</p><p name="p6">$ok.s.cc[1]</p><math name="m6" extend="$ok.s.cc[1]"/>`,
            );
            // decided at load, in the case not shown
            expect(d.codes()).eqls([
                "doenet-e0095",
                "doenet-e0095",
                "doenet-e0095",
                "doenet-e0095",
                "doenet-e0095",
            ]);
            expect(await d.text("p6")).eq("3");
            expect(await d.typeOf("m6")).eq("math");
            expect(await d.text("m6")).eq("3");
        },
    );

    it(
        "an index after one with an else written with copy, decided at load",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `<conditionalContent name="c0"><case condition="false"><math>1</math></case><else name="e"><math>1</math><math>2</math></else></conditionalContent><conditionalContent name="c1"><case condition="false"><math>1</math></case><else name="e2"><math>(5,6)</math></else></conditionalContent><conditionalContent name="cc"><case condition="false"><math>3</math></case><else copy="$e"/></conditionalContent><conditionalContent name="cc2"><case condition="false"><math>3</math></case><else copy="$e2"/></conditionalContent><p name="p">$cc[1]</p><p name="p2">$cc2[1]</p><math name="m2" extend="$cc2[1]"/>`,
            );
            expect(d.diagnostics()).eqls([
                "doenet-e0095: `$cc[1]` can't be used: an index after `cc` reaches into what the case shown holds, which must be one component of one type in every case, and the `<else>` holds several. To use a component inside, give it a name in each and refer to it by that name.",
            ]);
            expect(await d.text("p2")).eq("5");
            expect(await d.typeOf("m2")).eq("math");
        },
    );

    it(
        "a case or option that copies one it is in is a cycle at load, not a crash",
        { tags: ["internal"] },
        async () => {
            // Each stopped the load with "Maximum call stack size exceeded":
            // following the copied case or option led back to itself
            for (const doenetML of [
                `<conditionalContent name="outer"><case name="k" condition="true"><conditionalContent><case condition="true"><conditionalContent name="cc"><case condition="true"><math>1</math></case></conditionalContent></case><case copy="$k"/></conditionalContent></case></conditionalContent><p>$outer.cc[1]</p>`,
                `<select name="outer"><option name="k"><select><option><conditionalContent name="cc"><case condition="true"><math>1</math></case></conditionalContent></option><option copy="$k"/></select></option></select><p>$outer.cc[1]</p>`,
                `<conditionalContent name="outer"><case condition="false"><math>1</math></case><else name="e"><math>3</math><conditionalContent><case condition="false"><math>4</math></case><else copy="$e"/></conditionalContent></else></conditionalContent><math extend="$outer"/>`,
                `<select name="outer"><option name="k"><math>1</math><select><option><math>2</math></option><option copy="$k"/></select></option><option><math>5</math></option></select><math extend="$outer"/>`,
            ]) {
                const d = await load(doenetML);
                expect(d.codes(), doenetML).eqls(["doenet-e0005"]);
            }
        },
    );

    it(
        "a name inside the cases of one type, and an index into one type, are fine",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `${cc('<math name="x">(1,2)</math>', '<math name="x">(3,4)</math>')}<p name="p">$cc.x $cc[1]</p>`,
            );
            expect(d.codes()).eqls([]);
            expect(await d.text("p")).eq("(3, 4) 3");
        },
    );
});

describe("A reference through a chooser inside a chooser loads (DIAGNOSTICS-2.5) @group4", () => {
    it(
        "a composite in a section in an option of one in a section in an option of another",
        { tags: ["internal"] },
        async () => {
            for (const [inner, shown] of [
                [`<group name="cc"><math>x</math></group>`, "x"],
                [
                    `<conditionalContent name="cc"><case condition="true"><math>x</math></case></conditionalContent>`,
                    "x",
                ],
            ]) {
                for (const [index, expected] of [
                    ["", shown],
                    ["[2]", "＿"],
                ]) {
                    const d = await load(
                        `<select name="s2"><option><section name="s1"><select name="s"><option><section name="s0"><p>a</p>${inner}</section></option></select></section></option></select><p name="p">$s2.s1.cc${index}</p><p name="q">$s2.s1.s.s0.cc${index}</p>`,
                    );
                    expect(await d.text("p")).eq(expected);
                    expect(await d.text("q")).eq(expected);
                }
            }
        },
    );
});

describe("A collection's type in the every-branch rule is a collection of T (D74 amendment) @group4", () => {
    const branches = (a: string, b: string) =>
        `<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b">${a}</case><else>${b}</else></conditionalContent>`;
    const repeatOfMaths = `<repeat name="x" for="1 2" valueName="v"><math>$v</math></repeat>`;

    it(
        "a repeat of maths and a select of maths name alike",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `${branches(repeatOfMaths, `<select name="x" numToSelect="2"><option><math>3</math></option><option><math>3</math></option></select>`)}<p name="p1">$cc.x</p><p name="p2">$cc.x[2]</p><p name="p3"><mathList name="ml" extend="$cc.x"/></p><math name="m" extend="$cc.x[2]"/><repeat name="r" extend="$cc.x"/>`,
            );
            expect(await d.text("p1")).eq("3, 3");
            expect(await d.text("p2")).eq("3");
            expect(await d.text("p3")).eq("3, 3");
            expect(await d.text("m")).eq("3");
            // a tag that makes its own content is made from one written tag (D78.1)
            expect(d.codes()).eqls(["doenet-e0071"]);
            await d.setBoolean("b", true);
            expect(await d.text("p1")).eq("1, 2");
            expect(await d.text("p2")).eq("2");
            expect(await d.text("m")).eq("2");
            await d.reload();
            expect(await d.text("p2")).eq("2");
        },
    );

    it(
        "collections of different item types still differ",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `${branches(repeatOfMaths, `<select name="x" numToSelect="2"><option><text>a</text></option><option><text>b</text></option></select>`)}<p name="p1">$cc.x</p>`,
            );
            expect(await d.typeOf("p1")).eq("p");
            // the message names the item types, which are what differ
            expect(d.diagnostics()).eqls([
                "doenet-e0094: `$cc.x` can't be used: `x` holds `<math>` items in one case of `cc` and `<text>` items in another, so the type of its items would change with what is shown. Use the same type, or different names.",
            ]);
        },
    );

    it(
        "collections of one tag and different item types differ too",
        { tags: ["internal"] },
        async () => {
            const repeatOfTexts = `<repeat name="x" for="1 2" valueName="v"><text>t$v</text></repeat>`;
            const selectOf = (tag: string) =>
                `<select name="x" numToSelect="2"><option><${tag}>a</${tag}></option><option><${tag}>b</${tag}></option></select>`;
            for (const [a, b] of [
                [repeatOfMaths, repeatOfTexts],
                [selectOf("math"), selectOf("text")],
            ]) {
                const d = await load(
                    `${branches(a, b)}<p name="p1">$cc.x</p><p name="p2">$cc.x[1]</p><p name="p3">$cc.x.numItems</p>`,
                );
                const expected = (reference: string) =>
                    `doenet-e0094: \`${reference}\` can't be used: \`x\` holds \`<math>\` items in one case of \`cc\` and \`<text>\` items in another, so the type of its items would change with what is shown. Use the same type, or different names.`;
                // decided at load; `numItems` is of each collection, a number
                expect(d.diagnostics()).eqls([
                    expected("$cc.x"),
                    expected("$cc.x[1]"),
                ]);
                expect(await d.text("p1")).eq("");
                expect(await d.text("p3")).eq("2");
                await d.setBoolean("b", true);
                expect(await d.text("p1")).eq("");
                expect(d.diagnostics()).eqls([
                    expected("$cc.x"),
                    expected("$cc.x[1]"),
                ]);
            }
        },
    );

    it(
        "of different item types, a property of an item differs, and one of the collection is compared by tags",
        { tags: ["internal"] },
        async () => {
            const repeatOfTexts = `<repeat name="x" for="1 2" valueName="v"><text>t$v</text></repeat>`;
            const selectOfTexts = `<select name="x" numToSelect="2"><option><text>a</text></option><option><text>b</text></option></select>`;
            for (const other of [repeatOfTexts, selectOfTexts]) {
                const d = await load(
                    `${branches(repeatOfMaths, other)}<p name="p1">$cc.x[1].value</p><math name="m" extend="$cc.x[1].value"/><p name="p2">$cc.x.value</p><p name="p3">$cc.x.numItems</p>`,
                );
                const expected = (reference: string) =>
                    `doenet-e0094: \`${reference}\` can't be used: \`x\` holds \`<math>\` items in one case of \`cc\` and \`<text>\` items in another, so the type of its items would change with what is shown. Use the same type, or different names.`;
                // the item's type differs, as for `$cc.x[1]`; `value` is no
                // property of either collection, and `numItems` is of both
                expect(d.diagnostics()).eqls([
                    expected("$cc.x[1].value"),
                    expected("$cc.x[1].value"),
                    "doenet-w0200: `$cc.x.value` names nothing: a `<repeat>` has no property `value` of its own, and a property after it does not reach into its items. To read it from one item, give its index, such as `$cc.x[1].value`.",
                ]);
                expect(await d.typeOf("m")).eq("_error");
                expect(await d.text("p3")).eq("2");
            }
        },
    );

    it(
        "a property only some of their tags have is missing in a branch",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `${branches(`<repeat name="x" for="1 2" valueName="v"><number>$v</number></repeat>`, `<selectFromSequence name="x" from="3" to="4" numToSelect="2"/>`)}<p name="p1">$cc.x.numItems</p><p name="p2">$cc.x.displayDigits</p>`,
            );
            expect(await d.text("p1")).eq("2");
            // the message names the tag that lacks it, and asks for no name
            expect(d.diagnostics()).eqls([
                "doenet-e0093: `$cc.x.displayDigits` can't be used: case 1 of `cc` has `x` as a `<repeat>`, which has no property `displayDigits`, so what it names would change with what is shown. Use a property `x` has in every case.",
            ]);
        },
    );
});

describe("The every-branch rule through an iteration or a copy (D74) @group4", () => {
    const cases = (r2: string) =>
        `<conditionalContent name="cc"><case condition="$b"><math name="r">1</math></case><else>${r2}</else></conditionalContent>`;
    const throughIteration = (r2: string, ref: string) =>
        `<booleanInput name="b"/><repeat name="outer" for="1" valueName="v">${cases(r2)}</repeat><p name="p1">${ref}</p><p name="p2"><math name="m" extend="${ref}"/></p>`;
    const throughCopy = (r2: string, ref: string) =>
        `<booleanInput name="b"/><section name="sec">${cases(r2)}</section><section name="sec2" copy="$sec"/><p name="p1">${ref}</p><p name="p2"><math name="m" extend="${ref}"/></p>`;

    for (const [how, doc, ref] of [
        ["an iteration", throughIteration, "$outer[1].cc.r"],
        ["a copy", throughCopy, "$sec2.cc.r"],
    ] as const) {
        it(
            `a name of different types through ${how}`,
            { tags: ["internal"] },
            async () => {
                const d = await load(doc(`<text name="r">t</text>`, ref));
                expect(await d.typeOf("m")).eq("_error");
                // one code bare and on a tag (#2781 decision 1)
                expect(d.codes()).eqls(["doenet-e0094", "doenet-e0094"]);
                await d.setBoolean("b", true);
                expect(await d.typeOf("m")).eq("_error");
            },
        );

        it(
            `a name some case lacks through ${how}`,
            { tags: ["internal"] },
            async () => {
                const d = await load(doc(`<math name="q">2</math>`, ref));
                expect(await d.typeOf("m")).eq("_error");
                expect(d.codes()).eqls(["doenet-e0093", "doenet-e0093"]);
            },
        );

        it(
            `a name every case has with one type through ${how}`,
            { tags: ["internal"] },
            async () => {
                const d = await load(doc(`<math name="r">2</math>`, ref));
                expect(await d.text("p1")).eq("2");
                expect(await d.text("m")).eq("2");
                await d.setBoolean("b", true);
                expect(await d.text("m")).eq("1");
                expect(d.codes()).eqls([]);
            },
        );
    }

    it(
        "a name some option of a one-pick select lacks through an iteration",
        { tags: ["internal"] },
        async () => {
            const d = await load(
                `<repeat name="outer" for="1" valueName="v"><select name="s"><option><math name="r">1</math></option><option><math name="q">2</math></option></select></repeat><p name="p1">$outer[1].s.r</p><p name="p2"><math name="m" extend="$outer[1].s.r"/></p>`,
            );
            expect(await d.typeOf("m")).eq("_error");
            expect(d.codes()).eqls(["doenet-e0093", "doenet-e0093"]);
        },
    );
});
