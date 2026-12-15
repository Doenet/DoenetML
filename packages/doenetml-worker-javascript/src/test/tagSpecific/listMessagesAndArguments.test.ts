import { describe, expect, it, vi } from "vitest";
import { createTestCore } from "../utils/test-core";
import {
    getDiagnosticsBesideTypedListTagDeprecations,
    getDiagnosticsByType,
} from "../utils/diagnostics";
import { principle } from "../principles/principle";
import {
    updateBooleanInputValue,
    updateTextInputValue,
} from "../utils/actions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

/**
 * What a `<list>` says and gives beyond its type (#2713 items 7–12): an info
 * for a text entry holding a comma, messages naming a `<list>` as written
 * (`e0005`) and suggesting an index into a list of components (`e0064`), a
 * list of what aren't values given to a function (`w0203`, VALUES-1.4, LISTS-1.7), and a
 * `<conditionalContent>` given to a function standing for what it shows
 * (CHOICES-1.8, VALUES-1.2). The editor's `e0099` is tested in `@doenet/lsp-tools`.
 */
describe("list messages and arguments @group3", async () => {
    /** The core, the text of each named component, and the diagnostics. */
    async function load(doenetML: string) {
        const { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML,
        });
        async function textOf(name: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            return stateVariables[await resolvePathToNodeIdx(name)].stateValues
                .text;
        }
        // the deprecation of each typed list tag written is checked apart
        const diagnostics = getDiagnosticsBesideTypedListTagDeprecations(
            core,
            doenetML,
        );
        return { core, resolvePathToNodeIdx, textOf, diagnostics };
    }

    /** The codes of the diagnostics `records`. */
    function codes(records: { code?: string }[]) {
        return records.map((record) => record.code);
    }

    /** The entries the infos `i0065` among `records` name. */
    function entriesWithComma(records: { code?: string; args?: any }[]) {
        return records
            .filter((record) => record.code === "doenet-i0065")
            .map((record) => record.args.entry);
    }

    describe("a text entry holding a comma (item 7)", () => {
        it("is an info naming the entry and the list as written", async () => {
            const { textOf, diagnostics } = await load(`
    <p name="p1"><list name="l" type="text"><text>red, green</text> blue</list></p>
    <p name="p2"><textList><text>x,y</text> z</textList></p>
    <p name="p3"><sort><text>b, c</text><text>a</text></sort></p>
    `);
            expect(await textOf("p1")).eq("red, green, blue");
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
            expect(codes(diagnostics.infos)).eqls([
                "doenet-i0065",
                "doenet-i0065",
                "doenet-i0065",
            ]);
            expect(diagnostics.infos.map((info) => info.args)).eqls([
                { entry: "red, green", component: "list" },
                { entry: "x,y", component: "list" },
                { entry: "b, c", component: "sort" },
            ]);
            expect(diagnostics.infos[0].message).eq(
                "The entry `red, green` of this `<list>` holds a comma, and a list shows its entries separated by commas, so where it is shown it reads as more than one entry. It is still one entry, which an index picks whole.",
            );
            // at the list
            expect(diagnostics.infos[0].position?.start.line).eq(2);
        });

        it("names no tag for a list a property makes, which the author didn't write", async () => {
            const { textOf, diagnostics } = await load(`
    <choiceInput name="ci"><choice>a, b</choice><choice>c</choice></choiceInput>
    <p name="p1">$ci.choiceTexts</p>
    <p name="p2"><textList extend="$ci.choiceTexts"/></p>
    `);
            expect(await textOf("p1")).eq("a, b, c");
            expect(diagnostics.infos.map((info) => info.args)).eqls([
                { entry: "a, b", component: "none" },
                { entry: "a, b", component: "list" },
            ]);
            expect(diagnostics.infos[0].message).eq(
                "The entry `a, b` of this list holds a comma, and a list shows its entries separated by commas, so where it is shown it reads as more than one entry. It is still one entry, which an index picks whole.",
            );
            // at the reference
            expect(diagnostics.infos[0].position?.start.line).eq(3);
        });

        it("is none for text split at its commas, an entry with none, or a list shown without commas", async () => {
            const { textOf, diagnostics } = await load(`
    <p name="p1"><list name="l1" type="text">red, green blue</list></p>
    <p name="p2"><list name="l2" type="text"><text>red</text> <text>green</text></list></p>
    <p name="p3"><list name="l3" type="text" asList="false"><text>q, r</text> s</list></p>
    <p name="p4"><list name="l4"><math>(1,2)</math> 3</list></p>
    `);
            expect(await textOf("p1")).eq("red, green blue");
            expect(await textOf("p2")).eq("red, green");
            expect(await textOf("p3")).eq("q, rs");
            expect(await textOf("p4")).eq("(1, 2), 3");
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
            expect(diagnostics.infos).eqls([]);
        });

        it("follows a referenced text and an input's value as they change", async () => {
            const { core, resolvePathToNodeIdx, textOf, diagnostics } =
                await load(`
    <textInput name="ti" prefill="a, b"/>
    <text name="t">c, d</text>
    <p name="p1"><list name="l1" type="text">$ti blue</list></p>
    <p name="p2"><list name="l2">$t blue</list></p>
    `);
            expect(await textOf("p1")).eq("a, b, blue");
            expect(await textOf("p2")).eq("c, d, blue");
            expect(entriesWithComma(diagnostics.infos)).eqls(["a, b", "c, d"]);
            expect(diagnostics.warnings).eqls([]);

            const ti = await resolvePathToNodeIdx("ti");
            await updateTextInputValue({ text: "ab", componentIdx: ti, core });
            expect(await textOf("p1")).eq("ab, blue");
            expect(entriesWithComma(diagnostics.infos)).eqls(["c, d"]);

            await updateTextInputValue({ text: "e,f", componentIdx: ti, core });
            expect(await textOf("p1")).eq("e,f, blue");
            expect(entriesWithComma(diagnostics.infos)).eqls(["c, d", "e,f"]);
            expect(diagnostics.warnings).eqls([]);
        });
        it("is none for a list in a `<setup>`, which isn't shown, and is at a reference that shows it", async () => {
            const { textOf, diagnostics } = await load(`
    <setup>
      <list name="l" type="text"><text>a, b</text> c</list>
      <module name="m"><p name="mp"><list type="text"><text>d, e</text></list></p></module>
    </setup>
    <p name="p1">$l[1].text</p>
    <p name="p2">$l</p>
    <module name="m2" copy="$m"/>
    <repeat name="r" for="1" valueName="v"><p><list type="text"><text>f, g</text></list></p></repeat>
    `);
            expect(await textOf("p1")).eq("a, b");
            expect(await textOf("p2")).eq("a, b, c");
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
            // not at the list in the `<setup>` (line 3), whose reference
            // (line 7) shows it; the module's copy shows its list, written
            // on line 4; and the repeat's list (line 9)
            expect(
                diagnostics.infos.map((info) => [
                    info.args?.entry,
                    info.position?.start.line,
                ]),
            ).eqls([
                ["a, b", 7],
                ["d, e", 4],
                ["f, g", 9],
            ]);
        });
        it("is one, at the list that shows it, for a list that is another's item, and none for a hidden list, once computed (#2731 item 25)", async () => {
            const { core, textOf } = await load(`
    <textInput name="ti" prefill="a, b"/>
    <p name="p1"><list name="l1"><textList>$ti c</textList></list></p>
    <list name="l2" type="text" hide>$ti d</list>
    <p name="p2"><list name="l3"><textList><text>e, f</text></textList> g</list></p>
    `);
            expect(await textOf("p1")).eq("a, b, c");
            expect(await textOf("p2")).eq("e, f, g");
            await textOf("l2");
            // read after every list's entries are computed: the inner
            // lists (lines 3 and 5) and the hidden one (line 4) report none
            const infos = getDiagnosticsByType(core).infos;
            expect(
                infos.map((info) => [
                    info.args?.entry,
                    info.args?.component,
                    info.position?.start.line,
                ]),
            ).eqls([
                ["a, b", "list", 3],
                ["e, f", "list", 5],
            ]);
        });
    });

    describe("an entry holding a comma, shown later (#2781)", () => {
        it("is reported when a hidden list is shown, and not for one in a `<setup>`", async () => {
            const { core, resolvePathToNodeIdx } = await load(`
    <booleanInput name="b"/>
    <textList name="l1" hide="!$b"><text>a, b</text></textList>
    <conditionalContent><case condition="$b"><textList name="l2"><text>c, d</text></textList></case></conditionalContent>
    <setup><group><textList name="l3"><text>e, f</text></textList></group></setup>
    `);
            const infos = () =>
                getDiagnosticsByType(core).infos.map((info) => [
                    info.args?.entry,
                    info.position?.start.line,
                ]);
            await core.returnAllStateVariables(false, true);
            expect(infos()).eqls([]);
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("b"),
                core,
            });
            await core.returnAllStateVariables(false, true);
            expect(infos()).eqls([
                ["a, b", 3],
                ["c, d", 4],
            ]);
        });
    });

    describe("messages name a `<list>` as written (item 8)", () => {
        it("e0005 names `<list>`, and `<mathList>` when written so", async () => {
            const { diagnostics } = await load(`
    <list name="l">1 2 $l.numItems</list>
    <list name="a">$b</list><list name="b">$a</list>
    <mathList name="m">1 $m.numItems</mathList>
    `);
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0005",
                "doenet-e0005",
                "doenet-e0005",
                "doenet-e0005",
            ]);
            expect(diagnostics.errors.map((error) => error.message)).eqls([
                "Circular dependency detected involving `<list>` component.",
                "Circular dependency detected involving `<list>` component.",
                "Circular dependency detected involving `<list>` component.",
                // a `<mathList>` is a `<list>` (it was named as written)
                "Circular dependency detected involving `<list>` component.",
            ]);
        });
    });

    describe("e0064 for a list of components suggests an index (item 10)", () => {
        it("as it does for a list of values", async () => {
            const { diagnostics } = await load(`
    <list name="l"><atom symbol="H"/><atom symbol="C"/></list>
    <atom extend="$l"/>
    <list name="ps"><p>a</p><p>b</p></list>
    <p extend="$ps"/>
    <list name="m">1 2</list>
    <math extend="$m"/>
    <list name="one"><atom symbol="O"/></list>
    <atom name="a1" extend="$one"/>
    `);
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0064",
                "doenet-e0064",
                "doenet-e0064",
            ]);
            expect(diagnostics.errors.map((error) => error.message)).eqls([
                'A `<atom>` can be made from a `<list>` only when it holds one component, and `$l` holds 2. To use one of them, write `$l[1]` or name it. To keep them all, write `<list extend="$l"/>`.',
                'A `<p>` can be made from a `<list>` only when it holds one component, and `$ps` holds 2. To use one of them, write `$ps[1]` or name it. To keep them all, write `<list extend="$ps"/>`.',
                'A `<math>` can be made from a `<list>` only when it holds one component, and `$m` holds 2. To use one of them, write `$m[1]` or name it. To keep them all, write `<list extend="$m"/>`.',
            ]);
        });

        it("and of a `<sort>` or `<shuffle>`", async () => {
            const { textOf, diagnostics } = await load(`
    <sort name="s"><math>2</math><math>1</math></sort>
    <math extend="$s"/>
    <math name="first" extend="$s[1]"/>
    <shuffle name="sh"><p>a</p><p>b</p></shuffle>
    <p extend="$sh"/>
    `);
            expect(await textOf("first")).eq("1");
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0064",
                "doenet-e0064",
            ]);
            expect(diagnostics.errors.map((error) => error.message)).eqls([
                'A `<math>` can be made from a `<sort>` only when it holds one component, and `$s` holds 2. To use one of them, write `$s[1]` or name it. To keep them all, write `<list extend="$s"/>`.',
                'A `<p>` can be made from a `<shuffle>` only when it holds one component, and `$sh` holds 2. To use one of them, write `$sh[1]` or name it. To keep them all, write `<list extend="$sh"/>`.',
            ]);
        });

        it("a `<group>` holding several still suggests a name", async () => {
            const { diagnostics } = await load(`
    <group name="g"><atom symbol="H"/><atom symbol="C"/></group>
    <atom extend="$g"/>
    `);
            expect(codes(diagnostics.errors)).eqls(["doenet-e0064"]);
            expect(diagnostics.errors[0].message).contains(
                "give it a name and refer to it by that name",
            );
        });

        it("a list whose item is a `<group>` of several suggests a name, as its index picks the group", async () => {
            const { diagnostics } = await load(`
    <list name="l"><group><atom symbol="H"/><atom symbol="C"/></group></list>
    <atom extend="$l"/>
    <shuffle name="s"><group><p>a</p><p>b</p></group><group><p>c</p><p>d</p></group></shuffle>
    <p extend="$s"/>
    <list name="one"><group><atom symbol="H"/></group><atom symbol="C"/></list>
    <atom extend="$one"/>
    `);
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0064",
                "doenet-e0064",
                "doenet-e0064",
            ]);
            expect(
                diagnostics.errors.map((error) => error.args?.indexSelectsOne),
            ).eqls(["false", "false", "true"]);
            expect(diagnostics.errors[0].message).contains(
                "give it a name and refer to it by that name",
            );
        });

        it("suggests an index only when one item makes the tag", async () => {
            // `$l[1]` of a `<p>` is no `<text>`, of an `<atom>` no
            // `<point>`: an index would be an error too
            const { textOf, diagnostics } = await load(`
    <list name="ps"><p>a</p><p>b</p></list>
    <text extend="$ps"/>
    <list name="as"><atom symbol="H"/><atom symbol="C"/></list>
    <point extend="$as"/>
    <math extend="$as"/>
    <math name="m" extend="$as[1]"/>
    <slider name="s1"/><slider name="s2"/>
    <shuffle name="ss">$s1 $s2</shuffle>
    <number extend="$ss"/>
    <list name="pd"><p>a</p><div>b</div></list>
    <text extend="$pd"/>
    <shuffle name="sd"><p>a</p><div>b</div></shuffle>
    <p extend="$sd"/>
    `);
            // of a `<p>` and a `<div>`, `$l[1]` is no `<text>`, and of a
            // `<shuffle>` may be a `<div>`, no `<p>`
            expect(codes(diagnostics.errors)).eqls([
                "doenet-e0064",
                "doenet-e0064",
                "doenet-e0064",
                "doenet-e0064",
                "doenet-e0064",
                "doenet-e0064",
            ]);
            expect(
                diagnostics.errors.map((error) => error.args?.indexSelectsOne),
            ).eqls(["false", "false", "true", "true", "false", "false"]);
            expect(await textOf("m")).eq("H");
        });
    });

    it("e0064 suggests no index when an item can't make the tag either (#2731 item 23)", async () => {
        const { diagnostics } = await load(`
    <p name="a">A</p><p name="b">B</p>
    <collect name="c" componentType="p" from="$a $b"/>
    <select name="s" numToSelect="2"><option><p>x</p></option><option><p>y</p></option></select>
    <list name="l">1 2</list>
    <list name="lp"><point>(1,2)</point><point>(3,4)</point></list>
    <pointList name="pl">(1,2) (3,4)</pointList>
    <point name="A">(1,2)</point><pointList name="pr">$A (3,4)</pointList>
    <mathList name="ml">1 2</mathList>
    <text extend="$c"/>
    <text extend="$s"/>
    <atom extend="$l"/>
    <text extend="$lp"/>
    <text extend="$pl"/>
    <text extend="$pr"/>
    <point extend="$ml"/>
    `);
        const messages = diagnostics.errors.map(({ code, message }) => [
            code,
            message,
        ]);
        const fit = (tag: string, source: string) => [
            "doenet-e0064",
            `A \`<${tag}>\` can't be made from \`${source}\`: it can hold several components, and they aren't of a type a \`<${tag}>\` can be made from, so an index into it wouldn't make one either. To show what it holds, write \`${source}\`.`,
        ];
        expect(messages).eqls([
            fit("text", "$c"),
            fit("text", "$s"),
            fit("atom", "$l"),
            fit("text", "$lp"),
            fit("text", "$pl"),
            // a point is made from a math, so `$ml[1]` is suggested
            [
                "doenet-e0064",
                'A `<point>` can be made from a `<list>` only when it holds one component, and `$ml` holds 2. To use one of them, write `$ml[1]` or name it. To keep them all, write `<list extend="$ml"/>`.',
            ],
            // counted as the document runs (`Copy.js`)
            fit("text", "$pr"),
        ]);
    });

    describe("a list given to a function (item 11)", () => {
        it("of what aren't values is a blank with w0203", async () => {
            const { textOf, diagnostics } = await load(`
    <function name="f" variables="x y">x+y</function>
    <list name="cl"><circle/><circle/></list>
    <list name="pp"><p>a</p><p>b</p></list>
    <list name="gg"><group><math>1</math><math>2</math></group><group><math>3</math><math>4</math></group></list>
    <p name="p1">$$f($cl)</p>
    <p name="p2">$$f($cl, 3)</p>
    <p name="p3"><evaluate function="$f" input="$cl"/></p>
    <p name="p4">$$f($pp)</p>
    <p name="p5">$$f($gg)</p>
    <list name="pg"><polygon vertices="(0,0) (1,0) (0,1)"/><polygon vertices="(0,0) (2,0) (0,1)"/></list>
    <list name="lb"><label>a</label><label>b</label></list>
    <list name="g1"><group><math>1</math><math>2</math></group></list>
    <p name="p6">$$f($pg)</p>
    <p name="p7">$$f($lb)</p>
    <p name="p8">$$f($g1)</p>
    <p name="n8">$g1.numItems</p>
    `);
            expect(await textOf("p1")).eq("＿");
            expect(await textOf("p2")).eq("＿ + 3");
            expect(await textOf("p3")).eq("＿");
            expect(await textOf("p4")).eq("＿");
            expect(await textOf("p5")).eq("＿");
            expect(await textOf("p6")).eq("＿");
            expect(await textOf("p7")).eq("＿");
            // one item, a group of two maths: one argument, not the two maths
            expect(await textOf("p8")).eq("＿");
            expect(await textOf("n8")).eq("1");
            expect(diagnostics.errors).eqls([]);
            expect(codes(diagnostics.warnings)).eqls([
                "doenet-w0203",
                "doenet-w0203",
                "doenet-w0203",
                "doenet-w0203",
                "doenet-w0203",
                "doenet-w0203",
                "doenet-w0203",
                "doenet-w0203",
            ]);
            expect(diagnostics.warnings.map((w) => w.args?.itemType)).eqls([
                "circle",
                "circle",
                "circle",
                "content",
                "several",
                "polygon",
                "content",
                "several",
            ]);
            expect(diagnostics.warnings[0].message).eq(
                "`$cl` holds `<circle>`s, which aren't values, so a function can't take them as arguments, and it is a blank here. To give a function a value from an item, write the item's property, as `$cl[1].` followed by the property's name.",
            );
            expect(diagnostics.warnings[3].message).eq(
                "`$pp` holds content, not values, so a function can't take its items as arguments, and it is a blank here. To give a function a value from an item, write the item's property, as `$pp[1].` followed by the property's name.",
            );
            expect(diagnostics.warnings[4].message).eq(
                "`$gg` holds an item of several components, which isn't a value, so a function can't take its items as arguments, and it is a blank here. To give a function a value an item holds, give it a name, such as `name=\"P\"`, and write `$gg[1].P`.",
            );
        });

        it("suggests what works: an item's property, or a name in an item of several", async () => {
            // what each `w0203` suggests, written: no property passes into
            // an item of several components, so a name does
            const { textOf, diagnostics } = await load(`
    <function name="h">x+1</function>
    <list name="cl"><circle radius="2"/><circle radius="3"/></list>
    <list name="pp"><p>3</p><p>4</p></list>
    <list name="gg"><group><math name="P">1</math><math>2</math></group></list>
    <repeat name="r" for="1 2" valueName="v"><math name="P">$v</math><math>2$v</math></repeat>
    <p name="c">$$h($cl[1].radius)</p>
    <p name="t">$$h($pp[1].text)</p>
    <p name="g">$$h($gg[1].P)</p>
    <p name="i">$$h($r[1].P)</p>
    <p name="w">$$h($r)</p>
    `);
            expect(await textOf("c")).eq("3");
            expect(await textOf("t")).eq("4");
            expect(await textOf("g")).eq("2");
            expect(await textOf("i")).eq("2");
            expect(await textOf("w")).eq("＿ + 1");
            expect(codes(diagnostics.warnings)).eqls(["doenet-w0203"]);
            expect(diagnostics.warnings[0].args?.itemType).eq("several");
        });

        it("of booleans keeps saying they are true or false, not numbers", async () => {
            const { textOf, diagnostics } = await load(`
    <function name="f" variables="x y">x+y</function>
    <list name="bl"><boolean>true</boolean><boolean>false</boolean></list>
    <booleanInput name="b1"/><booleanInput name="b2"/>
    <list name="bi">$b1 $b2</list>
    <booleanList name="bb">true false</booleanList>
    <p name="p1">$$f($bl)</p>
    <p name="p2"><evaluate function="$f" input="$bi"/></p>
    <p name="p3">$$f($bb)</p>
    `);
            expect(await textOf("p1")).eq("＿");
            expect(await textOf("p2")).eq("＿");
            expect(await textOf("p3")).eq("＿");
            expect(codes(diagnostics.warnings)).eqls([
                "doenet-w0203",
                "doenet-w0203",
                "doenet-w0203",
            ]);
            expect(diagnostics.warnings.map((w) => w.args?.reason)).eqls([
                "booleanAsNumber",
                "booleanAsNumber",
                "booleanAsNumber",
            ]);
        });

        it("of objects that stand in as maths gives their maths, as one does (REFERENCES-2.2)", async () => {
            const { textOf, diagnostics } = await load(`
    <function name="f" variables="x y">x+y</function>
    <function name="g">10x</function>
    <list name="at"><atom symbol="H"/><atom symbol="C"/></list>
    <atom name="a" symbol="H"/>
    <list name="pl"><point>(1,2)</point><point>(3,4)</point></list>
    <point name="P">(1,2)</point>
    <p name="p1">$$f($at)</p>
    <p name="p2">$$g($a)</p>
    <p name="p3">$$f($pl)</p>
    <p name="p4">$$f($P)</p>
    <p name="p5">$$f($at.atomicNumber)</p>
    <p name="p6">$$f($at[1].atomicNumber, $at[2].atomicNumber)</p>
    <list name="vl"><vector>(1,2)</vector><vector>(3,4)</vector></list>
    <list name="ml"><m>x</m><m>y</m></list>
    <list name="fl"><function>x^2</function><function>x</function></list>
    <list name="il"><interval>(1,2)</interval><interval>(3,4)</interval></list>
    <p name="p7">$$f($vl)</p>
    <p name="p8">$$f($ml)</p>
    <p name="p9">$$f($fl)</p>
    <p name="p10">$$f($il)</p>
    `);
            expect(await textOf("p1")).eq("C + H");
            expect(await textOf("p2")).eq("10 H");
            expect(await textOf("p3")).eq("(4, 6)");
            // a point is one argument (LISTS-1.7), so `f` of two variables
            // is missing its second
            expect(await textOf("p4")).eq("＿");
            expect(await textOf("p6")).eq("7");
            expect(await textOf("p7")).eq("(4, 6)");
            expect(await textOf("p8")).eq("x + y");
            expect(await textOf("p9")).eq("x² + x");
            expect(await textOf("p10")).eq("(1, 2) + (3, 4)");
            expect(diagnostics.warnings.map((w) => w.code)).not.contains(
                "doenet-w0203",
            );
        });
    });

    describe("what isn't a value given to a function by itself (#2731 items 19–21)", () => {
        it("one object is w0203 at the reference, as a list of them is, also in brackets", async () => {
            const { textOf, diagnostics } = await load(`
    <function name="f">x^2</function>
    <circle name="c"/>
    <list name="cl"><circle/><circle center="(2,2)"/></list>
    <p name="p1">$$f($c)</p>
    <p name="p2"><evaluate function="$f" input="$c"/></p>
    <p name="p3">$$f(($cl))</p>
    <p name="p4"><evaluate function="$f" input="($cl)"/></p>
    `);
            for (const name of ["p1", "p2", "p3", "p4"]) {
                expect(await textOf(name), name).eq("＿²");
            }
            expect(diagnostics.errors).eqls([]);
            expect(
                diagnostics.warnings.map(({ code, message, position }) => [
                    code,
                    message,
                    position?.start.line,
                ]),
            ).eqls([
                [
                    "doenet-w0203",
                    "`$c` is a `<circle>`, which isn't a value, so a function can't take it as an argument, and it is a blank here. To give a function a value from it, write its property, as `$c.` followed by the property's name.",
                    5,
                ],
                [
                    "doenet-w0203",
                    "`$c` is a `<circle>`, which isn't a value, so a function can't take it as an argument, and it is a blank here. To give a function a value from it, write its property, as `$c.` followed by the property's name.",
                    6,
                ],
                [
                    "doenet-w0203",
                    "`$cl` holds `<circle>`s, which aren't values, so a function can't take them as arguments, and it is a blank here. To give a function a value from an item, write the item's property, as `$cl[1].` followed by the property's name.",
                    7,
                ],
                [
                    "doenet-w0203",
                    "`$cl` holds `<circle>`s, which aren't values, so a function can't take them as arguments, and it is a blank here. To give a function a value from an item, write the item's property, as `$cl[1].` followed by the property's name.",
                    8,
                ],
            ]);
        });

        it(
            "a group of several is w0203, directly and as what a conditionalContent shows, pointing to a collect (LISTS-1.7)",
            { tags: principle("LISTS-2.4") },
            async () => {
                const { textOf, diagnostics } = await load(`
    <function name="f" variables="x y">x+y</function>
    <function name="f1">x^2</function>
    <group name="g"><math>1</math><math>2</math></group>
    <conditionalContent name="cc"><case condition="true"><group><math>1</math><math>2</math></group></case></conditionalContent>
    <conditionalContent name="cc2"><case condition="true"><math>1</math><math>2</math></case></conditionalContent>
    <collect name="co" componentType="math" from="$g"/>
    <collect name="cco" componentType="math" from="$cc"/>
    <collect name="cco2" componentType="math" from="$cc2"/>
    <p name="p1">$$f($g)</p>
    <p name="p2">$$f1($g)</p>
    <p name="p3"><evaluate function="$f" input="$g"/></p>
    <p name="p4">$$f($cc)</p>
    <p name="p5"><evaluate function="$f" input="$cc"/></p>
    <p name="p6">$$f($co)</p>
    <p name="p7">$$f($cco)</p>
    <p name="p8">$$f($cc2)</p>
    <p name="p9"><evaluate function="$f" input="$cc2"/></p>
    <p name="p10">$$f($cco2)</p>
    `);
                const texts: string[] = [];
                for (const name of [
                    "p1",
                    "p2",
                    "p3",
                    "p4",
                    "p5",
                    "p6",
                    "p7",
                    "p8",
                    "p9",
                    "p10",
                ]) {
                    texts.push(await textOf(name));
                }
                // a case holding several components without a written
                // `<group>` is a wrapper of several too (LISTS-2.4), so the same
                // (LISTS-1.7)
                expect(texts).eqls([
                    "＿",
                    "＿²",
                    "＿",
                    "＿",
                    "＿",
                    "3",
                    "3",
                    "＿",
                    "＿",
                    "3",
                ]);
                expect(diagnostics.errors).eqls([]);
                const group =
                    '`$g` holds several components, a container, not a value, so a function can\'t take it as an argument, and it is a blank here. To give a function the maths it holds, make them a list first, such as `<collect name="x" componentType="math" from="$g"/>`, and give the function `$x`.';
                const shown =
                    '`$cc` can show several components together, a container, not a value, so a function can\'t take what it shows as an argument, and it is a blank here. To give a function the maths it shows, make them a list first, such as `<collect name="x" componentType="math" from="$cc"/>`, and give the function `$x`.';
                expect(
                    diagnostics.warnings.map(({ code, message }) => [
                        code,
                        message,
                    ]),
                ).eqls([
                    ["doenet-w0203", group],
                    ["doenet-w0203", group],
                    ["doenet-w0203", group],
                    ["doenet-w0203", shown],
                    ["doenet-w0203", shown],
                    ["doenet-w0203", shown.replaceAll("$cc", "$cc2")],
                    ["doenet-w0203", shown.replaceAll("$cc", "$cc2")],
                ]);
            },
        );

        it("content a conditionalContent shows beside another argument is w0203 at the reference (item 21)", async () => {
            const { textOf, diagnostics } = await load(`
    <function name="f" variables="x y">x+y</function>
    <conditionalContent name="cc"><case condition="true"><p>hi</p></case></conditionalContent>
    <p name="p1">$$f($cc, 1)</p>
    <p name="p2"><evaluate function="$f" input="$cc 1"/></p>
    `);
            expect(await textOf("p1")).eq("＿ + 1");
            expect(await textOf("p2")).eq("＿ + 1");
            expect(diagnostics.errors).eqls([]);
            expect(
                diagnostics.warnings.map(({ code, message, position }) => [
                    code,
                    message,
                    position?.start.line,
                ]),
            ).eqls(
                [4, 5].map((line) => [
                    "doenet-w0203",
                    "`$cc` can show content, which isn't a value, so a function can't take what it shows as an argument, and it is a blank here. To give a function a value from it, write a property of what it shows, as `$cc.` followed by the property's name.",
                    line,
                ]),
            );
        });

        it("an input or slider is given its value, also as what a group or conditionalContent shows", async () => {
            const { textOf, diagnostics } = await load(`
    <function name="f">x^2</function>
    <slider name="s" from="2" to="5"/>
    <choiceInput name="ci" preselectChoice="1"><choice>3</choice><choice>4</choice></choiceInput>
    <group name="g"><slider from="2" to="5"/></group>
    <conditionalContent name="cc"><case condition="true"><slider from="2" to="5"/></case></conditionalContent>
    <p name="p1">$$f($s)</p>
    <p name="p2"><evaluate function="$f" input="$s"/></p>
    <p name="p3">$$f($ci)</p>
    <p name="p4"><evaluate function="$f" input="$ci"/></p>
    <p name="p5">$$f($g)</p>
    <p name="p6">$$f($cc)</p>
    `);
            const texts: string[] = [];
            for (const name of ["p1", "p2", "p3", "p4", "p5", "p6"]) {
                texts.push(await textOf(name));
            }
            expect(texts).eqls(["4", "4", "9", "9", "4", "4"]);
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
        });
    });

    describe("a `<conditionalContent>` given to a function (item 12)", () => {
        it("stands for what it shows, as in an `<evaluate>`'s input, as it changes", async () => {
            const { core, resolvePathToNodeIdx, textOf, diagnostics } =
                await load(`
    <function name="f" variables="x y">x+y</function>
    <function name="g">x+1</function>
    <booleanInput name="b"/><booleanInput name="c"/>
    <conditionalContent name="cc">
      <case condition="$b"><list>1 2</list></case>
      <case condition="$c"></case>
      <else><math>5</math></else>
    </conditionalContent>
    <p name="f1">$$f($cc)</p>
    <p name="g1">$$g($cc)</p>
    <p name="f7">$$f($cc, 7)</p>
    <p name="fe"><evaluate function="$f" input="$cc"/></p>
    <p name="ge"><evaluate function="$g" input="$cc"/></p>
    `);
            async function all() {
                return [
                    await textOf("f1"),
                    await textOf("fe"),
                    await textOf("g1"),
                    await textOf("ge"),
                    await textOf("f7"),
                ];
            }
            // one value is one argument
            expect(await all()).eqls(["＿", "＿", "6", "6", "12"]);

            // a list shown spreads
            const b = await resolvePathToNodeIdx("b");
            const c = await resolvePathToNodeIdx("c");
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: b,
                core,
            });
            expect(await all()).eqls(["3", "3", "＿", "＿", "＿"]);

            // an empty case shows nothing, so gives no argument (VALUES-1.2)
            await updateBooleanInputValue({
                boolean: false,
                componentIdx: b,
                core,
            });
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: c,
                core,
            });
            expect(await all()).eqls(["＿", "＿", "＿", "＿", "＿"]);

            // and back to one value
            await updateBooleanInputValue({
                boolean: false,
                componentIdx: c,
                core,
            });
            expect(await all()).eqls(["＿", "＿", "6", "6", "12"]);
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
        });

        it("a name every branch declares as a list gives the shown list's items, as in an `<evaluate>`'s input, as it changes", async () => {
            const { core, resolvePathToNodeIdx, textOf, diagnostics } =
                await load(`
    <function name="f" variables="x y">x+y</function>
    <booleanInput name="b"/>
    <conditionalContent name="cc">
      <case condition="$b"><numberList name="x">1 2</numberList></case>
      <else><p><mathList name="x">3 4</mathList></p></else>
    </conditionalContent>
    <select name="s"><option><mathList name="y">5 6</mathList></option></select>
    <conditionalContent name="cc2">
      <case condition="$b"><list name="z"><circle/><circle/></list></case>
      <else><list name="z"><circle/></list></else>
    </conditionalContent>
    <p name="p1">$$f($cc.x)</p>
    <p name="p2"><evaluate function="$f" input="$cc.x"/></p>
    <p name="p3">$$f($s.y)</p>
    <p name="p4">$$f($cc2.z)</p>
    <p name="p5"><evaluate function="$f" input="$cc2.z"/></p>
    `);
            async function all() {
                const texts: string[] = [];
                for (const name of ["p1", "p2", "p3", "p4", "p5"]) {
                    texts.push(await textOf(name));
                }
                return texts;
            }
            expect(await all()).eqls(["7", "7", "11", "＿", "＿"]);
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("b"),
                core,
            });
            expect(await all()).eqls(["3", "3", "11", "＿", "＿"]);
            expect(diagnostics.errors).eqls([]);
            // a list of what aren't values is a blank, as one not in
            // branches is
            expect(
                diagnostics.warnings.map(({ code, message, position }) => [
                    code,
                    message,
                    position?.start.line,
                ]),
            ).eqls(
                [16, 17].map((line) => [
                    "doenet-w0203",
                    "`$cc2.z` holds `<circle>`s, which aren't values, so a function can't take them as arguments, and it is a blank here. To give a function a value from an item, write the item's property, as `$cc2.z[1].` followed by the property's name.",
                    line,
                ]),
            );
        });

        it("a name the branches declare as lists of different item types is the every-branch error, not a type mix", async () => {
            const { textOf, diagnostics } = await load(`
    <function name="f" variables="x y">x+y</function>
    <conditionalContent name="cc">
      <case condition="true"><mathList name="x">1 2</mathList></case>
      <else><list name="x"><circle/><circle/></list></else>
    </conditionalContent>
    <p name="p1">$$f($cc.x)</p>
    <p name="p2">$cc.x</p>
    `);
            expect(await textOf("p1")).eq("");
            expect(await textOf("p2")).eq("");
            // as the reference by itself, `doenet-e0094` naming the item
            // types, not `doenet-w0203` for the case not shown
            expect(diagnostics.warnings.map(({ code }) => code)).not.contain(
                "doenet-w0203",
            );
            expect(
                diagnostics.errors
                    .filter(({ code }) => code === "doenet-e0094")
                    .map(({ position }) => position?.start.line),
            ).eqls([7, 8]);
        });

        it("a name a case declares only inside a nested `<conditionalContent>` gives the shown list's items (#2781)", async () => {
            const { core, resolvePathToNodeIdx, textOf, diagnostics } =
                await load(`
    <function name="f" variables="x y">x+y</function>
    <booleanInput name="b"/>
    <conditionalContent name="cc">
      <case condition="$b">
        <conditionalContent>
          <case condition="true"><mathList name="x">1 2</mathList></case>
        </conditionalContent>
      </case>
      <else><mathList name="x">3 4</mathList></else>
    </conditionalContent>
    <p name="p1">$$f($cc.x)</p>
    <p name="p2"><evaluate function="$f" input="$cc.x"/></p>
    `);
            expect([await textOf("p1"), await textOf("p2")]).eqls(["7", "7"]);
            await updateBooleanInputValue({
                boolean: true,
                componentIdx: await resolvePathToNodeIdx("b"),
                core,
            });
            expect([await textOf("p1"), await textOf("p2")]).eqls(["3", "3"]);
            expect(diagnostics.errors).eqls([]);
            expect(diagnostics.warnings).eqls([]);
        });

        it("a name in an iteration of a repeat gives a list's items, and an iteration of several is a blank (#2781)", async () => {
            const { textOf, diagnostics } = await load(`
    <function name="f">x^2</function>
    <function name="g" variables="x y">x+y</function>
    <repeatForSequence name="r" length="2" valueName="v">
      <mathList name="l">$v 5</mathList>
      <math name="m">$v+1</math>
    </repeatForSequence>
    <repeatForSequence name="r2" length="2"><math>1</math><math>2</math></repeatForSequence>
    <p name="p1">$$g($r[2].l)</p>
    <p name="p2"><evaluate function="$g" input="$r[2].l"/></p>
    <p name="p3">$$f($r[2].m)</p>
    <p name="p4">$$f($r2[1])</p>
    <p name="p5"><evaluate function="$f" input="$r2[1]"/></p>
    `);
            const texts: string[] = [];
            for (const name of ["p1", "p2", "p3", "p4", "p5"]) {
                texts.push(await textOf(name));
            }
            // the list's items are the arguments, a math is one, and an
            // iteration of several is a container, as a `<group>` of
            // several is (LISTS-1.7)
            expect(texts).eqls(["7", "7", "9", "＿²", "＿²"]);
            expect(diagnostics.errors).eqls([]);
            expect(
                diagnostics.warnings.map(({ code, message, position }) => [
                    code,
                    message,
                    position?.start.line,
                ]),
            ).eqls(
                [12, 13].map((line) => [
                    "doenet-w0203",
                    '`$r2[1]` holds several components, a container, not a value, so a function can\'t take it as an argument, and it is a blank here. To give a function the maths it holds, make them a list first, such as `<collect name="x" componentType="math" from="$r2[1]"/>`, and give the function `$x`.',
                    line,
                ]),
            );
        });

        it(
            "stands for what it shows when nested, through a reload, but not a case of several (LISTS-1.7)",
            { tags: principle("LISTS-2.4") },
            async () => {
                const doenetML = `
    <function name="f2" variables="x y">x+y</function>
    <function name="f3" variables="x y z">x+y+z</function>
    <booleanInput name="b"/><booleanInput name="c"/>
    <conditionalContent name="cc">
      <case condition="$b">
        <conditionalContent>
          <case condition="$c"><list>1 2</list></case>
          <else><math>10</math></else>
        </conditionalContent>
      </case>
      <else><mathList>3 4</mathList></else>
    </conditionalContent>
    <conditionalContent name="mix">
      <case condition="$c"><math>1</math><list>2 3</list></case>
      <else><math>5</math> <math>6</math> <math>7</math></else>
    </conditionalContent>
    <p name="n1">$$f2($cc)</p>
    <p name="ne"><evaluate function="$f2" input="$cc"/></p>
    <p name="m1">$$f3($mix)</p>
    <p name="me"><evaluate function="$f3" input="$mix"/></p>
    `;
                let { core, resolvePathToNodeIdx, scoreState } =
                    await createTestCore({ doenetML });
                async function all() {
                    const stateVariables = await core.returnAllStateVariables(
                        false,
                        true,
                    );
                    const names = ["n1", "ne", "m1", "me"];
                    const texts: string[] = [];
                    for (const name of names) {
                        texts.push(
                            stateVariables[await resolvePathToNodeIdx(name)]
                                .stateValues.text,
                        );
                    }
                    return texts;
                }
                async function set(name: string, boolean: boolean) {
                    await updateBooleanInputValue({
                        boolean,
                        componentIdx: await resolvePathToNodeIdx(name),
                        core,
                    });
                }
                // A case holding several components (a math and a list, or
                // three maths) is a wrapper of several, a container (LISTS-2.4),
                // so `$mix` given to a function is a type mix, a blank with
                // `doenet-w0203`, whichever case shows (LISTS-1.7, #2731 item
                // 20). #2717 had it spread them (18, then 6); that predates LISTS-1.7, which says a `<group>` of several shown is not
                // spread, and a case of several is the same.
                const mixWarnings = [
                    ["doenet-w0203", 20],
                    ["doenet-w0203", 21],
                ];
                const warningsOf = (c: typeof core) =>
                    getDiagnosticsBesideTypedListTagDeprecations(
                        c,
                        doenetML,
                    ).warnings.map(({ code, position }) => [
                        code,
                        position?.start.line,
                    ]);
                expect(warningsOf(core)).eqls(mixWarnings);
                expect(await all()).eqls(["7", "7", "＿", "＿"]);
                // the inner one shows one value
                await set("b", true);
                expect(await all()).eqls(["＿", "＿", "＿", "＿"]);
                // the inner one shows a list
                await set("c", true);
                expect(await all()).eqls(["3", "3", "＿", "＿"]);

                await core.saveImmediately();
                ({ core, resolvePathToNodeIdx, scoreState } =
                    await createTestCore({
                        doenetML,
                        initialState: scoreState.state,
                    }));
                expect(await all()).eqls(["3", "3", "＿", "＿"]);
                await set("b", false);
                expect(await all()).eqls(["7", "7", "＿", "＿"]);
                expect(warningsOf(core)).eqls(mixWarnings);
            },
        );

        it(
            "with no case shown gives none, and a one-pick select stands for its pick (LISTS-2.4, DIAGNOSTICS-2.1)",
            { tags: principle("LISTS-2.4", "DIAGNOSTICS-2.1") },
            async () => {
                const { textOf, diagnostics } = await load(`
    <function name="f" variables="x y">x+y</function>
    <function name="h" variables="x">x+1</function>
    <conditionalContent name="none"><case condition="false"><math>1</math></case></conditionalContent>
    <conditionalContent name="cc"><case condition="true"><list>1 2</list></case></conditionalContent>
    <conditionalContent name="cc2" extend="$cc"/>
    <select name="s"><option><list>3 4</list></option></select>
    <p name="p1">$$f($none, 4)</p>
    <p name="p2"><evaluate function="$f" input="$none 4"/></p>
    <p name="p3">$$f($cc2)</p>
    <p name="p4">$$f($s)</p>
    <p name="p5"><evaluate function="$f" input="$s"/></p>
    <group name="gr"><list>1 2</list></group>
    <p name="p6">$$h($gr)</p>
    <conditionalContent name="two"><else><math>1</math><math>2</math></else></conditionalContent>
    <conditionalContent name="gtwo"><else><group><math>1</math><math>2</math></group></else></conditionalContent>
    <conditionalContent name="para"><else><p>q</p></else></conditionalContent>
    <p name="p7">$$f($two)</p>
    <p name="p8">$$h($two)</p>
    <p name="p9">$$f($gtwo)</p>
    <p name="p10">$$h($gtwo)</p>
    <p name="p11">$$f($para, 1)</p>
    `);
                expect(await textOf("p1")).eq("＿");
                expect(await textOf("p2")).eq("＿");
                expect(await textOf("p3")).eq("3");
                expect(await textOf("p4")).eq("7");
                expect(await textOf("p5")).eq("7");
                // a `<group>` of one list stands for the list (LISTS-2.4), which
                // spreads: two arguments to a function of one (#2794)
                expect(await textOf("p6")).eq("＿");
                // several components shown, in a case or a `<group>`, are a
                // container, not spread (LISTS-1.7, #2731 item 20)
                expect(await textOf("p7")).eq("＿");
                expect(await textOf("p8")).eq("＿ + 1");
                expect(await textOf("p9")).eq("＿");
                expect(await textOf("p10")).eq("＿ + 1");
                // what isn't a value shown is a blank in its place (#2731 item
                // 21)
                expect(await textOf("p11")).eq("＿ + 1");
                expect(diagnostics.errors).eqls([]);
                expect(
                    diagnostics.warnings.map(({ code, message }) => [
                        code,
                        message.slice(0, 22),
                    ]),
                ).eqls([
                    ["doenet-w0203", "`$two` can show severa"],
                    ["doenet-w0203", "`$two` can show severa"],
                    ["doenet-w0203", "`$gtwo` can show sever"],
                    ["doenet-w0203", "`$gtwo` can show sever"],
                    ["doenet-w0203", "`$para` can show conte"],
                    // one argument to a function of two, and two to a
                    // function of one (LISTS-1.7, #2794)
                    ["doenet-w0249", "`$$f($none, 4)` gives "],
                    ["doenet-w0249", "This `<evaluate>` give"],
                    ["doenet-w0249", "`$$h($gr)` gives the f"],
                ]);
            },
        );
    });
});
